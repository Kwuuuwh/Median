use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;

pub struct AppPaths {
    pub root: PathBuf,
    pub logs: PathBuf,
    pub replays: PathBuf,
    pub webview: PathBuf,
    pub storage: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> Result<Self> {
        let proj = ProjectDirs::from("", "", "Median")
            .context("failed to resolve AppData\\Local\\Median directory")?;

        let root = proj.data_local_dir().to_path_buf();
        let paths = Self {
            logs: root.join("logs"),
            replays: root.join("logs/replays"),
            webview: root.join("webview"),
            storage: root.join("storage"),
            root,
        };

        fs::create_dir_all(&paths.logs)?;
        fs::create_dir_all(&paths.replays)?;
        fs::create_dir_all(&paths.webview)?;
        fs::create_dir_all(&paths.storage)?;

        Ok(paths)
    }
}
