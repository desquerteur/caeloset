//! Only verify private staged copies. Never use keys supplied with the download.
use super::{Metadata, Preview, parse_metadata};
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const TRUST: &str = "/etc/caeloset/preview";
pub const MANIFEST: &str = "caeloset-preview.json";
pub const SIGNATURE_LIMIT: u64 = 8192;

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Untrusted,
    WrongPackage,
    Integrity,
    Unavailable,
    Network,
    Unsupported,
}

pub type Result<T> = std::result::Result<T, Failure>;

pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new() -> Result<Self> {
        let mut bytes = [0; 16];
        File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes))
            .map_err(|_| Failure::Unavailable)?;
        let path = PathBuf::from(format!("/tmp/caeloset-{:032x}", u128::from_ne_bytes(bytes)));
        fs::DirBuilder::new().mode(0o700).create(&path).map_err(|_| Failure::Unavailable)?;
        Ok(Self(path))
    }

    pub fn path(&self) -> &Path { &self.0 }
}

impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

pub(super) fn command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.env_clear().env("PATH", "/usr/bin").env("LC_ALL", "C")
        .current_dir("/").stdin(Stdio::null()).stderr(Stdio::null());
    cmd
}

fn owned(path: &Path, directory: bool) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| {
        m.uid() == 0 && m.mode() & 0o022 == 0
            && if directory { m.is_dir() } else { m.is_file() }
    })
}

fn fingerprint(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_lowercase())
}

pub struct Trust {
    primary: String,
    signer: String,
    ring: PathBuf,
}

impl Trust {
    /// Public certificate and pins are provisioned independently, not by the updater.
    pub fn installed() -> Result<Self> {
        let root = Path::new(TRUST);
        let ring = root.join("release.gpg");
        let pins = root.join("fingerprints");
        if !owned(Path::new("/etc/caeloset"), true) || !owned(root, true)
            || !owned(&ring, false) || !owned(&pins, false) {
            return Err(Failure::Untrusted);
        }
        let text = fs::read_to_string(pins).map_err(|_| Failure::Untrusted)?;
        let mut lines = text.lines();
        let primary = lines.next().unwrap_or_default();
        let signer = lines.next().unwrap_or_default();
        if !fingerprint(primary) || !fingerprint(signer) || primary == signer || lines.next().is_some() {
            return Err(Failure::Untrusted);
        }
        Ok(Self { primary: primary.into(), signer: signer.into(), ring })
    }

    fn accepts(&self, status: &str) -> bool {
        let mut valid = 0;
        let mut good = 0;
        for line in status.lines() {
            let Some(payload) = line.strip_prefix("[GNUPG:] ") else { return false };
            let fields: Vec<_> = payload.split_ascii_whitespace().collect();
            match fields.first().copied() {
                Some("VALIDSIG") => {
                    // Binary document signature by the exact current signing subkey.
                    if fields.len() != 11 || fields[1] != self.signer || fields[10] != self.primary
                        || fields[9] != "00" || !matches!(fields[8], "8" | "9" | "10") {
                        return false;
                    }
                    valid += 1;
                }
                Some("GOODSIG") => good += 1,
                Some("EXPSIG" | "EXPKEYSIG" | "REVKEYSIG" | "KEYEXPIRED" | "SIGEXPIRED"
                    | "BADSIG" | "ERRSIG" | "NO_PUBKEY" | "FAILURE" | "ERROR" | "NODATA") => return false,
                _ => {}
            }
        }
        valid == 1 && good == 1
    }

    fn verify(&self, dir: &Path, name: &str, max_bytes: u64) -> Result<()> {
        let file = dir.join(name);
        let sig = dir.join(format!("{name}.sig"));
        for (path, limit) in [(&file, max_bytes), (&sig, SIGNATURE_LIMIT)] {
            let meta = fs::symlink_metadata(path).map_err(|_| Failure::Unavailable)?;
            if !meta.is_file() || meta.len() == 0 || meta.len() > limit {
                return Err(Failure::Integrity);
            }
        }
        let home = Scratch::new()?;
        let output = command("/usr/bin/gpg")
            .args(["--no-options", "--batch", "--no-tty", "--no-autostart",
                "--no-auto-key-retrieve", "--no-auto-key-import", "--no-default-keyring",
                "--status-fd=1", "--homedir"]).arg(home.path())
            .arg("--keyring").arg(&self.ring)
            .arg("--assert-signer").arg(&self.signer)
            .arg("--verify").arg(sig).arg(file)
            .output().map_err(|_| Failure::Unavailable)?;
        if !output.status.success() || !self.accepts(&String::from_utf8_lossy(&output.stdout)) {
            return Err(Failure::Untrusted);
        }
        Ok(())
    }

