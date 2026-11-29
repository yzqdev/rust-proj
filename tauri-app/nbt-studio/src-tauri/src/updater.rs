//! GitHub release update checking (lightweight port of the C# Updater:
//! query releases/latest, compare versions, hand back download links —
//! the frontend opens them with the opener plugin).

use serde::{Deserialize, Serialize};

/// Repo to poll; a fork/repack can point this at its own releases by
/// changing this constant.
pub const GITHUB_REPO: &str = "tryashtar/NbtStudio";

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_url: String,
    pub notes: String,
    /// direct installer asset URLs from the latest release
    pub assets: Vec<AssetInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AssetInfo {
    pub name: String,
    pub url: String,
}

#[derive(Deserialize, Default)]
struct GithubRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    body: String,
    #[serde(default, rename = "html_url")]
    html_url: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize, Default)]
struct GithubAsset {
    #[serde(default)]
    name: String,
    #[serde(default, rename = "browser_download_url")]
    browser_download_url: String,
}

fn parse_version(tag: &str) -> Option<semver::Version> {
    let cleaned = tag.trim().trim_start_matches(['v', 'V']);
    semver::Version::parse(cleaned).ok()
}

/// Queries GitHub for the latest release and compares with `current_version`.
/// Network or parse failures return an Err (the frontend shows no update UI).
pub fn check_update(current_version: &str) -> Result<UpdateInfo, String> {
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let client = reqwest::blocking::Client::builder()
        .user_agent("nbt-studio-tauri")
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let release: GithubRelease = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;

    let latest = parse_version(&release.tag_name);
    let current = semver::Version::parse(current_version).ok();
    let update_available = match (latest, current) {
        (Some(l), Some(c)) => l > c,
        // if either side isn't semver-parseable, fall back to tag inequality
        _ => release.tag_name.trim_start_matches(['v', 'V']) != current_version,
    };

    Ok(UpdateInfo {
        current_version: current_version.to_string(),
        latest_version: release.tag_name.trim_start_matches(['v', 'V']).to_string(),
        update_available,
        release_url: if release.html_url.is_empty() {
            format!("https://github.com/{GITHUB_REPO}/releases/latest")
        } else {
            release.html_url
        },
        notes: release.body,
        assets: release
            .assets
            .into_iter()
            .map(|a| AssetInfo {
                name: a.name,
                url: a.browser_download_url,
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_handles_v_prefix() {
        assert_eq!(
            parse_version("v1.15.3"),
            Some(semver::Version::new(1, 15, 3))
        );
        assert_eq!(parse_version("2.0.0"), Some(semver::Version::new(2, 0, 0)));
        assert_eq!(parse_version("banana"), None);
    }

    #[test]
    fn version_comparison_logic() {
        // the comparison embedded in check_update
        let cmp = |tag: &str, current: &str| -> bool {
            match (parse_version(tag), semver::Version::parse(current).ok()) {
                (Some(l), Some(c)) => l > c,
                _ => tag.trim_start_matches(['v', 'V']) != current,
            }
        };
        assert!(cmp("v1.16.0", "1.15.3"));
        assert!(!cmp("v1.15.3", "1.15.3"));
        assert!(!cmp("v1.15.2", "1.15.3"));
    }
}
