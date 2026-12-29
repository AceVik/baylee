//! How the release pipeline builds, signs and publishes the server package
//! (`docs/releasing.md` §"The server package"), held to what the deploy
//! relies on: built at the version commit (`.github/workflows/ci.yml`) on
//! the glibc floor the manifest promises, taken by the tag
//! (`.github/workflows/release.yml`) only from that run and checked against
//! the tag, the server's own key only in a job that compiles nothing and
//! only a tag may run, the manifest uploaded last, and a switch quoted so
//! YAML cannot read it as a boolean.

use baylee_ops::package;
use std::path::Path;

fn workflow() -> String {
    read(".github/workflows/release.yml")
}

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(path)).unwrap()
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
    // At the version commit: a tag builds none of it.
    let workflow = read(".github/workflows/ci.yml");
    assert!(
        !self::workflow().contains("\n  server-build:\n"),
        "the tag builds no part"
    );
    let build = job(&workflow, "server-build");
    assert!(
        build.contains("if: needs.changes.outputs.server-package == 'on'"),
        "{build}"
    );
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
    assert!(pack.contains("needs: [changes, server-build]"), "{pack}");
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
    // The browser client runs in a browser before it is packed.
    let smoke = at("cargo tools web smoke parts/server-part-trees/trees/play --software");
    assert!(smoke < at("\"$packer\" pack parts server/package"));
    assert!(at("\"$packer\" pack parts") < at("\"$packer\" selftest server/package"));
    assert!(at("selftest") < at("name: server-package"));
    // The manifest names the version the tag must, and the commit.
    assert!(pack.contains(
        "\"$packer\" pack parts server/package --version \"$version\" --commit \"$GITHUB_SHA\""
    ));
}

/// The tag takes the package only from its version commit's run, proven
/// first (`release verify-run --server`: a main push at this commit, every
/// release job green, the parts built on GitHub's `ubuntu-22.04` or the laptop's
/// 22.04 container), and checks it against the tag before `server-sign`
/// sees it: the manifest must name this tag, version and commit.
#[test]
fn the_tag_takes_the_package_from_its_version_commits_run_and_checks_it_against_the_tag() {
    let workflow = workflow();
    let take = job(&workflow, "server-package");
    assert!(take.contains("needs: version"), "{take}");
    assert!(
        take.contains(
            "if: github.ref_type == 'tag' && needs.version.outputs.server-package == 'on'"
        ),
        "{take}"
    );
    assert!(!take.contains("secrets.") && !take.contains("contents: write"));
    let at = |needle: &str| {
        take.find(needle)
            .unwrap_or_else(|| panic!("no {needle} in {take}"))
    };
    let proven = at("cargo tools release verify-run --server \"$SOURCE_RUN\"");
    assert_eq!(
        take.matches("run-id: ${{ needs.version.outputs.ci-run }}")
            .count(),
        2,
        "the packer and the package come from the proven run: {take}"
    );
    assert!(proven < at("name: server-packer") && proven < at("path: server/package"));
    let checked = at(
        "\"$packer\" selftest server/package --tag \"$GITHUB_REF_NAME\" --commit \"$GITHUB_SHA\"",
    );
    assert!(checked < take.rfind("name: server-package").unwrap());
    // What it hands on is what `server-sign` and `publish-server` take.
    assert!(job(&workflow, "server-sign").contains("name: server-package"));
    assert!(job(&workflow, "publish-server").contains("name: server-package"));
}

