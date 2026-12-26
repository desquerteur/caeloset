//! Only compiled for tests. The test owns a fresh session bus, never the system bus.
use super::{connection, interface, HashMap, Helper, Subject, ACTION};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zbus_polkit::policykit1::AuthorizationResult;

struct FakeAuthority {
    first_caller: String,
    seen: Arc<Mutex<Vec<String>>>,
}

#[interface(name = "org.freedesktop.PolicyKit1.Authority")]
impl FakeAuthority {
    fn check_authorization(
        &self,
        subject: Subject<'_>,
        action: &str,
        details: HashMap<String, String>,
        flags: u32,
        cancel: &str,
    ) -> zbus::fdo::Result<AuthorizationResult<'static>> {
        let caller = subject.bus_name().map(|name| name.as_str()).unwrap_or_default();
        if action != ACTION || flags != 0 || !details.is_empty() || !cancel.is_empty() {
            return Err(zbus::fdo::Error::Failed("Unexpected request".into()));
        }
        let mut seen = self.seen.lock().unwrap();
        seen.push(caller.to_owned());
        let (is_authorized, is_challenge) = match seen.len() {
            1 => (caller == self.first_caller, false),
            2 => (false, false),
            3 => (false, true),
            _ => return Err(zbus::fdo::Error::Failed("Simulated outage".into())),
        };
        Ok(AuthorizationResult { is_authorized, is_challenge, details: HashMap::new() })
    }
}

#[zbus::proxy(
    interface = "io.github.desquerteur.CaeloSet.Helper1",
    default_service = "io.github.desquerteur.CaeloSet.TestHelper",
    default_path = "/io/github/desquerteur/CaeloSet/Helper1"
)]
trait Probe {
    fn check_access(&self) -> zbus::Result<bool>;
}

struct FixtureBus(std::process::Child);

impl Drop for FixtureBus {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "requires dbus-daemon in a disposable Linux environment"]
fn private_authority_checks_the_actual_caller() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    // Never use a system bus or the developer's desktop bus, even when run by hand.
    let mut daemon = FixtureBus(Command::new("dbus-daemon")
        .args(["--session", "--nofork", "--print-address=1", "--nosyslog"])
        .stdout(Stdio::piped())
        .spawn().expect("private session bus"));
    let mut address = String::new();
    let pipe = daemon.0.stdout.take().unwrap();
    BufReader::new(pipe).read_line(&mut address).unwrap();
    assert!(address.starts_with("unix:"));
    zbus::block_on(async {
        let connect = || connection::Builder::address(address.trim())
            .method_timeout(Duration::from_secs(3));
        let one = connect().build().await.unwrap();
        let two = connect().build().await.unwrap();
        let first = one.unique_name().unwrap().as_str().to_owned();
        let second = two.unique_name().unwrap().as_str().to_owned();
        assert_ne!(first, second);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let fixture = FakeAuthority { first_caller: first.clone(), seen: Arc::clone(&seen) };
        let _authority = connect()
            .name("org.freedesktop.PolicyKit1")
            .serve_at("/org/freedesktop/PolicyKit1/Authority", fixture)
            .build().await.unwrap();
        let _server = connect()
            .name("io.github.desquerteur.CaeloSet.TestHelper")
            .serve_at("/io/github/desquerteur/CaeloSet/Helper1", Helper)
            .build().await.unwrap();
        let client = ProbeProxy::new(&one).await.unwrap();
        let other = ProbeProxy::new(&two).await.unwrap();
        assert!(client.check_access().await.unwrap());
        assert!(!other.check_access().await.unwrap());
        assert!(!client.check_access().await.unwrap());
        assert!(!client.check_access().await.unwrap());
        assert_eq!(*seen.lock().unwrap(), vec![first.clone(), second, first.clone(), first]);
    });
}
