pub const PRODUCT: &str = env!("PRODUCT_NAME");
pub const INSTALLER: &str = concat!(env!("PRODUCT_NAME"), "-Setup.exe");

#[tauri::command]
pub fn open_project(website: bool) -> Result<(), ()> {
    let url = if website {
        env!("CARGO_PKG_HOMEPAGE")
    } else {
        env!("PROJECT_URL")
    };
    open::that(url).map_err(|_| ())
}
