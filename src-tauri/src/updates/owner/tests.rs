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
    let file = |truncated| File {
        content: r#"{"username":"Example-123","repository":"ignored"}"#.into(),
        truncated,
    };
    assert_eq!(parse(file(false)).as_deref(), Some("Example-123"));
    assert_eq!(parse(file(true)), None);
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
#[ignore = "Requires access to the configured public GitHub Gist"]
fn live_gist() {
    tauri::async_runtime::block_on(async {
        let client = crate::updates::github::client().unwrap();
        let repo = lookup(&client, None).await.unwrap();
        println!("Resolved {repo}");
        assert!(repo.ends_with(&format!("/{}", CONFIG.repository)));
    });
}
