//! Every refusal of [`super::verify`] by name: a package signed by another
//! key, a program changed after signing, a manifest for another commit, one
//! without its signature, an older release offered for a newer tag, and the
//! archive's own tricks. Each test names the [`Refused`] it expects, so one
//! that stops for a reason other than the one it is about fails.

use super::*;
use std::path::PathBuf;

const VERSION: &str = "0.4.2-beta.o1";
const TAG: &str = "v0.4.2-beta.o1";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const OTHER: &str = "fedcba9876543210fedcba9876543210fedcba98";

fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

/// A built release: every program (a few distinct bytes each), the three
/// engine profiles, packed into `out`.
struct Fixture {
    dir: tempfile::TempDir,
    out: PathBuf,
    names: Names,
    manifest: Vec<u8>,
}

impl Fixture {
    fn new() -> Self {
        Self::of(VERSION, COMMIT)
    }

    fn of(version: &str, commit: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let programs = dir.path().join("release");
        fs::create_dir(&programs).unwrap();
        for (at, name) in PROGRAMS.iter().enumerate() {
            fs::write(
                programs.join(name),
                format!("#!program {at} {name}\n").repeat(at + 1),
            )
            .unwrap();
        }
        let profiles: Vec<(String, PathBuf)> = ["standard", "standard-loops", "tower"]
            .iter()
            .map(|variant| {
                let path = dir.path().join(format!("{variant}.profdata"));
                fs::write(&path, variant.as_bytes()).unwrap();
                ((*variant).to_owned(), path)
            })
            .collect();
        let programs_of = [
            "baylee-engine-server",
            "baylee-engine-standard-loops",
            "baylee-engine-tower",
        ];
        let profiles: Vec<(&str, &str, &Path)> = profiles
            .iter()
            .zip(programs_of)
            .map(|((variant, path), program)| (variant.as_str(), program, path.as_path()))
            .collect();
        // The browser client's and the feedback UI's trees, one nested.
        let play = dir.path().join("play");
        fs::create_dir_all(play.join("assets/fonts")).unwrap();
        fs::write(play.join("index.html"), b"<html>play</html>").unwrap();
        fs::write(play.join("assets/fonts/Body-Regular.ttf"), b"font").unwrap();
        let feedback = dir.path().join("feedback-web");
        fs::create_dir_all(&feedback).unwrap();
        fs::write(feedback.join("index.html"), b"<html>feedback</html>").unwrap();
        let out = dir.path().join("package");
        let manifest = pack(
            &Built {
                programs: &programs,
                version,
                commit,
                glibc: GLIBC,
                run: "4242",
                rustc: "rustc 1.99.0 (test)\nhost: x86_64-unknown-linux-gnu\n",
                profiles: &profiles,
                trees: &[("play", &play), ("feedback-web", &feedback)],
            },
            &out,
        )
        .unwrap();
        Self {
            out,
            names: Names::of(version),
            manifest,
            dir,
        }
    }

    fn archive(&self) -> PathBuf {
        self.out.join(&self.names.archive)
    }

    fn parsed(&self) -> Manifest {
        serde_json::from_slice(&self.manifest).unwrap()
    }

    /// A directory to unpack into that does not exist yet.
    fn dest(&self) -> PathBuf {
        static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        self.dir.path().join(format!(
            "unpacked-{}",
            RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ))
    }

    /// [`verify`] of `manifest` with `signature` and this archive, by `keys`,
    /// expecting `tag` at `commit` on a machine with glibc 2.43.
    fn verify_with(
        &self,
        manifest: &[u8],
        signature: Option<&str>,
        keys: &[VerifyingKey],
        tag: &str,
        commit: &str,
    ) -> Result<Manifest, Refused> {
        let dest = self.dest();
        let archive = self.archive();
        let verdict = verify(
            &Package {
                manifest,
                signature: signature.map(str::as_bytes),
                archive: Some(&archive),
            },
            keys,
            &Expect {
                tag,
                commit,
                glibc: Some("glibc 2.43"),
                quick: false,
            },
            &dest,
        );
        if verdict.is_err() {
            assert!(!dest.exists(), "a refused package leaves nothing unpacked");
        }
        verdict
    }

    /// Signed by the right key, expected as it is.
    fn verify_signed(&self, manifest: &[u8]) -> Result<Manifest, Refused> {
        let signature = sign(&key(1), manifest);
        self.verify_with(
            manifest,
            Some(&signature),
            &[key(1).verifying_key()],
            TAG,
            COMMIT,
        )
    }
}

/// A manifest changed by `edit`, as a compromised packer would sign it.
fn edited(manifest: &Manifest, edit: impl FnOnce(&mut Manifest)) -> Vec<u8> {
    let mut manifest = manifest.clone();
    edit(&mut manifest);
    serde_json::to_vec_pretty(&manifest).unwrap()
}

