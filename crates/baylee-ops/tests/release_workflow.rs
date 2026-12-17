//! How `.github/workflows/release.yml` builds, signs and publishes the
//! server package (`docs/releasing.md` §"The server package"), held to what
//! the deploy relies on: the server's own key only in a job that compiles
//! nothing and only a tag may run, the glibc floor the manifest promises,
//! the manifest uploaded last, and a switch quoted so YAML cannot read it as
//! a boolean.

use baylee_ops::package;
use std::path::Path;

fn workflow() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap()
}

/// A job: its `  name:` line and every line up to the next one indented
/// the same.
fn job(workflow: &str, name: &str) -> String {
    let lines: Vec<&str> = workflow.lines().collect();
    let head = format!("  {name}:");
    let start = lines
        .iter()
        .position(|l| *l == head)
        .unwrap_or_else(|| panic!("no job {name}"));
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.starts_with("  ") && !l.starts_with("   ") && !l.trim().is_empty())
        .map_or(lines.len(), |i| start + 1 + i);
    lines[start..end]
        .iter()
        .filter(|l| !l.trim_start().starts_with('#'))
        .copied()
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_server_key_is_read_only_where_a_tag_signs_and_nothing_compiles() {
    let workflow = workflow();
    let sign = job(&workflow, "server-sign");
    assert!(sign.contains("environment: server-release"), "{sign}");
    assert!(sign.contains("if: github.ref_type == 'tag'"), "{sign}");
    assert!(
        sign.contains("BAYLEE_SERVER_SIGNING_KEY: ${{ secrets.BAYLEE_SERVER_SIGNING_KEY }}"),
        "{sign}"
    );
    assert!(
        sign.contains("signer/baylee-server-package sign server --tag \"$GITHUB_REF_NAME\" --commit \"$GITHUB_SHA\""),
        "{sign}"
    );
    for compiles in ["cargo ", "rust-toolchain", "rust-cache", "actions/checkout"] {
        assert!(
            !sign.contains(compiles),
            "{compiles} in server-sign: {sign}"
        );
    }
    // The seed is named in that job alone, and the client's key not there.
    assert_eq!(
        workflow
            .matches("secrets.BAYLEE_SERVER_SIGNING_KEY")
            .count(),
        1,
        "the server key leaves server-sign"
    );
    assert!(!sign.contains("BAYLEE_UPDATE_SIGNING_KEY"));
    // Its signer is built where no secret is, in a job apart from the
    // client's signer, so a failure there never holds the client's `sign`.
    let signer = job(&workflow, "server-signer");
    assert!(
        signer.contains(
            "cargo build --locked -q -p baylee-ops --bin baylee-server-package --profile tools"
        ),
        "{signer}"
    );
    assert!(!signer.contains("secrets.") && !signer.contains("environment:"));
    assert!(
        sign.contains("needs: [version, server-package, server-signer]"),
        "{sign}"
    );
    let client_signer = job(&workflow, "signer");
    assert!(!client_signer.contains("server"), "{client_signer}");
}

#[test]
fn the_package_is_built_in_parts_on_the_glibc_floor_its_manifest_promises_and_self_tested() {
    let workflow = workflow();
    let build = job(&workflow, "server-build");
    assert!(!build.contains("secrets.") && !build.contains("contents: write"));
    assert!(build.contains("baylee-acenb-jammy") && build.contains("ubuntu-22.04"));
    assert!(
        build.contains(
            "part: [programs, engine-standard, engine-standard-loops, engine-tower, trees]"
        ),
        "{build}"
    );
    assert!(
        build.contains(
            "\"$RUNNER_TEMP/packer/baylee-server-package\" part \"$PART\" \"server-part-$PART\" --commit \"$GITHUB_SHA\""
        ),
        "{build}"
    );
    // No target CPU or other flags the server's own build would not have.
    assert!(!build.contains("RUSTFLAGS") && !build.contains("--target"));
    // The static trees are built there too, so the server builds nothing.
    assert!(build.contains("targets: wasm32-unknown-unknown") && build.contains("trunk 0.21.14"));
    assert!(build.contains("actions/setup-node@"));

    let pack = job(&workflow, "server-package");
    assert!(pack.contains("needs: [version, server-build]"), "{pack}");
    assert!(!pack.contains("secrets.") && !pack.contains("contents: write"));
    let at = |needle: &str| {
        pack.find(needle)
            .unwrap_or_else(|| panic!("no {needle} in {pack}"))
    };
    assert!(
        pack.contains(&format!(
            "cargo tools release glibc-floor {} \"${{programs[@]}}\"",
            package::GLIBC
        )),
        "{pack}"
    );
    assert!(at("glibc-floor") < at("\"$packer\" pack parts server/package"));
    assert!(at("\"$packer\" pack parts") < at("\"$packer\" selftest server/package"));
    assert!(at("selftest") < at("name: server-package"));
}

#[test]
fn the_package_is_published_under_its_own_release_without_waiting_for_the_clients() {
    let workflow = workflow();
    let publish = job(&workflow, "publish-server");
    // Signed is enough: no client row, no `publish`.
    assert!(
        publish.contains("needs: [version, server-package, server-sign]"),
        "{publish}"
    );
    assert!(
        publish.contains("release=\"server/$GITHUB_REF_NAME\""),
        "{publish}"
    );
    assert_eq!(
        package::release_tag("$GITHUB_REF_NAME"),
        "server/$GITHUB_REF_NAME",
        "the deploy downloads from the release this job makes"
    );
    assert!(
        publish.contains("--target \"$GITHUB_SHA\" --prerelease --latest=false"),
        "{publish}"
    );
    let archive = publish.find("$stem.tar.gz\"").unwrap();
    let signature = publish.find("$stem.manifest.json.sig\"").unwrap();
    let manifest = publish.find("$stem.manifest.json\")").unwrap();
    assert!(archive < signature && signature < manifest, "{publish}");
    // A re-run takes the manifest away before it replaces anything.
    let gone = publish
        .find("gh release delete-asset \"$release\" \"$stem.manifest.json\"")
        .unwrap();
    let replaced = publish
        .find("gh release upload \"$release\" \"$file\" --clobber")
        .unwrap();
    assert!(gone < replaced, "{publish}");
    // The client release neither waits for nor carries the server package.
    let client = job(&workflow, "publish");
    assert!(!client.contains("server"), "{client}");
    for compiles in ["cargo ", "rust-toolchain", "actions/checkout"] {
        assert!(!publish.contains(compiles), "{compiles} in publish-server");
    }
}

#[test]
fn the_switch_is_quoted() {
    let workflow = workflow();
    let line = workflow
        .lines()
        .find(|l| l.trim_start().starts_with("SERVER_PACKAGES:"))
        .expect("the switch");
    let value = line.split_once(':').unwrap().1.trim();
    assert!(value == "'on'" || value == "'off'", "{line}");
}
