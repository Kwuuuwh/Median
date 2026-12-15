use std::sync::OnceLock;

const UPDATE_PUBKEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDhCNjhENDc1QjIzRjg4NjQKUldSa2lEK3lkZFJvaTljMTNqNlFBaVhINVgrczM3Rk4yMS9Fa292cHVVdEl3MlBsNmI1MWJDaDIK";

#[derive(Debug, Clone)]
pub struct BuildInfo {
    pub r: u32,
    pub commit: String,
    pub built_at: String,
}

pub fn build_info() -> &'static BuildInfo {
    static INFO: OnceLock<BuildInfo> = OnceLock::new();
    INFO.get_or_init(|| BuildInfo {
        r: option_env!("MEDIAN_BUILD_R")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        commit: option_env!("MEDIAN_BUILD_COMMIT")
            .unwrap_or("unknown")
            .to_string(),
        built_at: option_env!("MEDIAN_BUILD_AT")
            .unwrap_or("unknown")
            .to_string(),
    })
}

pub fn update_pubkey() -> &'static str {
    UPDATE_PUBKEY
}

impl BuildInfo {
    pub fn display(&self) -> String {
        format!("r{} ({}, {})", self.r, self.commit, self.built_at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_matches_format() {
        let info = BuildInfo {
            r: 31,
            commit: "d1b6105bd".into(),
            built_at: "27.11.2026, 20:55".into(),
        };
        assert_eq!(info.display(), "r31 (d1b6105bd, 27.11.2026, 20:55)");
    }
}