/// A gzip'd tar of `entries` (name, bytes, type) at `path`, written raw so
/// it can hold what [`pack`] never writes.
fn write_tar(path: &Path, entries: &[(&str, &[u8], tar::EntryType)]) {
    let gz = flate2::write::GzEncoder::new(
        fs::File::create(path).unwrap(),
        flate2::Compression::default(),
    );
    let mut tar = tar::Builder::new(gz);
    for (name, bytes, kind) in entries {
        let mut header = tar::Header::new_gnu();
        // Raw, so `..` and `/` reach the archive as a forger would write them.
        let field = &mut header.as_old_mut().name;
        field[..name.len()].copy_from_slice(name.as_bytes());
        header.set_entry_type(*kind);
        header.set_size(bytes.len() as u64);
        header.set_mode(0o755);
        if *kind == tar::EntryType::Symlink {
            header.set_link_name("/etc/passwd").unwrap();
        }
        header.set_cksum();
        tar.append(&header, *bytes).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap();
}

/// The archive replaced by `entries`, and a manifest naming the new
/// archive's digest and size but the programs as `programs` says.
fn with_archive(
    fixture: &Fixture,
    entries: &[(&str, &[u8], tar::EntryType)],
    programs: impl FnOnce(&mut Vec<FileId>),
) -> Vec<u8> {
    write_tar(&fixture.archive(), entries);
    let (sha256, size) = file_id(&fixture.archive()).unwrap();
    edited(&fixture.parsed(), |m| {
        m.archive.sha256 = sha256;
        m.archive.size = size;
        programs(&mut m.programs);
    })
}

/// The program `name` of the fixture, as the packer read it.
fn program_bytes(fixture: &Fixture, name: &str) -> Vec<u8> {
    fs::read(fixture.dir.path().join("release").join(name)).unwrap()
}

#[test]
fn a_signed_package_verifies_and_unpacks_every_program() {
    let fixture = Fixture::new();
    let signature = sign(&key(1), &fixture.manifest);
    let dest = fixture.dest();
    let archive = fixture.archive();
    let manifest = verify(
        &Package {
            manifest: &fixture.manifest,
            signature: Some(signature.as_bytes()),
            archive: Some(&archive),
        },
        // Behind a key that is not the signer's: a rotation list.
        &[key(2).verifying_key(), key(1).verifying_key()],
        &Expect {
            tag: TAG,
            commit: COMMIT,
            glibc: Some("2.35"),
            quick: false,
        },
        &dest,
    )
    .unwrap();
    assert_eq!(manifest.commit, COMMIT);
    assert_eq!(manifest.programs.len(), PROGRAMS.len());
    assert_eq!(manifest.engine_profiles.len(), 3);
    for name in PROGRAMS {
        assert_eq!(
            fs::read(dest.join(name)).unwrap(),
            program_bytes(&fixture, name)
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = fs::metadata(dest.join(name)).unwrap().permissions().mode();
            assert_eq!(mode & 0o7777, 0o755, "{name}");
        }
    }
}

#[test]
fn packing_the_same_programs_twice_writes_the_same_bytes() {
    let (a, b) = (Fixture::new(), Fixture::new());
    assert_eq!(a.manifest, b.manifest);
    assert_eq!(
        fs::read(a.archive()).unwrap(),
        fs::read(b.archive()).unwrap()
    );
}

#[test]
fn a_package_signed_by_another_key_is_refused() {
    let fixture = Fixture::new();
    let signature = sign(&key(2), &fixture.manifest);
    assert_eq!(
        fixture.verify_with(
            &fixture.manifest,
            Some(&signature),
            &[key(1).verifying_key()],
            TAG,
            COMMIT
        ),
        Err(Refused::UnknownKey)
    );
}

/// While the key changes a release carries both signatures, and a program that
/// knows one of the keys takes it, whichever that is. Nothing beside the good
/// line can take that away: this is how a key, or the form of a line, is
/// changed under programs nobody replaces.
#[test]
fn a_package_signed_with_two_keys_is_taken_by_who_knows_one() {
    let manifest = b"manifest";
    let [one, two] = [1, 2].map(|k| sign(&key(k), manifest));
    let both = format!("{one}{two}");
    let checked = |signature: &str, known: u8| {
        let known = [key(9).verifying_key(), key(known).verifying_key()];
        check_signature(manifest, signature.as_bytes(), &known)
    };
    assert_eq!(checked(&both, 1), Ok(1));
    assert_eq!(checked(&both, 2), Ok(1));
    assert_eq!(checked(&both, 3), Err(Refused::UnknownKey));
    let elsewhere = sign(&key(1), b"another manifest");
    let long = format!("{} \n", "A".repeat(LONGEST_LINE + 1));
    for beside in [
        two.as_str(),
        "not base64!\n",
        &two.replace('\n', " and more\n"),
        &elsewhere,
        &long,
        "\n\n",
    ] {
        assert_eq!(checked(&format!("{beside}{one}"), 1), Ok(1), "{beside}");
        assert_eq!(checked(&format!("{one}{beside}"), 1), Ok(1), "{beside}");
    }
    let mut bytes = b"\xff\xfe\n".to_vec();
    bytes.extend(one.as_bytes());
    let known = [key(1).verifying_key()];
    assert_eq!(check_signature(manifest, &bytes, &known), Ok(0));
}

/// Only who is signed by strangers throughout is told to fetch another
/// program. Whatever else does not fit is damaged, and may be mended.
#[test]
fn a_damaged_signature_is_told_from_one_of_an_unknown_key() {
    let manifest = b"manifest";
    let known = [key(1).verifying_key()];
    let checked = |text: &str| check_signature(manifest, text.as_bytes(), &known).unwrap_err();
    let [own, other] = [1, 2].map(|k| sign(&key(k), manifest));
    let [bent, others_bent] = [1, 2].map(|k| sign(&key(k), b"another manifest"));
    assert_eq!(checked(&other), Refused::UnknownKey);
    assert_eq!(
        checked(&format!("{other}{}", sign(&key(3), manifest))),
        Refused::UnknownKey
    );
    // It names a key that is known, or none that made it.
    let named = |line: &str, by: u8| {
        let signature = line.split(' ').next().unwrap();
        format!("{signature} {}\n", public_text(&key(by).verifying_key()))
    };
    for text in [
        bent.clone(),
        others_bent.clone(),
        named(&other, 1),
        named(&own, 2),
        format!("{other}{bent}"),
        format!("{other}{others_bent}"),
    ] {
        assert_eq!(checked(&text), Refused::BadSignature, "{text}");
    }
    // Cut short anywhere, it is never taken for a stranger's.
    for end in 0..other.len() - 1 {
        assert_ne!(checked(&other[..end]), Refused::UnknownKey, "{end}");
    }
    let more = other.replace('\n', " and more\n");
    for text in ["", "\n", "not base64!\n", &more, &format!("{other}{more}")] {
        assert_eq!(checked(text), Refused::MalformedSignature, "{text:?}");
    }
}

/// A line without a name is held to the one key that signs so, and to no other
/// a program may know.
#[test]
fn an_unnamed_signature_is_only_ever_the_first_key_s() {
    let manifest = b"manifest";
    let [first, second] = [1, 2].map(|k| key(k).verifying_key());
    let unnamed = public_text(&first);
    let line = |k: u8| sign_line(&key(k), manifest, &public_text(&key(k).verifying_key()));
    let checked = |text: &str, keys: &[_]| check_lines(manifest, text.as_bytes(), keys, &unnamed);
    assert!(!line(1).contains(' '));
    assert_eq!(sign_line(&key(1), manifest, &unnamed), line(1));
    assert!(sign_line(&key(2), manifest, &unnamed).contains(' '));
    assert_eq!(checked(&line(1), &[second, first]), Ok(1));
    // Signed by a key that is known, and it does not say so.
    let damaged = Err(Refused::BadSignature);
    assert_eq!(checked(&line(2), &[second, first]), damaged);
    // By the first key, where that is not known any more.
    assert_eq!(checked(&line(1), &[second]), damaged);
    // The `baylee-deploy` of 0.5.4 decodes the whole file.
    let text = line(1);
    assert_eq!(STANDARD.decode(text.trim()).unwrap().len(), 64);
}

/// The key that signs without its name is one the pipeline signs with.
#[test]
fn the_key_without_a_name_is_listed() {
    let listed = parse_keys(REPOSITORY_KEYS).unwrap();
    assert!(
        listed.contains(&public_key(UNNAMED).unwrap()),
        "it left the list: `UNNAMED` goes with it, and every signature is named"
    );
}

/// What is not read costs nothing, and takes nothing away from what is.
#[test]
fn no_more_lines_are_read_than_a_release_may_have() {
    let manifest = b"manifest";
    let known = [key(1).verifying_key()];
    let [own, other] = [1, 2].map(|k| sign(&key(k), manifest));
    let checked = |text: String| check_signature(manifest, text.as_bytes(), &known);
    let others = |n: usize| other.repeat(n);
    assert_eq!(checked(others(MOST_SIGNATURES - 1) + &own), Ok(0));
    assert_eq!(checked(own.clone() + &others(100)), Ok(0));
    assert_eq!(
        checked(others(MOST_SIGNATURES) + &own),
        Err(Refused::UnknownKey)
    );
    // A longer line would say the same, and is not looked into.
    assert_eq!(own.trim_end().len(), LONGEST_LINE);
    assert_eq!(
        checked(own.replace(' ', "  ")),
        Err(Refused::MalformedSignature)
    );
    assert!((own.len() * MOST_SIGNATURES) as u64 <= MOST_SIGNATURE_BYTES);
}

#[test]
fn a_package_without_its_signature_or_with_a_broken_one_is_refused() {
    let fixture = Fixture::new();
    let keys = [key(1).verifying_key()];
    let checked = |signature: Option<&str>| {
        fixture.verify_with(&fixture.manifest, signature, &keys, TAG, COMMIT)
    };
    assert_eq!(checked(None), Err(Refused::NoSignature));
    for broken in ["", "not base64!", &STANDARD.encode([0u8; 63])] {
        assert_eq!(
            checked(Some(broken)),
            Err(Refused::MalformedSignature),
            "{broken:?}"
        );
    }
    // Well formed, signs nothing.
    assert_eq!(
        checked(Some(&STANDARD.encode([0u8; 64]))),
        Err(Refused::BadSignature)
    );
}

#[test]
fn no_pinned_key_trusts_nothing() {
    let fixture = Fixture::new();
    let signature = sign(&key(1), &fixture.manifest);
    assert_eq!(
        fixture.verify_with(&fixture.manifest, Some(&signature), &[], TAG, COMMIT),
        Err(Refused::NoKeys)
    );
}

#[test]
fn one_changed_byte_of_the_manifest_is_refused() {
    let fixture = Fixture::new();
    let signature = sign(&key(1), &fixture.manifest);
    let mut changed = fixture.manifest.clone();
    let at = changed.len() / 2;
    changed[at] ^= 1;
    assert_eq!(
        fixture.verify_with(
            &changed,
            Some(&signature),
            &[key(1).verifying_key()],
            TAG,
            COMMIT
        ),
        Err(Refused::BadSignature)
    );
}

/// A program changed after the manifest was signed: the archive's digest no
/// longer matches, and nothing of it is parsed.
#[test]
fn a_program_changed_after_signing_is_refused() {
    // One byte of the archive, its size kept: the digest alone tells.
    let fixture = Fixture::new();
    let mut bytes = fs::read(fixture.archive()).unwrap();
    let at = bytes.len() / 2;
    bytes[at] ^= 1;
    fs::write(fixture.archive(), &bytes).unwrap();
    assert_eq!(
        fixture.verify_signed(&fixture.manifest),
        Err(Refused::ArchiveDigest)
    );

    // The gateway changed and packed again: another archive altogether.
    let fixture = Fixture::new();
    let mut entries: Vec<(String, Vec<u8>)> = PROGRAMS
        .iter()
        .map(|name| ((*name).to_owned(), program_bytes(&fixture, name)))
        .collect();
    entries[0].1[0] ^= 1;
    let entries: Vec<(&str, &[u8], tar::EntryType)> = entries
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice(), tar::EntryType::Regular))
        .collect();
    write_tar(&fixture.archive(), &entries);
    let refused = fixture.verify_signed(&fixture.manifest).unwrap_err();
    assert!(
        matches!(
            refused,
            Refused::ArchiveDigest | Refused::ArchiveSize { .. }
        ),
        "{refused:?}"
    );
}

