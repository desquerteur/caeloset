//! Read-only Linux device summary. Never collect hostnames or serial numbers.
use serde_json::{json, Value};
use std::fs;
use std::io::{self, Read};

fn read(path: &str) -> io::Result<String> {
    let mut text = String::new();
    fs::File::open(path)?.take(65536).read_to_string(&mut text)?;
    Ok(text)
}

fn label(value: &str) -> Option<&str> {
    let text = value.trim();
    (!text.is_empty() && text.len() <= 256 && !text.chars().any(char::is_control))
        .then_some(text)
}

// Accept plain and simply quoted labels. Never source os-release or expand variables.
fn os_name(data: &str) -> Option<&str> {
    let raw = data.lines().rev().find_map(|line| line.strip_prefix("PRETTY_NAME="))?.trim();
    let value = match raw.chars().next()? {
        q @ ('"' | '\'') => raw.strip_prefix(q)?.strip_suffix(q)?,
        _ => raw,
    };
    if value.contains('\\') { return None; }
    label(value)
}

fn field<'a>(data: &'a str, key: &str) -> Option<&'a str> {
    data.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name.trim() == key).then_some(value.trim())
    })
}

fn memory_kib(data: &str) -> Option<u64> {
    let mut parts = field(data, "MemTotal")?.split_ascii_whitespace();
    let total = parts.next()?.parse::<u64>().ok()?;
    (total > 0 && parts.next()? == "kB" && parts.next().is_none()).then_some(total)
}

pub(super) fn overview() -> Value {
    let release = match read("/etc/os-release") {
        Err(err) if err.kind() == io::ErrorKind::NotFound => read("/usr/lib/os-release"),
        result => result,
    }.unwrap_or_default();
    let kernel = read("/proc/sys/kernel/osrelease").unwrap_or_default();
    let cpus = read("/proc/cpuinfo").unwrap_or_default();
    let memory = read("/proc/meminfo").unwrap_or_default();
    json!({
        "os": os_name(&release),
        "kernel": label(&kernel),
        "cpu": field(&cpus, "model name").and_then(label),
        "memoryKiB": memory_kib(&memory),
    })
}

pub(super) fn battery() -> Option<bool> {
    let mut complete = true;
    for entry in fs::read_dir("/sys/class/power_supply").ok()? {
        match entry.and_then(|e| fs::read_to_string(e.path().join("type"))) {
            Ok(kind) if kind.trim() == "Battery" => return Some(true),
            Ok(kind) if !kind.trim().is_empty() => {}
            _ => complete = false,
        }
    }
    complete.then_some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_release_is_data_not_a_script() {
        assert_eq!(os_name("NAME=X\nPRETTY_NAME=\"CachyOS Linux\"\n"), Some("CachyOS Linux"));
        assert_eq!(os_name("PRETTY_NAME=old\nPRETTY_NAME='Rolling'"), Some("Rolling"));
        assert_eq!(os_name("PRETTY_NAME=\"broken"), None);
        assert_eq!(os_name("PRETTY_NAME=x\u{1b}y"), None);
        assert_eq!(os_name("NAME=Other"), None);
    }

    #[test]
    fn hardware_fields_do_not_guess_missing_values() {
        assert_eq!(field("model\t: 3\nmodel name\t: Example CPU\n", "model name"), Some("Example CPU"));
        assert_eq!(field("processor : 1", "model name"), None);
        assert_eq!(memory_kib("MemFree: 3 kB\nMemTotal:  8388608 kB\n"), Some(8388608));
        for data in ["", "MemTotal: 0 kB", "MemTotal: -2 kB", "MemTotal: 1024 MB", "MemTotal: 1 kB extra"] {
            assert_eq!(memory_kib(data), None);
        }
    }
}
