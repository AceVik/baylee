//! Union of several live exports without duplicates: `NNNNNN.jsonl.gz` files that are the same
//! game (identical bytes, by SHA-256) are taken once, from the earliest export that holds them.
//!
//! ```text
//! live_union --out DIR --report FILE --export NAME=DIR [--export NAME=DIR]...
//! ```
//!
//! Exports are read in the order given. Unique files are hard-linked into `DIR` as
//! `{counter:06}.jsonl.gz`; `FILE` names every file's source export, original stem and SHA-256 and
//! counts per export how many files it held, how many were new and how many duplicated an earlier
//! one. `builds.json` and other non-record files are ignored.
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use serde_json::json;
use sha2::{Digest, Sha256};

#[derive(Parser)]
struct Args {
    /// `name=dir` of an export, earliest first.
    #[arg(long = "export", required = true)]
    exports: Vec<String>,
    /// The union directory (must not exist).
    #[arg(long)]
    out: PathBuf,
    /// The report (JSON).
    #[arg(long)]
    report: PathBuf,
}

fn sha_of(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0_u8; 1 << 16];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure!(!args.out.exists(), "{} exists", args.out.display());
    std::fs::create_dir_all(&args.out)?;
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    let mut files = Vec::new();
    let mut per_export = Vec::new();
    for spec in &args.exports {
        let (name, dir) = spec.split_once('=').with_context(|| format!("{spec}: want name=dir"))?;
        let mut stems: Vec<String> = std::fs::read_dir(dir)?
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with(".jsonl.gz"))
            .collect();
        stems.sort();
        let (mut held, mut new, mut duplicate) = (0_u64, 0_u64, 0_u64);
        for file in &stems {
            held += 1;
            let path = Path::new(dir).join(file);
            let sha = sha_of(&path)?;
            if let Some(first) = seen.get(&sha) {
                duplicate += 1;
                let _ = first;
                continue;
            }
            seen.insert(sha.clone(), name.to_owned());
            new += 1;
            let target = format!("{:06}.jsonl.gz", seen.len());
            if std::fs::hard_link(&path, args.out.join(&target)).is_err() {
                bail!("cannot link {} (same filesystem needed)", path.display());
            }
            files.push(json!({"file": target, "export": name, "stem": file, "sha256": sha}));
        }
        per_export.push(json!({"export": name, "files": held, "new": new, "duplicate_of_earlier": duplicate}));
    }
    let report = json!({"unique": seen.len(), "per_export": per_export, "files": files});
    std::fs::write(&args.report, serde_json::to_vec_pretty(&report)?)?;
    println!("{}", serde_json::to_string_pretty(&json!({"unique": seen.len(), "per_export": per_export}))?);
    Ok(())
}