/// A packer that signed an archive whose program is not the one it names:
/// the archive's digest holds, the program's does not.
#[test]
fn a_program_that_is_not_the_one_the_manifest_names_is_refused() {
    let fixture = Fixture::new();
    let mut entries: Vec<(String, Vec<u8>)> = PROGRAMS
        .iter()
        .map(|name| ((*name).to_owned(), program_bytes(&fixture, name)))
        .collect();
    let last = entries.len() - 1;
    entries[last].1[0] ^= 1;
    let borrowed: Vec<(&str, &[u8], tar::EntryType)> = entries
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice(), tar::EntryType::Regular))
        .collect();
    let manifest = with_archive(&fixture, &borrowed, |_| {});
    assert_eq!(
        fixture.verify_signed(&manifest),
        Err(Refused::ProgramDigest(PROGRAMS[last].to_owned()))
    );
}

#[test]
fn a_manifest_for_another_commit_is_refused() {
    let fixture = Fixture::of(VERSION, OTHER);
    assert_eq!(
        fixture.verify_signed(&fixture.manifest),
        Err(Refused::Field {
            field: "commit",
            found: OTHER.into(),
            expected: COMMIT.into(),
        })
    );
}

/// An older release, signed and whole, offered as the newer one: its tag
/// says what it is.
#[test]
fn an_older_release_offered_for_a_newer_tag_is_refused() {
    let older = Fixture::of("0.4.1-beta.o1", COMMIT);
    assert_eq!(
        older.verify_signed(&older.manifest),
        Err(Refused::Field {
            field: "tag",
            found: "v0.4.1-beta.o1".into(),
            expected: TAG.into(),
        })
    );
    // Its commit too, when the tags differ in nothing else.
    let older = Fixture::of(VERSION, OTHER);
    let signature = sign(&key(1), &older.manifest);
    assert!(matches!(
        older.verify_with(
            &older.manifest,
            Some(&signature),
            &[key(1).verifying_key()],
            TAG,
            COMMIT
        ),
        Err(Refused::Field {
            field: "commit",
            ..
        })
    ));
}

