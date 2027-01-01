use reqwest::{Client, StatusCode};
use semver::Version;
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
}

pub struct Candidate {
    pub version: Version,
    pub url: String,
    pub signature: String,
}

pub fn api(repo: &str) -> String {
    format!("https://api.github.com/repos/{repo}/releases/latest")
}

pub fn asset_url(repo: &str, version: &str) -> String {
    format!(
        "https://github.com/{repo}/releases/download/v{version}/{}",
        crate::project::INSTALLER
    )
}

fn candidate(
    repo: &str,
    release: Release,
    current: &Version,
) -> Result<Option<(Version, String)>, &'static str> {
    if release.draft || release.prerelease {
        return Ok(None);
    }
    let version = Version::parse(release.tag_name.strip_prefix('v').ok_or("invalid")?)
        .map_err(|_| "invalid")?;
    if &version <= current || !version.pre.is_empty() {
        return Ok(None);
    }
    let file = crate::project::INSTALLER;
    let present = |name: &str, limit| {
        release
            .assets
            .iter()
            .any(|a| a.name == name && a.size > 0 && a.size <= limit)
    };
    if !present(file, 256 * 1024 * 1024) || !present(&format!("{file}.sig"), 16384) {
        return Err("invalid");
    }
    // Construct both URLs from the configured repository and parsed version.
    let url = asset_url(repo, &version.to_string());
    Ok(Some((version, url)))
}

pub fn client() -> Result<Client, &'static str> {
    Client::builder()
        .user_agent(concat!(
            env!("PRODUCT_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        ))
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|_| "offline")
}
pub async fn latest(
    client: &Client,
    repo: &str,
    current: &Version,
) -> Result<Option<Candidate>, &'static str> {
    let response = client.get(api(repo)).send().await.map_err(|_| "offline")?;
    match response.status() {
        StatusCode::NOT_FOUND => return Err("unpublished"),
        StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => return Err("limited"),
        code if !code.is_success() => return Err("offline"),
        _ => {}
    }
    let release = response.json().await.map_err(|_| "invalid")?;
    let Some((version, url)) = candidate(repo, release, current)? else {
        return Ok(None);
    };
    let signature = client
        .get(format!("{url}.sig"))
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| "offline")?
        .text()
        .await
        .map_err(|_| "invalid")?;
    if signature.len() > 16384 || signature.trim().is_empty() {
        return Err("invalid");
    }
    Ok(Some(Candidate {
        version,
        url,
        signature,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(tag: &str) -> Release {
        Release {
            draft: false,
            prerelease: false,
            tag_name: tag.into(),
            assets: ["", ".sig"]
                .map(|suffix| Asset {
                    name: format!("{}{suffix}", crate::project::INSTALLER),
                    size: 120,
                })
                .into(),
        }
    }
    #[test]
    fn stable_releases_only() {
        let repo = "new-owner/LocalApp";
        let current = Version::new(1, 9, 0);
        let (_, url) = candidate(repo, sample("v1.10.0"), &current)
            .unwrap()
            .unwrap();
        assert!(url.starts_with("https://github.com/new-owner/LocalApp/"));
        assert!(url.ends_with(&format!("/v1.10.0/{}", crate::project::INSTALLER)));
        for tag in ["v1.9.0", "v1.8.0", "v2.0.0-rc.1"] {
            assert!(candidate(repo, sample(tag), &current).unwrap().is_none());
        }
        let mut missing = sample("v1.10.0");
        missing.assets.pop();
        assert!(candidate(repo, missing, &current).is_err());
    }
}
