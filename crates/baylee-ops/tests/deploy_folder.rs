//! `baylee-deploy stage <rev> --from <dir>` (`docs/staging.md`): the signed
//! server package out of a folder on the machine, for a commit without a tag
//! as well, held to everything a release's package is held to. A machine that
//! pins the release key alone takes no quick build; another commit's package
//! is refused; and a deploy that goes on later goes on with the files it
//! began with, whatever became of the folder.

#![cfg(unix)]

mod hooks_harness;

use baylee_ops::package::{self, GLIBC, Names, PROGRAMS};
use hooks_harness::packages::{Key, Made, make, make_for, new_key, pin};
use hooks_harness::{A, B, Ran, Server};
use std::path::{Path, PathBuf};

const VERSION: &str = "0.6.0";

/// The tag a quick build of `commit` is packed under.
fn quick(commit: &str) -> String {
    format!("v{}", package::quick_version(VERSION, commit))
}

/// A machine that pins `keys` and has the commits' `Cargo.toml`.
fn machine(server: Server, keys: &[&Key]) -> Server {
    pin(&server, keys, 0o644);
    server.set(
        "shown",
        &format!("[workspace.package]\nversion = \"{VERSION}\"\n"),
    );
    server
}

/// `made` as the three files of a folder.
fn folder(server: &Server, name: &str, made: &Made) -> PathBuf {
    let dir = server.scratch.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(&made.archive, dir.join(&made.names.archive)).unwrap();
    std::fs::write(dir.join(&made.names.manifest), &made.manifest).unwrap();
    std::fs::write(dir.join(&made.names.signature), &made.signature).unwrap();
    dir
}

fn stage(server: &Server, rev: &str, dir: &Path) -> Ran {
    server.run(&["stage", rev, "--from", dir.to_str().unwrap()])
}

fn gateway_of(made: &Made) -> Vec<u8> {
    std::fs::read(made.programs.join("baylee-gateway")).unwrap()
}

fn staged_gateway(server: &Server) -> Option<Vec<u8>> {
    std::fs::read(server.root.join("state/staged/baylee-gateway")).ok()
}

/// Nothing was built, downloaded, staged or restarted.
#[track_caller]
fn nothing_happened(server: &Server, ran: &Ran) {
    assert!(!ran.ok, "{}", ran.said);
    assert!(!server.staged(), "{}", ran.said);
    assert!(server.deployed().is_none(), "{}", ran.said);
    for call in [
        "cargo",
        "rustup",
        "curl -sS",
        "git checkout",
        "sudo systemctl",
    ] {
        assert!(ran.first(call).is_none(), "{call}:\n{}", ran.calls);
    }
}

/// A commit no tag names is staged byte for byte from the folder, waits for
/// the running game without it, and is deployed. It is no release: nothing
/// the timer goes by is written.
#[test]
fn a_commit_without_a_tag_is_deployed_from_a_folder() {
    let key = new_key();
    let server = machine(Server::bare(), &[&key]);
    let made = make(&server, &quick(A), A, &key, "");
    let dir = folder(&server, "sent", &made);
    server.set("running", "1");

    let ran = stage(&server, A, &dir);
    assert!(ran.ok, "{}", ran.said);
    assert!(ran.said.contains("a quick build"), "{}", ran.said);
    assert!(ran.said.contains("1 game(s) running"), "{}", ran.said);
    assert!(ran.first("cargo").is_none(), "built:\n{}", ran.calls);
    for name in PROGRAMS
        .iter()
        .filter(|name| server.root.join("state/staged").join(name).exists())
    {
        assert_eq!(
            std::fs::read(server.root.join("state/staged").join(name)).unwrap(),
            std::fs::read(made.programs.join(name)).unwrap(),
            "{name}"
        );
    }
    assert_eq!(staged_gateway(&server), Some(gateway_of(&made)));
    assert_eq!(server.state("staged/from").as_deref(), Some("folder"));
    assert!(server.deployed().is_none(), "a game runs: it waits");

    std::fs::remove_dir_all(&dir).unwrap();
    server.set("running", "0");
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(ran.first("cargo").is_none(), "built:\n{}", ran.calls);
    assert!(
        ran.has("sudo systemctl restart baylee-gateway"),
        "{}",
        ran.calls
    );
    assert_eq!(server.deployed().as_deref(), Some(A));
    for release in ["deployed-tag", "last-release", "refused"] {
        assert!(server.state(release).is_none(), "{release}");
    }
    assert!(
        !server.root.join("state/package").exists(),
        "nothing is left"
    );
}

