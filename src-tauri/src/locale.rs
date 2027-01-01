use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
pub struct Native {
    pub open: String,
    pub exit: String,
    pub notifications: String,
    pub new_port: String,
    pub pressure: String,
    pub startup: String,
    pub pid: String,
    pub more: String,
}
pub static TEXT: LazyLock<Native> = LazyLock::new(|| {
    let mut text: Native = serde_json::from_str(include_str!("../../src/locales/en/native.json"))
        .expect("Invalid native locale");
    text.open = text.open.replace("{app}", crate::project::PRODUCT);
    text.startup = text.startup.replace("{app}", crate::project::PRODUCT);
    text
});