#[test]
fn a_tag_whose_version_differs_from_the_manifests_is_refused() {
    let fixture = Fixture::new();
    let manifest = edited(&fixture.parsed(), |m| m.version = "0.4.3-beta.o1".into());
    assert!(matches!(
        fixture.verify_signed(&manifest),
        Err(Refused::Field {
            field: "version",
            ..
        })
    ));
}

#[test]
fn programs_that_need_a_newer_glibc_than_this_machine_has_are_refused() {
    let fixture = Fixture::new();
    let manifest = edited(&fixture.parsed(), |m| m.glibc = "2.44".into());
    assert_eq!(
        fixture.verify_signed(&manifest),
        Err(Refused::GlibcTooNew {
            needs: "2.44".into(),
            has: "glibc 2.43".into(),
        })
    );
    assert_eq!(glibc("glibc 2.43"), Some(vec![2, 43]));
    assert!(glibc("2.9") < glibc("2.35"));
    assert_eq!(glibc("2"), None);
}

#[test]
fn a_field_the_manifest_should_not_have_is_refused() {
    let fixture = Fixture::new();
    let mut value: serde_json::Value = serde_json::from_slice(&fixture.manifest).unwrap();
    value["install"] = "curl | sh".into();
    let manifest = serde_json::to_vec(&value).unwrap();
    assert!(matches!(
        fixture.verify_signed(&manifest),
        Err(Refused::MalformedManifest(_))
    ));
}

