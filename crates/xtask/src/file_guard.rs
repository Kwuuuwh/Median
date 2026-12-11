use anyhow::{Result, bail};
use walkdir::WalkDir;

const MAX_LEAF_LINES: usize = 500;
const MAX_ROOT_LINES: usize = 800;

pub fn run() -> Result<()> {
    let mut violations = Vec::new();
    let mut checked = 0;

    for dir in ["crates", "apps", "tauri"] {
        if !std::path::Path::new(dir).exists() {
            continue;
        }

        for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("rs") {
                continue;
            }
            if path
                .components()
                .any(|c| c.as_os_str() == "xtask" || c.as_os_str() == "target")
            {
                continue;
            }

            checked += 1;
            let content = std::fs::read_to_string(path)?;
            let lines = content.lines().count();

            let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let limit = if file_name == "lib.rs" || file_name == "mod.rs" || file_name == "main.rs"
            {
                MAX_ROOT_LINES
            } else {
                MAX_LEAF_LINES
            };

            if lines > limit {
                violations.push(format!(
                    "{}: {} lines (max: {})",
                    path.display(),
                    lines,
                    limit
                ));
            }
        }
    }

    if !violations.is_empty() {
        eprintln!("file-guard: {} violation(s) found:", violations.len());
        for v in violations {
            eprintln!("  {v}");
        }
        bail!("file size check failed");
    }

    println!("file-guard: ok ({} files checked)", checked);
    Ok(())
}
