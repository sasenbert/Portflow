use serde_json::Value;

fn main() {
    println!("cargo:rerun-if-changed=../package.json");
    let package: Value = serde_json::from_str(include_str!("../package.json")).unwrap();
    let config: Value = serde_json::from_str(include_str!("tauri.conf.json")).unwrap();
    let product = package["productName"].as_str().unwrap();
    let url = package["projectUrl"].as_str().unwrap();
    assert!(url.starts_with("https://"));
    assert_eq!(package["name"], env!("CARGO_PKG_NAME"));
    assert_eq!(package["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(package["author"], env!("CARGO_PKG_AUTHORS"));
    assert_eq!(package["homepage"], env!("CARGO_PKG_HOMEPAGE"));
    assert_eq!(config["productName"], product);
    assert_eq!(config["app"]["windows"][0]["title"], product);
    assert_eq!(config["version"], package["version"]);
    assert_eq!(config["bundle"]["publisher"], package["author"]);
    assert_eq!(config["bundle"]["homepage"], package["homepage"]);
    println!("cargo:rustc-env=PRODUCT_NAME={product}");
    println!("cargo:rustc-env=PROJECT_URL={url}");
    tauri_build::build()
}
