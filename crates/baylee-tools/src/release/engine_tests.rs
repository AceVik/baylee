use super::*;

#[test]
fn release_engine_inputs_read_the_workspace_manifests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    workspace_inputs(&root, &mut Sha256::new()).unwrap();
}

#[test]
fn a_signed_worker_can_be_reused_only_for_its_recorded_inputs() {
    use baylee_update::sign::{SigningKey, sign};
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("worker.zip");
    let sig = temp.path().join("worker.sig");
    let bin = temp.path().join(PACKAGE);
    let key = SigningKey::from_bytes(&[7; 32]);
    let keys = [key.verifying_key()];
    let component = Component {
        target: "x86_64-unknown-linux-gnu",
        inputs: "original",
    };
    pack(
        &component,
        fs::File::create(&file).unwrap(),
        &mut b"the original worker".as_slice(),
    )
    .unwrap();
    fs::write(&sig, sign(&key, &fs::read(&file).unwrap())).unwrap();
    let changed = Component {
        inputs: "changed engine",
        ..component
    };
    assert!(extract(&changed, &file, &sig, &bin, &keys).is_err());
    assert!(!bin.exists());
    extract(&component, &file, &sig, &bin, &keys).unwrap();
    assert_eq!(fs::read(&bin).unwrap(), b"the original worker");
    fs::write(&file, b"changed bytes").unwrap();
    assert!(extract(&component, &file, &sig, &bin, &keys).is_err());
    assert_eq!(fs::read(&bin).unwrap(), b"the original worker");
}

/// A renderer crate's sources stay out of the engine's key only because no
/// engine links it: walk `baylee-engine-local`'s workspace dependencies (every
/// normal table, target-specific ones included) and find none of them.
#[test]
fn renderer_crates_are_outside_the_engine() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut seen = std::collections::BTreeSet::new();
    let mut queue = vec!["baylee-engine-local".to_owned()];
    while let Some(name) = queue.pop() {
        if !seen.insert(name.clone()) {
            continue;
        }
        let manifest = fs::read_to_string(root.join("crates").join(&name).join("Cargo.toml"))
            .unwrap_or_default();
        let mut normal = false;
        for line in manifest.lines() {
            if line.starts_with('[') {
                normal = line.ends_with("dependencies]")
                    && !line.contains("dev-dependencies")
                    && !line.contains("build-dependencies");
            } else if normal {
                let key = line.split(['.', ' ', '=']).next().unwrap_or_default();
                if key.starts_with("baylee-") {
                    queue.push(key.to_owned());
                }
            }
        }
    }
    assert!(seen.contains("baylee-engine"), "the walk found {seen:?}");
    for name in RENDERER_CRATES {
        assert!(!seen.contains(name), "the engine links {name}");
        assert!(!engine_input(
            format!("crates/{name}/src/lib.rs").as_bytes()
        ));
        assert!(engine_input(format!("crates/{name}/Cargo.toml").as_bytes()));
    }
    assert!(engine_input(b"crates/baylee-engine/src/lib.rs"));
}

/// What `engine-key --await` reads back from the artifact the engine half
/// uploads: the one line `engine-key` printed, nothing else.
#[test]
fn an_engine_key_artifact_holds_exactly_one_key() {
    fn zipped(files: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        for (name, text) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }
    let key = "0123456789abcdef".repeat(4);
    assert_eq!(
        key_in(&zipped(&[("key", &format!("{KEY}={key}\n"))])).unwrap(),
        key
    );
    for bad in [
        zipped(&[("key", &format!("OTHER={key}\n"))]),
        zipped(&[("key", &format!("{KEY}={}\n", key.to_uppercase()))]),
        zipped(&[("key", &format!("{KEY}={key}0\n"))]),
        zipped(&[("key", &format!("{KEY}={key}\nX=1\n"))]),
        zipped(&[("other", &format!("{KEY}={key}\n"))]),
        zipped(&[("key", &format!("{KEY}={key}\n")), ("more", "")]),
        b"not a zip".to_vec(),
    ] {
        assert!(key_in(&bad).is_err());
    }
}

