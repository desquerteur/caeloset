//! Qt-independent catalogue and read-only session evidence.
use serde_json::{json, Value};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

pub const CATALOG: &str = include_str!("../catalog.json");

pub fn matches(section: &Value, query: &str) -> bool {
    let haystack = ["en", "de"].iter()
        .flat_map(|key| section[*key].as_array().into_iter().flatten())
        .chain(std::iter::once(&section["tags"]))
        .filter_map(Value::as_str)
        .collect::<Vec<_>>().join(" ").to_lowercase();
    query.to_lowercase().split_whitespace().all(|word| haystack.contains(word))
}

pub fn search(query: &str) -> Vec<String> {
    let Ok(data) = serde_json::from_str::<Value>(CATALOG) else { return vec![] };
    data["sections"].as_array().into_iter().flatten()
        .filter(|s| matches(s, query))
        .filter_map(|s| s["id"].as_str().map(str::to_owned))
        .collect()
}

fn desktop(names: &str, hypr_session: bool) -> &'static str {
    if hypr_session { return "Hyprland"; }
    for name in names.split(':') {
        match name.trim().to_ascii_lowercase().as_str() {
            "hyprland" => return "Hyprland",
            "gnome" => return "GNOME",
            "plasma" | "kde" => return "KDE Plasma",
            "niri" => return "Niri",
            _ => {}
        }
    }
    ""
}

// Inspect only same-user processes. Neither arguments nor environment enter the UI or logs.
fn shell_running() -> bool {
    let Ok(entries) = fs::read_dir("/proc") else { return false };
    let uid = rustix::process::geteuid().as_raw();
    entries.flatten().any(|entry| {
        if entry.file_name().to_string_lossy().parse::<u32>().is_err() { return false; }
        let path = entry.path();
        if !fs::metadata(&path).is_ok_and(|m| m.uid() == uid) { return false; }
        let Ok(cmd) = fs::File::open(path.join("cmdline")) else { return false };
        let mut buf = vec![];
        if cmd.take(4096).read_to_end(&mut buf).is_err() { return false; }
        shell_args(&buf)
    })
}

fn shell_args(cmd: &[u8]) -> bool {
    let mut args = cmd.split(|b| *b == 0);
    let Some(program) = args.next() else { return false };
    let name = program.rsplit(|b| *b == b'/').next().unwrap_or_default();
    if name != b"qs" && name != b"quickshell" { return false; }
    let mut previous = "";
    for raw in args {
        let arg = std::str::from_utf8(raw).unwrap_or_default();
        if (matches!(previous, "-c" | "--config") && arg == "caelestia")
            || arg == "--config=caelestia"
            || arg.ends_with("/caelestia/shell.qml") { return true; }
        previous = arg;
    }
    false
}

fn state_dir() -> Option<PathBuf> {
    let absolute = |name| env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    absolute("XDG_STATE_HOME").or_else(|| absolute("HOME").map(|p| p.join(".local/state")))
}

fn palette(input: &[u8]) -> Option<Value> {
    let data: Value = serde_json::from_slice(input).ok()?;
    let mut clean = json!({});
    for role in ["background", "surfaceContainer", "surfaceContainerHigh", "onSurface",
        "onSurfaceVariant", "outline", "primary", "onPrimary"] {
        let hex = data["colours"][role].as_str()?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
        clean[role] = Value::String(format!("#{hex}"));
    }
    Some(clean)
}

fn read_palette(path: &Path) -> Option<Value> {
    let flags = rustix::fs::OFlags::NONBLOCK | rustix::fs::OFlags::NOFOLLOW;
    let f = OpenOptions::new().read(true).custom_flags(flags.bits() as i32).open(path).ok()?;
    if !f.metadata().ok()?.is_file() { return None; }
    let mut bytes = vec![];
    f.take(65537).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 65536 { return None; }
    palette(&bytes)
}

const SYSTEM_SERVICES: &[(&str, &str)] = &[
    ("org.freedesktop.NetworkManager", "NetworkManager"),
    ("org.bluez", "BlueZ"),
    ("org.freedesktop.UPower", "UPower"),
    ("org.freedesktop.UDisks2", "UDisks2"),
];

