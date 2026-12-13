use anyhow::{Context, Result, bail};
use cargo_metadata::{MetadataCommand, Node, PackageId};
use std::collections::{HashMap, HashSet, VecDeque};

enum ExternalPolicy {
    AllowOnly(&'static [&'static str]),
    ForbidTransitive(&'static [&'static str]),
    ForbidDirect {
        direct: &'static [&'static str],
        transitive: &'static [&'static str],
    },
    Unrestricted,
}

struct Rule {
    allowed_internal: &'static [&'static str],
    external: ExternalPolicy,
}

const PURE_DEPS: &[&str] = &[
    "serde",
    "serde_derive",
    "serde_core",
    "serde_json",
    "specta",
    "specta-macros",
    "paste",
    "Inflector",
    "zmij",
    "valuable",
    "thiserror",
    "thiserror-impl",
    "tracing",
    "tracing-core",
    "tracing-attributes",
    "pin-project-lite",
    "once_cell",
    "proc-macro2",
    "quote",
    "syn",
    "unicode-ident",
    "itoa",
    "ryu",
    "memchr",
];

const IO_AND_UI_FORBIDDEN: &[&str] = &[
    "tokio",
    "rusqlite",
    "deadpool-sqlite",
    "reqwest",
    "windows",
    "windows-sys",
    "tauri",
    "ort",
];

pub fn run() -> Result<()> {
    let metadata = MetadataCommand::new()
        .exec()
        .context("failed to execute cargo metadata")?;

    let resolve = metadata
        .resolve
        .as_ref()
        .context("cargo metadata did not return resolve graph")?;

    let pkg_by_id: HashMap<&PackageId, &cargo_metadata::Package> =
        metadata.packages.iter().map(|p| (&p.id, p)).collect();

    let node_by_id: HashMap<&PackageId, &Node> = resolve.nodes.iter().map(|n| (&n.id, n)).collect();

    let workspace_ids: HashSet<&PackageId> = metadata.workspace_members.iter().collect();
    let workspace_names: HashSet<&str> = workspace_ids
        .iter()
        .filter_map(|id| pkg_by_id.get(id).map(|p| p.name.as_str()))
        .collect();

    let mut violations = Vec::new();

    for &ws_id in &workspace_ids {
        let pkg = pkg_by_id[ws_id];
        let Some(rule) = rule_for(&pkg.name) else {
            violations.push(format!("unregistered workspace crate: {}", pkg.name));
            continue;
        };

        for dep in &pkg.dependencies {
            let dep_name = dep.name.as_str();
            if workspace_names.contains(dep_name) {
                if !rule.allowed_internal.contains(&dep_name) {
                    violations.push(format!(
                        "layer violation: {} must not depend on {}",
                        pkg.name, dep_name
                    ));
                }
            } else if let ExternalPolicy::ForbidDirect { direct, .. } = rule.external
                && direct.contains(&dep_name)
            {
                violations.push(format!(
                    "direct dependency forbidden: {} must not directly depend on {}",
                    pkg.name, dep_name
                ));
            }
        }

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        if let Some(root_node) = node_by_id.get(ws_id) {
            for dep_id in &root_node.dependencies {
                queue.push_back(dep_id);
            }
        }

        while let Some(curr_id) = queue.pop_front() {
            if !visited.insert(curr_id) {
                continue;
            }

            if let Some(dep_pkg) = pkg_by_id.get(curr_id) {
                let dep_name = dep_pkg.name.as_str();
                if !workspace_names.contains(dep_name) {
                    let broken = match rule.external {
                        ExternalPolicy::AllowOnly(allowed) => !allowed.contains(&dep_name),
                        ExternalPolicy::ForbidTransitive(forbidden) => {
                            forbidden.contains(&dep_name)
                        }
                        ExternalPolicy::ForbidDirect { transitive, .. } => {
                            transitive.contains(&dep_name)
                        }
                        ExternalPolicy::Unrestricted => false,
                    };

                    if broken {
                        violations.push(format!(
                            "dependency leak: {} pulls forbidden external crate {}",
                            pkg.name, dep_name
                        ));
                    }
                }
            }

            if let Some(curr_node) = node_by_id.get(curr_id) {
                for next_id in &curr_node.dependencies {
                    queue.push_back(next_id);
                }
            }
        }
    }

    if !violations.is_empty() {
        eprintln!("layers: {} violation(s) found:", violations.len());
        for v in violations {
            eprintln!("  {v}");
        }
        bail!("architecture layer check failed");
    }

    println!("layers: ok ({} crates checked)", workspace_ids.len());
    Ok(())
}

fn rule_for(crate_name: &str) -> Option<Rule> {
    match crate_name {
        "xtask" => Some(Rule {
            allowed_internal: &[],
            external: ExternalPolicy::Unrestricted,
        }),
        "median-domain" => Some(Rule {
            allowed_internal: &[],
            external: ExternalPolicy::AllowOnly(PURE_DEPS),
        }),
        "median-protocol" => Some(Rule {
            allowed_internal: &["median-domain"],
            external: ExternalPolicy::AllowOnly(PURE_DEPS),
        }),
        "median-engine" => Some(Rule {
            allowed_internal: &["median-domain", "median-protocol"],
            external: ExternalPolicy::ForbidTransitive(IO_AND_UI_FORBIDDEN),
        }),
        "median-storage" | "median-market" | "median-ocr" | "median-game" => Some(Rule {
            allowed_internal: &["median-domain", "median-protocol"],
            external: ExternalPolicy::ForbidTransitive(&["tauri"]),
        }),
        "median-app" => Some(Rule {
            allowed_internal: &[
                "median-domain",
                "median-protocol",
                "median-engine",
                "median-storage",
                "median-market",
                "median-ocr",
                "median-game",
            ],
            external: ExternalPolicy::ForbidDirect {
                direct: &["tauri", "rusqlite", "windows", "windows-sys"],
                transitive: &["tauri", "rusqlite", "ort"],
            },
        }),
        "median-tauri" => Some(Rule {
            allowed_internal: &["median-protocol", "median-app", "median-domain"],
            external: ExternalPolicy::ForbidDirect {
                direct: &["rusqlite", "reqwest", "windows", "windows-sys", "ort"],
                transitive: &["rusqlite", "ort"],
            },
        }),
        "window" => Some(Rule {
            allowed_internal: &["median-protocol", "median-app", "median-domain"],
            external: ExternalPolicy::ForbidTransitive(&["tauri", "rusqlite"]),
        }),
        _ => None,
    }
}