#[test]
fn a_package_without_a_program_this_deploy_needs_is_refused() {
    let fixture = Fixture::new();
    let manifest = edited(&fixture.parsed(), |m| {
        m.programs.retain(|p| p.name != "baylee-gateway");
    });
    assert_eq!(
        fixture.verify_signed(&manifest),
        Err(Refused::Missing("baylee-gateway".into()))
    );
}

#[test]
fn a_name_that_could_leave_the_directory_is_refused_before_unpacking() {
    let fixture = Fixture::new();
    for bad in [
        "../baylee-gateway",
        "bin/baylee-gateway",
        "Baylee",
        ".hidden",
        "",
    ] {
        let manifest = edited(&fixture.parsed(), |m| m.programs[0].name = bad.into());
        assert_eq!(
            fixture.verify_signed(&manifest),
            Err(Refused::BadName(bad.into())),
            "{bad:?}"
        );
    }
}

/// An archive's entries, as a test changes them.
type Entries = Vec<(String, Vec<u8>, tar::EntryType)>;
/// A case: what it is, how it changes the entries, which refusal it meets.
type Case = (
    &'static str,
    Box<dyn Fn(&mut Entries)>,
    fn(&Refused) -> bool,
);

/// What the archive may not hold even where its digest is signed: a link,
/// a path, an entry the manifest does not name, an entry twice, too few.
#[test]
fn an_archive_entry_that_is_not_a_named_plain_file_is_refused() {
    let base: Vec<(String, Vec<u8>)> = PROGRAMS
        .iter()
        .map(|name| ((*name).to_owned(), Vec::new()))
        .collect();
    let cases: Vec<Case> = vec![
        (
            "a link",
            Box::new(|e| e[0].2 = tar::EntryType::Symlink),
            |r| matches!(r, Refused::Entry(_)),
        ),
        (
            "a path out",
            Box::new(|e| e[0].0 = "../baylee-gateway".into()),
            |r| matches!(r, Refused::Entry(_)),
        ),
        (
            "an absolute path",
            Box::new(|e| e[0].0 = "/usr/local/sbin/baylee-deploy".into()),
            |r| matches!(r, Refused::Entry(_)),
        ),
        (
            "an unnamed entry",
            Box::new(|e| e.push(("baylee-extra".into(), Vec::new(), tar::EntryType::Regular))),
            |r| matches!(r, Refused::Entry(_)),
        ),
        (
            "an entry twice",
            Box::new(|e| {
                let first = e[0].clone();
                e.push(first);
            }),
            |r| matches!(r, Refused::Duplicate(_)),
        ),
        (
            "an entry missing",
            Box::new(|e| {
                e.pop();
            }),
            |r| matches!(r, Refused::Absent(_)),
        ),
        (
            "a directory",
            Box::new(|e| e[0].2 = tar::EntryType::Directory),
            |r| matches!(r, Refused::Entry(_)),
        ),
    ];
    for (what, change, expected) in cases {
        let fixture = Fixture::new();
        let mut entries: Entries = base
            .iter()
            .map(|(n, _)| {
                (
                    n.clone(),
                    program_bytes(&fixture, n),
                    tar::EntryType::Regular,
                )
            })
            .collect();
        change(&mut entries);
        // Keep a link's or a directory's size at what the header may say.
        for entry in &mut entries {
            if entry.2 != tar::EntryType::Regular {
                entry.1.clear();
            }
        }
        let borrowed: Vec<(&str, &[u8], tar::EntryType)> = entries
            .iter()
            .map(|(n, b, k)| (n.as_str(), b.as_slice(), *k))
            .collect();
        let manifest = with_archive(&fixture, &borrowed, |_| {});
        let refused = fixture.verify_signed(&manifest).unwrap_err();
        assert!(expected(&refused), "{what}: {refused:?}");
    }
}

