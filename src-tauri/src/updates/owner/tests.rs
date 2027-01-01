use super::*;

#[test]
fn accepts_only_usernames() {
    for name in [
        "",
        "-invalid",
        "bad--name",
        "bad-",
        "a/b",
        "a?b",
        "../user",
        "a.b",
        "x\n",
        &"x".repeat(40),
    ] {
        assert!(!valid(name));
    }
    assert!(valid("Example-123"));
}

#[test]
fn only_accepts_the_configured_account() {
    let id = CONFIG.user_id.get();
    let account = |id: u64, login: &str| {
        parse(
            serde_json::json!({"id": id, "login": login})
                .to_string()
                .as_bytes(),
        )
    };
    for login in ["old-user", "new-user"] {
        assert_eq!(account(id, login).as_deref(), Some(login));
    }
    assert_eq!(account(id - 1, "other"), None);
    assert_eq!(account(id, "../invalid"), None);
    assert_eq!(parse(br#"{"login":"unknown"}"#), None);
}

#[test]
fn cache_tracks_renames_and_rejects_bad_data() {
    let path = std::env::temp_dir().join(format!(
        "portflow-owner-{}-{}.txt",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let file = Some(path.as_path());
    assert_eq!(resolve(None, file), None);
    for login in ["old-user", "new-user"] {
        assert_eq!(resolve(Some(login.into()), file).as_deref(), Some(login));
        assert_eq!(resolve(None, file).as_deref(), Some(login));
    }
    assert_eq!(
        resolve(Some("../bad".into()), file).as_deref(),
        Some("new-user")
    );
    fs::write(&path, "bad/name").unwrap();
    assert_eq!(resolve(None, file), None);
    fs::remove_file(path).unwrap();
}

#[test]
#[ignore = "Requires access to the GitHub user API"]
fn live_user_lookup() {
    tauri::async_runtime::block_on(async {
        let client = crate::updates::github::client().unwrap();
        let repo = lookup(&client, None).await.unwrap();
        println!("Resolved {repo}");
        assert!(repo.ends_with(&format!("/{}", CONFIG.repository)));
    });
}
