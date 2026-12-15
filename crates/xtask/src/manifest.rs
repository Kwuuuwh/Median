use anyhow::{Context, Result};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ManifestInput {
    pub app: PathBuf,
    pub collector: PathBuf,
    pub channel: String,
    pub notes: PathBuf,
    pub out: PathBuf,
}

pub fn run(input: ManifestInput) -> Result<()> {
    let r: u32 = std::env::var("MEDIAN_BUILD_R")
        .context("MEDIAN_BUILD_R is not set")?
        .parse()?;
    let commit = std::env::var("MEDIAN_BUILD_COMMIT").unwrap_or_else(|_| "unknown".into());
    let built_at = std::env::var("MEDIAN_BUILD_AT").unwrap_or_else(|_| "unknown".into());

    let notes: Vec<String> = fs::read_to_string(&input.notes)?
        .lines()
        .map(str::to_owned)
        .collect();
    let base = format!(
        "https://github.com/Kwuuuwh/Median/releases/download/{}",
        input.channel
    );

    let manifest = json!({
        "r": r,
        "commit": commit,
        "builtAt": built_at,
        "notes": notes,
        "artifacts": {
            "app": artifact(&input.app, &base)?,
            "collector": artifact(&input.collector, &base)?,
        }
    });

    fs::write(&input.out, serde_json::to_vec_pretty(&manifest)?)?;
    Ok(())
}

fn artifact(path: &Path, base: &str) -> Result<serde_json::Value> {
    let name = path
        .file_name()
        .context("artifact path has no file name")?
        .to_string_lossy()
        .into_owned();

    let mut signature_path = path.as_os_str().to_owned();
    signature_path.push(".sig");

    let bytes = fs::read(path)?;
    let signature = fs::read_to_string(&signature_path)?;

    Ok(json!({
        "url": format!("{base}/{name}"),
        "size": bytes.len(),
        "blake3": blake3::hash(&bytes).to_hex().to_string(),
        "signature": signature.trim(),
    }))
}
