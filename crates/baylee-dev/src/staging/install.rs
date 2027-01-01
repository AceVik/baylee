//! First install from the same signed index, into this user's own folders.
//! Subsequent runs use the launcher's ordinary generations.
use anyhow::{Context as _, Result, bail, ensure};
use baylee_update::{
    apply::Install,
    check::{Checker, Context, Outcome},
    launch,
    plan::{NEW, Os},
    staging::{self, BUNDLE, FIRST, LINUX, MAC, Pin},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub(super) fn open(pin: Pin) -> Result<i32> {
    let home = std::env::home_dir().context("no home folder")?;
    let (target, os, parent) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => (MAC, Os::MacOs, home.join("Applications")),
        ("linux", "x86_64") => (LINUX, Os::Linux, data(&home).join(staging::FOLDER)),
        _ => bail!("staging packages are for Apple Silicon and Linux x86-64"),
    };
    fs::create_dir_all(&parent)?;
    let parent = fs::canonicalize(parent)?;
    let mac = target == MAC;
    let destination = parent.join(if mac { BUNDLE } else { "client" });
    let base = if mac { parent } else { destination.clone() };
    let program = if mac { BUNDLE } else { "baylee-client" };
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
        ensure!(
            !public.try_exists()? || Pin::parse(&fs::read_to_string(&public)?)? == pin,
            "the installed staging public key differs"
        );
        fetch(&install, target, &destination, pin)?;
        if !public.try_exists()? {
            let temp = public.with_extension("tmp");
            fs::write(&temp, pin.text())?;
            fs::rename(temp, public)?;
        }
        if !mac {
            let apps = data(&home).join("applications");
            fs::create_dir_all(&apps)?;
            let temp = apps.join(".baylee-staging.tmp");
            fs::write(&temp, desktop(&destination)?)?;
            fs::rename(temp, apps.join("baylee-staging.desktop"))?;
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

fn fetch(install: &Install, target: &str, destination: &Path, pin: Pin) -> Result<()> {
    let mac = target == MAC;
    let first = !destination.try_exists()?;
    let mut current = FIRST.to_owned();
    if !first {
        let stamp = if mac {
            "Contents/Resources/staging-version"
        } else {
            "staging-version"
        };
        current = fs::read_to_string(destination.join(stamp))
            .context("the destination is not a staging installation")?;
        ensure!(
            staging::build(&current).is_some(),
            "invalid staging installation"
        );
        let folder = if mac { &install.base } else { destination };
        tempfile::NamedTempFile::new_in(folder).context("the installation is read-only")?;
        if let Some(selected) = launch::selected_version(install)?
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
    match checker.run(&context) {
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

fn desktop(folder: &Path) -> Result<String> {
    let path = folder.to_str().context("non-UTF-8 desktop path")?;
    ensure!(
        !path.contains(['\n', '\r', '\\', '"', '$', '`']),
        "unsupported desktop path"
    );
    let command = path.replace('%', "%%");
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName=Baylee Staging\nExec=\"{command}/baylee-client\" --staging\nIcon={path}/baylee-staging.png\nTerminal=false\nStartupWMClass=baylee-staging\nCategories=Game;\n"
    ))
}

#[test]
fn the_desktop_entry_has_no_link_handler() {
    let text = desktop(Path::new("/test/with spaces")).unwrap();
    assert!(text.contains("Exec=\"/test/with spaces/baylee-client\" --staging\n"));
    assert!(!text.contains("MimeType") && !text.contains("%u"));
    assert!(desktop(Path::new("/test/\nExec=other")).is_err());
}
