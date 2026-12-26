//! Read-only package identity checks. A printout is not a transaction lock.
use super::delivery::{command, Failure, Result};
use super::Preview;

const PACMAN: &str = "/usr/bin/pacman";

/// No UI-supplied version is accepted as evidence of the installed package.
pub fn installed() -> Result<Preview> {
    let owner = command(PACMAN).args(["-Qqo", "/usr/bin/caeloset"])
        .output().map_err(|_| Failure::Unsupported)?;
    let package = command(PACMAN).args(["-Q", "caeloset-preview"])
        .output().map_err(|_| Failure::Unsupported)?;
    if !owner.status.success() || !package.status.success() {
        return Err(Failure::Unsupported);
    }
    identify(&owner.stdout, &package.stdout).ok_or(Failure::Unsupported)
}

fn identify(owner: &[u8], package: &[u8]) -> Option<Preview> {
    if owner != b"caeloset-preview\n" { return None; }
    let line = std::str::from_utf8(package).ok()?;
    let revision = line.strip_prefix("caeloset-preview 0.1.0preview.")?
        .strip_suffix("-1\n")?;
    let version = Preview::parse(&format!("0.1.0-preview.{revision}"))?;
    (line == format!("caeloset-preview {}\n", version.package_version())).then_some(version)
}

/// Validate only the add/upgrade rows from a successful pacman -U --print-format.
/// This cannot prove absence of removals, ignored packages, or concurrent changes.
pub const PLAN_FORMAT: &str = "%n|%v|%a|%l";

pub fn matches_plan(output: &[u8], installed: Preview, target: Preview, directory: &std::path::Path) -> bool {
    if target <= installed { return false; }
    let path = directory.join(target.package_name());
    let Some(location) = path.to_str() else { return false };
    if !directory.is_absolute() || location.contains(['|', '\n', '\r']) { return false; }
    let expected = format!("caeloset-preview|{}|x86_64|{location}\n", target.package_version());
    output == expected.as_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn exact_owner_and_canonical_local_revision_only() {
        let owner = b"caeloset-preview\n";
        let line = b"caeloset-preview 0.1.0preview.12-1\n";
        assert_eq!(identify(owner, line), Some(Preview(12)));
        assert_eq!(identify(b"caeloset\n", line), None);
        for bad in ["0", "012", "+12", "12-2", "12\nother", "12.1"] {
            let forged = format!("caeloset-preview 0.1.0preview.{bad}-1\n");
            assert_eq!(identify(owner, forged.as_bytes()), None);
        }
    }

    #[test]
    fn plan_requires_one_exact_local_upgrade() {
        let dir = Path::new("/private");
        let row = "caeloset-preview|0.1.0preview.2-1|x86_64|/private/caeloset-preview-0.1.0preview.2-1-x86_64.pkg.tar.zst\n";
        let accepts = |line: &str| matches_plan(line.as_bytes(), Preview(1), Preview(2), dir);
        assert!(accepts(row));
        assert!(!matches_plan(row.as_bytes(), Preview(2), Preview(2), dir));
        assert!(!matches_plan(row.as_bytes(), Preview(3), Preview(2), dir));
        for other in [String::new(), row.repeat(2), format!("dependency\n{row}"),
            row.replace("/private/", "/other/"), row.replace("x86_64|", "any|"),
            row.replace("preview.2-1|", "preview.3-1|"), row.replace("preview|", "other|")] {
            assert!(!accepts(&other));
        }
    }
}
