//! `baylee-deploy` on a server set to take the release's signed server
//! package (`BAYLEE_DEPLOY_FROM=release`, `docs/deploy-hooks.md` §"Release
//! packages"): a package that verifies is staged and nothing is built; one
//! not published yet is asked for again; one that does not verify is refused
//! once and never replaced by a build, unless an operator asks; the choice
//! survives a stopped transaction; Adventure's programs go in with the
//! gateway. The packages are real ones, made and signed here with
//! [`baylee_ops::package`]; GitHub is a directory the `curl` stand-in serves.

#![cfg(unix)]

mod hooks_harness;

use baylee_ops::package::{self, Built, Names, PROGRAMS};
use hooks_harness::{A, Ran, Server};
use std::os::unix::fs::PermissionsExt as _;

const TAG: &str = "v0.4.2-beta.o1";
const RELEASES: &str = "https://github.com/AceVik/baylee/releases/download/";

type Key = ed25519_dalek::SigningKey;

fn new_key() -> Key {
    package::signing_key(&package::new_seed_text().unwrap()).unwrap()
}

/// What a test leaves out of a release.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Omit {
    Nothing,
    Signature,
}

/// Publishes `tag`'s server package for `commit`, signed by `signer`: each
/// program a script that says which it is and of which release.
fn publish(server: &Server, tag: &str, commit: &str, signer: &Key, omit: Omit) {
    let version = tag.strip_prefix('v').unwrap();
    let build = server.scratch.join(format!("build-{tag}"));
    let programs = build.join("release");
    std::fs::create_dir_all(&programs).unwrap();
    for name in PROGRAMS {
        let path = programs.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n# {name} of {tag}\nexit 0\n")).unwrap();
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
            run: "777",
            rustc: "rustc 1.99.0 (test)\n",
            profiles: &profiles,
            trees: &[("play", &play), ("feedback-web", &feedback)],
        },
        &out,
    )
    .unwrap();
    let names = Names::of(version);
    // Published under the package's own release, `server/<tag>`.
    let release = server.ctl.join("releases").join(package::release_tag(tag));
    std::fs::create_dir_all(&release).unwrap();
    for name in [&names.archive, &names.manifest] {
        std::fs::copy(out.join(name), release.join(name)).unwrap();
    }
    if omit != Omit::Signature {
        std::fs::write(
            release.join(&names.signature),
            package::sign(signer, &manifest),
        )
        .unwrap();
    }
}

