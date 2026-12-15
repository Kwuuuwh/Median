use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PackError {
    #[error("pack index line {0} is malformed: {1}")]
    Malformed(usize, String),
    #[error("pack index has {index} entries, manifest declares {expected}")]
    CountMismatch { index: usize, expected: u64 },
    #[error("pack entry {0} is missing from the index")]
    Missing(String),
    #[error("failed to read pack entry {0}: {1}")]
    Io(String, std::io::Error),
    #[error("pack entry {0} content hash mismatch")]
    HashMismatch(String),
}

#[derive(Debug, Clone)]
pub struct PackEntry {
    pub offset: u64,
    pub size: u64,
    pub hash: String,
}

#[derive(Debug, Clone, Default)]
pub struct PackIndex {
    entries: HashMap<String, PackEntry>,
}

impl PackIndex {
    pub fn parse(text: &str) -> Result<Self, PackError> {
        let mut entries = HashMap::new();
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split(' ').collect();
            if parts.len() != 4 {
                return Err(PackError::Malformed(number + 1, line.to_owned()));
            }
            let offset: u64 = parts[1]
                .parse()
                .map_err(|_| PackError::Malformed(number + 1, line.to_owned()))?;
            let size: u64 = parts[2]
                .parse()
                .map_err(|_| PackError::Malformed(number + 1, line.to_owned()))?;
            entries.insert(
                parts[0].to_owned(),
                PackEntry {
                    offset,
                    size,
                    hash: parts[3].to_owned(),
                },
            );
        }
        Ok(Self { entries })
    }

    pub fn get(&self, id: &str) -> Option<&PackEntry> {
        self.entries.get(id)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

pub struct PackStore {
    file: File,
    index: PackIndex,
}

impl PackStore {
    pub fn open(pack: &Path, index_text: &str) -> Result<Self, PackError> {
        let file = File::open(pack).map_err(|error| PackError::Io("open".into(), error))?;
        Ok(Self {
            file,
            index: PackIndex::parse(index_text)?,
        })
    }

    pub fn index(&self) -> &PackIndex {
        &self.index
    }

    pub fn read(&mut self, id: &str) -> Result<Vec<u8>, PackError> {
        let entry = self
            .index
            .get(id)
            .ok_or_else(|| PackError::Missing(id.to_owned()))?
            .clone();

        self.file
            .seek(SeekFrom::Start(entry.offset))
            .map_err(|error| PackError::Io(id.to_owned(), error))?;
        let mut content = vec![0u8; entry.size as usize];
        self.file
            .read_exact(&mut content)
            .map_err(|error| PackError::Io(id.to_owned(), error))?;

        let hex = blake3::hash(&content).to_hex().to_string();
        if hex[..16] != entry.hash {
            return Err(PackError::HashMismatch(id.to_owned()));
        }
        Ok(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parse_reads_lines() {
        let index = PackIndex::parse("000074f177a0df5f 512 6434 44cd0a2e4cc9b34c\n\n").unwrap();
        let entry = index.get("000074f177a0df5f").unwrap();
        assert_eq!(entry.offset, 512);
        assert_eq!(entry.size, 6434);
        assert_eq!(entry.hash, "44cd0a2e4cc9b34c");
        assert!(index.get("nope").is_none());
    }

    #[test]
    fn parse_rejects_malformed_line() {
        assert!(PackIndex::parse("badline\n").is_err());
    }

    #[test]
    fn store_reads_entry_by_offset() {
        let dir = std::env::temp_dir().join(format!("median-pack-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pack = dir.join("pack.tar");

        let content = b"icon-bytes";
        let hash = blake3::hash(content).to_hex().to_string();
        let mut file = File::create(&pack).unwrap();
        file.write_all(&[0u8; 512]).unwrap();
        file.write_all(content).unwrap();
        file.write_all(&[0u8; 512]).unwrap();
        drop(file);

        let text = format!("abc 512 {} {}", content.len(), &hash[..16]);
        let mut store = PackStore::open(&pack, &text).unwrap();
        assert_eq!(store.read("abc").unwrap(), content);
        assert!(store.read("nope").is_err());
        assert!(
            PackStore::open(&pack, "abc 512 5 0000000000000000")
                .unwrap()
                .read("abc")
                .is_err()
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