#[test]
fn a_manifest_with_an_archive_too_short_for_it_is_refused() {
    let fixture = Fixture::new();
    let manifest = edited(&fixture.parsed(), |m| m.archive.size += 1);
    assert!(matches!(
        fixture.verify_signed(&manifest),
        Err(Refused::ArchiveSize { .. })
    ));
    let signature = sign(&key(1), &fixture.manifest);
    let dest = fixture.dest();
    assert_eq!(
        verify(
            &Package {
                manifest: &fixture.manifest,
                signature: Some(signature.as_bytes()),
                archive: None,
            },
            &[key(1).verifying_key()],
            &Expect {
                tag: TAG,
                commit: COMMIT,
                glibc: None,
                quick: false,
            },
            &dest,
        ),
        Err(Refused::NoArchive)
    );
}

#[test]
fn the_key_file_takes_keys_comments_and_blank_lines_and_nothing_else() {
    let (a, b) = (key(1).verifying_key(), key(2).verifying_key());
    let text = format!(
        "# the release key\n\n{}\n  {}  \n",
        public_text(&a),
        public_text(&b)
    );
    assert_eq!(parse_keys(&text), Ok(vec![a, b]));
    assert_eq!(parse_keys("# none yet\n\n"), Err(Refused::NoKeys));
    assert!(matches!(
        parse_keys(&format!("{}\nssh-ed25519 AAAA\n", public_text(&a))),
        Err(Refused::KeyFile(_))
    ));
    // The identity point: a key of small order verifies forgeries.
    let mut identity = [0u8; 32];
    identity[0] = 1;
    assert!(matches!(
        parse_keys(&STANDARD.encode(identity)),
        Err(Refused::KeyFile(_))
    ));
}

/// The repository's list is the signer's reference: it parses, never holds a
/// line a server would refuse, and names at least the owner's key (made
/// 17.12.2026), so a list emptied by mistake fails here before a tag fails
/// to sign.
#[test]
fn the_repositorys_key_list_parses() {
    let keys = parse_keys(REPOSITORY_KEYS)
        .unwrap_or_else(|e| panic!("scripts/server/server-release-keys: {e}"));
    assert!(
        !keys.is_empty(),
        "scripts/server/server-release-keys names no key"
    );
}

#[test]
fn a_seed_signs_what_its_public_key_verifies() {
    let text = new_seed_text().unwrap();
    let signer = signing_key(&format!("{text}\n")).unwrap();
    let public = public_key(&public_text(&signer.verifying_key())).unwrap();
    let signature = sign(&signer, b"manifest");
    assert_eq!(
        check_signature(b"manifest", signature.as_bytes(), &[public]),
        Ok(0)
    );
    assert!(signing_key("c2hvcnQ=").is_none());
    assert_ne!(new_seed_text().unwrap(), text);
}

#[test]
fn versions_and_names_are_what_the_release_workflow_writes() {
    for good in [
        "0.4.2",
        "0.4.2-beta.o1",
        "1.0.0+build.7",
        "0.2.0-beta.o1-dev.0123456789",
    ] {
        assert!(valid_version(good), "{good}");
    }
    for bad in ["", "0.4", "v0.4.2", "0.4.2 ", "0.4.2/../x", "0..2"] {
        assert!(!valid_version(bad), "{bad}");
    }
    assert_eq!(
        Names::of(VERSION).archive,
        "baylee-server-0.4.2-beta.o1-x86_64-unknown-linux-gnu.tar.gz"
    );
    for name in PROGRAMS {
        assert!(program_name(name), "{name}");
    }
}

/// Every entry a whole archive of the fixture holds: the programs, then
/// each tree's files under its name.
fn all_entries(fixture: &Fixture) -> Vec<(String, Vec<u8>)> {
    let mut entries: Vec<(String, Vec<u8>)> = PROGRAMS
        .iter()
        .map(|name| ((*name).to_owned(), program_bytes(fixture, name)))
        .collect();
    for tree in &fixture.parsed().trees {
        for file in &tree.files {
            let path = fixture.dir.path().join(&tree.name).join(&file.name);
            entries.push((
                format!("{}/{}", tree.name, file.name),
                fs::read(path).unwrap(),
            ));
        }
    }
    entries
}

