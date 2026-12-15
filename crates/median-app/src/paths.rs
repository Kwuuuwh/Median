use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

#[derive(Clone)]
pub struct AppPaths {
    pub root: PathBuf,
    pub logs: PathBuf,
    pub webview: PathBuf,
    pub storage: PathBuf,
    pub update: PathBuf,
    pub collector: PathBuf,
    pub data: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> Result<Self> {
        let proj = ProjectDirs::from("", "", "Median")
            .context("failed to resolve AppData\\Local\\Median directory")?;

        let root = proj.data_local_dir().to_path_buf();
        let paths = Self {
            logs: root.join("logs"),
            webview: root.join("webview"),
            storage: root.join("storage"),
            update: root.join("update"),
            collector: root.join("collector"),
            data: root.join("data"),
            root,
        };

        fs::create_dir_all(&paths.logs)?;
        fs::create_dir_all(&paths.webview)?;
        fs::create_dir_all(&paths.storage)?;
        fs::create_dir_all(&paths.update)?;
        fs::create_dir_all(&paths.collector)?;
        fs::create_dir_all(&paths.data)?;

        Ok(paths)
    }
}
