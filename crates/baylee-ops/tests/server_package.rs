//! `baylee-server-package`, the pipeline's half (`src/pipeline.rs`), on a
//! package packed here: `selftest` passes it and refuses it for another
//! commit, `sign` refuses without the secret and with a key the repository
//! does not list, `verify` checks one signed by hand, and `key` makes a seed
//! only its owner can read and never overwrites it. (`build` runs the real
//! release build and is exercised by the release workflow, not here.)

#![cfg(unix)]

use baylee_ops::package::{self, Built, Names, PROGRAMS};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Command, Output};

const TAG: &str = "v0.4.2-beta.o1";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn packed(dir: &Path) -> std::path::PathBuf {
    let programs = dir.join("programs");
    std::fs::create_dir_all(&programs).unwrap();
    for name in PROGRAMS {
        std::fs::write(programs.join(name), format!("{name}\n")).unwrap();
    }
    let profile = dir.join("merged.profdata");
    std::fs::write(&profile, b"counts").unwrap();
    let out = dir.join("package");
    package::pack(
        &Built {
            programs: &programs,
            version: "0.4.2-beta.o1",
            commit: COMMIT,
            glibc: package::GLIBC,
            run: "",
            rustc: "rustc\n",
            profiles: &[("standard", "baylee-engine-server", &profile)],
            trees: &[],
        },
        &out,
    )
    .unwrap();
    out
}

fn run(args: &[&str], seed: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_baylee-server-package"));
    command.args(args).env_remove("BAYLEE_SERVER_SIGNING_KEY");
    if let Some(seed) = seed {
        command.env("BAYLEE_SERVER_SIGNING_KEY", seed);
    }
    command.output().unwrap()
}

fn said(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

#[test]
fn selftest_passes_a_whole_package_and_refuses_it_for_another_commit() {
    let dir = tempfile::tempdir().unwrap();
    let out = packed(dir.path());
    let dir_arg = out.display().to_string();
    let ok = run(
        &["selftest", &dir_arg, "--tag", TAG, "--commit", COMMIT],
        None,
    );
    assert!(ok.status.success(), "{}", said(&ok));
    assert!(said(&ok).contains("passes a deploy's whole check"));
    let other = "f".repeat(40);
    let refused = run(
        &["selftest", &dir_arg, "--commit", &other, "--tag", TAG],
        None,
    );
    assert!(!refused.status.success());
    assert!(
        said(&refused).contains("the manifest's commit"),
        "{}",
        said(&refused)
    );
    // Nothing of the throwaway key is left beside the package.
    assert!(!out.join(Names::of("0.4.2-beta.o1").signature).exists());
}

#[test]
fn sign_refuses_without_the_secret_or_with_a_key_the_repository_does_not_list() {
    let dir = tempfile::tempdir().unwrap();
    let out = packed(dir.path());
    let dir_arg = out.display().to_string();
    let args = ["sign", &dir_arg, "--tag", TAG, "--commit", COMMIT];
    let none = run(&args, None);
    assert!(!none.status.success());
    assert!(
        said(&none).contains("BAYLEE_SERVER_SIGNING_KEY is not set"),
        "{}",
        said(&none)
    );
    let seed = package::new_seed_text().unwrap();
    let unlisted = run(&args, Some(&seed));
    assert!(!unlisted.status.success());
    let text = said(&unlisted);
    assert!(
        text.contains("server-release-keys"),
        "the repository's list decides: {text}"
    );
    assert!(!text.contains(&seed), "the seed was printed");
    // Two while the key changes, a line each, and every one is looked at.
    let two = run(&args, Some(&format!("{seed}\n{seed}\n")));
    assert!(said(&two).contains("server-release-keys"), "{}", said(&two));
    let broken = run(&args, Some(&format!("{seed}\nno seed\n")));
    assert!(said(&broken).contains("not base64"), "{}", said(&broken));
    assert!(!out.join(Names::of("0.4.2-beta.o1").signature).exists());
}

#[test]
fn verify_checks_a_package_signed_by_hand_against_a_key_file() {
    let dir = tempfile::tempdir().unwrap();
    let out = packed(dir.path());
    let names = Names::of("0.4.2-beta.o1");
    let key = package::signing_key(&package::new_seed_text().unwrap()).unwrap();
    let manifest = std::fs::read(out.join(&names.manifest)).unwrap();
    std::fs::write(out.join(&names.signature), package::sign(&key, &manifest)).unwrap();
    let keys = dir.path().join("keys");
    std::fs::write(&keys, package::public_text(&key.verifying_key())).unwrap();
    let dir_arg = out.display().to_string();
    let keys_arg = keys.display().to_string();
    let ok = run(
        &[
            "verify", &dir_arg, "--tag", TAG, "--commit", COMMIT, "--keys", &keys_arg,
        ],
        None,
    );
    assert!(ok.status.success(), "{}", said(&ok));
    let other = package::signing_key(&package::new_seed_text().unwrap()).unwrap();
    std::fs::write(&keys, package::public_text(&other.verifying_key())).unwrap();
    let refused = run(
        &[
            "verify", &dir_arg, "--tag", TAG, "--commit", COMMIT, "--keys", &keys_arg,
        ],
        None,
    );
    assert!(!refused.status.success());
    assert!(
        said(&refused).contains("no pinned key signed"),
        "{}",
        said(&refused)
    );
}

#[test]
fn key_writes_a_private_seed_once_and_prints_only_its_public_half() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("release/server-signing.key");
    let path_arg = path.display().to_string();
    let first = run(&["key", "--out", &path_arg], None);
    assert!(first.status.success(), "{}", said(&first));
    let seed = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let key = package::signing_key(&seed).unwrap();
    let public = package::public_text(&key.verifying_key());
    assert!(said(&first).contains(&public));
    assert!(!said(&first).contains(seed.trim()), "the seed was printed");
    let again = run(&["key", "--out", &path_arg], None);
    assert!(again.status.success());
    assert!(said(&again).contains("left as it is") && said(&again).contains(&public));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), seed);
}

