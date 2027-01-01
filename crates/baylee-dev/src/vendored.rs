//! What `vendor/` promises (`vendor/README.md`): a patched copy of somebody
//! else's crate is the one the clients are built from, and it is the published
//! crate with the named change and nothing else.
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One patched copy.
struct Copy {
    name: &'static str,
    version: &'static str,
    /// The change beside it, and the folders in front of the crate's own in
    /// the paths it names.
    change: &'static str,
    strip: &'static str,
    /// [`digest`] of the crate as crates.io publishes it, without its
    /// `Cargo.lock` and Cargo's own `.cargo-ok`.
    published: &'static str,
}

const COPIES: [Copy; 4] = [
    Copy {
        name: "bevy_image",
        version: "0.20.1",
        change: "bevy_image-zeroed-fill.patch",
        strip: "-p1",
        published: "a0b12c27ecc9445cc5e1a09f6e77c8edab120567dda2e56e1da8997cb8bb8fed",
    },
    Copy {
        name: "opus-decoder",
        version: "0.1.1",
        change: "opus-decoder-ecb22cf6.patch",
        strip: "-p3",
        published: "97e50668dccfcf9d8d892e0048f1282d30e0504ddea2ef83b0d732ed9b76d712",
    },
    Copy {
        name: "wgpu-hal",
        version: "30.0.2",
        change: "wgpu-hal-10264.patch",
        strip: "-p2",
        published: "07ada4d1a4d366357adebc993485195f0221240d73a4517f1fbda0a147ac4473",
    },
    Copy {
        name: "winit",
        version: "0.30.13",
        change: "winit-android-controllers.patch",
        strip: "-p1",
        published: "9aeafda215bc529612cfbfc6074d3491aee430c62da0eea5f9aec9ac8afade94",
    },
];

/// The decision itself, out of the copy of winit: it needs no Android.
#[path = "../../../vendor/winit/src/platform_impl/android/joystick.rs"]
mod joystick;

/// winit's change is on Android alone, and it takes nothing away there: what is
/// no controller's goes on to the lines that were there before.
#[test]
fn winit_is_changed_on_android_alone_and_only_added_to() {
    let change = fs::read_to_string(root().join("vendor/winit-android-controllers.patch")).unwrap();
    let mut files = Vec::new();
    for line in change.lines() {
        if let Some(file) = line.strip_prefix("+++ b/") {
            files.push(file);
        } else {
            assert!(!line.starts_with('-') || line.starts_with("--- "), "{line}");
        }
    }
    files.sort_unstable();
    assert_eq!(
        files,
        ["joystick.rs", "mod.rs"].map(|file| format!("src/platform_impl/android/{file}"))
    );
}

/// Android's sources and actions by its own numbers (`InputDevice`,
/// `MotionEvent`).
#[test]
fn only_a_controllers_motion_is_taken_from_the_touch() {
    use joystick::{Motion, motion};
    let (touch, stylus, mouse) = (0x1002, 0x4002, 0x2002);
    let (bluetooth_stylus, captured_mouse, touchpad) = (0xc002, 0x2_0004, 0x10_0008);
    let (trackball, rotary, keyboard, cross) = (0x1_0004, 0x40_0000, 0x101, 0x201);
    let (gamepad, joystick) = (0x401, 0x100_0010);
    for action in 0..=12 {
        for source in [
            0,
            touch,
            stylus,
            touch | stylus,
            bluetooth_stylus,
            mouse,
            captured_mouse,
            touchpad,
            trackball,
            rotary,
            keyboard,
            cross,
            // One with a place on the screen keeps it, whatever else it is.
            touch | gamepad,
            mouse | joystick,
        ] {
            assert_eq!(motion(source, action), Motion::Pointer, "{source:#x}");
        }
        for source in [gamepad, joystick, gamepad | joystick, joystick | cross] {
            let moves = action == 2;
            let expected = if moves { Motion::Axes } else { Motion::Unused };
            assert_eq!(motion(source, action), expected, "{source:#x} {action}");
        }
    }
    // Both sticks, the cross, and the triggers under both their names.
    assert_eq!(joystick::AXES, [0, 1, 11, 14, 15, 16, 17, 18, 22, 23]);
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file below `dir` by its path from there, with the line ends of the
/// repository: the published crate has a file with Windows' own.
fn files(dir: &Path, below: &str, into: &mut BTreeMap<String, Vec<u8>>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let name = format!("{below}{}", entry.file_name().to_str().unwrap());
        if entry.file_type().unwrap().is_dir() {
            files(&entry.path(), &format!("{name}/"), into);
        } else {
            let mut text = fs::read(entry.path()).unwrap();
            text.retain(|byte| *byte != b'\r');
            into.insert(name, text);
        }
    }
}