#[test]
fn the_trees_unpack_under_their_names_as_plain_files() {
    let fixture = Fixture::new();
    let signature = sign(&key(1), &fixture.manifest);
    let dest = fixture.dest();
    let archive = fixture.archive();
    let manifest = verify(
        &Package {
            manifest: &fixture.manifest,
            signature: Some(signature.as_bytes()),
            archive: Some(&archive),
        },
        &[key(1).verifying_key()],
        &Expect {
            tag: TAG,
            commit: COMMIT,
            glibc: None,
            quick: false,
        },
        &dest,
    )
    .unwrap();
    let names: Vec<&str> = manifest.trees.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, TREES);
    assert_eq!(
        fs::read(dest.join("play/assets/fonts/Body-Regular.ttf")).unwrap(),
        b"font"
    );
    assert_eq!(
        fs::read(dest.join("feedback-web/index.html")).unwrap(),
        b"<html>feedback</html>"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = fs::metadata(dest.join("play/index.html"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o7777, 0o644);
    }
}

#[test]
fn a_tree_path_that_climbs_hides_or_collides_is_refused_before_unpacking() {
    let fixture = Fixture::new();
    for bad in [
        "../x",
        ".hidden",
        "assets/../x",
        "a//b",
        "/etc/passwd",
        "",
        "a b",
    ] {
        let manifest = edited(&fixture.parsed(), |m| m.trees[0].files[0].name = bad.into());
        assert!(
            matches!(fixture.verify_signed(&manifest), Err(Refused::BadName(_))),
            "{bad:?}"
        );
    }
    // A tree named like a program would write over it.
    let manifest = edited(&fixture.parsed(), |m| {
        m.trees[0].name = "baylee-gateway".into();
    });
    assert_eq!(
        fixture.verify_signed(&manifest),
        Err(Refused::BadName("baylee-gateway".into()))
    );
    // A file and a directory of one name cannot both be written out.
    let manifest = edited(&fixture.parsed(), |m| {
        let mut file = m.trees[0].files[0].clone();
        file.name = "assets".into();
        m.trees[0].files.push(file);
    });
    assert!(matches!(
        fixture.verify_signed(&manifest),
        Err(Refused::Duplicate(_))
    ));
}

/// An archive whose digest the manifest names may still not climb out of
/// a tree or put a file the manifest does not name into one.
#[test]
fn an_archive_tree_entry_that_climbs_or_is_unnamed_is_refused() {
    for extra in ["play/../../escaped", "play/unnamed.js"] {
        let fixture = Fixture::new();
        let mut entries = all_entries(&fixture);
        entries.push((extra.to_owned(), b"x".to_vec()));
        let borrowed: Vec<(&str, &[u8], tar::EntryType)> = entries
            .iter()
            .map(|(n, b)| (n.as_str(), b.as_slice(), tar::EntryType::Regular))
            .collect();
        let manifest = with_archive(&fixture, &borrowed, |_| {});
        let refused = fixture.verify_signed(&manifest).unwrap_err();
        assert!(matches!(refused, Refused::Entry(_)), "{extra}: {refused:?}");
        assert!(!fixture.dir.path().join("escaped").exists());
    }
}

#[cfg(unix)]
#[test]
fn packing_refuses_a_tree_with_a_link() {
    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("play");
    fs::create_dir(&tree).unwrap();
    std::os::unix::fs::symlink("/etc/passwd", tree.join("index.html")).unwrap();
    let programs = dir.path().join("release");
    fs::create_dir(&programs).unwrap();
    for name in PROGRAMS {
        fs::write(programs.join(name), name).unwrap();
    }
    let packed = pack(
        &Built {
            programs: &programs,
            version: VERSION,
            commit: COMMIT,
            glibc: GLIBC,
            run: "",
            rustc: "",
            profiles: &[],
            trees: &[("play", &tree)],
        },
        &dir.path().join("out"),
    );
    assert!(packed.is_err());
}

#[test]
fn tree_paths_are_plain_relative_paths() {
    for good in [
        "index.html",
        "assets/fonts/Body-Regular.ttf",
        "baylee-client-0a1b_bg.wasm",
        "_x",
    ] {
        assert!(tree_path(good), "{good}");
    }
    for bad in [
        "",
        ".",
        "..",
        "a/../b",
        "./a",
        "a/",
        "/a",
        ".git/config",
        "a b",
        "a\\b",
    ] {
        assert!(!tree_path(bad), "{bad:?}");
    }
}

