use serde_json::Value;
use std::{collections::BTreeMap, fs, io, path::Path};

const SOURCE: &str = "../src/locales/en.json";
const OUTPUT: &str = "gen/nsis/english.nsh";

pub fn write_english() -> io::Result<()> {
    println!("cargo:rerun-if-changed={SOURCE}");
    println!("cargo:rerun-if-changed={OUTPUT}");
    let dictionary: Value = serde_json::from_slice(&fs::read(SOURCE)?)?;
    let strings: BTreeMap<String, String> =
        serde_json::from_value(dictionary["installer"].clone())?;
    let mut output = String::from("\u{feff}; Generated from src/locales/en.json\n");
    for (key, value) in strings {
        if key.is_empty()
            || !key
                .bytes()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == b'_')
        {
            return Err(io::Error::new(io::ErrorKind::InvalidData, key));
        }
        let value = nsis_text(&value);
        output.push_str(&format!("LangString {key} ${{LANG_ENGLISH}} \"{value}\"\n"));
    }

    if fs::read_to_string(OUTPUT).as_deref().ok() != Some(&output) {
        fs::create_dir_all(Path::new("gen/nsis"))?;
        fs::write(OUTPUT, output)?;
    }
    Ok(())
}

fn nsis_text(value: &str) -> String {
    let escaped = value
        .replace('$', "$$")
        .replace('"', "$\\\"")
        .replace("\r\n", "\n")
        .replace('\n', "$\\n");
    [
        ("{app}", "${PRODUCTNAME}"),
        ("{version}", "${VERSION}"),
        ("{runningApp}", "{{product_name}}"),
        ("{existingVersionKind}", "$ExistingVersionKind"),
        ("{downloadResult}", "$Webview2DownloadResult"),
        ("{exitCode}", "$Webview2InstallExitCode"),
    ]
    .into_iter()
    .fold(escaped, |text, (placeholder, value)| {
        text.replace(placeholder, value)
    })
}