/// A tag's own package does as well, and then it is that release.
#[test]
fn a_tag_s_package_is_taken_from_a_folder() {
    let key = new_key();
    let server = machine(Server::bare(), &[&key]);
    let tag = format!("v{VERSION}");
    server.set("local-tags", &tag);
    let made = make(&server, &tag, A, &key, "");
    let ran = stage(&server, &tag, &folder(&server, "sent", &made));
    assert!(ran.ok, "{}", ran.said);
    assert!(!ran.said.contains("quick"), "{}", ran.said);
    assert_eq!(server.deployed().as_deref(), Some(A));
    assert_eq!(server.state("deployed-tag"), Some(tag.clone()));

    // A quick build of its commit is not the release.
    let made = make(&server, &quick(A), A, &key, "");
    let ran = stage(&server, &tag, &folder(&server, "quick", &made));
    assert!(!ran.ok && ran.said.contains("holds no"), "{}", ran.said);
}

/// The live server pins the release key alone: a package signed with the key
/// of a staging machine is refused there, whatever else is right about it.
#[test]
fn a_live_machine_refuses_what_the_staging_key_signed() {
    let (release, staging) = (new_key(), new_key());
    let server = machine(Server::bare(), &[&release]);
    for tag in [quick(A), format!("v{VERSION}")] {
        let made = make(&server, &tag, A, &staging, "");
        let ran = stage(&server, A, &folder(&server, &tag, &made));
        nothing_happened(&server, &ran);
        assert!(
            ran.said.contains("no pinned key signed this manifest"),
            "{}",
            ran.said
        );
        assert!(server.state("refused").unwrap().contains("no pinned key"));
    }
    // With that key pinned as well it is a staging machine.
    pin(&server, &[&release, &staging], 0o644);
    let ran = stage(&server, A, &server.scratch.join(quick(A)));
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(server.deployed().as_deref(), Some(A));
}

/// A quick build is no release even where the release key signed it and it
/// is published as one.
#[test]
fn a_quick_build_published_as_a_release_is_refused() {
    let key = new_key();
    let server = machine(Server::bare(), &[&key]);
    let tag = quick(A);
    std::fs::write(
        server.etc.join("deploy.env"),
        "BAYLEE_DEPLOY_FROM=release\n",
    )
    .unwrap();
    server.set("tags", &format!("{A}\trefs/tags/{tag}"));
    server.set("local-tags", &tag);
    let made = make(&server, &tag, A, &key, "");
    let release = server.ctl.join("releases").join(package::release_tag(&tag));
    std::fs::create_dir_all(release.parent().unwrap()).unwrap();
    std::fs::rename(folder(&server, "sent", &made), release).unwrap();

    let ran = server.run(&["watch"]);
    assert!(!ran.ok && !server.staged(), "{}", ran.said);
    assert!(ran.said.contains("is a quick build"), "{}", ran.said);
}

/// Another commit's package is refused, under its own name and under this
/// commit's.
#[test]
fn another_commit_s_package_is_refused() {
    let key = new_key();
    let server = machine(Server::bare(), &[&key]);
    let made = make(&server, &quick(B), B, &key, "");
    let ran = stage(&server, A, &folder(&server, "other", &made));
    nothing_happened(&server, &ran);
    assert!(ran.said.contains("holds no"), "{}", ran.said);

    for (name, tag) in [("renamed", quick(A)), ("version", format!("v{VERSION}"))] {
        let made = make(&server, &tag, B, &key, "");
        let ran = stage(&server, A, &folder(&server, name, &made));
        nothing_happened(&server, &ran);
        assert!(
            ran.said.contains("the manifest's commit is"),
            "{}",
            ran.said
        );
    }
}

