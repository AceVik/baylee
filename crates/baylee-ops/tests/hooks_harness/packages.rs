//! Real server packages for the scratch server, made and signed here with
//! [`baylee_ops::package`], and the keys it pins.

use super::Server;
use baylee_ops::package::{self, Built, GLIBC, Names, PROGRAMS};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

pub type Key = ed25519_dalek::SigningKey;

pub fn new_key() -> Key {
    package::signing_key(&package::new_seed_text().unwrap()).unwrap()
}

/// A package made and signed, not published yet.
pub struct Made {
    pub names: Names,
    pub manifest: Vec<u8>,
    pub signature: String,
    pub archive: PathBuf,
    /// The programs it was packed from.
    pub programs: PathBuf,
}

/// `tag`'s package for `commit`, signed by `signer`; `label` makes another
/// one of the same tag (a republished build).
pub fn make(server: &Server, tag: &str, commit: &str, signer: &Key, label: &str) -> Made {
    make_for(server, tag, commit, signer, label, GLIBC)
}

/// The same, of programs that may need this glibc.
pub fn make_for(
    server: &Server,
    tag: &str,
    commit: &str,
    signer: &Key,
    label: &str,
    glibc: &str,
) -> Made {
    let version = tag.strip_prefix('v').unwrap();
    let build = (0..100)
        .map(|at| {
            server
                .scratch
                .join(format!("build-{tag}{label}{}", ".".repeat(at)))
        })
        .find(|build| !build.exists())
        .unwrap();
    let programs = build.join("release");
    std::fs::create_dir_all(&programs).unwrap();
    for name in PROGRAMS {
        let path = programs.join(name);
        std::fs::write(
            &path,
            format!("#!/bin/sh\n# {name} of {tag}{label}\nexit 0\n"),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let profile = build.join("merged.profdata");
    std::fs::write(&profile, b"counts").unwrap();
    let profiles = [
        ("standard", "baylee-engine-server", profile.as_path()),
        (
            "standard-loops",
            "baylee-engine-standard-loops",
            profile.as_path(),
        ),
        ("tower", "baylee-engine-tower", profile.as_path()),
    ];
    let play = build.join("play");
    std::fs::create_dir_all(play.join("assets")).unwrap();
    std::fs::write(play.join("index.html"), format!("<html>{tag}</html>")).unwrap();
    std::fs::write(play.join("assets/boot.js"), b"boot").unwrap();
    let feedback = build.join("feedback-web");
    std::fs::create_dir_all(&feedback).unwrap();
    std::fs::write(feedback.join("index.html"), b"<html>feedback</html>").unwrap();
    let out = build.join("package");
    let manifest = package::pack(
        &Built {
            programs: &programs,
            version,
            commit,
            glibc,
            run: "777",
            rustc: "rustc 1.99.0 (test)\n",
            profiles: &profiles,
            trees: &[("play", &play), ("feedback-web", &feedback)],
        },
        &out,
    )
    .unwrap();
    let names = Names::of(version);
    Made {
        archive: out.join(&names.archive),
        signature: package::sign(signer, &manifest),
        manifest,
        names,
        programs,
    }
}

/// Pins `keys` on the server, root's (the test's own user) and `mode`.
pub fn pin(server: &Server, keys: &[&Key], mode: u32) {
    let file = server.etc.join("server-release-keys");
    let text: String = keys
        .iter()
        .flat_map(|k| [package::public_text(&k.verifying_key()), "\n".to_owned()])
        .collect();
    std::fs::write(&file, format!("# the release key\n{text}")).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
}
