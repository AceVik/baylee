//! The jobs that run a program of ours beside a key or a token that writes
//! (`docs/releasing.md` §"Signing"). Such a job compiles nothing: another
//! job builds the program and hands it on as an artifact, and names its
//! SHA-256 as an output, which the running job checks before the step that
//! reads the key. And what is shipped or signs is built without a cache. What
//! a job takes, an earlier job has uploaded under that name.
//!
//! Each rule is tried on the workflows as they are and on ones it was taken
//! out of, which must fail.

use std::path::Path;

/// One program, from the job that builds it to the job that runs it.
struct Handed {
    workflow: &'static str,
    builder: &'static str,
    built: &'static str,
    runner: &'static str,
    path: &'static str,
    /// What the running job must not read before the check.
    key: &'static str,
}

const HANDED: [Handed; 5] = [
    Handed {
        workflow: "release.yml",
        builder: "signer",
        built: "target/tools/baylee-update-sign",
        runner: "sign",
        path: "signer/baylee-update-sign",
        key: "secrets.BAYLEE_UPDATE_SIGNING_KEY",
    },
    Handed {
        workflow: "release.yml",
        builder: "server-signer",
        built: "target/tools/baylee-server-package",
        runner: "server-sign",
        path: "signer/baylee-server-package",
        key: "secrets.BAYLEE_SERVER_SIGNING_KEY",
    },
    Handed {
        workflow: "android.yml",
        builder: "package",
        built: "target/debug/baylee-update-sign",
        runner: "sign",
        path: "signer/baylee-update-sign",
        key: "secrets.BAYLEE_UPDATE_SIGNING_KEY",
    },
    Handed {
        workflow: "media.yml",
        builder: "build",
        built: "target/tools/media-publish",
        runner: "sign",
        path: "tools/media-publish",
        key: "secrets.BAYLEE_MEDIA_SIGNING_KEY",
    },
    Handed {
        workflow: "ci.yml",
        builder: "release-tools",
        built: "target/tools/baylee-tools",
        runner: "client-profile",
        path: "$RUNNER_TEMP/tools/baylee-tools",
        key: "github.token",
    },
];

/// Jobs whose programs are shipped or sign something, or that sign: no cache
/// in any of them. The desktop packages have a rule of their own below.
const NO_CACHE: [(&str, &[&str]); 4] = [
    ("release.yml", &[]),
    ("android.yml", &[]),
    ("media.yml", &[]),
    (
        "ci.yml",
        &[
            "release-tools",
            "client-profile",
            "pgo",
            "server-build",
            "server-package",
        ],
    ),
];

/// The condition of every cache step of the desktop packages: neither a
/// release (`release`) nor a dry run, which signs too (`version`).
const UNSIGNED: &str = "&& !inputs.release && inputs.version == ''";

fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut found: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "yml"))
        .map(|path| {
            (
                path.file_name().unwrap().to_str().unwrap().to_owned(),
                without_comments(&std::fs::read_to_string(&path).unwrap()),
            )
        })
        .collect();
    found.sort();
    assert!(found.len() > 5, "the workflows are where they were");
    found
}

fn workflow(name: &str) -> String {
    workflows()
        .into_iter()
        .find_map(|(found, text)| (found == name).then_some(text))
        .unwrap_or_else(|| panic!("no workflow {name}"))
}

fn without_comments(text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .fold(String::new(), |text, line| text + line + "\n")
}

