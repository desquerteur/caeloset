//! Release discovery is not authorization. Never install from API metadata.
//! The delivery layer must verify the signed manifest and downloaded artifact.
use serde_json::Value;

pub mod delivery;
pub mod check;
pub mod transfer;
pub mod package;
pub mod transaction;

const PACKAGE_LIMIT: u64 = 268435456;

pub const INDEX: &str = "https://api.github.com/repos/desquerteur/caeloset/releases?per_page=30";
const BASE: &str = "https://github.com/desquerteur/caeloset/releases/download";
const PREFIX: &str = "0.1.0-preview.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Preview(u32);

impl Preview {
    pub fn parse(version: &str) -> Option<Self> {
        let number = version.strip_prefix(PREFIX)?;
        let revision = number.parse::<u32>().ok()?;
        (revision > 0 && revision.to_string() == number).then_some(Self(revision))
    }

    pub fn version(self) -> String {
        format!("{PREFIX}{}", self.0)
    }

    pub fn package_version(self) -> String {
        format!("0.1.0preview.{}-1", self.0)
    }

    pub fn package_name(self) -> String {
        format!("caeloset-preview-{}-x86_64.pkg.tar.zst", self.package_version())
    }

    pub fn manifest_url(self) -> String {
        format!("{BASE}/v{}/caeloset-preview.json", self.version())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidIndex,
    WrongRelease,
    InvalidManifest,
    Stale,
}

/// Only accept canonical preview tags. Never follow URLs supplied in a release body.
pub fn discover(index: &[u8], current: Preview) -> Result<Option<Preview>, Error> {
    if index.len() > 2 * 1024 * 1024 { return Err(Error::InvalidIndex); }
    let data: Value = serde_json::from_slice(index).map_err(|_| Error::InvalidIndex)?;
    let entries = data.as_array().ok_or(Error::InvalidIndex)?;
    if entries.len() > 30 { return Err(Error::InvalidIndex); }
    let mut newest = None;
    for entry in entries {
        let draft = entry["draft"].as_bool().ok_or(Error::InvalidIndex)?;
        let prerelease = entry["prerelease"].as_bool().ok_or(Error::InvalidIndex)?;
        let tag = entry["tag_name"].as_str().ok_or(Error::InvalidIndex)?;
        if draft || !prerelease { continue; }
        let Some(candidate) = tag.strip_prefix('v').and_then(Preview::parse) else { continue };
        if candidate > current {
            newest = newest.max(Some(candidate));
        }
    }
    Ok(newest)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Metadata {
    pub version: Preview,
    pub size: u64,
    pub sha256: String,
    pub notes_en: String,
    pub notes_de: String,
}

/// Validate the content of a manifest. This is not a signature check.
/// No server-supplied path, command, package name or repository is accepted.
pub fn parse_metadata(bytes: &[u8], requested: Preview, installed: Preview) -> Result<Metadata, Error> {
    if requested <= installed { return Err(Error::Stale); }
    if bytes.len() > 16384 { return Err(Error::InvalidManifest); }
    let value: Value = serde_json::from_slice(bytes).map_err(|_| Error::InvalidManifest)?;
    if value.as_object().map(|o| o.len()) != Some(7)
        || value["schema"] != "caeloset-preview-v1"
        || value["target"] != "cachyos-x86_64"
        || value["version"].as_str().and_then(Preview::parse) != Some(requested)
    {
        return Err(Error::WrongRelease);
    }
    let size = value["size"].as_u64().filter(|n| (1..=PACKAGE_LIMIT).contains(n))
        .ok_or(Error::InvalidManifest)?;
    let sha256 = value["sha256"].as_str().filter(|s| {
        s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    }).ok_or(Error::InvalidManifest)?;
    let notes = |lang: &str| {
        value[lang].as_str().filter(|s| {
            !s.trim().is_empty() && s.len() <= 4096 && !s.chars().any(|c| c.is_control() && c != '\n')
        }).map(str::to_owned).ok_or(Error::InvalidManifest)
    };
    Ok(Metadata {
        version: requested, size, sha256: sha256.to_owned(),
        notes_en: notes("notes_en")?, notes_de: notes("notes_de")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_newer_published_previews_on_this_line() {
        let index = json!([
            {"tag_name":"v0.1.0-preview.9","draft":false,"prerelease":true},
            {"tag_name":"v0.1.0-preview.11","draft":true,"prerelease":true},
            {"tag_name":"v0.1.0-preview.10","draft":false,"prerelease":true},
            {"tag_name":"v0.1.0-preview.12","draft":false,"prerelease":false},
            {"tag_name":"v0.2.0-preview.30","draft":false,"prerelease":true}
        ]).to_string();
        assert_eq!(discover(index.as_bytes(), Preview(1)), Ok(Some(Preview(10))));
        assert_eq!(discover(index.as_bytes(), Preview(10)), Ok(None));
        assert_eq!(discover(b"{}", Preview(1)), Err(Error::InvalidIndex));
        for suffix in ["", "+1", "0", "03", "4294967296", "5/other"] {
            assert_eq!(Preview::parse(&format!("{PREFIX}{suffix}")), None);
        }
    }

    #[test]
    fn reject_misdirected_or_invalid_metadata() {
        let good = json!({"schema":"caeloset-preview-v1","target":"cachyos-x86_64",
            "version":Preview(2).version(),"size":512,"sha256":"a".repeat(64),
            "notes_en":"Changes","notes_de":"Änderungen"});
        let parse = |v: &Value| parse_metadata(v.to_string().as_bytes(), Preview(2), Preview(1));
        assert_eq!(parse(&good).unwrap().size, 512);
        for (field, invalid) in [
            ("target", json!("other")), ("version", json!(Preview(3).version())),
            ("sha256", json!("bad")), ("size", json!(0)), ("size", json!(268435457)),
            ("notes_de", json!("")), ("url", json!("unexpected")),
        ] {
            let mut changed = good.clone();
            changed[field] = invalid;
            assert!(parse(&changed).is_err());
        }
        assert_eq!(parse_metadata(b"{}", Preview(1), Preview(2)), Err(Error::Stale));
    }
}
