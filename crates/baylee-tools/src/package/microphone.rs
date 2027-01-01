//! macOS asks in the system language even before the game can show a sheet.
use anyhow::{Context, Result};
use std::{fs, path::Path};

fn read(root: &Path, lang: &str) -> Result<String> {
    let source = fs::read_to_string(
        root.join("crates/baylee-client-core/locales")
            .join(lang)
            .join("chat/voice.ftl"),
    )?;
    source
        .lines()
        .find_map(|line| line.strip_prefix("VoicePermission = "))
        .map(str::to_owned)
        .context("missing microphone prompt")
}

pub(super) fn prompts(root: &Path, resources: &Path) -> Result<String> {
    for lang in [
        "de", "en", "es", "fr", "it", "ja", "ko", "pt-BR", "ru", "zh-Hans", "zh-Hant",
    ] {
        let prompt = read(root, &lang.to_ascii_lowercase())?;
        let folder = resources.join(format!("{lang}.lproj"));
        fs::create_dir_all(&folder)?;
        fs::write(
            folder.join("InfoPlist.strings"),
            format!("\"NSMicrophoneUsageDescription\" = {prompt:?};\n"),
        )?;
    }
    Ok(read(root, "en")?
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;"))
}

#[test]
fn chat_media_permission_words_and_entitlement() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let prompt = read(&root, "en").unwrap();
    let plist = super::info_plist("client", "1", &prompt, false);
    assert!(plist.contains("NSMicrophoneUsageDescription"));
    assert!(plist.contains(&prompt));
    assert!(include_str!("microphone.plist").contains("com.apple.security.device.audio-input"));
}
