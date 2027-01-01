use reqwest::Client;
use serde::Deserialize;
use std::{fs, path::Path, sync::LazyLock, time::Duration};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    repository: String,
    user_id: std::num::NonZeroU64,
}

static CONFIG: LazyLock<Config> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../github.json")).expect("Invalid GitHub settings")
});

#[derive(Deserialize)]
struct Owner {
    id: u64,
    login: String,
}

fn valid(name: &str) -> bool {
    (1..=39).contains(&name.len())
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}

fn parse(body: &[u8]) -> Option<String> {
    let owner: Owner = serde_json::from_slice(body).ok()?;
    (owner.id == CONFIG.user_id.get() && valid(&owner.login)).then_some(owner.login)
}

async fn fetch(client: &Client) -> Option<String> {
    let mut response = client
        .get(format!("https://api.github.com/user/{}", CONFIG.user_id))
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
    parse(&body)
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

pub fn migrate_cache(legacy: &Path, cache: &Path) {
    let file = format!("github-user-{}.txt", CONFIG.user_id);
    let destination = cache.join(&file);
    if !destination.exists()
        && let Some(name) = cached(&legacy.join(file))
    {
        resolve(Some(name), Some(&destination));
    }
}

pub async fn lookup(client: &Client, dir: Option<&Path>) -> Result<String, &'static str> {
    let path = dir.map(|d| d.join(format!("github-user-{}.txt", CONFIG.user_id)));
    let name = resolve(fetch(client).await, path.as_deref()).ok_or("config")?;
    Ok(repository(&name))
}

#[cfg(test)]
mod tests;