/// One digest of a whole folder: names and contents.
fn digest(dir: &Path) -> String {
    let mut all = BTreeMap::new();
    files(dir, "", &mut all);
    let mut hash = Sha256::new();
    for (name, text) in all {
        for part in [name.as_bytes(), &text] {
            hash.update((part.len() as u64).to_le_bytes());
            hash.update(part);
        }
    }
    hash.finalize()
        .iter()
        .fold(String::new(), |hex, byte| hex + &format!("{byte:02x}"))
}

/// Cargo only warns when a patch no longer fits what the lock file asks for,
/// and then takes the published crate: the client would die on Mali phones
/// again and no test would say so.
#[test]
fn the_lock_file_takes_the_patched_copies_and_no_others() {
    let lock = fs::read_to_string(root().join("Cargo.lock")).unwrap();
    for Copy { name, version, .. } in COPIES {
        let locked: Vec<&str> = lock
            .split("[[package]]")
            .filter(|package| package.contains(&format!("\nname = \"{name}\"\n")))
            .collect();
        assert_eq!(locked.len(), 1, "one {name}: {locked:?}");
        assert!(locked[0].contains(&format!("\nversion = \"{version}\"\n")));
        assert!(
            !locked[0].contains("\nsource = "),
            "the published crate is locked, not `vendor/{name}`"
        );
    }
}

#[test]
fn a_patched_copy_is_the_published_crate_with_the_named_change_alone() {
    let vendor = root().join("vendor");
    for copy in COPIES {
        let temp = tempfile::tempdir().unwrap();
        let mut all = BTreeMap::new();
        files(&vendor.join(copy.name), "", &mut all);
        for (name, text) in all {
            let path = temp.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        assert_ne!(
            digest(temp.path()),
            copy.published,
            "the change is missing in {}",
            copy.name
        );
        let undone = Command::new("git")
            .current_dir(temp.path())
            .args(["apply", "--reverse", copy.strip])
            .arg(vendor.join(copy.change).canonicalize().unwrap())
            .status()
            .unwrap();
        assert!(
            undone.success(),
            "the change is not in {} as it is upstream",
            copy.name
        );
        assert_eq!(digest(temp.path()), copy.published, "{}", copy.name);
    }
}

/// CI's test jobs keep the crates of this repository in a cache of their own,
/// and a copy left out of it would be compiled by every run, with everything
/// that depends on it.
#[test]
fn ci_keeps_the_build_of_every_copy() {
    let ci = fs::read_to_string(root().join(".github/workflows/ci.yml")).unwrap();
    for entry in fs::read_dir(root().join("vendor")).unwrap() {
        let entry = entry.unwrap();
        if !entry.file_type().unwrap().is_dir() {
            continue;
        }
        let name = entry.file_name().into_string().unwrap();
        assert!(COPIES.iter().any(|copy| copy.name == name), "{name}");
        assert!(
            crate::ci_cache::is_ours(&name),
            "{name} is not ours to `ci_cache`"
        );
        for profile in ["gate", "ci-release"] {
            let kept = |package: &str| {
                let line = format!("            target/{profile}/build/{package}\n");
                ci.matches(&line).count()
            };
            assert!(kept("xtask") > 0);
            assert_eq!(kept(&name), kept("xtask"), "{name} in {profile}");
        }
    }
}
