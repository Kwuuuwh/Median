use std::io::Write;
use std::path::Path;
use std::time::Duration;
use thiserror::Error;

const PROGRESS_STEP: u64 = 256 * 1024;
const MAX_PREALLOC: u64 = 256 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum DownloadError {
    #[error("request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("received {actual} bytes, expected {expected}")]
    SizeMismatch { actual: u64, expected: u64 },
    #[error("checksum mismatch: expected {expected}, got {actual}")]
    HashMismatch { expected: String, actual: String },
}

#[derive(Debug, Clone)]
pub struct DownloadExpectation {
    pub size: u64,
    pub blake3: String,
}

#[derive(Debug, Clone, Copy)]
pub struct DownloadProgress {
    pub received: u64,
    pub total: u64,
}

pub fn blake3_hex(data: &[u8]) -> String {
    blake3::hash(data).to_hex().to_string()
}

fn client() -> Result<reqwest::Client, DownloadError> {
    Ok(reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .build()?)
}

pub async fn fetch(url: &str) -> Result<Vec<u8>, DownloadError> {
    let bytes = client()?
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    Ok(bytes.to_vec())
}

pub async fn download(
    url: &str,
    expected: &DownloadExpectation,
    mut on_progress: impl FnMut(DownloadProgress) + Send,
) -> Result<Vec<u8>, DownloadError> {
    let mut response = client()?.get(url).send().await?.error_for_status()?;

    let mut buffer = Vec::with_capacity(expected.size.min(MAX_PREALLOC) as usize);
    let mut hasher = blake3::Hasher::new();
    let mut received = 0u64;
    let mut reported = 0u64;

    while let Some(chunk) = response.chunk().await? {
        hasher.update(&chunk);
        buffer.extend_from_slice(&chunk);
        received += chunk.len() as u64;

        if received - reported >= PROGRESS_STEP || received >= expected.size {
            reported = received;
            on_progress(DownloadProgress {
                received,
                total: expected.size,
            });
        }
    }

    if received != expected.size {
        return Err(DownloadError::SizeMismatch {
            actual: received,
            expected: expected.size,
        });
    }

    let actual = hasher.finalize();
    if actual.to_hex().to_string() != expected.blake3.to_lowercase() {
        return Err(DownloadError::HashMismatch {
            expected: expected.blake3.clone(),
            actual: actual.to_hex().to_string(),
        });
    }

    Ok(buffer)
}

pub async fn download_to_file(
    url: &str,
    expected: &DownloadExpectation,
    destination: &Path,
    mut on_progress: impl FnMut(DownloadProgress) + Send,
) -> Result<(), DownloadError> {
    let mut response = client()?.get(url).send().await?.error_for_status()?;

    let part = destination.with_extension("part");
    let mut file = std::fs::File::create(&part)?;
    let mut hasher = blake3::Hasher::new();
    let mut received = 0u64;
    let mut reported = 0u64;

    while let Some(chunk) = response.chunk().await? {
        hasher.update(&chunk);
        file.write_all(&chunk)?;
        received += chunk.len() as u64;

        if received - reported >= PROGRESS_STEP {
            reported = received;
            on_progress(DownloadProgress {
                received,
                total: expected.size,
            });
        }
    }
    file.flush()?;

    if received != expected.size {
        std::fs::remove_file(&part).ok();
        return Err(DownloadError::SizeMismatch {
            actual: received,
            expected: expected.size,
        });
    }

    let actual = hasher.finalize();
    if actual.to_hex().to_string() != expected.blake3.to_lowercase() {
        std::fs::remove_file(&part).ok();
        return Err(DownloadError::HashMismatch {
            expected: expected.blake3.clone(),
            actual: actual.to_hex().to_string(),
        });
    }

    std::fs::rename(&part, destination)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blake3_hex_matches_known_vector() {
        assert_eq!(
            blake3_hex(b""),
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
        );
    }
}