    pub fn metadata(&self, dir: &Path, target: Preview, installed: Preview) -> Result<Metadata> {
        self.verify(dir, MANIFEST, 16384)?;
        let bytes = fs::read(dir.join(MANIFEST)).map_err(|_| Failure::Unavailable)?;
        parse_metadata(&bytes, target, installed).map_err(|_| Failure::WrongPackage)
    }

    /// Use a fresh private staging directory at each trust boundary.
    pub fn package(&self, dir: &Path, target: Preview, installed: Preview) -> Result<Metadata> {
        let metadata = self.metadata(dir, target, installed)?;
        let name = target.package_name();
        self.verify(dir, &name, metadata.size)?;
        let file = dir.join(name);
        if fs::metadata(&file).map_err(|_| Failure::Unavailable)?.len() != metadata.size {
            return Err(Failure::Integrity);
        }
        let digest = command("/usr/bin/sha256sum").arg(&file).output().map_err(|_| Failure::Unavailable)?;
        if !digest.status.success()
            || String::from_utf8_lossy(&digest.stdout).split_ascii_whitespace().next() != Some(metadata.sha256.as_str()) {
            return Err(Failure::Integrity);
        }
        super::package::verify_archive(&file, target)?;
        Ok(metadata)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "only in an approved guest with external disposable signatures"]
    fn signed_trial_artifacts() {
        assert_eq!(std::env::var("CAELOSET_SIGNED_TRIAL").as_deref(), Ok("1"));
        assert!(!rustix::process::geteuid().is_root());
        let trust = Trust::installed().expect("independently provisioned test pins");
        let target = Preview(2);
        let installed = Preview(1);
        let base = Path::new("/var/lib/caeloset-trial");
        let dir = Scratch::new().unwrap();
        let package = target.package_name();
        for name in [MANIFEST, package.as_str()] {
            for suffix in ["", ".sig"] {
                let leaf = format!("{name}{suffix}");
                fs::copy(base.join(&leaf), dir.path().join(&leaf)).unwrap();
            }
        }
        let check = || trust.package(dir.path(), target, installed);
        let approved = check().unwrap();
        let receive = || super::super::transfer::Inputs::from_stage(&dir, &approved)
            .and_then(|input| input.receive(installed, target, &approved.sha256))
            .map(|(_, metadata)| metadata);
        assert_eq!(receive().unwrap(), approved);
        let file = dir.path().join(&package);
        let mut bytes = fs::read(&file).unwrap();
        bytes[0] ^= 1;
        fs::write(&file, &bytes).unwrap();
        assert_eq!(check(), Err(Failure::Untrusted));
        assert_eq!(receive(), Err(Failure::Untrusted));
        fs::copy(base.join(&package), &file).unwrap();
        for name in [package.as_str(), MANIFEST] {
            let sig = format!("{name}.sig");
            fs::copy(base.join(format!("{name}.foreign.sig")), dir.path().join(&sig)).unwrap();
            assert_eq!(check(), Err(Failure::Untrusted));
            assert_eq!(receive(), Err(Failure::Untrusted));
            fs::copy(base.join(&sig), dir.path().join(&sig)).unwrap();
        }
        assert!(check().is_ok());
    }

    #[test]
    fn require_one_current_signing_subkey_and_matching_primary() {
        let trust = Trust { primary: "A".repeat(40), signer: "B".repeat(40), ring: PathBuf::new() };
        let report = format!("[GNUPG:] GOODSIG fixture\n[GNUPG:] VALIDSIG {} 2026-01-01 1 0 4 0 22 8 00 {}\n",
            trust.signer, trust.primary);
        assert!(trust.accepts(&report));
        assert!(!trust.accepts(&report.replace(&trust.signer, &"C".repeat(40))));
        assert!(!trust.accepts(&report.replace(&trust.primary, &"D".repeat(40))));
        assert!(!trust.accepts(&report.repeat(2)));
        assert!(!trust.accepts(&report.replace(" 8 00 ", " 2 00 ")));
        for reason in ["REVKEYSIG", "EXPKEYSIG", "KEYEXPIRED", "SIGEXPIRED", "BADSIG", "ERRSIG"] {
            assert!(!trust.accepts(&format!("{report}[GNUPG:] {reason}\n")));
        }
    }
}