/// Which artifact a waiting half takes: the one its engine half uploaded in
/// the attempt the run's jobs show, never an earlier attempt's, still listed
/// beside it.
#[test]
fn a_half_takes_its_engine_halfs_artifact_of_this_attempt_only() {
    use serde_json::json;
    let half = "build (x86_64-unknown-linux-gnu, engine)";
    let name = "handoff-engine-x86_64-unknown-linux-gnu";
    let job = |status: &str, started: &str| {
        json!([{
            "name": format!("packages / {half}"),
            "status": status,
            "conclusion": if status == "completed" { "failure" } else { "" },
            "started_at": started,
        }])
    };
    let artifact = |id: u64, created: &str| json!({"name": name, "id": id, "expired": false, "created_at": created});
    let stale = json!({"artifacts": [artifact(1, "2026-12-16T09:30:00Z")]});
    let both = json!({"artifacts": [artifact(1, "2026-12-16T09:30:00Z"), artifact(2, "2026-12-16T10:20:00Z")]});
    let running = job("in_progress", "2026-12-16T10:00:00Z");
    let look = |jobs: &serde_json::Value, artifacts| {
        look_at(jobs.as_array().unwrap(), artifacts, half, name).unwrap()
    };
    // "Re-run all jobs": attempt 1's artifact is older than the half.
    assert_eq!(look(&running, &stale), Look::Waiting);
    assert_eq!(look(&running, &both), Look::Found(2));
    // "Re-run failed jobs" kept a half that succeeded in attempt 1.
    let kept = job("in_progress", "2026-12-16T09:00:00Z");
    assert_eq!(look(&kept, &stale), Look::Found(1));
    // A half that ended without this attempt's artifact ends the wait.
    let Look::Ended(why) = look(&job("completed", "2026-12-16T10:00:00Z"), &stale) else {
        panic!("a finished half without its artifact is no reason to wait");
    };
    assert!(why.contains("failure") && why.contains(name), "{why}");
    // A run without the half is an error, not a wait.
    assert!(look_at(&[], &stale, half, name).is_err());
}

/// GitHub failing to answer a look is tried again; only twenty failures in
/// a row end the wait, and an answer starts the count anew.
#[test]
fn a_look_github_did_not_answer_is_tried_again() {
    let scripted = |script: Vec<Result<Look<u8>>>| {
        let mut script = script.into_iter();
        wait(move || script.next().unwrap(), || {})
    };
    let failures = |n| {
        (0..n)
            .map(|_| Err(anyhow::anyhow!("HTTP 502")))
            .collect::<Vec<_>>()
    };
    let mut recovers = failures(UNANSWERED_POLLS - 1);
    recovers.push(Ok(Look::Found(7)));
    assert_eq!(scripted(recovers).unwrap(), 7);
    assert!(scripted(failures(UNANSWERED_POLLS)).is_err());
    let mut reset = failures(UNANSWERED_POLLS - 1);
    reset.push(Ok(Look::Waiting));
    reset.extend(failures(UNANSWERED_POLLS - 1));
    reset.push(Ok(Look::Found(8)));
    assert_eq!(scripted(reset).unwrap(), 8);
    let ended = scripted(vec![Ok(Look::Ended("the half failed".into()))]).unwrap_err();
    assert!(ended.to_string().contains("the half failed"));
}

