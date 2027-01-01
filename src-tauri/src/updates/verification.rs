use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri_plugin_updater::UpdaterExt;

#[test]
#[ignore = "Requires a signed local installer"]
fn verify_release_asset() {
    let version = std::env::var("PORTFLOW_VERIFY_VERSION").unwrap();
    let installer = crate::project::INSTALLER;
    let repo = super::owner::repository("local-verification");
    let path = format!("../release/v{version}/{installer}");
    let bytes = std::fs::read(&path).unwrap();
    let signature = std::fs::read_to_string(format!("{path}.sig")).unwrap();
    let mut context = mock_context(noop_assets());
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    context.config_mut().plugins = serde_json::from_value(config["plugins"].clone()).unwrap();
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .unwrap();
    // Use the same signed manifest path as the desktop app without starting setup.
    let updater = app
        .updater_builder()
        .endpoints(vec![super::github::api(&repo).parse().unwrap()])
        .unwrap()
        .version_comparator(|_, _| true)
        .build()
        .unwrap();
    let update = updater
        .restore_update(serde_json::json!({
            "version": version,
            "url": super::github::asset_url(&repo,&version),
            "signature": signature.trim()
        }))
        .unwrap()
        .unwrap();
    update.verify(&bytes).unwrap();
}
