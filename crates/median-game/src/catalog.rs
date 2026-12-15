use crate::download::{DownloadExpectation, DownloadProgress, download, download_to_file, fetch};
use crate::pack::PackIndex;
use flate2::read::GzDecoder;
use median_domain::data::DataManifest;
use std::fs;
use std::io;
use std::path::Path;
use thiserror::Error;

pub const DEFAULT_DATA_BASE: &str =
    "https://github.com/Kwuuuwh/Median-data/releases/latest/download";

const INDEX_NAME: &str = "pack.index";
const CATALOG_NAME: &str = "catalog.sqlite";
const MANIFEST_NAME: &str = "manifest.json";

#[derive(Debug, Error)]
pub enum DataError {
    #[error("download failed: {0}")]
    Download(#[from] crate::download::DownloadError),
    #[error("failed to parse data manifest: {0}")]
    Manifest(#[from] serde_json::Error),
    #[error("pack index is not valid utf8")]
    NotUtf8,
    #[error("pack index has {index} entries, manifest declares {expected}")]
    CountMismatch { index: usize, expected: u64 },
    #[error("pack index is invalid: {0}")]
    Pack(#[from] crate::pack::PackError),
    #[error("io failed: {0}")]
    Io(#[from] io::Error),
}

pub async fn fetch_manifest(base: &str) -> Result<DataManifest, DataError> {
    let raw = fetch(&format!("{base}/manifest.json")).await?;
    Ok(serde_json::from_slice(&raw)?)
}

pub async fn install(
    base: &str,
    root: &Path,
    mut on_progress: impl FnMut(DownloadProgress) + Send,
) -> Result<DataManifest, DataError> {
    let manifest = fetch_manifest(base).await?;

    let staging = root.with_extension("new");
    let backup = root.with_extension("old");
    fs::remove_dir_all(&staging).ok();
    fs::create_dir_all(&staging)?;

    if let Err(err) = install_into(base, &manifest, &staging, &mut on_progress).await {
        fs::remove_dir_all(&staging).ok();
        return Err(err);
    }

    fs::remove_dir_all(&backup).ok();
    if root.exists() {
        fs::rename(root, &backup)?;
    }
    fs::rename(&staging, root)?;
    fs::remove_dir_all(&backup).ok();
    Ok(manifest)
}

async fn install_into<F>(
    base: &str,
    manifest: &DataManifest,
    staging: &Path,
    on_progress: &mut F,
) -> Result<(), DataError>
where
    F: FnMut(DownloadProgress) + Send,
{
    let db_bytes = download(
        &format!("{base}/{}", manifest.db.file),
        &DownloadExpectation {
            size: manifest.db.size,
            blake3: manifest.db.blake3.clone(),
        },
        &mut *on_progress,
    )
    .await?;
    write_gunzip(&staging.join(CATALOG_NAME), &db_bytes)?;

    let index_bytes = fetch(&format!("{base}/{INDEX_NAME}")).await?;
    let index_text = String::from_utf8(index_bytes.clone()).map_err(|_| DataError::NotUtf8)?;
    let index = PackIndex::parse(&index_text)?;
    if index.len() as u64 != manifest.pack.count {
        return Err(DataError::CountMismatch {
            index: index.len(),
            expected: manifest.pack.count,
        });
    }
    fs::write(staging.join(INDEX_NAME), &index_bytes)?;

    download_to_file(
        &format!("{base}/{}", manifest.pack.file),
        &DownloadExpectation {
            size: manifest.pack.size,
            blake3: manifest.pack.blake3.clone(),
        },
        &staging.join("pack.tar"),
        &mut *on_progress,
    )
    .await?;

    fs::write(
        staging.join(MANIFEST_NAME),
        serde_json::to_vec_pretty(manifest)?,
    )?;
    Ok(())
}

fn write_gunzip(destination: &Path, gz: &[u8]) -> Result<(), DataError> {
    let mut decoder = GzDecoder::new(gz);
    let mut file = fs::File::create(destination)?;
    io::copy(&mut decoder, &mut file)?;
    Ok(())
}