/// A package archive of `target` at `version` in `dir` holding `engine` as
/// its local engine (zip, or tar.gz for Linux), beside another program.
fn package_with(dir: &Path, target: &str, version: &str, engine: &[u8]) {
    use std::io::Write as _;
    let names = super::super::artifacts::names(version, target).unwrap();
    let root = format!("baylee-client-{version}-{target}");
    let exe = if target.contains("-windows-") {
        ".exe"
    } else {
        ""
    };
    let inside = if target.ends_with("-apple-darwin") {
        format!("{root}/Baylee.app/Contents/MacOS")
    } else {
        root
    };
    let file = fs::File::create(dir.join(&names.archive)).unwrap();
    let entries = [
        (format!("{inside}/{PACKAGE}{exe}"), engine.to_vec()),
        (
            format!("{inside}/baylee-runtime{exe}"),
            b"renderer".to_vec(),
        ),
    ];
    if Path::new(&names.archive)
        .extension()
        .is_some_and(|e| e == "zip")
    {
        let mut zip = zip::ZipWriter::new(file);
        for (name, bytes) in entries {
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(&bytes).unwrap();
        }
        zip.finish().unwrap();
    } else {
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            file,
            flate2::Compression::fast(),
        ));
        for (name, bytes) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(0o755);
            tar.append_data(&mut header, name, bytes.as_slice())
                .unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
    }
}

/// What a tag promotes from the version commit's run is one component of its
/// row, named by the key inside it, and its engine is the one the row's
/// package ships: the same bytes, or on macOS, where packing re-signs the
/// engine, both carrying the key.
#[test]
fn a_promoted_component_is_the_engine_its_row_ships() {
    let version = "0.4.2-beta.o1";
    let key = "a".repeat(64);
    let engine = [b"engine ".as_slice(), key.as_bytes(), b" end"].concat();
    let made = |target: &str, inputs: &str, name: &str, engine: &[u8]| {
        let dir = tempfile::tempdir().unwrap();
        let component = Component { target, inputs };
        pack(
            &component,
            fs::File::create(dir.path().join(name)).unwrap(),
            &mut &engine[..],
        )
        .unwrap();
        dir
    };
    for target in [
        "x86_64-pc-windows-msvc",
        "x86_64-unknown-linux-gnu",
        "aarch64-apple-darwin",
    ] {
        let component = Component {
            target,
            inputs: &key,
        };
        let good = made(target, &key, &component.name(), &engine);
        let packages = tempfile::tempdir().unwrap();
        package_with(packages.path(), target, version, &engine);
        verify_component(good.path(), target, packages.path(), version).unwrap();

        // Another row's, a name that is not its key, or a second file.
        assert!(
            verify_component(
                good.path(),
                "aarch64-pc-windows-msvc",
                packages.path(),
                version
            )
            .is_err()
        );
        let other = "b".repeat(64);
        let renamed = made(
            target,
            &key,
            &Component {
                target,
                inputs: &other,
            }
            .name(),
            &engine,
        );
        assert!(verify_component(renamed.path(), target, packages.path(), version).is_err());
        let short = made(
            target,
            "short",
            &format!("{PACKAGE}-{target}-short.zip"),
            &engine,
        );
        assert!(verify_component(short.path(), target, packages.path(), version).is_err());

        // A package whose engine is another build: other bytes, no key.
        let elsewhere = tempfile::tempdir().unwrap();
        package_with(elsewhere.path(), target, version, b"another engine");
        assert!(
            verify_component(good.path(), target, elsewhere.path(), version).is_err(),
            "{target}"
        );
        fs::write(good.path().join("extra.zip"), b"x").unwrap();
        assert!(verify_component(good.path(), target, packages.path(), version).is_err());
    }
    // Re-signed on macOS: other bytes, the same key, is the same engine; on
    // Windows other bytes are another engine.
    let resigned = [engine.as_slice(), b" signature"].concat();
    for (target, ok) in [
        ("aarch64-apple-darwin", true),
        ("x86_64-pc-windows-msvc", false),
    ] {
        let component = Component {
            target,
            inputs: &key,
        };
        let dir = made(target, &key, &component.name(), &engine);
        let packages = tempfile::tempdir().unwrap();
        package_with(packages.path(), target, version, &resigned);
        assert_eq!(
            verify_component(dir.path(), target, packages.path(), version).is_ok(),
            ok,
            "{target}"
        );
    }
}
