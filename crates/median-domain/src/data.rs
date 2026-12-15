use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataManifest {
    pub schema: u32,
    pub version: String,
    pub db: DataArtifact,
    pub pack: DataPackArtifact,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataArtifact {
    pub file: String,
    pub blake3: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataPackArtifact {
    pub file: String,
    pub blake3: String,
    pub size: u64,
    pub count: u64,
}

pub fn version_gt(remote: &str, current: &str) -> bool {
    let parse = |value: &str| -> Vec<u64> {
        value
            .split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    let (remote, current) = (parse(remote), parse(current));
    for index in 0..remote.len().max(current.len()) {
        match remote
            .get(index)
            .copied()
            .unwrap_or(0)
            .cmp(&current.get(index).copied().unwrap_or(0))
        {
            Ordering::Greater => return true,
            Ordering::Less => return false,
            Ordering::Equal => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_json() -> &'static str {
        r#"{
            "schema": 19,
            "version": "19.7.1",
            "fetched_ms": 1797111286083,
            "sources": { "wfm": "wfm-e74b549dc7483770" },
            "db": {
                "file": "catalog.sqlite.gz",
                "blake3": "13421addb516713de1ccf7ae59d96268db81ef6ebea30a40d09b27deecf3ab3d",
                "size": 7958352,
                "unpacked": 59731968
            },
            "pack": {
                "file": "pack.tar",
                "blake3": "2a146ec39e80f2760078232d403e2c234325f48b96b820b46f72dad38df6d4fb",
                "size": 117976064,
                "count": 12355
            },
            "total": 125934416
        }"#
    }

    #[test]
    fn manifest_parses_real_format() {
        let manifest: DataManifest = serde_json::from_str(sample_json()).unwrap();
        assert_eq!(manifest.version, "19.7.1");
        assert_eq!(manifest.schema, 19);
        assert_eq!(manifest.db.file, "catalog.sqlite.gz");
        assert_eq!(manifest.pack.size, 117976064);
    }

    #[test]
    fn version_compares_numerically() {
        assert!(version_gt("19.10.0", "19.9.1"));
        assert!(version_gt("20.0.0", "19.9.9"));
        assert!(!version_gt("19.7.1", "19.7.1"));
        assert!(!version_gt("19.6.0", "19.7.1"));
        assert!(version_gt("19.8", "19.7.1"));
    }
}
