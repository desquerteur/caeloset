//! Linux-only handoff for a future authorized helper call. No path crosses the bus.
//! Seals stabilize the bytes but confer no trust. Reverify private copies separately.
use super::delivery::{Failure, Result, Scratch, Trust, MANIFEST, SIGNATURE_LIMIT};
use super::{Metadata, Preview};
use rustix::fs::{fcntl_add_seals, fcntl_get_seals, memfd_create, MemfdFlags, SealFlags};
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::unix::fs::FileExt;
use std::path::Path;

const MANIFEST_LIMIT: u64 = 16384;

fn seals() -> SealFlags {
    SealFlags::WRITE | SealFlags::GROW | SealFlags::SHRINK | SealFlags::SEAL
}

fn snapshot(path: &Path, limit: u64) -> Result<File> {
    let source = File::open(path).map_err(|_| Failure::Unavailable)?;
    let info = source.metadata().map_err(|_| Failure::Unavailable)?;
    if !info.is_file() || info.len() == 0 || info.len() > limit {
        return Err(Failure::Integrity);
    }
    let fd = memfd_create("caeloset", MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)
        .map_err(|_| Failure::Unavailable)?;
    let mut file = File::from(fd);
    let count = io::copy(&mut source.take(limit + 1), &mut file)
        .map_err(|_| Failure::Unavailable)?;
    if count != info.len() { return Err(Failure::Integrity); }
    fcntl_add_seals(&file, seals()).map_err(|_| Failure::Unavailable)?;
    Ok(file)
}

pub struct Inputs {
    pub manifest: File,
    pub manifest_sig: File,
    pub package: File,
    pub package_sig: File,
}

impl Inputs {
    /// Called only on the unprivileged side, after download verification.
    pub fn from_stage(stage: &Scratch, approved: &Metadata) -> Result<Self> {
        let path = stage.path();
        let package = approved.version.package_name();
        Ok(Self {
            manifest: snapshot(&path.join(MANIFEST), MANIFEST_LIMIT)?,
            manifest_sig: snapshot(&path.join(format!("{MANIFEST}.sig")), SIGNATURE_LIMIT)?,
            package: snapshot(&path.join(&package), approved.size.min(super::PACKAGE_LIMIT))?,
            package_sig: snapshot(&path.join(format!("{package}.sig")), SIGNATURE_LIMIT)?,
        })
    }

    /// The caller must authorize the sender first and establish the installed
    /// version independently. Neither the descriptors nor the target are trusted.
    pub fn receive(self, installed: Preview, target: Preview, expected_sha256: &str) -> Result<(Scratch, Metadata)> {
        if target <= installed { return Err(Failure::WrongPackage); }
        let trust = Trust::installed()?;
        let scratch = Scratch::new()?;
        let path = scratch.path();
        copy_sealed(self.manifest, &path.join(MANIFEST), MANIFEST_LIMIT)?;
        copy_sealed(self.manifest_sig, &path.join(format!("{MANIFEST}.sig")), SIGNATURE_LIMIT)?;
        let approved = trust.metadata(path, target, installed)?;
        if approved.sha256 != expected_sha256 { return Err(Failure::WrongPackage); }
        let name = target.package_name();
        copy_sealed(self.package_sig, &path.join(format!("{name}.sig")), SIGNATURE_LIMIT)?;
        copy_sealed(self.package, &path.join(&name), approved.size)?;
        if trust.package(path, target, installed)? != approved {
            return Err(Failure::Integrity);
        }
        Ok((scratch, approved))
    }
}

fn copy_sealed(file: File, path: &Path, limit: u64) -> Result<()> {
    let flags = fcntl_get_seals(&file).map_err(|_| Failure::Integrity)?;
    if !flags.contains(seals()) { return Err(Failure::Integrity); }
    let info = file.metadata().map_err(|_| Failure::Integrity)?;
    if !info.is_file() || info.len() == 0 || info.len() > limit {
        return Err(Failure::Integrity);
    }
    let mut output = File::create_new(path).map_err(|_| Failure::Unavailable)?;
    let mut buffer = [0u8; 65536];
    let mut offset = 0;
    while offset < info.len() {
        let len = (info.len() - offset).min(buffer.len() as u64) as usize;
        // A sender can still change a shared offset after applying seals.
        file.read_exact_at(&mut buffer[..len], offset).map_err(|_| Failure::Integrity)?;
        output.write_all(&buffer[..len]).map_err(|_| Failure::Unavailable)?;
        offset += len as u64;
    }
    output.sync_all().map_err(|_| Failure::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::{Seek, SeekFrom};

    #[test]
    fn only_immutable_bounded_inputs_are_copied_from_zero() {
        let scratch = Scratch::new().unwrap();
        let source = scratch.path().join("source");
        let target = scratch.path().join("target");
        let data = vec![37u8; 65539];
        fs::write(&source, &data).unwrap();
        let size = data.len() as u64;
        assert_eq!(copy_sealed(File::open(&source).unwrap(), &target, size), Err(Failure::Integrity));
        assert_eq!(copy_sealed(snapshot(&source, size).unwrap(), &target, size - 1), Err(Failure::Integrity));
        assert!(!target.exists());
        let mut file = snapshot(&source, size).unwrap();
        file.seek(SeekFrom::Start(3)).unwrap();
        assert!(file.write_all(b"change").is_err());
        assert!(file.set_len(1).is_err());
        copy_sealed(file, &target, size).unwrap();
        assert_eq!(fs::read(target).unwrap(), data);
    }
}