/// The release the package is published under is never a version nor one
/// plain segment, so neither the updater nor Central's pages take it for a
/// client release.
#[test]
fn the_package_release_is_neither_a_version_nor_a_plain_segment() {
    let tag = release_tag(TAG);
    assert_eq!(tag, "server/v0.4.2-beta.o1");
    assert!(tag.contains('/') && !tag.starts_with('v'));
}

/// What a player's gateway takes of a package: it knows no commit, so the
/// signed one is taken over; it needs four programs, and writes only them,
/// while every other byte is still held to the manifest.
#[test]
fn a_gateway_takes_the_signed_commit_and_only_the_programs_it_needs() {
    const NEEDS: [&str; 2] = ["baylee-agent", "baylee-engine-server"];
    let fixture = Fixture::new();
    let archive = fixture.out.join(&fixture.names.archive);
    let signature = sign(&key(1), &fixture.manifest);
    let read = |tag: &str, signature: &str, needs: &[&str]| {
        signed_manifest(
            &fixture.manifest,
            signature.as_bytes(),
            &[key(1).verifying_key()],
            tag,
            None,
            needs,
        )
    };
    let manifest = read(TAG, &signature, &NEEDS).unwrap();
    assert_eq!(manifest.commit, COMMIT);
    assert_eq!(
        read(TAG, &sign(&key(2), &fixture.manifest), &NEEDS),
        Err(Refused::UnknownKey)
    );
    assert!(matches!(
        read("v0.4.3", &signature, &NEEDS),
        Err(Refused::Field { field: "tag", .. })
    ));
    assert_eq!(
        read(TAG, &signature, &["baylee-moon"]),
        Err(Refused::Missing("baylee-moon".into()))
    );

    let dest = fixture.dir.path().join("kept");
    unpack_only(&archive, &manifest, &dest, Some(&NEEDS)).unwrap();
    let mut written: Vec<_> = fs::read_dir(&dest)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    written.sort();
    assert_eq!(written, NEEDS);

    // A program nobody keeps is still held to what was signed.
    let mut other = manifest.clone();
    let left = other
        .programs
        .iter_mut()
        .find(|p| p.name == "baylee-realm")
        .unwrap();
    left.sha256 = "0".repeat(64);
    let dest = fixture.dir.path().join("refused");
    assert_eq!(
        unpack_only(&archive, &other, &dest, Some(&NEEDS)),
        Err(Refused::ProgramDigest("baylee-realm".into()))
    );
    assert!(!dest.exists());
}

/// A quick build says so in the fields every manifest has, so the format is
/// the same and a program from before quick builds refuses it at its tag.
#[test]
fn a_quick_build_is_no_release_s_package() {
    let dir = tempfile::tempdir().unwrap();
    let programs = dir.path().join("programs");
    fs::create_dir(&programs).unwrap();
    for name in PROGRAMS {
        fs::write(programs.join(name), name).unwrap();
    }
    let version = quick_version("1.2.3", COMMIT);
    assert_eq!(version, format!("1.2.3+quick.{}", &COMMIT[..12]));
    assert!(is_quick(&version) && valid_version(&version));
    assert!(!is_quick("1.2.3") && !is_quick("1.2.3-quick.1"));
    let out = dir.path().join("out");
    let manifest = pack(
        &Built {
            programs: &programs,
            version: &version,
            commit: COMMIT,
            glibc: "2.43",
            run: "",
            rustc: "rustc",
            profiles: &[],
            trees: &[],
        },
        &out,
    )
    .unwrap();
    let signature = sign(&key(1), &manifest);
    let keys = [key(1).verifying_key()];
    let tag = format!("v{version}");
    let archive = out.join(Names::of(&version).archive);
    let check = |tag: &str, glibc, quick| {
        let dest = dir.path().join("dest");
        let verdict = verify(
            &Package {
                manifest: &manifest,
                signature: Some(signature.as_bytes()),
                archive: Some(&archive),
            },
            &keys,
            &Expect {
                tag,
                commit: COMMIT,
                glibc: Some(glibc),
                quick,
            },
            &dest,
        );
        let _ = fs::remove_dir_all(&dest);
        verdict.map(|manifest| manifest.version)
    };
    assert_eq!(check(&tag, "2.43", true), Ok(version.clone()));
    assert_eq!(
        check(&tag, "2.43", false),
        Err(Refused::Quick(version.clone()))
    );
    assert!(matches!(
        check("v1.2.3", "2.43", true),
        Err(Refused::Field { field: "tag", .. })
    ));
    // It names the glibc it was built against, newer than a release's.
    assert!(matches!(
        check(&tag, "2.39", true),
        Err(Refused::GlibcTooNew { .. })
    ));
    assert_eq!(
        signed_manifest(&manifest, signature.as_bytes(), &keys, &tag, None, &[]),
        Err(Refused::Quick(version))
    );
}