/// Every job with its name and its text.
fn jobs(workflow: &str) -> Vec<(&str, String)> {
    let (_, jobs) = workflow.split_once("\njobs:\n").expect("jobs");
    let mut found: Vec<(&str, String)> = Vec::new();
    for line in jobs.lines() {
        match line.strip_prefix("  ").and_then(|l| l.strip_suffix(':')) {
            Some(name) if !name.starts_with(' ') => found.push((name, String::new())),
            _ => {
                let (_, text) = found.last_mut().expect("a job before its lines");
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    found
}

fn job(workflow: &str, name: &str) -> String {
    jobs(workflow)
        .into_iter()
        .find_map(|(found, text)| (found == name).then_some(text))
        .unwrap_or_else(|| panic!("no job {name}"))
}

/// What a job says before its steps, and its steps.
fn parts(job: &str) -> (&str, Vec<&str>) {
    let (head, steps) = job.split_once("    steps:\n").expect("steps");
    let steps = steps.strip_prefix("      - ").expect("a first step");
    (head, steps.split("\n      - ").collect())
}

fn need(holds: bool, what: &str) -> Result<(), String> {
    holds.then_some(()).ok_or_else(|| what.to_owned())
}

/// The hash the building job takes of the program.
fn hash_line(handed: &Handed) -> String {
    format!(
        "run: sha256sum {} | sed 's/ .*//; s/^/sha256=/' >> \"$GITHUB_OUTPUT\"",
        handed.built
    )
}

/// The three lines that stop the running job unless the program is the one
/// that was hashed, and make it a program only then.
fn check_lines(handed: &Handed) -> [String; 3] {
    [
        "[[ $SHA256 =~ ^[0-9a-f]{64}$ ]] || { echo \"::error::the job that built it named no SHA-256\"; exit 1; }".into(),
        format!("echo \"$SHA256  {}\" | sha256sum --check --strict", handed.path),
        format!("chmod +x \"{}\"", handed.path),
    ]
}

/// Whether the program is held from the job that builds it to the step that
/// runs it beside the key.
fn held(workflow: &str, handed: &Handed) -> Result<(), String> {
    let builder = job(workflow, handed.builder);
    let (head, steps) = parts(&builder);
    need(
        head.contains("    outputs:\n")
            && head.contains("      sha256: ${{ steps.hash.outputs.sha256 }}\n"),
        "the building job names no hash",
    )?;
    let at = |needle: &str| steps.iter().position(|step| step.contains(needle));
    let hashed = at(&hash_line(handed)).ok_or("the building job takes no hash")?;
    need(
        steps[hashed].contains("id: hash\n") && steps[hashed].contains("shell: bash\n"),
        "the step of the hash has another name or shell",
    )?;
    let uploaded = steps
        .iter()
        .position(|step| {
            step.contains("actions/upload-artifact@")
                && step.contains(&format!("path: {}\n", handed.built))
        })
        .ok_or("the program is not handed on")?;
    need(hashed + 1 == uploaded, "something stands before the upload")?;

    let runner = job(workflow, handed.runner);
    let (head, steps) = parts(&runner);
    need(
        head.lines().any(|line| {
            line.trim().strip_prefix("needs: ").is_some_and(|needs| {
                needs
                    .trim_matches(['[', ']'])
                    .split(", ")
                    .any(|need| need == handed.builder)
            })
        }),
        "the running job does not name the building one",
    )?;
    need(!head.contains(handed.key), "every step can read the key")?;
    let keyed = steps
        .iter()
        .position(|step| step.contains(handed.key))
        .ok_or("no step reads the key")?;
    let program = handed.path.rsplit('/').next().unwrap();
    need(
        steps[keyed].contains(&format!("{} ", handed.path))
            || steps[keyed].contains(&format!("\"{}\" ", handed.path)),
        "the step with the key runs another program",
    )?;
    need(keyed > 0, "nothing stands before the key")?;
    let check = steps[keyed - 1];
    need(
        check.contains("shell: bash\n")
            && check.contains(&format!(
                "SHA256: ${{{{ needs.{}.outputs.sha256 }}}}\n",
                handed.builder
            )),
        "the step before the key does not know the hash",
    )?;
    let mut rest = check;
    for line in check_lines(handed) {
        let (_, after) = rest
            .split_once(&format!("{line}\n"))
            .or_else(|| rest.strip_suffix(&line).map(|before| (before, "")))
            .ok_or("the step before the key checks no hash")?;
        rest = after;
    }
    need(
        steps[..keyed - 1]
            .iter()
            .all(|step| !step.contains(program) && !step.contains("chmod")),
        "the program is touched before the check",
    )?;
    for (name, job) in [(handed.builder, &builder), (handed.runner, &runner)] {
        need(!caches(job), &format!("{name} restores a cache"))?;
    }
    need(
        !builder.contains("secrets.")
            && !builder.contains("environment:")
            && !builder.contains(": write"),
        "the building job holds a secret or a token that writes",
    )
}

/// Whether a job restores anything an earlier run left. `setup-node` does so
/// by itself once a `package.json` names its package manager.
fn caches(job: &str) -> bool {
    job.contains("rust-cache@")
        || job.contains("actions/cache")
        || job.contains("actions/scryfall-cache")
        || job.contains("\n          cache: ")
        || job.matches("actions/setup-node@").count()
            != job.matches("package-manager-cache: false\n").count()
}

#[test]
fn every_program_beside_a_key_is_the_one_its_job_built() {
    for handed in &HANDED {
        if let Err(what) = held(&workflow(handed.workflow), handed) {
            panic!("{}, {}: {what}", handed.workflow, handed.runner);
        }
    }
}

/// Each line the rule stands on, taken out of its job or changed, is missed.
#[test]
fn a_check_that_is_taken_out_is_missed() {
    let changed = |handed: &Handed, name: &str, from: &str, to: &str| {
        let whole = workflow(handed.workflow);
        let before = job(&whole, name);
        assert!(before.contains(from), "{name} has {from:?}: {before}");
        let after = before.replacen(from, to, 1);
        let broken = whole.replacen(&before, &after, 1);
        assert_ne!(whole, broken);
        assert!(
            held(&broken, handed).is_err(),
            "{}, {name}: {from:?} is gone and nobody saw it",
            handed.workflow
        );
    };
    for handed in &HANDED {
        let line = |line: &str| format!("          {line}\n");
        let (builder, runner) = (handed.builder, handed.runner);
        let output = "      sha256: ${{ steps.hash.outputs.sha256 }}\n";
        changed(handed, builder, output, "");
        changed(handed, builder, &hash_line(handed), "run: true");
        changed(handed, builder, "id: hash\n", "id: other\n");
        for check in check_lines(handed) {
            changed(handed, runner, &line(&check), "");
        }
        let known = format!("${{{{ needs.{builder}.outputs.sha256 }}}}");
        changed(handed, runner, &known, "${{ vars.SHA256 }}");
        // Checked, and fetched once more behind the check.
        let whole = job(&workflow(handed.workflow), runner);
        let (_, steps) = parts(&whole);
        let keyed = steps
            .iter()
            .find(|step| step.contains(handed.key))
            .unwrap()
            .to_owned();
        let again = format!("uses: actions/download-artifact@x\n      - {keyed}");
        changed(handed, runner, keyed, &again);
        // The key in reach of the steps before the check.
        let early = format!(
            "    env:\n      KEY: ${{{{ {} }}}}\n    steps:\n",
            handed.key
        );
        changed(handed, runner, "    steps:\n", &early);
        let cache = "    steps:\n      - uses: Swatinem/rust-cache@x\n";
        changed(handed, builder, "    steps:\n", cache);
    }
}

/// An artifact arrives without its executable mark, so a job that runs one
/// sets it. Each such job with a secret, an environment or a token that
/// writes is one of [`HANDED`].
#[test]
fn no_other_job_runs_a_handed_program_beside_a_secret() {
    let mut found = Vec::new();
    for (name, text) in workflows() {
        for (job, text) in jobs(&text) {
            let secret = text.contains("secrets.")
                || text.contains("    environment:")
                || text.contains(": write\n");
            if secret && text.contains("actions/download-artifact@") && text.contains("chmod") {
                found.push((name.clone(), job.to_owned()));
            }
        }
    }
    let mut known: Vec<_> = HANDED
        .iter()
        .map(|handed| (handed.workflow.to_owned(), handed.runner.to_owned()))
        .collect();
    known.sort();
    found.sort();
    assert_eq!(found, known);
}

#[test]
fn what_is_shipped_or_signs_is_built_without_a_cache() {
    for (name, only) in NO_CACHE {
        let text = workflow(name);
        let mut seen = 0;
        for (job, text) in jobs(&text) {
            if only.is_empty() || only.contains(&job) {
                seen += 1;
                assert!(!caches(&text), "{name}, {job} restores a cache: {text}");
            }
        }
        assert!(seen >= only.len().max(1), "{name} lost one of {only:?}");
    }
    assert!(cached_packages(&workflow("client-packages.yml")).is_ok());
}

/// The desktop packages restore main's cache only where nothing is signed:
/// the steps are written once and the ten jobs share them.
fn cached_packages(workflow: &str) -> Result<(), String> {
    let steps: Vec<&str> = workflow.split("\n      - ").collect();
    let cached: Vec<_> = steps.iter().filter(|step| caches(step)).collect();
    need(cached.len() == 2, "there are other caches than the two")?;
    for step in cached {
        let condition = step.lines().next().unwrap();
        need(
            condition.starts_with("if: ")
                && condition.ends_with(UNSIGNED)
                && !condition.contains("||"),
            condition,
        )?;
    }
    Ok(())
}

#[test]
fn a_cache_for_what_is_signed_is_seen() {
    let packages = workflow("client-packages.yml");
    for gone in ["&& !inputs.release ", "&& inputs.version == ''"] {
        for (at, _) in packages.match_indices(gone) {
            let mut broken = packages.clone();
            broken.replace_range(at..at + gone.len(), "");
            assert!(cached_packages(&broken).is_err(), "{gone} at {at}");
        }
        assert_eq!(packages.matches(gone).count(), 2, "{gone}");
    }
    // What a release and a dry run pass, so that the condition means them.
    let release = job(&workflow("release.yml"), "build");
    assert!(
        release.contains("      version: ${{ needs.version.outputs.version }}\n")
            && release.contains("      release: ${{ github.ref_type == 'tag' }}\n"),
        "{release}"
    );
    assert!(
        job(&workflow("ci.yml"), "packages")
            .contains("      release: ${{ needs.changes.outputs.release == 'true' }}\n")
    );
}

/// The signer of the client's archives gets the version and the commit they
/// have to be of, and refuses all others (`baylee-update-sign`).
#[test]
fn the_archives_are_signed_for_one_version_and_commit() {
    let release = job(&workflow("release.yml"), "sign");
    assert!(
        release.contains("          VERSION: ${{ needs.version.outputs.version }}\n")
            && release.contains(
                "run: signer/baylee-update-sign release out --version \"$VERSION\" --commit \"$GITHUB_SHA\"\n"
            ),
        "{release}"
    );
    let android = job(&workflow("android.yml"), "sign");
    assert!(
        android.contains(
            "run: signer/baylee-update-sign release out --version \"${GITHUB_REF_NAME#v}\" --commit \"$GITHUB_SHA\"\n"
        ),
        "{android}"
    );
}

/// What one step hands on or takes: the artifact's name or pattern, an
/// expression in it (`${{ matrix.target }}`) written `any`, and whether it
/// comes from another run.
struct Artifact {
    name: String,
    elsewhere: bool,
}

fn artifacts(job: &str, action: &str) -> Vec<Artifact> {
    job.split("\n      - ")
        .filter(|step| step.contains(action))
        .map(|step| {
            let name = step
                .lines()
                .find_map(|line| {
                    // The step's own name stands less deep than `with`'s.
                    let field = line.strip_prefix("          ")?;
                    field
                        .strip_prefix("pattern: ")
                        .or_else(|| field.strip_prefix("name: "))
                })
                .unwrap_or_else(|| panic!("which artifact: {step}"));
            let mut plain = String::new();
            let mut rest = name;
            while let Some((before, after)) = rest.split_once("${{") {
                plain += before;
                plain += "any";
                rest = after.split_once("}}").expect("an expression ends").1;
            }
            Artifact {
                name: plain + rest,
                elsewhere: step.contains("\n          run-id: "),
            }
        })
        .collect()
}

fn takes(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((before, after)) => name
            .strip_prefix(before)
            .is_some_and(|rest| rest.ends_with(after)),
    }
}

/// The jobs `name` waits for, directly or through another.
fn waits_for(workflow: &str, name: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open = vec![name.to_owned()];
    while let Some(next) = open.pop() {
        let text = job(workflow, &next);
        let needs = text
            .lines()
            .find_map(|line| line.strip_prefix("    needs: "))
            .unwrap_or_default();
        for need in needs.trim_matches(['[', ']']).split(", ") {
            if !need.is_empty() && !found.iter().any(|known| known == need) {
                found.push(need.to_owned());
                open.push(need.to_owned());
            }
        }
    }
    found
}

/// Every artifact of a run with the job that uploads it. A called workflow's
/// belong to the job that calls it.
fn uploads(workflow: &str, packages: &str) -> Vec<(String, String)> {
    let own = |text: &str| artifacts(text, "actions/upload-artifact@");
    jobs(workflow)
        .into_iter()
        .flat_map(|(name, text)| {
            let mut here = own(&text);
            if text.contains("uses: ./.github/workflows/client-packages.yml") {
                here.extend(jobs(packages).iter().flat_map(|(_, text)| own(text)));
            }
            here.into_iter()
                .map(move |artifact| (name.to_owned(), artifact.name))
        })
        .collect()
}

/// Holds each download of `workflow` to an upload: one of the version
/// commit's run (`ci`) where it names another run, else of jobs it waits
/// for. A pattern takes whatever the run has by then, so it may match nothing
/// of a job that is not waited for.
fn handed_over(workflow: &str, packages: &str, ci: &[(String, String)]) -> Result<usize, String> {
    let there = uploads(workflow, packages);
    let mut seen = 0;
    for (name, text) in jobs(workflow) {
        let before = waits_for(workflow, name);
        for wanted in artifacts(&text, "actions/download-artifact@") {
            let from = if wanted.elsewhere { ci } else { &there };
            let matching: Vec<_> = from
                .iter()
                .filter(|(_, upload)| takes(&wanted.name, upload))
                .collect();
            need(
                !matching.is_empty(),
                &format!("{name} takes {}, which nobody uploads", wanted.name),
            )?;
            for (uploader, upload) in matching {
                need(
                    wanted.elsewhere || before.contains(uploader),
                    &format!("{name} takes {upload} and does not wait for {uploader}"),
                )?;
            }
            seen += 1;
        }
    }
    Ok(seen)
}

#[test]
fn every_artifact_a_job_takes_is_one_it_waits_for() {
    let packages = workflow("client-packages.yml");
    let ci = uploads(&workflow("ci.yml"), &packages);
    for (name, least) in [
        ("release.yml", 17),
        ("android.yml", 7),
        ("media.yml", 3),
        ("ci.yml", 4),
    ] {
        match handed_over(&workflow(name), &packages, &ci) {
            Ok(seen) => assert!(seen >= least, "{name}: only {seen} downloads seen"),
            Err(what) => panic!("{name}: {what}"),
        }
    }
    // The packages are built in a run of `ci.yml`, whose profiles they take.
    let mut whole = packages.clone();
    whole += "  client-profile:\n    steps:\n      - uses: actions/upload-artifact@x\n        with:\n          name: client-profile\n";
    let whole = whole.replacen(
        "  build-linux-x64:\n",
        "  build-linux-x64:\n    needs: client-profile\n",
        1,
    );
    assert_eq!(handed_over(&whole, "\njobs:\n", &ci), Ok(4));

    let release = workflow("release.yml");
    for (from, to) in [
        (
            "needs: [version, build, client-profile, signer]",
            "needs: [version, client-profile, signer]",
        ),
        (
            "needs: [version, server-package, server-signer]",
            "needs: [version, server-signer]",
        ),
        (
            "          pattern: client-*\n",
            "          pattern: clients-*\n",
        ),
        (
            "          name: server-packer\n",
            "          name: packer\n",
        ),
        (
            "          name: signatures\n          overwrite",
            "          name: sigs\n          overwrite",
        ),
    ] {
        assert!(release.contains(from), "{from:?}");
        let broken = release.replacen(from, to, 1);
        assert!(
            handed_over(&broken, &packages, &ci).is_err(),
            "{to:?} was not seen"
        );
    }
}