#[test]
fn the_package_is_published_under_its_own_release_without_waiting_for_the_clients() {
    let workflow = workflow();
    let publish = job(&workflow, "publish-server");
    // Signed, and Central has what it links: no client row, no `publish`.
    assert!(
        publish.contains("needs: [version, server-package, server-sign, central]"),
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

/// Central installs its own releases: neither the server package nor the
/// client goes out before the live one has the revision this release links.
#[test]
fn nothing_is_published_before_central_has_what_it_links() {
    let workflow = workflow();
    let central = job(&workflow, "central");
    assert!(
        central.contains("run: cargo tools release central-await 300"),
        "{central}"
    );
    assert!(
        central.contains("if: github.ref_type == 'tag'"),
        "{central}"
    );
    // It compiles, so it may write nothing and holds no secret.
    assert!(!central.contains("secrets.") && !central.contains("write"));
    for publishes in ["publish", "publish-server"] {
        let job = job(&workflow, publishes);
        let needs = job.lines().find(|line| line.contains("needs:")).unwrap();
        assert!(needs.contains("central]"), "{publishes}: {needs}");
        assert!(runs_after(&job, "success"), "{publishes}");
        for central in ["failure", "cancelled", "skipped"] {
            assert!(!runs_after(&job, central), "{publishes} after {central}");
        }
    }
}

/// Whether a job's `if:` lets it run on a tag when `central` ended like this and
/// everything else went well. It knows the terms these jobs use and no other.
fn runs_after(job: &str, central: &str) -> bool {
    let condition = job
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("if: "))
        .expect("a condition");
    let condition = condition
        .trim_start_matches("${{")
        .trim_end_matches("}}")
        .trim();
    // GitHub asks `success()` first unless the condition asks one of these.
    let asks = ["cancelled()", "failure()", "always()", "success()"];
    if !asks.iter().any(|ask| condition.contains(ask)) && central != "success" {
        return false;
    }
    condition.split("&&").all(|term| match term.trim() {
        // The run is not cancelled; a single job of it may be.
        "!cancelled()"
        | "github.ref_type == 'tag'"
        | "needs.version.outputs.server-package == 'on'" => true,
        "!failure()" => central != "failure",
        "needs.central.result == 'success'" => central == "success",
        other => panic!("{other:?} is not known here"),
    })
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

/// The gateway's image (`deploy/gateway/`): only a tag makes it, out of the
/// archive that was signed, with nothing compiled and no key in reach; and it
/// carries what a gateway brings along, no more.
#[test]
fn the_image_holds_the_signed_programs_and_only_a_tag_makes_it() {
    let image = job(&workflow(), "server-image");
    assert!(image.contains("if: github.ref_type == 'tag'"), "{image}");
    assert!(
        image.contains("needs: [version, server-package, server-sign, publish-server]"),
        "{image}"
    );
    assert!(image.contains("sha256sum --check --strict"), "{image}");
    assert!(
        image.contains("for program in baylee-gateway baylee-agent baylee-engine-server baylee-engine-standard-loops; do"),
        "{image}"
    );
    for not_here in ["cargo ", "rust-toolchain", "secrets.", "contents: write"] {
        assert!(!image.contains(not_here), "{not_here} in {image}");
    }
    // The token goes in by standard input, never as an argument.
    assert!(image.contains("--password-stdin"), "{image}");
    // Nothing else may push one.
    assert_eq!(workflow().matches("packages: write").count(), 1);

    let dockerfile = read("deploy/gateway/Dockerfile");
    assert!(dockerfile.contains("ARG BASE=debian:trixie-slim@sha256:"));
    assert!(dockerfile.contains("USER baylee"));
}

/// What an operator is told to start: the database is reached by nobody else,
/// the gateway from this machine alone, and stopping leaves time for the
/// games to be stored.
#[test]
fn the_compose_file_opens_no_more_than_the_gateway_on_loopback() {
    let compose: Vec<String> = read("deploy/gateway/compose.yaml")
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .map(str::to_owned)
        .collect();
    let text = compose.join("\n");
    assert!(text.starts_with("name: baylee-gateway"), "{text}");
    let ports: Vec<_> = compose
        .iter()
        .zip(&compose[1..])
        .filter(|(line, _)| line.trim() == "ports:")
        .map(|(_, port)| port.trim())
        .collect();
    assert_eq!(ports, ["- \"127.0.0.1:28766:28766\""]);
    assert!(text.contains("\"listen_addresses=\""), "{text}");
    assert_eq!(text.matches("stop_grace_period: 60s").count(), 2);
    assert!(text.contains("init: true") && text.contains("read_only: true"));
    assert!(text.contains("- state:/var/lib/baylee"), "{text}");
}
