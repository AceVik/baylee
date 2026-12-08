//! Baylee's copy of Central's `ops/grants.sql` must be the pinned revision's
//! file, byte for byte. The gateway's Central fixtures, `baylee-dev-provision`
//! and `cargo dev stack --central` apply it to the runtime role. A Central
//! migration that adds a table adds its grant there. A stale copy leaves the
//! role without it, and Central's startup check refuses the store
//! (`Unavailable` in `e2e_central`, as after the pin to Central's MCP account
//! grants on 08.12.2026).
use crate::run::{self, Steps, cargo_with};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The workspace's copy, relative to the repository root.
pub(crate) const COPY: &str = "crates/baylee-gateway/tests/central/runtime-grants.sql";
const CENTRAL: &str = "git+https://github.com/AceVik/baylee-central.git";

/// Compares the copy with the pinned checkout's file.
pub(super) fn check(steps: &mut Steps) {
    let checked = (|| -> Result<()> {
        let output = run::captured(&mut cargo_with([
            "metadata",
            "--locked",
            "--format-version",
            "1",
        ]))
        .context("could not run cargo metadata")?;
        ensure!(
            output.status.success(),
            "cargo metadata failed: {}",
            run::tail(&run::text(&output), 8)
        );
        let pinned = pinned_grants(&serde_json::from_slice(&output.stdout)?)?;
        let central = std::fs::read(&pinned)
            .with_context(|| format!("could not read {}", pinned.display()))?;
        let copy = std::fs::read(COPY).with_context(|| format!("could not read {COPY}"))?;
        same(&central, &copy)
    })();
    match &checked {
        Ok(()) => println!("STEP central-grants ok (the pinned Central's ops/grants.sql)"),
        Err(error) => println!("STEP central-grants FAILED: {error:#}"),
    }
    steps.record(checked.is_ok());
}

/// `ops/grants.sql` in cargo's checkout of the pinned Central revision.
fn pinned_grants(metadata: &Value) -> Result<PathBuf> {
    let manifest = metadata["packages"]
        .as_array()
        .context("missing cargo packages")?
        .iter()
        .find(|package| {
            package["name"].as_str() == Some("central-postgres")
                && package["source"]
                    .as_str()
                    .is_some_and(|source| source.starts_with(CENTRAL))
        })
        .and_then(|package| package["manifest_path"].as_str())
        .context("the pinned central-postgres is missing from the graph")?;
    // <checkout>/crates/central-postgres/Cargo.toml
    let root = Path::new(manifest)
        .ancestors()
        .nth(3)
        .context("unexpected central-postgres manifest path")?;
    Ok(root.join("ops/grants.sql"))
}

fn same(central: &[u8], copy: &[u8]) -> Result<()> {
    if central == copy {
        return Ok(());
    }
    let (central, copy) = (
        String::from_utf8_lossy(central),
        String::from_utf8_lossy(copy),
    );
    let line = central
        .lines()
        .zip(copy.lines())
        .position(|(theirs, ours)| theirs != ours)
        .unwrap_or_else(|| central.lines().count().min(copy.lines().count()));
    bail!(
        "{COPY} differs from the pinned Central's ops/grants.sql at line {}; copy that file",
        line + 1
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_copy_without_a_new_tables_grant_is_refused_at_its_line() {
        let central = b"GRANT USAGE ON SCHEMA s TO r;\nGRANT SELECT ON s.a TO r;\nGRANT SELECT ON s.b TO r;\n";
        let stale = b"GRANT USAGE ON SCHEMA s TO r;\nGRANT SELECT ON s.a TO r;\n";
        let changed = b"GRANT USAGE ON SCHEMA s TO r;\nGRANT INSERT ON s.a TO r;\nGRANT SELECT ON s.b TO r;\n";
        assert!(same(central, central).is_ok());
        let missing = same(central, stale).unwrap_err().to_string();
        assert!(missing.contains("at line 3"), "{missing}");
        let edited = same(central, changed).unwrap_err().to_string();
        assert!(edited.contains("at line 2"), "{edited}");
    }

    #[test]
    fn the_pinned_file_is_found_in_central_postgres_checkout() {
        let metadata = json!({"packages": [
            {
                "name": "central-postgres",
                "source": "registry+https://github.com/rust-lang/crates.io-index",
                "manifest_path": "/registry/central-postgres-0.1.0/Cargo.toml"
            },
            {
                "name": "central-postgres",
                "source": format!("{CENTRAL}?rev=abc#abc"),
                "manifest_path": "/git/checkouts/baylee-central-1/abc/crates/central-postgres/Cargo.toml"
            }
        ]});
        assert_eq!(
            pinned_grants(&metadata).unwrap(),
            Path::new("/git/checkouts/baylee-central-1/abc/ops/grants.sql")
        );
        assert!(pinned_grants(&json!({"packages": []})).is_err());
    }
}
