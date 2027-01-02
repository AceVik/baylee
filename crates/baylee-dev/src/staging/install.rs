//! First install from the same signed index, into this user's own folders.
//! Subsequent runs use the launcher's ordinary generations.
use anyhow::{Context as _, Result, bail, ensure};
use baylee_update::{
    apply::Install,
    check::{Checker, Context, Outcome},
    launch,
    plan::{NEW, Os},
    staging::{self, BUNDLE, LINUX, MAC, Pin},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub(super) fn open(pin: Pin, harness: bool) -> Result<i32> {
    let home = std::env::home_dir().context("no home folder")?;
    let (target, os, parent) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => (MAC, Os::MacOs, home.join("Applications")),
        ("linux", "x86_64") => (LINUX, Os::Linux, data(&home).join(staging::FOLDER)),
        _ => bail!("staging packages are for Apple Silicon and Linux x86-64"),
    };
    fs::create_dir_all(&parent)?;
    let parent = fs::canonicalize(parent)?;
    let mac = target == MAC;
    let name = match (mac, harness) {
        (true, false) => BUNDLE,
        (true, true) => "Baylee Staging Harness.app",
        (false, false) => "client",
        (false, true) => "client-harness",
    };
    let destination = parent.join(name);
    let base = if mac { parent } else { destination.clone() };
    let program = if mac { name } else { "baylee-client" };
    let original = base.join(program);
    let public = staging::public_file()?;
    let root = public
        .parent()
        .and_then(Path::parent)
        .context("no state root")?;
    let plain = Install {
        base,
        program: program.into(),
        os,
        state: None,
    };
    let install = staging::beside(launch::in_state_root_of(&plain, root, Some(&original))?)?;
    {
        let _lease =
            launch::staging_lease(&install).context("close Baylee Staging before updating it")?;
        check_pin(&public, pin)?;
        fetch(&install, target, &destination, pin, harness)?;
        if !public.try_exists()? {
            let temp =
                tempfile::NamedTempFile::new_in(public.parent().context("missing state folder")?)?;
            fs::write(temp.path(), pin.text())?;
            temp.persist_noclobber(&public)?;
        }
        if !mac {
            let apps = data(&home).join("applications");
            fs::create_dir_all(&apps)?;
            let id = if harness {
                "baylee-staging-harness"
            } else {
                "baylee-staging"
            };
            let temp = apps.join(format!(".{id}.tmp"));
            fs::write(&temp, desktop(&destination, harness)?)?;
            fs::rename(temp, apps.join(format!("{id}.desktop")))?;
        }
    }
    if mac {
        ensure!(
            Command::new("open").arg(&destination).status()?.success(),
            "could not open staging"
        );
    } else {
        Command::new(original).arg(staging::FLAG).spawn()?;
    }
    Ok(0)
}

fn data(home: &Path) -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".local/share"))
}

fn check_pin(public: &Path, pin: Pin) -> Result<()> {
    if public.try_exists()? {
        let installed = fs::read_to_string(public).and_then(|text| Pin::parse(&text));
        ensure!(
            installed.is_ok_and(|key| key == pin),
            "The installed staging public key at {} differs or cannot be read. {}",
            public.display(),
            staging::RESET_PIN
        );
    }
    Ok(())
}

#[test]
fn a_changed_pin_requires_an_explicit_reset() {
    use baylee_update::sign::{SigningKey, public_text};
    let dir = tempfile::tempdir().unwrap();
    let public = dir.path().join("client.pub");
    let key = |n| {
        Pin::parse(&public_text(
            &SigningKey::from_bytes(&[n; 32]).verifying_key(),
        ))
        .unwrap()
    };
    fs::write(&public, key(1).text()).unwrap();
    check_pin(&public, key(1)).unwrap();
    let error = check_pin(&public, key(2)).unwrap_err().to_string();
    assert!(error.contains("client.pub") && error.contains("cargo dev staging client"));
    assert_eq!(fs::read_to_string(public).unwrap(), key(1).text());
}

