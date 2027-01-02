//! Only the builder runs this step. It signs archives before the index,
//! taking unchanged entries only from an index it signed before.
use super::{LINUX, MAC, Package, build};
use anyhow::{Context, Result, ensure};
use baylee_update::{
    sign,
    staging::{Index, Pin},
};
use std::{fs, path::Path};

pub(super) fn sign(
    out: &Path,
    path: &Path,
    version: &str,
    commit: &str,
    targets: &[&str],
) -> Result<()> {
    let key = baylee_ops::staging_key(path).map_err(|_| anyhow::anyhow!("no staging key"))?;
    println!("{}", signed(out, &key, version, commit, targets)?);
    Ok(())
}

fn signed(
    out: &Path,
    key: &sign::SigningKey,
    version: &str,
    commit: &str,
    targets: &[&str],
) -> Result<String> {
    let (number, harness) = build(version).context("invalid staging version")?;
    ensure!(!targets.is_empty(), "no client targets");
    let pin = Pin::parse(&sign::public_text(&key.verifying_key()))?;
    let mut index = Index {
        version: version.into(),
        commit: commit.into(),
        published_at: Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs(),
        ),
        packages: Vec::new(),
    };
    let previous = out.join("previous.json");
    if previous.try_exists()? {
        let old = pin.verify(&fs::read(previous)?)?;
        let (last, dev) = build(&old.version).context("invalid previous version")?;
        ensure!(last < number, "staging build number did not advance");
        // The caller supplies previous.json only for unchanged desktop inputs.
        if harness == dev {
            index.packages = old.packages;
        }
    }
    for &target in targets {
        ensure!(matches!(target, LINUX | MAC), "unknown staging target");
        let archive = out.join(Package::name(version, target));
        let bytes = fs::read(&archive).with_context(|| archive.display().to_string())?;
        index.packages.retain(|p| p.target != target);
        index
            .packages
            .push(Package::sign(version, target, &bytes, key));
    }
    Ok(serde_json::to_string(&index.sign(key)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_builder_can_add_a_mac_without_resigning_linux_or_mixing_harnesses() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let out = dir.path();
        let key = sign::SigningKey::from_bytes(&[38; 32]);
        let pin = Pin::parse(&sign::public_text(&key.verifying_key()))?;
        let commit = "b".repeat(40);
        let publish = |stamp, target, data: &[u8]| -> Result<Index> {
            fs::write(out.join(Package::name(stamp, target)), data)?;
            let text = signed(out, &key, stamp, &commit, &[target])?;
            fs::write(out.join("previous.json"), &text)?;
            Ok(pin.verify(text.as_bytes())?)
        };
        let first = publish("0.0.0-staging.41", LINUX, b"linux")?;
        assert!(first.published_at.is_some_and(|at| at > 0));
        fs::remove_file(out.join(&first.packages[0].file))?;
        let next = publish("0.0.0-staging.42", MAC, b"mac")?;
        assert_eq!(first.package(LINUX), next.package(LINUX));
        let package = next.package(MAC).unwrap();
        assert!(sign::verify(b"mac", package.signature.as_bytes(), &[key.verifying_key()]).is_ok());
        assert!(sign::verify(b"mac", package.signature.as_bytes(), &sign::trusted_keys()).is_err());
        let film = publish("0.0.0-staging.43.dev-control", LINUX, b"film")?;
        assert!(film.package(MAC).is_none());
        assert!(publish("0.0.0-staging.42", MAC, b"mac").is_err());
        Ok(())
    }

    #[test]
    fn staging_has_its_own_name_and_no_scheme() {
        let words = Default::default();
        let plist = super::super::info_plist("baylee-client", "0.0.0-staging.2", &words, true);
        assert!(plist.contains("local.baylee.staging") && plist.contains("Baylee Staging"));
        assert!(!plist.contains("CFBundleURL"));
        let film =
            super::super::info_plist("baylee-client", "0.0.0-staging.2.dev-control", &words, true);
        assert!(
            film.contains("local.baylee.staging.harness")
                && film.contains("Baylee Staging Harness")
        );
        assert!(
            super::super::info_plist("baylee-client", "1.0.0", &words, false)
                .contains("CFBundleURLTypes")
        );
    }

    #[test]
    fn linux_package_contains_its_own_launcher_icon_and_stamp() {
        let dir = tempfile::tempdir().unwrap();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        for name in [
            "baylee-client",
            "baylee-launch",
            "baylee-engine-local",
            "baylee-seat",
            "baylee-party",
        ] {
            fs::write(dir.path().join(name), name).unwrap();
        }
        let version = "0.0.0-staging.2.dev-control";
        let out = dir.path().join("packages");
        let archive = super::super::pack(root, dir.path(), LINUX, version, &out, true).unwrap();
        assert_eq!(archive, out.join(Package::name(version, LINUX)));
        let tree = out.join(format!("baylee-staging-{version}-{LINUX}"));
        assert_eq!(
            fs::read_to_string(tree.join("baylee-client")).unwrap(),
            "baylee-launch"
        );
        assert_eq!(
            fs::read_to_string(tree.join("staging-version")).unwrap(),
            version
        );
        assert!(tree.join("baylee-staging.png").is_file());
    }
}