/// Pins `keys` on the server, root's (the test's own user) and 0644.
fn pin(server: &Server, keys: &[&Key], mode: u32) {
    let file = server.etc.join("server-release-keys");
    let text: String = keys
        .iter()
        .flat_map(|k| [package::public_text(&k.verifying_key()), "\n".to_owned()])
        .collect();
    std::fs::write(&file, format!("# the release key\n{text}")).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// A server set to take release packages, with `tag` (at [`A`]) its newest
/// release tag and one its checkout has.
fn release_server(server: Server, tag: &str) -> Server {
    std::fs::write(
        server.etc.join("deploy.env"),
        "BAYLEE_DEPLOY_FROM=release\n",
    )
    .unwrap();
    server.set("tags", &format!("{A}\trefs/tags/{tag}"));
    server.set("local-tags", tag);
    server
}

/// The program of the published release, by name.
fn published(server: &Server, tag: &str, name: &str) -> Vec<u8> {
    std::fs::read(
        server
            .scratch
            .join(format!("build-{tag}/release"))
            .join(name),
    )
    .unwrap()
}

fn built(ran: &Ran) -> bool {
    ran.first("cargo build").is_some() || ran.first("rustup component add").is_some()
}

fn downloaded(ran: &Ran) -> bool {
    ran.lines()
        .iter()
        .any(|l| l.starts_with("curl ") && l.contains(RELEASES))
}

/// A package that verifies is what the stage holds, byte for byte, and what
/// is deployed once the games are over; nothing is built.
#[test]
fn a_release_deploys_from_its_signed_package_and_builds_nothing() {
    let server = release_server(Server::bare(), TAG);
    let key = new_key();
    pin(&server, &[&key], 0o644);
    publish(&server, TAG, A, &key, Omit::Nothing);
    server.set("running", "1");

    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(!built(&ran), "built:\n{}", ran.calls);
    assert!(downloaded(&ran), "{}", ran.calls);
    assert!(
        ran.said
            .contains("server package of v0.4.2-beta.o1 verified"),
        "{}",
        ran.said
    );
    for name in [
        "baylee-gateway",
        "baylee-agent",
        "baylee-engine-server",
        "baylee-engine-tower",
        "baylee-deploy",
    ] {
        assert_eq!(
            std::fs::read(server.root.join("state/staged").join(name)).unwrap(),
            published(&server, TAG, name),
            "{name}"
        );
    }
    assert_eq!(server.state("staged/from").as_deref(), Some("release"));
    assert_eq!(server.state("staged/tag").as_deref(), Some(TAG));
    assert_eq!(server.state("last-release").as_deref(), Some(TAG));
    assert!(server.deployed().is_none(), "a game runs: it waits");

    server.set("running", "0");
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(!built(&ran) && !downloaded(&ran), "{}", ran.calls);
    assert!(
        ran.has("sudo systemctl restart baylee-gateway"),
        "{}",
        ran.calls
    );
    assert_eq!(server.deployed().as_deref(), Some(A));
    assert_eq!(server.state("deployed-tag").as_deref(), Some(TAG));
    assert!(!server.root.join("state/package").exists());
}

/// No manifest on the release yet: nothing is staged or built, and the
/// next run asks again, until it is there.
#[test]
fn a_package_not_published_yet_is_asked_for_again_and_nothing_is_built() {
    let server = release_server(Server::bare(), TAG);
    let key = new_key();
    pin(&server, &[&key], 0o644);
    for _ in 0..2 {
        let ran = server.run(&["watch"]);
        assert!(ran.ok, "{}", ran.said);
        assert!(downloaded(&ran), "asked again:\n{}", ran.calls);
        assert!(!built(&ran), "{}", ran.calls);
        assert!(!server.staged());
        assert!(
            ran.said
                .contains("waiting for v0.4.2-beta.o1's server package"),
            "{}",
            ran.said
        );
        assert_eq!(server.state("last-release"), None, "not remembered");
    }
    publish(&server, TAG, A, &key, Omit::Nothing);
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(server.deployed().as_deref(), Some(A), "{}", ran.said);
}

/// Signed by a key the server does not pin: refused, said, remembered so
/// the timer does not ask every minute, and never built in its place. By
/// hand, `stage <tag>` tries the package again and `--from-source` builds.
#[test]
fn a_package_signed_by_another_key_is_refused_once_and_never_built() {
    let server = release_server(Server::bare(), TAG);
    let (pinned, other) = (new_key(), new_key());
    pin(&server, &[&pinned], 0o644);
    publish(&server, TAG, A, &other, Omit::Nothing);

    let ran = server.run(&["watch"]);
    assert_eq!(ran.code, Some(1), "{}", ran.said);
    assert!(
        ran.said
            .contains("refusing the server package of v0.4.2-beta.o1")
            && ran.said.contains("no pinned key signed this manifest"),
        "{}",
        ran.said
    );
    assert!(!built(&ran), "built in its place:\n{}", ran.calls);
    assert!(!server.staged() && !server.held());
    assert!(server.state("refused").unwrap().contains("no pinned key"));
    assert_eq!(server.state("last-release").as_deref(), Some(TAG));
    assert!(!server.root.join("state/package").exists());

    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(
        !downloaded(&ran) && !built(&ran),
        "asked again:\n{}",
        ran.calls
    );

    let ran = server.run(&["stage", TAG]);
    assert_eq!(ran.code, Some(1), "{}", ran.said);
    assert!(downloaded(&ran) && !built(&ran), "{}", ran.calls);

    let ran = server.run(&["stage", TAG, "--from-source"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(built(&ran) && !downloaded(&ran), "{}", ran.calls);
    assert!(
        ran.said
            .contains("built here from source, as asked (--from-source)")
    );
    assert_eq!(server.deployed().as_deref(), Some(A));
}

#[test]
fn a_manifest_without_its_signature_is_refused() {
    let server = release_server(Server::bare(), TAG);
    let key = new_key();
    pin(&server, &[&key], 0o644);
    publish(&server, TAG, A, &key, Omit::Signature);
    let ran = server.run(&["watch"]);
    assert_eq!(ran.code, Some(1), "{}", ran.said);
    assert!(
        ran.said.contains("the manifest has no signature beside it"),
        "{}",
        ran.said
    );
    assert!(!built(&ran) && !server.staged(), "{}", ran.calls);
}

/// Without the pinned key file, or with one anybody could have written,
/// nothing is downloaded: a server set to take packages takes none unsigned.
#[test]
fn without_a_pinned_key_root_alone_nothing_is_taken() {
    for mode in [None, Some(0o666)] {
        let server = release_server(Server::bare(), TAG);
        let key = new_key();
        if let Some(mode) = mode {
            pin(&server, &[&key], mode);
        }
        publish(&server, TAG, A, &key, Omit::Nothing);
        let ran = server.run(&["watch"]);
        assert_eq!(ran.code, Some(1), "{mode:?}: {}", ran.said);
        assert!(ran.said.contains("the pinned key file"), "{}", ran.said);
        assert!(!downloaded(&ran) && !built(&ran), "{mode:?}: {}", ran.calls);
    }
}

/// A package of another release (here: built for another commit) offered
/// under this tag is refused.
#[test]
fn a_package_for_another_commit_is_refused() {
    let server = release_server(Server::bare(), TAG);
    let key = new_key();
    pin(&server, &[&key], 0o644);
    publish(&server, TAG, hooks_harness::B, &key, Omit::Nothing);
    let ran = server.run(&["watch"]);
    assert_eq!(ran.code, Some(1), "{}", ran.said);
    assert!(ran.said.contains("the manifest's commit"), "{}", ran.said);
    assert!(!built(&ran) && !server.staged());
}

/// The timer never goes back below the release deployed last; a person
/// can (`stage <tag>`).
#[test]
fn a_tag_older_than_the_deployed_release_is_not_staged_by_the_timer() {
    let server = release_server(Server::bare(), TAG);
    let key = new_key();
    pin(&server, &[&key], 0o644);
    publish(&server, TAG, A, &key, Omit::Nothing);
    std::fs::write(server.root.join("state/deployed-tag"), "v0.4.10-beta.o1\n").unwrap();
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(
        ran.said.contains("is older than v0.4.10-beta.o1"),
        "{}",
        ran.said
    );
    assert!(!downloaded(&ran) && !server.staged(), "{}", ran.calls);
    let ran = server.run(&["stage", TAG]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(server.deployed().as_deref(), Some(A));
}

#[test]
fn a_commit_by_hand_is_built_here_even_on_a_release_server() {
    let server = release_server(Server::bare(), TAG);
    let ran = server.run(&["stage", A]);
    assert!(ran.ok, "{}", ran.said);
    assert!(built(&ran) && !downloaded(&ran), "{}", ran.calls);
    assert!(
        ran.said
            .contains("built here from source, as asked (a commit, not a release tag)"),
        "{}",
        ran.said
    );
}

#[test]
fn a_setting_that_is_neither_word_stops_every_deploy() {
    let server = release_server(Server::bare(), TAG);
    std::fs::write(server.etc.join("deploy.env"), "BAYLEE_DEPLOY_FROM=relase\n").unwrap();
    for args in [&["watch"][..], &["stage", TAG]] {
        let ran = server.run(args);
        assert_eq!(ran.code, Some(1), "{args:?}: {}", ran.said);
        assert!(
            ran.said.contains("neither 'source' nor 'release'"),
            "{}",
            ran.said
        );
        assert!(!downloaded(&ran) && !built(&ran));
    }
}

/// With deploy hooks: a refused package stops the transaction before
/// prepare, and the timer says so without asking again.
#[test]
fn with_hooks_a_refused_package_stops_before_prepare() {
    let server = release_server(Server::with_hooks(), TAG);
    let (pinned, other) = (new_key(), new_key());
    pin(&server, &[&pinned], 0o644);
    publish(&server, TAG, A, &other, Omit::Nothing);
    let ran = server.run(&["watch"]);
    assert_eq!(ran.code, Some(1), "{}", ran.said);
    assert_eq!(ran.phases(), Vec::<String>::new(), "{}", ran.calls);
    assert_eq!(server.txn("phase").as_deref(), Some("prepare"));
    assert_eq!(server.txn("failed").as_deref(), Some("package"));
    assert_eq!(server.txn("from").as_deref(), Some("release"));
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(ran.said.contains("stopped at package"), "{}", ran.said);
    assert!(!downloaded(&ran) && !built(&ran), "{}", ran.calls);
}

/// A prepare hook that is not ready yet (75): the next run stages the same
/// release from its package again, as the transaction recorded it, and never
/// builds it.
#[test]
fn with_hooks_a_prepare_not_ready_takes_the_package_again() {
    let server = release_server(Server::with_hooks(), TAG);
    let key = new_key();
    pin(&server, &[&key], 0o644);
    publish(&server, TAG, A, &key, Omit::Nothing);
    server.hook_codes("prepare", "75\n0");
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert_eq!(ran.phases(), ["prepare"], "{}", ran.calls);
    assert_eq!(server.txn("from").as_deref(), Some("release"));
    assert_eq!(server.txn("tag").as_deref(), Some(TAG));
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(downloaded(&ran) && !built(&ran), "{}", ran.calls);
    assert_eq!(server.deployed().as_deref(), Some(A), "{}", ran.said);
}

/// A run that died after prepare passed and before the stage was complete
/// stages again from the package, not from a build of the recorded commit.
#[test]
fn with_hooks_a_transaction_stopped_at_prepared_is_staged_again_from_its_package() {
    let server = release_server(Server::with_hooks(), TAG);
    let key = new_key();
    pin(&server, &[&key], 0o644);
    publish(&server, TAG, A, &key, Omit::Nothing);
    std::fs::write(
        server.root.join("state/transaction"),
        format!("target={A}\nphase=prepared\nfailed=\ntag={TAG}\nfrom=release\n"),
    )
    .unwrap();
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(downloaded(&ran) && !built(&ran), "{}", ran.calls);
    assert_eq!(server.deployed().as_deref(), Some(A), "{}", ran.said);

    // A release transaction that lost its tag cannot be fetched again, and
    // is not built instead.
    std::fs::write(
        server.root.join("state/transaction"),
        format!("target={A}\nphase=prepared\nfailed=\ntag=\nfrom=release\n"),
    )
    .unwrap();
    let ran = server.run(&["watch"]);
    assert_eq!(ran.code, Some(1), "{}", ran.said);
    assert!(!downloaded(&ran) && !built(&ran), "{}", ran.calls);
}

/// Adventure's realm and zone workers come with the release and go in
/// right after the gateway, before the agent starts again; a server without
/// the realm's unit is not touched.
#[test]
fn adventure_is_installed_and_restarted_right_after_the_gateway() {
    for world in [true, false] {
        let server = release_server(Server::bare(), TAG);
        if world {
            server.set("world", "");
        }
        let key = new_key();
        pin(&server, &[&key], 0o644);
        publish(&server, TAG, A, &key, Omit::Nothing);
        let ran = server.run(&["watch"]);
        assert!(ran.ok, "{}", ran.said);
        let staged = server.root.join("state/staged");
        let install = format!(
            "sudo install -m755 -o root -g root {} {} {} {}/",
            staged.join("baylee-realm").display(),
            staged.join("baylee-world-server").display(),
            staged.join("baylee-realm-erase").display(),
            server.root.join("world/bin").display()
        );
        let restart = "sudo systemctl try-restart baylee-realm baylee-world@*";
        assert_eq!(ran.has(&install), world, "{world}: {}", ran.calls);
        assert_eq!(ran.has(restart), world, "{world}: {}", ran.calls);
        if world {
            let gateway = ran.at("sudo systemctl restart baylee-gateway");
            let (installed, restarted) = (ran.at(&install), ran.at(restart));
            let agent = ran.at("sudo systemctl start baylee-agent");
            assert!(gateway < installed && installed < restarted && restarted < agent);
            assert!(ran.said.contains("Adventure's realm and zone workers"));
        }
    }
}

/// Built from source, Adventure's programs build in a cargo run of their
/// own, after the server's, so they change no feature of it.
#[test]
fn built_here_adventure_builds_in_a_run_of_its_own() {
    let server = Server::bare();
    server.set("world", "");
    let ran = server.run(&["stage", A]);
    assert!(ran.ok, "{}", ran.said);
    let builds: Vec<&str> = ran
        .lines()
        .into_iter()
        .filter(|l| l.starts_with("cargo build --release"))
        .collect();
    assert!(builds[0].contains("-p baylee-gateway") && !builds[0].contains("baylee-realm"));
    assert!(
        builds
            .iter()
            .any(|b| b.ends_with("-p baylee-realm -p baylee-world-server -p baylee-realm-store")),
        "{}",
        ran.calls
    );
}

/// A server that takes packages builds nothing at all: the browser client
/// and the feedback service's web UI come from the package's trees, staged
/// and installed as built ones were; neither trunk nor npm runs.
#[test]
fn the_browser_client_and_the_feedback_ui_come_from_the_package() {
    let server = release_server(Server::bare(), TAG);
    server.set("feedback", "");
    let key = new_key();
    pin(&server, &[&key], 0o644);
    publish(&server, TAG, A, &key, Omit::Nothing);
    server.set("running", "1");
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(!built(&ran), "{}", ran.calls);
    for tool in ["trunk ", "npm "] {
        assert!(ran.first(tool).is_none(), "{tool}ran:\n{}", ran.calls);
    }
    let staged = server.root.join("state/staged/play");
    assert_eq!(
        std::fs::read_to_string(staged.join("index.html")).unwrap(),
        format!("<html>{TAG}</html>")
    );
    assert_eq!(
        std::fs::read(staged.join("assets/boot.js")).unwrap(),
        b"boot"
    );
    assert!(
        ran.said
            .contains("browser client staged from the release package")
    );
    let tree = server.root.join("state/package/programs/feedback-web");
    let web = server.root.join("web/feedback");
    ran.at(&format!(
        "sudo cp -R {} {}.new",
        tree.display(),
        web.display()
    ));
    ran.at("sudo systemctl restart baylee-feedback");

    server.set("running", "0");
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    let play = server.root.join("web/play");
    ran.at(&format!(
        "sudo cp -R {} {}.new",
        staged.display(),
        play.display()
    ));
}

/// The timer never takes a server package's own release tag for a release.
#[test]
fn the_package_release_tag_is_never_a_release_to_stage() {
    let server = release_server(Server::bare(), TAG);
    let key = new_key();
    pin(&server, &[&key], 0o644);
    publish(&server, TAG, A, &key, Omit::Nothing);
    // `git ls-remote … v*` matches a tail after a `/`: both come back.
    server.set(
        "tags",
        &format!("{A}\trefs/tags/{TAG}\n{A}\trefs/tags/server/v9.9.9"),
    );
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(
        ran.said.contains("release v0.4.2-beta.o1 found"),
        "{}",
        ran.said
    );
    assert!(!ran.said.contains("v9.9.9"), "{}", ran.said);
    // Alone it is still none: nothing is found, fetched or built.
    let server = release_server(Server::bare(), TAG);
    server.set("tags", &format!("{A}\trefs/tags/server/v9.9.9"));
    let ran = server.run(&["watch"]);
    assert!(ran.ok, "{}", ran.said);
    assert!(
        !ran.said.contains("found") && !downloaded(&ran) && !built(&ran),
        "{}",
        ran.said
    );
}
