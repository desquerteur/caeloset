//! Unprivileged preview checks. The index is untrusted; only a verified offer reaches the UI.
use super::{Preview, Metadata, INDEX, BASE, discover};
use super::delivery::{command, Failure, Result, Scratch, Trust, MANIFEST, SIGNATURE_LIMIT};
use serde_json::json;
use std::fs;
use std::path::Path;

pub fn installed(version: &str) -> Result<Preview> {
    let current = Preview::parse(version).ok_or(Failure::Unsupported)?;
    if std::env::current_exe().ok().as_deref() != Some(Path::new("/usr/bin/caeloset"))
        || rustix::process::geteuid().is_root() {
        return Err(Failure::Unsupported);
    }
    let owner = command("/usr/bin/pacman").args(["-Qqo", "/usr/bin/caeloset"])
        .output().map_err(|_| Failure::Unsupported)?;
    let package = command("/usr/bin/pacman").args(["-Q", "caeloset-preview"])
        .output().map_err(|_| Failure::Unsupported)?;
    let expected = format!("caeloset-preview {}\n", current.package_version());
    if !owner.status.success() || owner.stdout != b"caeloset-preview\n"
        || !package.status.success() || package.stdout != expected.as_bytes() {
        return Err(Failure::Unsupported);
    }
    Ok(current)
}

fn fetch(url: &str, path: &Path, limit: u64) -> Result<()> {
    let status = command("/usr/bin/curl")
        .args(["--disable", "--silent", "--fail", "--location", "--max-redirs", "4",
            "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "6",
            "--max-time", if limit > 2097152 { "120" } else { "20" },
            "--user-agent", "CaeloSet-Preview", "--max-filesize"])
        .arg(limit.to_string()).arg("--output").arg(path).arg("--url").arg(url)
        .status().map_err(|_| Failure::Unavailable)?;
    if !status.success() { return Err(Failure::Network); }
    let metadata = fs::symlink_metadata(path).map_err(|_| Failure::Unavailable)?;
    if !metadata.is_file() || metadata.len() > limit || metadata.len() == 0 {
        return Err(Failure::Integrity);
    }
    Ok(())
}

fn signed_pair(url: &str, dir: &Path, name: &str, limit: u64) -> Result<()> {
    fetch(&format!("{url}.sig"), &dir.join(format!("{name}.sig")), SIGNATURE_LIMIT)?;
    fetch(url, &dir.join(name), limit)
}

fn offer(current: Preview) -> Result<Option<Metadata>> {
    let trust = Trust::installed()?;
    let temp = Scratch::new()?;
    let index = temp.path().join("index.json");
    fetch(INDEX, &index, 2097152)?;
    let bytes = fs::read(index).map_err(|_| Failure::Unavailable)?;
    let Some(target) = discover(&bytes, current).map_err(|_| Failure::WrongPackage)? else {
        return Ok(None);
    };
    signed_pair(&target.manifest_url(), temp.path(), MANIFEST, 16384)?;
    trust.metadata(temp.path(), target, current).map(Some)
}

/// Re-fetch metadata after consent and compare the entire approved offer, not just its tag.
/// Output is private staging, not authorization to install or pass a user path to root.
pub fn stage(version: &str, approved: &Metadata) -> Result<Scratch> {
    let current = installed(version)?;
    let trust = Trust::installed()?;
    let temp = Scratch::new()?;
    let target = approved.version;
    signed_pair(&target.manifest_url(), temp.path(), MANIFEST, 16384)?;
    if trust.metadata(temp.path(), target, current)? != *approved {
        return Err(Failure::WrongPackage);
    }
    let name = target.package_name();
    let url = format!("{BASE}/v{}/{name}", target.version());
    signed_pair(&url, temp.path(), &name, approved.size)?;
    if trust.package(temp.path(), target, current)? != *approved {
        return Err(Failure::WrongPackage);
    }
    Ok(temp)
}

pub fn check(version: &str) -> String {
    let report = match installed(version).and_then(offer) {
        Ok(Some(update)) => json!({
            "state":"available", "version":update.version.version(), "size":update.size,
            "en":update.notes_en, "de":update.notes_de,
        }),
        Ok(None) => json!({"state":"current"}),
        Err(Failure::Unsupported) => json!({"state":"unsupported"}),
        Err(Failure::Network) => json!({"state":"network"}),
        Err(Failure::Unavailable) => json!({"state":"unavailable"}),
        Err(_) => json!({"state":"untrusted"}),
    };
    report.to_string()
}
