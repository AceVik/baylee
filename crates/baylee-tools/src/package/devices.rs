//! macOS asks in the system language before the game may use the microphone or
//! a camera, even before the game can show a sheet.
use anyhow::{Context, Result};
use std::{fs, path::Path};

/// What is asked for: the bundle's key, and the file and the name of the
/// sentence that says what for.
const DEVICES: [(&str, &str, &str); 2] = [
    (
        "NSMicrophoneUsageDescription",
        "chat/voice.ftl",
        "VoicePermission = ",
    ),
    (
        "NSCameraUsageDescription",
        "chat/camera.ftl",
        "CameraPermission = ",
    ),
];

/// Each key with its sentence.
pub(super) type Prompts = [(&'static str, String); 2];

fn read(root: &Path, lang: &str) -> Result<Prompts> {
    let folder = root.join("crates/baylee-client-core/locales").join(lang);
    let mut prompts = DEVICES.map(|(key, ..)| (key, String::new()));
    for ((key, prompt), (_, file, name)) in prompts.iter_mut().zip(DEVICES) {
        *prompt = fs::read_to_string(folder.join(file))?
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .map(str::to_owned)
            .with_context(|| format!("{lang} has no {key}"))?;
    }
    Ok(prompts)
}

/// Writes them in every language beside the bundle's other files, and answers
/// with the English ones for its `Info.plist`.
pub(super) fn prompts(root: &Path, resources: &Path) -> Result<Prompts> {
    for lang in [
        "de", "en", "es", "fr", "it", "ja", "ko", "pt-BR", "ru", "zh-Hans", "zh-Hant",
    ] {
        let words = read(root, &lang.to_ascii_lowercase())?
            .map(|(key, prompt)| format!("\"{key}\" = {prompt:?};\n"))
            .concat();
        let folder = resources.join(format!("{lang}.lproj"));
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("InfoPlist.strings"), words)?;
    }
    read(root, "en")
}

/// Their lines of the `Info.plist`.
pub(super) fn plist(prompts: &Prompts) -> String {
    prompts
        .each_ref()
        .map(|(key, prompt)| {
            let prompt = prompt
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            format!("    <key>{key}</key><string>{prompt}</string>\n")
        })
        .concat()
}

#[test]
fn chat_media_permission_words_and_entitlements() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let resources = tempfile::tempdir().unwrap();
    let words = prompts(&root, resources.path()).unwrap();
    let bundle = super::info_plist("client", "1", &words, false);
    for (key, prompt) in &words {
        assert!(bundle.contains(&format!("<key>{key}</key><string>{prompt}</string>")));
        for folder in fs::read_dir(resources.path()).unwrap() {
            let file = folder.unwrap().path().join("InfoPlist.strings");
            assert!(fs::read_to_string(file).unwrap().contains(key));
        }
    }
    let rights = include_str!("devices.plist");
    for right in ["audio-input", "camera"] {
        let right = format!("<key>com.apple.security.device.{right}</key>\n    <true/>");
        assert!(rights.contains(&right), "{right}");
    }
}