/// No step of a release's check is left out: the signature, the archive, this
/// machine's glibc, and a key file that is root's alone.
#[test]
fn a_folder_is_held_to_every_check_of_a_release() {
    let key = new_key();
    let server = machine(Server::bare(), &[&key]);
    let made = make(&server, &quick(A), A, &key, "");
    let names = Names::of(&package::quick_version(VERSION, A));
    let broken = |name: &str, breaks: &dyn Fn(&Path)| {
        let dir = folder(&server, name, &made);
        breaks(&dir);
        let ran = stage(&server, A, &dir);
        nothing_happened(&server, &ran);
        ran.said
    };
    let said = broken("unsigned", &|dir| {
        std::fs::remove_file(dir.join(&names.signature)).unwrap();
    });
    assert!(said.contains("no signature beside it"), "{said}");
    let said = broken("empty", &|dir| {
        std::fs::remove_file(dir.join(&names.archive)).unwrap();
    });
    assert!(said.contains("no archive beside it"), "{said}");
    let said = broken("damaged", &|dir| {
        let archive = dir.join(&names.archive);
        let mut bytes = std::fs::read(&archive).unwrap();
        let middle = bytes.len() / 2;
        bytes[middle] ^= 1;
        std::fs::write(&archive, bytes).unwrap();
    });
    assert!(said.contains("not the one the manifest names"), "{said}");
    let said = broken("edited", &|dir| {
        let manifest = dir.join(&names.manifest);
        let text = std::fs::read_to_string(&manifest).unwrap();
        std::fs::write(&manifest, text.replace("\"run\": \"777\"", "\"run\": \"\"")).unwrap();
    });
    assert!(said.contains("does not fit this manifest"), "{said}");

    let newer = make_for(&server, &quick(A), A, &key, "-newer", "2.99");
    let ran = stage(&server, A, &folder(&server, "newer", &newer));
    nothing_happened(&server, &ran);
    assert!(ran.said.contains("need glibc 2.99"), "{}", ran.said);

    pin(&server, &[&key], 0o666);
    let ran = stage(&server, A, &folder(&server, "keys", &made));
    nothing_happened(&server, &ran);
    assert!(ran.said.contains("not root's alone"), "{}", ran.said);
}

/// With deploy hooks: a prepare that is not ready leaves the deploy waiting,
/// and the folder is gone, or holds another build, when it goes on. It goes
/// on with the files it began with.
#[test]
fn a_deploy_goes_on_with_the_files_it_began_with() {
    let key = new_key();
    let server = machine(Server::with_hooks(), &[&key]);
    server.hook_codes("prepare", "75\n75\n0");
    let first = make(&server, &quick(A), A, &key, "");
    let dir = folder(&server, "sent", &first);
    let ran = stage(&server, A, &dir);
    assert!(ran.ok && !server.staged(), "{}", ran.said);
    assert_eq!(server.txn("phase").as_deref(), Some("prepare"));
    assert_eq!(server.txn("from").as_deref(), Some("folder"));
    assert_eq!(
        server.txn("manifest"),
        Some(package::digest(&first.manifest))
    );

    std::fs::remove_dir_all(&dir).unwrap();
    let ran = server.run(&["watch"]);
    assert!(ran.ok && !server.staged(), "{}", ran.said);

    let second = make(&server, &quick(A), A, &key, "-again");
    folder(&server, "sent", &second);
    assert_ne!(gateway_of(&first), gateway_of(&second));
    server.set("running", "1");
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(ran.first("cargo").is_none(), "built:\n{}", ran.calls);
    assert_eq!(staged_gateway(&server), Some(gateway_of(&first)));

    // Staged and waiting for the game, it takes no other build either.
    let ran = stage(&server, A, &dir);
    assert!(
        ran.said.contains("goes on with what it staged"),
        "{}",
        ran.said
    );
    assert_eq!(staged_gateway(&server), Some(gateway_of(&first)));
    server.set("running", "0");
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(server.deployed().as_deref(), Some(A));
}