fn fetch(
    install: &Install,
    target: &str,
    destination: &Path,
    pin: Pin,
    harness: bool,
) -> Result<()> {
    let mac = target == MAC;
    let first = !destination.try_exists()?;
    let mut current = staging::version(0, harness);
    if !first {
        let stamp = if mac {
            "Contents/Resources/staging-version"
        } else {
            "staging-version"
        };
        current = fs::read_to_string(destination.join(stamp))
            .context("the destination is not a staging installation")?;
        ensure!(
            staging::build(&current).is_some_and(|(_, dev)| dev == harness),
            "invalid staging installation or wrong kind of build"
        );
        let folder = if mac { &install.base } else { destination };
        tempfile::NamedTempFile::new_in(folder).context("the installation is read-only")?;
        if let Some(selected) = launch::selected_version(install)?
            && staging::build(&selected).is_some_and(|(_, dev)| dev == harness)
            && staging::build(&selected) > staging::build(&current)
        {
            current = selected;
        }
    }
    let games = install.stage().join("games.json");
    if games.try_exists()? {
        let record: serde_json::Value = serde_json::from_slice(&fs::read(games)?)?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs();
        ensure!(
            seats_free(&record, now),
            "finish the game in Baylee Staging before updating"
        );
    }
    let mut checker = Checker::staging(pin, &current, std::sync::Arc::default());
    let context = Context {
        current: current.parse()?,
        target: target.into(),
        install: Ok(install.clone()),
        keys: Vec::new(),
        installs: Ok(()),
    };
    match checker.run_reporting(&context, &mut |stage| {
        if matches!(stage, baylee_update::progress::Stage::OldStagingIndex(true)) {
            eprintln!("Warning: the signed staging index is over 30 days old or undated. Check with the operator for a newer build.");
        }
        true
    }) {
        Outcome::UpToDate if !first => println!("staging: already at {current}"),
        Outcome::Staged { version, .. } => {
            if first {
                let tree = install.stage().join(NEW);
                let from = if mac { tree.join(BUNDLE) } else { tree.clone() };
                if mac {
                    ensure!(
                        Command::new("codesign")
                            .args(["--verify", "--deep", "--strict"])
                            .arg(&from)
                            .status()?
                            .success(),
                        "invalid ad hoc signature"
                    );
                }
                place(&from, destination).context("placing the first staging package")?;
                fs::remove_file(install.stage().join("staged.json"))?;
                if tree.try_exists()? {
                    fs::remove_dir_all(tree)?;
                }
            } else {
                launch::activate(install, &current)?;
            }
            println!("staging: installed {version} for {target}");
        }
        other => bail!("could not install staging for {target}: {other:?}"),
    }
    Ok(())
}

/// XDG state and applications can be on different volumes. Always
/// publish with a single rename in the destination directory.
fn place(source: &Path, destination: &Path) -> Result<()> {
    ensure!(
        fs::symlink_metadata(destination).is_err(),
        "destination already exists"
    );
    match fs::rename(source, destination) {
        Ok(()) => return Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => {}
        Err(e) => return Err(e.into()),
    }
    let temp = tempfile::tempdir_in(
        destination
            .parent()
            .context("missing installation folder")?,
    )?;
    let copy = temp.path().join("package");
    baylee_update::relocate::copy_tree(source, &copy)?;
    ensure!(
        fs::symlink_metadata(destination).is_err(),
        "destination already exists"
    );
    fs::rename(copy, destination)?;
    Ok(())
}

#[test]
fn the_first_install_cannot_overwrite_a_neighbour() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("new");
    let destination = temp.path().join("client");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("baylee-client"), b"fixture").unwrap();
    place(&source, &destination).unwrap();
    fs::create_dir(&source).unwrap();
    assert!(place(&source, &destination).is_err());
    assert_eq!(
        fs::read(destination.join("baylee-client")).unwrap(),
        b"fixture"
    );
}

/// The same day as `baylee_client_core::updating::games::HOLDS_SECS`.
/// A refused seat has timestamp zero. An unreadable record is not an all-clear.
fn seats_free(record: &serde_json::Value, now: u64) -> bool {
    record["games"].as_array().is_some_and(|games| {
        games.iter().all(|game| {
            game["at"]
                .as_u64()
                .is_some_and(|at| at == 0 || now.abs_diff(at) >= 86400)
        })
    })
}

#[test]
fn only_a_recent_seat_blocks_the_installer() {
    let seats = |at| serde_json::json!({"games":[{"at":at}]});
    assert!(!seats_free(&seats(99_999), 100_000));
    assert!(seats_free(&seats(0), 100_000));
    assert!(seats_free(&seats(1), 100_000));
    assert!(!seats_free(&serde_json::Value::Null, 100_000));
}

fn desktop(folder: &Path, harness: bool) -> Result<String> {
    let path = folder.to_str().context("non-UTF-8 desktop path")?;
    ensure!(
        !path.contains(['\n', '\r', '\\', '"', '$', '`']),
        "unsupported desktop path"
    );
    let command = path.replace('%', "%%");
    let name = if harness {
        "Baylee Staging Harness"
    } else {
        "Baylee Staging"
    };
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName={name}\nExec=\"{command}/baylee-client\" --staging\nIcon={path}/baylee-staging.png\nTerminal=false\nStartupWMClass=baylee-staging\nCategories=Game;\n"
    ))
}

#[test]
fn the_desktop_entry_has_no_link_handler() {
    let text = desktop(Path::new("/test/with spaces"), false).unwrap();
    assert!(text.contains("Exec=\"/test/with spaces/baylee-client\" --staging\n"));
    assert!(!text.contains("MimeType") && !text.contains("%u"));
    assert!(desktop(Path::new("/test/\nExec=other"), false).is_err());
    assert!(
        desktop(Path::new("/test/client-harness"), true)
            .unwrap()
            .contains("Name=Baylee Staging Harness\n")
    );
}