#[test]
fn options_are_each_given_once_and_none_is_unknown() {
    for args in [
        &["selftest", "x", "--tag", TAG][..],
        &[
            "selftest", "x", "--tag", TAG, "--tag", TAG, "--commit", COMMIT,
        ],
        &[
            "selftest", "x", "--tag", TAG, "--commit", COMMIT, "--force", "1",
        ],
        &["sign"],
    ] {
        let out = run(args, None);
        assert!(!out.status.success(), "{args:?}");
    }
}

/// Parts as the workflow downloads them: the programs, each engine
/// variant's program and profile, the trees; each with its commit and
/// compiler.
fn parts(dir: &Path) -> std::path::PathBuf {
    let parts = dir.join("parts");
    let write = |part: &str, file: &str, bytes: &[u8]| {
        let path = parts.join(part).join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    for name in PROGRAMS {
        let part = match name {
            "baylee-engine-server" => "server-part-engine-standard",
            "baylee-engine-standard-loops" => "server-part-engine-standard-loops",
            "baylee-engine-tower" => "server-part-engine-tower",
            _ => "server-part-programs",
        };
        write(part, &format!("programs/{name}"), name.as_bytes());
    }
    for variant in ["standard", "standard-loops", "tower"] {
        let part = format!("server-part-engine-{variant}");
        write(&part, &format!("profiles/{variant}.profdata"), b"counts");
    }
    write("server-part-trees", "trees/play/index.html", b"<html>");
    write("server-part-trees", "trees/play/assets/x.js", b"x");
    write(
        "server-part-trees",
        "trees/feedback-web/index.html",
        b"<html>",
    );
    for part in std::fs::read_dir(&parts).unwrap() {
        let part = part.unwrap().path();
        std::fs::write(part.join("commit"), format!("{COMMIT}\n")).unwrap();
        std::fs::write(part.join("rustc"), "rustc 1.99.0\n").unwrap();
    }
    parts
}

fn pack_args<'a>(parts: &'a str, out: &'a str) -> [&'a str; 7] {
    [
        "pack",
        parts,
        out,
        "--version",
        "0.4.2-beta.o1",
        "--commit",
        COMMIT,
    ]
}

#[test]
fn pack_assembles_the_parts_into_a_package_a_deploy_takes() {
    let dir = tempfile::tempdir().unwrap();
    let parts = parts(dir.path());
    let out = dir.path().join("package");
    let (parts_arg, out_arg) = (parts.display().to_string(), out.display().to_string());
    let packed = run(&pack_args(&parts_arg, &out_arg), None);
    assert!(packed.status.success(), "{}", said(&packed));
    let ok = run(
        &["selftest", &out_arg, "--tag", TAG, "--commit", COMMIT],
        None,
    );
    assert!(ok.status.success(), "{}", said(&ok));
    let manifest: baylee_ops::package::Manifest = serde_json::from_slice(
        &std::fs::read(out.join(Names::of("0.4.2-beta.o1").manifest)).unwrap(),
    )
    .unwrap();
    assert_eq!(manifest.engine_profiles.len(), 3);
    assert_eq!(manifest.trees.len(), 2);
    assert_eq!(manifest.rustc, "rustc 1.99.0\n");
}

