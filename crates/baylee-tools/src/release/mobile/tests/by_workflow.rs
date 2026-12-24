//! A package `android.yml` signs: what it takes from the draft, how it holds
//! the key, and what of the result is believed.
use super::*;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const BUILT: [(&str, &str); 3] = [
    ("AndroidManifest.xml", "manifest"),
    ("assets/font", "font"),
    ("lib/arm64-v8a/libbaylee_client_android.so", "the client"),
];
const SIGNATURE: [(&str, &str); 3] = [
    ("META-INF/BAYLEE-R.SF", "signature"),
    ("META-INF/BAYLEE-R.RSA", "certificate"),
    ("META-INF/MANIFEST.MF", "digests"),
];

/// A step's script as the runner is given it: no line of any `run:` holds an
/// expression, which would write an input's text into the program.
#[cfg_attr(not(unix), expect(dead_code, reason = "the steps run in bash"))]
pub(super) fn script(step: &str) -> String {
    let workflow = workflow();
    let (_, rest) = workflow
        .split_once(&format!("- name: {step}\n"))
        .expect(step);
    let (_, body) = rest.split_once("        run: ").expect(step);
    let (first, body) = body.split_once('\n').unwrap();
    if first != "|" {
        return first.to_owned();
    }
    body.lines()
        .take_while(|line| line.is_empty() || line.starts_with("          "))
        .flat_map(|line| [line.strip_prefix("          ").unwrap_or(line), "\n"])
        .collect()
}

fn workflow() -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/android.yml");
    fs::read_to_string(file).unwrap()
}

#[test]
fn no_script_of_the_workflow_holds_an_expression() {
    let workflow = workflow();
    let mut runs = 0;
    for (at, _) in workflow.match_indices("run: ") {
        let start = workflow[..at].rfind('\n').unwrap() + 1;
        let deep = at - start;
        let mut lines = workflow[at..].lines();
        let mut held = lines.next().unwrap().to_owned();
        held.extend(
            lines
                .take_while(|l| l.is_empty() || l.len() - l.trim_start().len() > deep)
                .flat_map(|l| ["\n", l]),
        );
        assert!(!held.contains("${{"), "{held}");
        runs += 1;
    }
    assert!(runs >= 9, "{runs}");
}

