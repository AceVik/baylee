//! The private output directory and the build record beside each package.
use super::{Platform, VERSION};
use anyhow::{Context, Result, ensure};
use baylee_pgo::ClientBuild;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

pub(super) fn default_directory() -> Result<PathBuf> {
    std::env::home_dir()
        .map(|home| home.join(".local/share/baylee/mobile-release"))
        .context("no home directory")
}

pub(super) fn private_directory(path: &Path, root: &Path) -> Result<PathBuf> {
    ensure!(path.is_absolute(), "use an absolute output directory");
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(true).create(path)?;
    let dir = path.canonicalize()?;
    ensure!(
        !dir.starts_with(root),
        "choose a private directory outside the checkout"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(
            dir.metadata()?.permissions().mode() & 0o777 == 0o700,
            "mobile output must be owner-only (0700)"
        );
    }
    Ok(dir)
}

pub(super) fn digest(path: &Path) -> Result<String> {
    use std::fmt::Write as _;
    let mut hash = Sha256::new();
    let mut reader = fs::File::open(path)?;
    let mut buffer = [0; 16384];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hash.update(&buffer[..read]);
    }
    let mut hex = String::with_capacity(64);
    for byte in hash.finalize() {
        write!(&mut hex, "{byte:02x}")?;
    }
    Ok(hex)
}

fn check_execution(summary: &str) -> Result<()> {
    let maximum = summary
        .lines()
        .find_map(|s| s.strip_prefix("Maximum function count: "))
        .and_then(|v| v.trim().parse::<u64>().ok());
    ensure!(
        maximum.is_some_and(|count| count > 0),
        "no recorded execution in device profile"
    );
    Ok(())
}

pub(super) fn merge(tool: &Path, raw: &Path, merged: &Path) -> Result<()> {
    ensure!(
        raw.is_file() && raw.metadata()?.len() > 0,
        "device wrote no profile"
    );
    let command = || {
        let mut cmd = Command::new(tool);
        cmd.env_remove("BAYLEE_ANDROID_STORE_PASSWORD")
            .env_remove("BAYLEE_ANDROID_KEY_PASSWORD");
        cmd
    };
    let status = command()
        .args(["merge", "-o"])
        .arg(merged)
        .arg(raw)
        .status()?;
    ensure!(status.success(), "merging device counts failed");
    let output = command().arg("show").arg(merged).output()?;
    ensure!(output.status.success(), "cannot inspect merged profile");
    check_execution(&String::from_utf8_lossy(&output.stdout))
}

pub(super) fn record(
    platform: Platform,
    commit: &str,
    app: &Path,
    build: &ClientBuild,
) -> Result<()> {
    let name = platform.name();
    let bytes = app.metadata()?.len();
    ensure!(bytes > 0, "empty mobile package");
    let entry = serde_json::json!({
        "schema": 2, "platform": name, "version": VERSION,
        "build": super::build_number()?, "commit": commit, "bytes": bytes,
        "sha256": digest(app)?, "profile_sha256": digest(&build.profile)?,
        "functions": build.functions, "unmatched": build.unmatched,
    });
    let parent = app.parent().context("missing package directory")?;
    write(&parent.join(record_name(name, commit)), &entry)
}

pub(super) fn record_name(platform: &str, commit: &str) -> String {
    format!("mobile-{platform}-{commit}.json")
}

pub(super) fn write(path: &Path, record: &serde_json::Value) -> Result<()> {
    fs::write(path, serde_json::to_vec_pretty(record)?)?;
    Ok(())
}

/// Moves a finished directory to its place, never over an earlier one.
pub(super) fn publish(staged: tempfile::TempDir, place: &Path) -> Result<()> {
    fs::create_dir_all(place.parent().context("missing parent")?)?;
    ensure!(
        !place.try_exists()?,
        "there is a build already in {}",
        place.display()
    );
    fs::rename(staged.keep(), place)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instrumentation_alone_does_not_count_as_training() {
        assert!(check_execution("Total functions: 100000").is_err());
        assert!(check_execution("Maximum function count: 0").is_err());
        assert!(check_execution("Maximum function count: 10\n").is_ok());
    }

    #[test]
    fn signed_package_digest_is_lowercase_sha256() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("package");
        fs::write(&file, b"abc").unwrap();
        assert_eq!(
            digest(&file).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