/// What a case spoils of the parts, and what the refusal says.
type Spoil = (&'static str, fn(&Path));

/// Parts that do not make one package are refused: one of another commit,
/// one built by another compiler, a program in two parts, a tree missing.
#[test]
fn pack_refuses_parts_that_do_not_make_one_package() {
    let cases: [Spoil; 4] = [
        ("is not a part of", |parts| {
            std::fs::write(parts.join("server-part-trees/commit"), "f".repeat(40)).unwrap();
        }),
        ("different compilers", |parts| {
            std::fs::write(
                parts.join("server-part-engine-tower/rustc"),
                "rustc 2.0.0\n",
            )
            .unwrap();
        }),
        ("in two parts", |parts| {
            std::fs::create_dir_all(parts.join("server-part-trees/programs")).unwrap();
            std::fs::write(
                parts.join("server-part-trees/programs/baylee-gateway"),
                b"x",
            )
            .unwrap();
        }),
        ("no feedback-web tree", |parts| {
            std::fs::remove_dir_all(parts.join("server-part-trees/trees/feedback-web")).unwrap();
        }),
    ];
    for (what, spoil) in cases {
        let dir = tempfile::tempdir().unwrap();
        let parts = parts(dir.path());
        spoil(&parts);
        let out = dir.path().join("package");
        let (parts_arg, out_arg) = (parts.display().to_string(), out.display().to_string());
        let packed = run(&pack_args(&parts_arg, &out_arg), None);
        assert!(!packed.status.success(), "{what}: {}", said(&packed));
        assert!(said(&packed).contains(what), "{what}: {}", said(&packed));
    }
}

/// A stand-in program that runs `body` (bash).
fn stand_in(dir: &Path, name: &str, body: &str) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/usr/bin/env bash\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.test")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.test")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", said(&out));
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// `part trees <out>` with a relative `out`, as the release workflow gives
/// it: trunk runs in the client's directory and writes its `--dist` from
/// there, so a relative path would land under `crates/baylee-client/`; the
/// part must end up where it was asked for, in the checkout's root.
#[test]
fn a_part_lands_where_it_was_asked_for_wherever_its_steps_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("checkout");
    std::fs::create_dir_all(root.join("crates/baylee-client")).unwrap();
    std::fs::create_dir_all(root.join("web/feedback")).unwrap();
    std::fs::write(root.join("crates/baylee-client/index.html"), "<html>").unwrap();
    std::fs::write(root.join("web/feedback/package.json"), "{}").unwrap();
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "a checkout"]);
    let commit = git(&root, &["rev-parse", "HEAD"]);
    let stubs = dir.path().join("stubs");
    std::fs::create_dir(&stubs).unwrap();
    // As the real ones: trunk writes `--dist` relative to where it runs,
    // npm builds `dist/` in the UI's directory.
    let trunk = stand_in(
        &stubs,
        "trunk",
        r#"while [ $# -gt 0 ]; do [ "$1" = --dist ] && dist=$2; shift; done
mkdir -p "$dist" && echo js > "$dist/boot.js" && echo js > "$dist/clock-1.js" && echo wasm > "$dist/a_bg.wasm"
echo wasm > "$dist/c_bg.wasm"
echo 'new URL("./c.js"); integrity: "sha384-x"; new URL("./c_bg.wasm"); integrity: "sha384-x"' > "$dist/account-1.js"
echo '<html "wgsl.js" integrity="sha384-x" "boot.js" integrity="sha384-x" data-clock="/play/clock-1.js" data-clock-integrity="sha384-x" data-integrity="sha384-x" data-account="/play/account-1.js" data-account-integrity="sha384-x" data-wasm="/play/a_bg.wasm">play' > "$dist/index.html""#,
    );
    let npm = stand_in(
        &stubs,
        "npm",
        r#"[ "$1" = run ] && { mkdir -p dist && echo '<html>feedback' > dist/index.html; }; exit 0"#,
    );
    let rustc = stand_in(&stubs, "rustc", r#"echo "rustc 1.99.0 (stand-in)""#);
    let out = Command::new(env!("CARGO_BIN_EXE_baylee-server-package"))
        .args(["part", "trees", "server-part-trees", "--commit", &commit])
        .current_dir(&root)
        .env("TRUNK", &trunk)
        .env("NPM", &npm)
        .env("RUSTC", &rustc)
        .env("CARGO", stubs.join("no-cargo"))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", said(&out));
    let part = root.join("server-part-trees");
    assert_eq!(
        std::fs::read_to_string(part.join("trees/play/index.html")).unwrap(),
        "<html \"wgsl.js\" integrity=\"sha384-x\" \"boot.js\" integrity=\"sha384-x\" data-clock=\"/play/clock-1.js\" data-clock-integrity=\"sha384-x\" data-integrity=\"sha384-x\" data-account=\"/play/account-1.js\" data-account-integrity=\"sha384-x\" data-wasm=\"/play/a_bg.wasm\">play\n"
    );
    assert!(part.join("trees/play/a_bg.wasm").is_file());
    assert!(part.join("trees/feedback-web/index.html").is_file());
    assert_eq!(
        std::fs::read_to_string(part.join("commit")).unwrap().trim(),
        commit
    );
    assert!(
        !root.join("crates/baylee-client/server-part-trees").exists(),
        "the part landed in the client's directory"
    );
}
