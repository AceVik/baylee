//! One deck manifest over every format of a live-deck directory, with the
//! accounts' own decks as training decks: what a training conversion's deck
//! guard (`convert4 --train-manifest`) reads live games against.
//!
//! Each format's manifest keeps its decks and their splits. The runner deck
//! `runner-decks/baylee2-FORMAT.txt` and every `instance-decks/inst-*-FORMAT.txt`
//! (the decks of the live Baylee AI instances) are added as `train`.
//!
//! ```text
//! live_manifest4 --live-decks live-decks-DATE --out manifest.combined.local.json
//! ```

// Looks cards up, so this program holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};
use clap::Parser;
use serde_json::{Value, json};

/// The formats of a live-deck directory, by directory name.
const FORMATS: [&str; 3] = ["standard", "highlander", "commander"];

#[derive(Parser)]
#[command(about = "One deck manifest over every live format, with the accounts' decks as train")]
struct Args {
    #[arg(long)]
    live_decks: PathBuf,
    /// The manifest file's name in each format's directory.
    #[arg(long, default_value = "manifest.playable-8db69ee57b.represented.json")]
    manifest_name: String,
    /// Written once; an existing file is never replaced.
    #[arg(long)]
    out: PathBuf,
}

fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_slice(&std::fs::read(path).with_context(|| path.display().to_string())?)
        .with_context(|| path.display().to_string())
}

/// A deck file of an account, as a `train` entry of `format`.
fn account_deck(id: &str, path: &Path, format: &Value, rated_format: &str) -> Result<Value> {
    Ok(
        json!({"id": id, "path": path, "sha256": baylee_train_ops::files::sha256(path)?,
        "format": format, "rated_format": rated_format, "split": "train"}),
    )
}

/// The decks of one format: the manifest's, then the runner's and the instances'.
fn format_decks(live: &Path, name: &str, rated: &str, manifest: &Value) -> Result<Vec<Value>> {
    let mut decks = manifest["decks"]
        .as_array()
        .cloned()
        .filter(|decks| !decks.is_empty())
        .with_context(|| format!("{name}: a manifest without decks"))?;
    let format = decks[0]["format"].clone();
    decks.push(account_deck(
        &format!("baylee2-{name}"),
        &live.join(format!("runner-decks/baylee2-{name}.txt")),
        &format,
        rated,
    )?);
    let suffix = format!("-{name}.txt");
    let mut instances: Vec<PathBuf> = std::fs::read_dir(live.join("instance-decks"))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<_>>()?;
    instances.retain(|path| {
        path.file_name()
            .and_then(|file| file.to_str())
            .is_some_and(|file| file.starts_with("inst-") && file.ends_with(&suffix))
    });
    instances.sort();
    for path in instances {
        let file = path
            .file_name()
            .and_then(|file| file.to_str())
            .unwrap_or("");
        decks.push(account_deck(
            file.trim_end_matches(".txt"),
            &path,
            &format,
            rated,
        )?);
    }
    Ok(decks)
}

/// The combined manifest of the formats' manifests, in `FORMATS` order.
///
/// # Errors
/// An unreadable manifest or deck file, or two decks of one key.
fn combine(live: &Path, manifest_name: &str) -> Result<Value> {
    let mut combined: Option<Value> = None;
    let mut decks: Vec<Value> = Vec::new();
    for name in FORMATS {
        let manifest = read_json(&live.join(name).join(manifest_name))?;
        decks.extend(format_decks(live, name, name, &manifest)?);
        combined.get_or_insert(manifest);
    }
    let mut ids: Vec<&str> = decks
        .iter()
        .filter_map(|deck| deck["id"].as_str())
        .collect();
    ids.sort_unstable();
    if let Some([key, _]) = ids.windows(2).find(|pair| pair[0] == pair[1]) {
        bail!("two decks are keyed {key}");
    }
    let mut combined = combined.context("no formats")?;
    combined["decks"] = Value::Array(decks);
    combined["variant"] = json!("combined-3fmt-acct");
    Ok(combined)
}

fn main() -> Result<()> {
    let args = Args::parse();
    // Deck paths are written absolute: the guard reads them from any directory.
    let live = std::fs::canonicalize(&args.live_decks)
        .with_context(|| args.live_decks.display().to_string())?;
    let manifest = combine(&live, &args.manifest_name)?;
    let bytes = serde_json::to_vec_pretty(&manifest)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args.out)
        .with_context(|| format!("{} exists or cannot be written", args.out.display()))?;
    std::io::Write::write_all(&mut file, &bytes)?;
    let count = |split: &str| {
        manifest["decks"].as_array().map_or(0, |decks| {
            decks.iter().filter(|deck| deck["split"] == split).count()
        })
    };
    println!(
        "{}: {} decks, {} train, {} test, {} other",
        args.out.display(),
        manifest["decks"].as_array().map_or(0, Vec::len),
        count("train"),
        count("test"),
        manifest["decks"].as_array().map_or(0, Vec::len) - count("train") - count("test"),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A live-deck directory of two-deck manifests per format: the splits
    /// stay, and the runner and instance decks of the format join as train.
    #[test]
    fn account_decks_join_as_train_and_splits_stay() {
        let dir = tempfile::tempdir().unwrap();
        let live = dir.path();
        std::fs::create_dir_all(live.join("runner-decks")).unwrap();
        std::fs::create_dir_all(live.join("instance-decks")).unwrap();
        for name in FORMATS {
            std::fs::create_dir_all(live.join(name)).unwrap();
            let decks = json!([
                {"id": format!("{name}-a"), "path": "a.txt", "split": "train", "format": "constructed"},
                {"id": format!("{name}-b"), "path": "b.txt", "split": "test", "format": "constructed"},
            ]);
            std::fs::write(
                live.join(name).join("m.json"),
                json!({"variant": "x", "decks": decks}).to_string(),
            )
            .unwrap();
            std::fs::write(live.join(format!("runner-decks/baylee2-{name}.txt")), name).unwrap();
        }
        std::fs::write(live.join("instance-decks/inst-red-standard.txt"), "red").unwrap();
        std::fs::write(live.join("instance-decks/inst-other-commander.txt"), "o").unwrap();

        let combined = combine(live, "m.json").unwrap();
        assert_eq!(combined["variant"], "combined-3fmt-acct");
        let split = |id: &str| {
            combined["decks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|deck| deck["id"] == id)
                .map(|deck| deck["split"].as_str().unwrap().to_owned())
        };
        assert_eq!(split("highlander-b").as_deref(), Some("test"));
        assert_eq!(split("baylee2-commander").as_deref(), Some("train"));
        assert_eq!(split("inst-red-standard").as_deref(), Some("train"));
        assert_eq!(split("inst-other-commander").as_deref(), Some("train"));
        // 2 per format + runner each + 2 instances.
        assert_eq!(combined["decks"].as_array().unwrap().len(), 6 + 3 + 2);
    }

    #[test]
    fn a_format_without_decks_is_refused() {
        assert!(
            format_decks(
                Path::new("/nonexistent"),
                "standard",
                "standard",
                &json!({"decks": []})
            )
            .is_err()
        );
    }
}
