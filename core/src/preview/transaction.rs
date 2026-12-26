//! MIT protocol endpoint. No process launch, privilege grant or UI activation.
//! Only the root broker may own the other end of its private worker socket.
use super::{Metadata, Preview};
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

const REVIEW: Duration = Duration::from_secs(60);
const IO: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub nonce: String,
    pub previous: Preview,
    pub target: Preview,
    pub sha256: String,
}

impl Plan {
    pub const NAME: &'static str = "caeloset-preview";
    pub const ARCH: &'static str = "x86_64";

    fn row(&self) -> String {
        format!("{} {} {} {} {} {} 0\n", self.nonce, Self::NAME, Self::ARCH,
            self.previous.package_version(), self.target.package_version(), self.sha256)
    }
}

fn hex(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn invalid() -> io::Error {
    io::Error::from(io::ErrorKind::InvalidData)
}

/// Non-cloneable and one-shot. Dropping this object closes the private channel.
/// The broker must also watch bus disconnects while awaiting a response.
pub struct Review {
    socket: UnixStream,
    sender: String,
    plan: Plan,
    deadline: Instant,
}

impl Review {
    /// The caller supplies the unique name from the authorized message header,
    /// not a UI argument. Use only after Inputs::receive and independent version checks.
    pub fn prepare(mut socket: UnixStream, sender: &str, old: Preview, verified: &Metadata)
        -> io::Result<Self>
    {
        if sender.len() < 2 || !sender.starts_with(':') || sender.len() > 255
            || !sender[1..].bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            || old.0 == 0 || verified.version <= old || !hex(&verified.sha256, 64) {
            return Err(invalid());
        }
        let deadline = Instant::now() + REVIEW;
        socket.set_write_timeout(Some(IO))?;
        let request = format!("PREPARE1 {} {} {}\n", old.0, verified.version.0, verified.sha256);
        socket.write_all(request.as_bytes())?;
        let mut line = Vec::new();
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() || line.len() >= 255 { return Err(invalid()); }
            socket.set_read_timeout(Some(left))?;
            let mut byte = [0];
            socket.read_exact(&mut byte)?;
            line.push(byte[0]);
            if byte[0] == b'\n' { break; }
        }
        let text = std::str::from_utf8(&line).map_err(|_| invalid())?;
        let nonce = text.strip_prefix("PLAN1 ").and_then(|s| s.split_once(' '))
            .map(|pair| pair.0).filter(|s| hex(s, 32)).ok_or_else(invalid)?;
        let plan = Plan {
            nonce: nonce.to_owned(), previous: old, target: verified.version,
            sha256: verified.sha256.clone(),
        };
        if text != format!("PLAN1 {}", plan.row()) || Instant::now() >= deadline {
            return Err(invalid());
        }
        Ok(Self { socket, sender: sender.to_owned(), plan, deadline })
    }

    pub fn plan(&self) -> &Plan { &self.plan }

    /// Only the broker supplies the live sender and fresh authorization.
    pub fn respond(self, sender: &str, reply: &Plan, authorized: bool, consent: bool) -> Delivery {
        self.dispatch(sender, reply, authorized, consent, Duration::from_secs(180))
    }

    fn dispatch(mut self, sender: &str, reply: &Plan, authorized: bool, consent: bool,
                eof_wait: Duration) -> Delivery {
        if !consent || !authorized || sender != self.sender || reply != &self.plan
            || Instant::now() >= self.deadline {
            return Delivery::NotSent;
        }
        // Reject pipelined bytes, EOF and pending errors before dispatch.
        if self.socket.set_nonblocking(true).is_err() { return Delivery::NotSent; }
        let idle = matches!(self.socket.read(&mut [0]),
            Err(ref err) if err.kind() == io::ErrorKind::WouldBlock);
        if !idle || self.socket.set_nonblocking(false).is_err()
            || self.socket.set_read_timeout(Some(eof_wait)).is_err()
            || Instant::now() >= self.deadline {
            return Delivery::NotSent;
        }
        // From the first write attempt, no cancellation, kill or retry is safe.
        let message = format!("COMMIT1 {}", self.plan.row());
        if self.socket.write_all(message.as_bytes()).is_err() { return Delivery::Uncertain; }
        match self.socket.read(&mut [0]) {
            Ok(0) => Delivery::SentAwaitingVerification,
            _ => Delivery::Uncertain,
        }
    }
}

/// None of these states proves installation. Always reap the original child;
/// reconcile any attempted dispatch against its exit status and installed state.
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Delivery {
    NotSent,
    Uncertain,
    SentAwaitingVerification,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn wire_consent_is_exact_and_one_shot() {
        for case in ["yes", "no", "sender", "auth", "stale", "nonce", "digest", "extra", "disconnect",
                     "empty", "partial", "trailing", "noise", "timeout"] {
            let (client, mut worker) = UnixStream::pair().unwrap();
            let hash = "ab".repeat(32);
            let verified = Metadata { version: Preview(2), size: 12, sha256: hash.clone(),
                notes_en: "test".into(), notes_de: "Test".into() };
            let task = thread::spawn(move || {
                worker.set_read_timeout(Some(IO)).unwrap();
                let expected = format!("PREPARE1 1 2 {hash}\n");
                let mut buf = vec![0; expected.len()];
                worker.read_exact(&mut buf).unwrap();
                assert_eq!(buf, expected.as_bytes());
                let count = if case == "extra" { 1 } else { 0 };
                let row = format!("{} caeloset-preview x86_64 0.1.0preview.1-1 0.1.0preview.2-1 {hash} {count}\n", "42".repeat(16));
                if case == "empty" { return; }
                if case == "partial" {
                    worker.write_all(b"PLAN1 deadbeef").unwrap();
                    return;
                }
                let tail = if case == "trailing" { "?" } else { "" };
                worker.write_all(format!("PLAN1 {row}{tail}").as_bytes()).unwrap();
                let mut actual = vec![0; row.len() + 8];
                if matches!(case, "yes" | "noise" | "timeout") {
                    worker.read_exact(&mut actual).unwrap();
                    assert_eq!(actual, format!("COMMIT1 {row}").as_bytes());
                    if case == "noise" { worker.write_all(b"unexpected").unwrap(); }
                    if case == "timeout" {
                        // Peer stays open until the caller's short EOF wait expires.
                        assert_eq!(worker.read(&mut actual).unwrap(), 0);
                    }
                    // Dropping the peer without reporting status is not success.
                } else {
                    assert_eq!(worker.read(&mut actual).unwrap(), 0);
                }
            });
            let review = Review::prepare(client, ":1.5", Preview(1), &verified);
            if matches!(case, "extra" | "empty" | "partial") {
                assert!(review.is_err());
            } else {
                let mut review = review.unwrap();
                let mut plan = review.plan().clone();
                if case == "stale" { review.deadline = Instant::now(); }
                if case == "nonce" { plan.nonce = "01".repeat(16); }
                if case == "digest" { plan.sha256 = "11".repeat(32); }
                if case == "disconnect" {
                    drop(review);
                } else {
                    let who = if case == "sender" { ":1.6" } else { ":1.5" };
                    let expected = match case {
                        "yes" => Delivery::SentAwaitingVerification,
                        "noise" | "timeout" => Delivery::Uncertain,
                        _ => Delivery::NotSent,
                    };
                    let wait = if case == "timeout" { Duration::from_millis(50) } else { IO };
                    assert_eq!(review.dispatch(who, &plan, case != "auth", case != "no", wait), expected);
                }
            }
            task.join().unwrap();
        }
    }
}