// Query active owners only; never activate a service just to display its status.
async fn active_services(
    bus: &zbus::Connection,
    known: &[(&str, &'static str)],
) -> Option<Vec<&'static str>> {
    let proxy = zbus::fdo::DBusProxy::new(bus).await.ok()?;
    let names = proxy.list_names().await.ok()?;
    Some(known.iter().filter_map(|&(id, label)| {
        names.iter().any(|name| name.as_str() == id).then_some(label)
    }).collect())
}

fn services() -> Option<Vec<&'static str>> {
    zbus::block_on(async {
        let bus = zbus::connection::Builder::system()
            .method_timeout(std::time::Duration::from_secs(2))
            .build().await.ok()?;
        active_services(&bus, SYSTEM_SERVICES).await
    })
}

pub fn inspect(full: bool) -> String {
    let value = |key| env::var(key).unwrap_or_default();
    let desktop = desktop(&value("XDG_CURRENT_DESKTOP"), !value("HYPRLAND_INSTANCE_SIGNATURE").is_empty());
    let session = match value("XDG_SESSION_TYPE").as_str() {
        "wayland" => "Wayland", "x11" => "X11", _ => "",
    };
    let running = shell_running();
    let colours = if running {
        state_dir().and_then(|dir| read_palette(&dir.join("caelestia/scheme.json")))
    } else { None };
    let mut snapshot = json!({"desktop":desktop, "session":session, "shell":running, "colours":colours});
    if full {
        snapshot["services"] = json!(services());
        let battery = fs::read_dir("/sys/class/power_supply").ok().map(|entries| {
            entries.flatten().any(|dev| {
                fs::read_to_string(dev.path().join("type")).is_ok_and(|s| s.trim() == "Battery")
            })
        });
        snapshot["battery"] = json!(battery);
    }
    snapshot.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "run only via dbus-run-session with a private test bus"]
    fn private_bus_lists_only_requested_active_names() {
        assert_eq!(env::var("CAELOSET_PRIVATE_BUS_TEST").as_deref(), Ok("1"));
        assert!(env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some());
        zbus::block_on(async {
            let client = zbus::connection::Builder::session()
                .method_timeout(std::time::Duration::from_secs(2))
                .build().await.expect("private test bus");
            let name = "io.github.desquerteur.CaeloSet.Fixture";
            let known = [(name, "fixture"), ("io.github.desquerteur.CaeloSet.Absent", "absent")];
            assert_eq!(active_services(&client, &known).await, Some(vec![]));
            let _fixture = zbus::connection::Builder::session()
                .name(name).build().await.expect("register test-only name");
            assert_eq!(active_services(&client, &known).await, Some(vec!["fixture"]));
        });
    }

    #[test]
    fn search_is_bilingual_and_stable() {
        for (term, id) in [(" Device MANAGER ", "drivers"), ("Geräte-Manager", "drivers"),
            ("Lautstärke pro App","sound"), ("Eingabesprache","input"), ("autostart","apps"),
            ("OpenRGB","personalisation"), ("keyboard layout","input"),
            ("CaeloSet aktualisieren", "updates"), ("in-app update", "updates")] {
            assert!(search(term).iter().any(|x| x == id), "{term}");
        }
        let mut all = search("");
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 18);
        assert!(search("zzzz-not-a-feature").is_empty());
    }

    #[test]
    fn session_evidence_is_not_a_substring() {
        assert_eq!(desktop("ubuntu:GNOME", false), "GNOME");
        assert_eq!(desktop("notkde", false), "");
        assert_eq!(desktop("", true), "Hyprland");
        assert!(shell_args(b"/usr/bin/qs\0-c\0caelestia\0"));
        assert!(!shell_args(b"echo\0-c\0caelestia\0"));
        assert!(!shell_args(b"qs\0-c\0other\0"));
    }

    #[test]
    fn palette_needs_all_valid_roles() {
        let mut obj = json!({"colours":{}});
        assert!(palette(obj.to_string().as_bytes()).is_none());
        for role in ["background","surfaceContainer","surfaceContainerHigh","onSurface",
            "onSurfaceVariant","outline","primary","onPrimary"] {
            obj["colours"][role] = json!("11aaFF");
        }
        assert_eq!(palette(obj.to_string().as_bytes()).unwrap()["primary"], "#11aaFF");
        obj["colours"]["primary"] = json!("bad url");
        assert!(palette(obj.to_string().as_bytes()).is_none());
        assert!(palette(b"{").is_none());
    }
}