/// Whoever swaps the kept files for another good package of the same commit
/// stops the deploy: it is not the one that began.
#[test]
fn a_deploy_goes_on_with_no_other_package() {
    let key = new_key();
    let server = machine(Server::with_hooks(), &[&key]);
    server.hook_codes("prepare", "75\n0");
    let first = make(&server, &quick(A), A, &key, "");
    assert!(stage(&server, A, &folder(&server, "sent", &first)).ok);

    let second = make(&server, &quick(A), A, &key, "-again");
    let kept = server.root.join("state/package/kept");
    std::fs::remove_dir_all(&kept).unwrap();
    std::fs::rename(folder(&server, "other", &second), &kept).unwrap();
    let ran = server.run(&["watch"]);
    assert!(!ran.ok && !server.staged(), "{}", ran.said);
    assert!(
        ran.said.contains("not the one this deploy began with"),
        "{}",
        ran.said
    );
    assert_eq!(server.txn("failed").as_deref(), Some("package"));
    assert!(!server.held());

    // Said once: the timer does not try it again, and says what would.
    let ran = server.run(&["watch"]);
    assert!(ran.ok && ran.first("git show").is_none(), "{}", ran.calls);
    assert!(
        ran.said.contains(&format!("stage {A} --from <dir>")),
        "{}",
        ran.said
    );
    assert!(stage(&server, A, &folder(&server, "again", &second)).ok);
    assert_eq!(server.deployed().as_deref(), Some(A));
}

/// A folder that is refused changes nothing of a deploy that is waiting.
#[test]
fn a_refused_folder_leaves_a_waiting_deploy_alone() {
    let (key, unknown) = (new_key(), new_key());
    let server = machine(Server::with_hooks(), &[&key]);
    server.hook_codes("prepare", "75\n0");
    let first = make(&server, &quick(A), A, &key, "");
    assert!(stage(&server, A, &folder(&server, "sent", &first)).ok);
    let waiting = server.state("transaction");

    server.set("rev", B);
    let bad = make(&server, &quick(B), B, &unknown, "");
    let ran = stage(&server, B, &folder(&server, "bad", &bad));
    nothing_happened(&server, &ran);
    assert_eq!(server.state("transaction"), waiting);

    server.set("rev", A);
    server.set("running", "1");
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(staged_gateway(&server), Some(gateway_of(&first)));
}

/// What the command line has to say, and how a busy machine answers: `75`,
/// so whoever sent the folder tries again, where a hand's `stage` just ends.
#[test]
fn the_flag_names_one_folder_and_a_busy_machine_says_try_again() {
    let key = new_key();
    let server = machine(Server::bare(), &[&key]);
    for flags in [
        &["--from"][..],
        &["--from", ""],
        &["--from", "/a", "--from", "/b"],
        &["--from", "/a", "--from-source"],
    ] {
        let ran = server.run(&[&["stage", A], flags].concat());
        assert_eq!(ran.code, Some(2), "{flags:?}: {}", ran.said);
    }
    let ran = stage(&server, A, Path::new("/nowhere/at/all"));
    nothing_happened(&server, &ran);
    assert!(ran.said.contains("nothing is staged"), "{}", ran.said);

    let held = std::fs::File::create(server.root.join("state/lock")).unwrap();
    held.try_lock().unwrap();
    let ran = stage(&server, A, &server.scratch);
    assert_eq!(ran.code, Some(75), "{}", ran.said);
    assert_eq!(server.run(&["stage", A]).code, Some(0));
}

/// The pipeline's own floor is a release's, never this machine's.
#[test]
fn a_release_s_glibc_stays_the_pipeline_s() {
    let key = new_key();
    let server = Server::bare();
    let made = make(&server, &format!("v{VERSION}"), A, &key, "");
    let manifest: package::Manifest = serde_json::from_slice(&made.manifest).unwrap();
    assert_eq!(manifest.glibc, GLIBC);
}