fn pack(path: &Path, files: &[&[(&str, &str)]], method: CompressionMethod) {
    let mut zip = ZipWriter::new(fs::File::create(path).unwrap());
    let options = SimpleFileOptions::default().compression_method(method);
    for (name, content) in files.concat() {
        if let Some(directory) = name.strip_suffix('/') {
            zip.add_directory(directory, options).unwrap();
            continue;
        }
        zip.start_file(name, options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

/// The unsigned package with its record as `--send` left them, and what the
/// signing job made of it.
fn made(root: &Path) -> (PathBuf, PathBuf, [PathBuf; 3]) {
    let (input, out) = handoff(root).unwrap();
    let [signed, hand] = files(COMMIT).map(|name| input.join(name));
    let [unsigned, json] = unsigned_files(COMMIT).map(|name| input.join(name));
    // `jar` packs the library's directory too, and the signer leaves it out.
    let directory = [("lib/arm64-v8a/", "")];
    let built = [&BUILT[..2], &directory, &BUILT[2..]];
    pack(&unsigned, &built, CompressionMethod::Deflated);
    pack(&signed, &[&BUILT, &SIGNATURE], CompressionMethod::Deflated);
    let mut record: Value = serde_json::from_slice(&fs::read(&hand).unwrap()).unwrap();
    let fields = record.as_object_mut().unwrap();
    fields.remove("certificate_sha256");
    fields.insert("sha256".into(), digest(&unsigned).unwrap().into());
    fields.insert("bytes".into(), unsigned.metadata().unwrap().len().into());
    fs::write(&json, record.to_string()).unwrap();
    fs::remove_file(hand).unwrap();
    (input, out, [unsigned, signed, json])
}

#[test]
fn a_package_the_workflow_signed_is_published_as_what_was_built() {
    let dir = tempfile::tempdir().unwrap();
    let (input, out, [_, signed, _]) = made(dir.path());
    let notes = stage(&input, &out, COMMIT, VERSION).unwrap();
    let sha = digest(&signed).unwrap();
    assert_eq!(digest(&out.join(APK)).unwrap(), sha);
    assert!(
        notes.contains(&sha),
        "the published file's, not the built one's"
    );
    let receipt = fs::read_to_string(out.join(format!("{APK}.sha256"))).unwrap();
    assert_eq!(receipt, format!("{sha}  {APK}\n"));
}

#[test]
fn a_signed_package_that_is_not_the_built_one_is_refused() {
    let refused = |what: &str, change: &dyn Fn(&[PathBuf; 3])| {
        let dir = tempfile::tempdir().unwrap();
        let (input, out, files) = made(dir.path());
        change(&files);
        assert!(stage(&input, &out, COMMIT, VERSION).is_err(), "{what}");
        assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "{what}");
    };
    let packed = CompressionMethod::Deflated;
    let other = [BUILT[0], BUILT[1], (BUILT[2].0, "a client")];
    let more = [("lib/arm64-v8a/other.so", "more")];
    let cert = [("META-INF/OTHER.RSA", "certificate")];
    refused("another file", &signed(&[&other, &SIGNATURE], packed));
    refused(
        "one file more",
        &signed(&[&BUILT, &more, &SIGNATURE], packed),
    );
    refused(
        "one signer more",
        &signed(&[&BUILT, &SIGNATURE, &cert], packed),
    );
    refused("one file less", &signed(&[&BUILT[1..], &SIGNATURE], packed));
    refused("no signature", &signed(&[&BUILT], packed));
    let stored = CompressionMethod::Stored;
    refused("packed anew", &signed(&[&BUILT, &SIGNATURE], stored));
    refused("no archive", &|[_, signed, _]| {
        fs::write(signed, "text").unwrap();
    });
    refused("nothing signed", &|[_, signed, _]| {
        fs::remove_file(signed).unwrap();
    });
    refused("another build beside its record", &|[
        unsigned,
        signed,
        _,
    ]| {
        fs::copy(signed, unsigned).unwrap();
    });
    refused("a record that names a certificate", &|[_, _, json]| {
        let mut record: Value = serde_json::from_slice(&fs::read(json).unwrap()).unwrap();
        record["certificate_sha256"] = "d".repeat(64).into();
        fs::write(json, record.to_string()).unwrap();
    });
    // The certificate itself: `stage` asks the APK, whatever lies beside it.
    let dir = tempfile::tempdir().unwrap();
    let (input, out, _) = made(dir.path());
    let theirs = |_: &Path| Ok("e".repeat(64));
    let ours = "d".repeat(64);
    assert!(super::super::stage(&input, &out, COMMIT, VERSION, &ours, &theirs).is_err());
}

/// Packs `files` as the signed APK of a handoff.
fn signed(
    files: &[&[(&'static str, &'static str)]],
    method: CompressionMethod,
) -> impl Fn(&[PathBuf; 3]) + use<> {
    let files = files.concat();
    move |[_, signed, _]| pack(signed, &[&files], method)
}

#[cfg(unix)]
mod steps {
    use super::*;
    use std::{
        os::unix::fs::PermissionsExt as _,
        process::{Command, Output},
    };

    fn program(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Runs a step as GitHub does, in `dir`, with the programs of `dir/bin`.
    fn run(step: &str, dir: &Path, env: &[(&str, &str)]) -> Output {
        let path = std::env::var("PATH").unwrap();
        Command::new("bash")
            .args(["-e", "-c", &script(step)])
            .current_dir(dir)
            .env("PATH", format!("{}:{path}", dir.join("bin").display()))
            .env("RUNNER_TEMP", dir.join("temp"))
            .env("ANDROID_HOME", dir.join("sdk"))
            .env("GITHUB_OUTPUT", dir.join("output"))
            .envs(env.iter().copied())
            .output()
            .unwrap()
    }

    fn text(output: &Output) -> String {
        let [out, err] = [&output.stdout, &output.stderr].map(|s| String::from_utf8_lossy(s));
        format!("{out}{err}")
    }

    const PASSWORD: &str = "a pass'word \"of ours\"";
    /// `the keystore`, as the secret holds it.
    const KEYSTORE: &str = "dGhlIGtleXN0b3Jl";

    /// The key's three steps with a signer that notes what it was given and,
    /// like a careless one, says the password aloud.
    fn signing(ends: i32) -> (tempfile::TempDir, Output) {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        for sub in ["temp", "android-input"] {
            fs::create_dir(at(sub)).unwrap();
        }
        program(
            &at("sdk/build-tools/35.0.0/apksigner"),
            &format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > arguments\nls -l \"$RUNNER_TEMP\" > modes\n\
                 cat \"$RUNNER_TEMP/baylee-release.p12\" > keystore\n\
                 echo \"it is $STORE_PASSWORD\"\n\
                 echo 'java.io.IOException: keystore password was incorrect' >&2\n\
                 echo signed > \"android-signed/mobile-android-$COMMIT.apk\"\nexit {ends}\n"
            ),
        );
        let wrote = run("Write the keystore", dir.path(), &[("KEYSTORE", KEYSTORE)]);
        assert!(wrote.status.success() && text(&wrote).is_empty());
        let secrets = [("COMMIT", COMMIT), ("STORE_PASSWORD", PASSWORD)];
        let output = run("Sign the package", dir.path(), &secrets);
        assert!(!text(&output).contains(PASSWORD), "{}", text(&output));
        assert!(!text(&output).contains(KEYSTORE), "{}", text(&output));
        assert!(run("Remove the keystore", dir.path(), &[]).status.success());
        assert_eq!(fs::read_dir(at("temp")).unwrap().count(), 0);
        (dir, output)
    }

    #[test]
    fn the_signer_gets_the_key_privately_and_the_password_by_its_name() {
        let (dir, output) = signing(0);
        assert!(output.status.success(), "{}", text(&output));
        assert_eq!(text(&output), "");
        let read = |name: &str| fs::read_to_string(dir.path().join(name)).unwrap();
        assert_eq!(read("keystore"), "the keystore");
        let modes = read("modes");
        let store = modes.lines().find(|l| l.ends_with("baylee-release.p12"));
        assert!(store.unwrap().starts_with("-rw-------"), "{modes}");
        let temp = dir.path().join("temp/baylee-release.p12");
        let expected = format!(
            "sign\n--v4-signing-enabled\nfalse\n--ks\n{}\n--ks-key-alias\nbaylee-release\n\
             --ks-pass\nenv:STORE_PASSWORD\n--out\nandroid-signed/mobile-android-{COMMIT}.apk\n\
             android-input/mobile-android-{COMMIT}-unsigned.apk\n",
            temp.display()
        );
        assert_eq!(read("arguments"), expected);
    }

    #[test]
    fn a_signer_that_fails_stops_the_run_in_our_own_words() {
        let (_dir, output) = signing(2);
        assert!(!output.status.success());
        assert_eq!(
            text(&output),
            "::error::apksigner did not sign the package (IOException password was incorrect)\n"
        );
    }

    #[test]
    fn a_missing_secret_is_named_and_nothing_is_written() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("temp")).unwrap();
        for (step, variable, secret) in [
            ("Write the keystore", "KEYSTORE", "BAYLEE_ANDROID_KEYSTORE"),
            (
                "Sign the package",
                "STORE_PASSWORD",
                "BAYLEE_ANDROID_STORE_PASSWORD",
            ),
        ] {
            let output = run(step, dir.path(), &[(variable, ""), ("COMMIT", COMMIT)]);
            assert!(!output.status.success());
            assert!(text(&output).contains(&format!("no secret {secret}")));
        }
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        assert_eq!(fs::read_dir(dir.path().join("temp")).unwrap().count(), 0);
    }

    /// What the draft holds, a line a file: name, asset and uploader.
    fn taking(assets: &[(&str, &str)]) -> (tempfile::TempDir, Output) {
        let dir = tempfile::tempdir().unwrap();
        let there: String = assets
            .iter()
            .enumerate()
            .map(|(id, (name, by))| format!("mobile-android-{name} {id} {by}\n"))
            .collect();
        fs::write(dir.path().join("draft"), there).unwrap();
        program(
            &dir.path().join("bin/gh"),
            &format!(
                "#!/bin/sh\ncase \"$*\" in\n\
                 'api repos/o/r/commits/refs/tags/v1 --jq .sha') echo {COMMIT} ;;\n\
                 'release view client-profiles --json databaseId --jq .databaseId') echo 7 ;;\n\
                 'api --paginate repos/o/r/releases/7/assets --jq '*) cat draft ;;\n\
                 'api -H Accept: application/octet-stream repos/o/r/releases/assets/'*) echo \"asset ${{4##*/}}\" ;;\n\
                 *) exit 9 ;;\nesac\n"
            ),
        );
        let output = run(
            "Take the package built from this commit",
            dir.path(),
            &[
                ("GITHUB_REPOSITORY", "o/r"),
                ("GITHUB_REPOSITORY_OWNER", "o"),
                ("GITHUB_REF", "refs/tags/v1"),
            ],
        );
        (dir, output)
    }

    #[test]
    fn a_package_signed_by_hand_comes_first_and_an_unsigned_one_from_the_owner_only() {
        let names = |suffix: &str| ["apk", "json"].map(|e| format!("{COMMIT}{suffix}.{e}"));
        let ([apk, json], [raw, rawjson]) = (names(""), names("-unsigned"));
        let old = "f".repeat(40) + ".apk";
        let bot = "github-actions[bot]";
        let took = |assets: &[(&str, &str)], signed: &str, held: [(&str, &str); 2]| {
            let (dir, output) = taking(assets);
            assert!(output.status.success(), "{}", text(&output));
            let input = dir.path().join("android-input");
            assert_eq!(fs::read_dir(&input).unwrap().count(), 2);
            for (name, asset) in held {
                let file = input.join(format!("mobile-android-{name}"));
                assert_eq!(fs::read_to_string(file).unwrap(), format!("{asset}\n"));
            }
            let said = fs::read_to_string(dir.path().join("output")).unwrap();
            assert_eq!(said, format!("commit={COMMIT}\nsigned={signed}\n"));
        };
        took(
            &[(&old, "o"), (&raw, "o"), (&rawjson, "o")],
            "false",
            [(&raw, "asset 1"), (&rawjson, "asset 2")],
        );
        took(
            &[(&raw, "o"), (&rawjson, "o"), (&apk, "o"), (&json, "o")],
            "true",
            [(&apk, "asset 2"), (&json, "asset 3")],
        );
        // Half of a package signed by hand is none.
        took(
            &[(&apk, "o"), (&raw, "o"), (&rawjson, "o")],
            "false",
            [(&raw, "asset 1"), (&rawjson, "asset 2")],
        );
        for (assets, said) in [
            (vec![(old.as_str(), "o")], "holds no package"),
            (vec![(&raw, "o")], "holds no package"),
            (vec![(&raw, bot), (&rawjson, "o")], "not uploaded by o"),
            (vec![(&raw, "o"), (&rawjson, bot)], "not uploaded by o"),
        ] {
            let (dir, output) = taking(&assets);
            assert!(!output.status.success(), "{assets:?}");
            assert!(text(&output).contains(said), "{}", text(&output));
            assert!(!dir.path().join("output").exists(), "nothing goes on");
        }
    }
}
