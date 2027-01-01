use reqwest::Client;
use serde::Deserialize;
use std::{fs, path::Path, sync::LazyLock, time::Duration};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    repository: String,
    config_url: String,
}

static CONFIG: LazyLock<Config> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../github.json")).expect("Invalid GitHub settings")
});

fn gist_id() -> Result<&'static str, &'static str> {
    CONFIG
        .config_url
        .strip_prefix("https://api.github.com/gists/")
        .filter(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or("config")
}

#[derive(Deserialize)]
struct Gist {
    files: Files,
}
#[derive(Deserialize)]
struct Files {
    #[serde(rename = "github.json")]
    github: File,
}
#[derive(Deserialize)]
struct File {
    content: String,
    truncated: bool,
}
#[derive(Deserialize)]
struct Owner {
    username: String,
}

fn valid(name: &str) -> bool {
    (1..=39).contains(&name.len())
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

fn parse(file: File) -> Option<String> {
    if file.truncated || file.content.len() > 4096 {
        return None;
    }
    let name = serde_json::from_str::<Owner>(&file.content).ok()?.username;
    valid(&name).then_some(name)
}

async fn fetch(client: &Client) -> Option<String> {
    let mut response = client
        .get(&CONFIG.config_url)
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if body.len() + chunk.len() > 256 * 1024 {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    let gist = serde_json::from_slice::<Gist>(&body).ok()?;
    parse(gist.files.github)
}

fn cached(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok().filter(|name| valid(name))
}

fn resolve(fresh: Option<String>, path: Option<&Path>) -> Option<String> {
    let Some(name) = fresh.filter(|s| valid(s)) else {
        return path.and_then(cached);
    };
    if let Some(path) = path
        && cached(path).as_deref() != Some(&name)
        && let Some(parent) = path.parent()
        && fs::create_dir_all(parent).is_ok()
    {
        let _ = fs::write(path, &name);
    }
    Some(name)
}

pub fn repository(owner: &str) -> String {
    format!("{owner}/{}", CONFIG.repository)
}

pub async fn lookup(client: &Client, dir: Option<&Path>) -> Result<String, &'static str> {
    let id = gist_id()?;
    let path = dir.map(|d| d.join(format!("github-{id}.txt")));
    let name = resolve(fetch(client).await, path.as_deref()).ok_or("config")?;
    Ok(repository(&name))
}

#[cfg(test)]
mod tests;
