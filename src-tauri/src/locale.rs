use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
pub struct Native {
    pub open: String,
    pub exit: String,
    pub notifications: String,
    pub new_port: String,
    pub closed_port: String,
    pub watched_open: String,
    pub watched_closed: String,
    pub pressure: String,
    pub startup: String,
    pub pid: String,
    pub more: String,
    pub etw_processing_ended: String,
}
#[derive(Deserialize)]
struct Dictionary {
    native: Native,
}

pub static TEXT: LazyLock<Native> = LazyLock::new(|| {
    let Dictionary { native: mut text } =
        serde_json::from_str(include_str!("../../src/locales/en.json"))
            .expect("Invalid English locale");
    text.open = text.open.replace("{app}", crate::project::PRODUCT);
    text.startup = text.startup.replace("{app}", crate::project::PRODUCT);
    text
});
