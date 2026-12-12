//! `cargo tools stream-pack`: cut a converted training dataset (as the H2/M2 trainer reads it) into shards
//! a Colab runtime can stream ("start fast, stream the rest").
//!
//! Input: a dataset directory (`meta.json`, `train/`, `val/`, `ready/`, the shared tables) and the H2 pilot plan.
//! A game (one `.bst4` file, both seats) is the unit; its frames, weights and targets are never touched, so the
//! sample weights are preserved exactly (the shard holds the very bytes of the input file).
//!
//! Output (`--out`):
//! - `common.tar`: the shared tables, a `meta.json` without shard lists, and `plan.json` (the plan of the packed games);
//! - `val.tar`: the validation games, one shard;
//! - `train-000.tar`: the starter shard (about `--starter-fraction` of the training bytes), then `train-001.tar` ...
//!   of about `--shard-bytes` each. Each is a seeded, stratified random sample: the games of every stratum
//!   (format x the seats' pilot classes) are shuffled with a seed derived from `--seed` and the stratum, laid on a cyclic
//!   byte scale and cut at the shard borders, so each shard holds its share of every stratum, up to one game;
//! - `manifest.json`: order, sizes, sha256 and the counts per format and class of every shard.
//!
//! Every game lands in exactly one training shard. The tar entries are `train/game-N.bst4` and `ready/game-N.json`
//! (`val/` for the validation shard), with fixed owner, mode and time, so equal input and seed give equal bytes.
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// The manifest format the trainer (`training4/stream.py`) and the fetcher read.
pub const MANIFEST_VERSION: u32 = 1;

/// Files every format shares; copied into `common.tar` when present.
const SHARED: [&str; 7] = [
    "card_abilities.bin",
    "card_dsl.bin",
    "card_dsl_back.bin",
    "card_structure.json",
    "dataset_header.json",
    "token_dsl.bin",
    "rejected-games.json",
];

#[derive(Parser)]
#[command(
    name = "stream-pack",
    about = "Cut a training dataset into stratified, checksummed shards for streaming"
)]
struct Args {
    /// Converted dataset (`meta.json`, `train/`, `val/`, `ready/`).
    #[arg(long)]
    data: PathBuf,
    /// H2 pilot plan of that dataset (`h2-plan.json`).
    #[arg(long)]
    plan: PathBuf,
    /// Output directory (created; must be empty or absent).
    #[arg(long)]
    out: PathBuf,
    /// Keep only this format (`deal.format` of the ready markers); default all.
    #[arg(long)]
    format: Option<String>,
    /// Seed of the shuffle.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Target size of a training shard in bytes.
    #[arg(long, default_value_t = 256 << 20)]
    shard_bytes: u64,
    /// Share of the training bytes in the starter shard.
    #[arg(long, default_value_t = 0.015)]
    starter_fraction: f64,
}

pub(super) fn run(_root: &Path, args: &[String]) -> Result<()> {
    let args = Args::try_parse_from(
        std::iter::once("stream-pack".to_owned()).chain(args.iter().cloned()),
    )?;
    let manifest = pack(&Options {
        data: &args.data,
        plan: &args.plan,
        out: &args.out,
        format: args.format.as_deref(),
        seed: args.seed,
        shard_bytes: args.shard_bytes,
        starter_fraction: args.starter_fraction,
    })?;
    let shards = manifest["train"].as_array().map_or(0, Vec::len);
    println!(
        "packed {} train games in {shards} shards (starter first), {} val games, into {}",
        manifest["totals"]["train"]["games"],
        manifest["totals"]["val"]["games"],
        args.out.display()
    );
    Ok(())
}

/// What `pack` needs; the tests build it without the command line.
pub struct Options<'a> {
    /// Dataset directory.
    pub data: &'a Path,
    /// Pilot plan.
    pub plan: &'a Path,
    /// Output directory.
    pub out: &'a Path,
    /// Format filter.
    pub format: Option<&'a str>,
    /// Shuffle seed.
    pub seed: u64,
    /// Target shard size in bytes.
    pub shard_bytes: u64,
    /// Starter share of the training bytes.
    pub starter_fraction: f64,
}

struct Game {
    id: u32,
    size: u64,
    frames: u64,
    format: String,
    pilots: Vec<usize>,
    scale: f64,
    marker: PathBuf,
    shard: PathBuf,
}

impl Game {
    fn stratum(&self) -> String {
        let mut pilots = self.pilots.clone();
        pilots.sort_unstable();
        format!(
            "{}|{}",
            self.format,
            pilots
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
    }
}

/// splitmix64: small, fixed and seedable; the packer's whole randomness.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        ((u128::from(self.next()) * n as u128) >> 64) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xCBF2_9CE4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3)
    })
}

fn read_json(path: &Path) -> Result<Value> {
    serde_json::from_slice(&fs::read(path).with_context(|| path.display().to_string())?)
        .with_context(|| path.display().to_string())
}

fn game_id(name: &str) -> Result<u32> {
    name.trim_start_matches("game-")
        .trim_end_matches(".bst4")
        .parse()
        .with_context(|| format!("shard name {name}"))
}

fn class_name(plan: &Value, index: usize) -> String {
    plan["classes"]
        .as_array()
        .and_then(|c| c.get(index))
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned()
}

/// The games of one split that pass the filter, with their plan entry.
fn games_of(opts: &Options, meta: &Value, plan: &Value, split: &str) -> Result<Vec<Game>> {
    let key = if split == "train" {
        "train_shards"
    } else {
        "val_shards"
    };
    let want = opts.format.map(str::to_lowercase);
    let mut out = Vec::new();
    for name in meta[key].as_array().with_context(|| key.to_owned())? {
        let name = name.as_str().context("shard name")?;
        let id = game_id(name)?;
        let marker = opts.data.join("ready").join(format!("game-{id:06}.json"));
        let m = read_json(&marker)?;
        ensure!(
            m["split"].as_str() == Some(split),
            "game {id}: marker split differs from the shard list"
        );
        let format = m["deal"]["format"]
            .as_str()
            .context("marker deal.format")?
            .to_lowercase();
        if want.as_ref().is_some_and(|w| *w != format) {
            continue;
        }
        let line = plan["games"]
            .get(id.to_string())
            .with_context(|| format!("game {id} is not in the pilot plan"))?;
        ensure!(
            line["split"].as_str() == Some(split),
            "game {id} is {} in the plan, {split} in the data",
            line["split"]
        );
        let pilots = line["pilots"]
            .as_array()
            .context("plan pilots")?
            .iter()
            .map(|p| p.as_u64().map(|p| p as usize))
            .collect::<Option<Vec<_>>>()
            .context("pilot index")?;
        let shard = opts.data.join(split).join(name);
        out.push(Game {
            id,
            size: fs::metadata(&shard)
                .with_context(|| shard.display().to_string())?
                .len(),
            frames: m["steps"].as_u64().context("marker steps")?,
            format,
            pilots,
            scale: line["scale"].as_f64().context("plan scale")?,
            marker,
            shard,
        });
    }
    out.sort_by_key(|g| g.id);
    ensure!(
        out.windows(2).all(|w| w[0].id != w[1].id),
        "a game is listed twice"
    );
    Ok(out)
}

/// Shard border positions on [0, 1]: the starter, then equal parts of the rest.
fn borders(total_bytes: u64, shard_bytes: u64, starter_fraction: f64) -> Vec<f64> {
    let starter = if starter_fraction > 0.0 {
        starter_fraction.min(0.5)
    } else {
        0.0
    };
    let rest = (total_bytes as f64 * (1.0 - starter)) / shard_bytes.max(1) as f64;
    let parts = (rest.ceil() as usize).max(1);
    let mut b = vec![0.0];
    if starter > 0.0 {
        b.push(starter);
    }
    for k in 1..=parts {
        b.push(starter + (1.0 - starter) * k as f64 / parts as f64);
    }
    *b.last_mut().unwrap() = 1.0;
    b
}

/// Which train shard holds each game (index into `games`): stratified, seeded, deterministic.
fn assign(games: &[Game], seed: u64, borders: &[f64]) -> Vec<usize> {
    let mut strata: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, g) in games.iter().enumerate() {
        strata.entry(g.stratum()).or_default().push(i);
    }
    let mut shard_of = vec![0; games.len()];
    for (key, mut members) in strata {
        let mut rng = Rng(seed ^ fnv(&key));
        rng.shuffle(&mut members);
        let shift = rng.unit();
        let total: u64 = members.iter().map(|&i| games[i].size).sum();
        let mut before = 0u64;
        for &i in &members {
            let mid = (before as f64 + games[i].size as f64 / 2.0) / total as f64;
            let pos = (mid + shift).fract();
            shard_of[i] = borders
                .windows(2)
                .position(|w| pos >= w[0] && pos < w[1])
                .unwrap_or(borders.len() - 2);
            before += games[i].size;
        }
    }
    shard_of
}

/// A writer that hashes and counts what passes through.
struct Hashing<W: Write> {
    inner: W,
    hash: Sha256,
    bytes: u64,
}

impl<W: Write> Write for Hashing<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.hash.update(&buf[..n]);
        self.bytes += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

fn header(path: &str, size: u64) -> tar::Header {
    let mut h = tar::Header::new_gnu();
    h.set_path(path).expect("short path");
    h.set_size(size);
    h.set_mode(0o644);
    h.set_uid(0);
    h.set_gid(0);
    h.set_mtime(0);
    h.set_entry_type(tar::EntryType::Regular);
    h.set_cksum();
    h
}

/// Write a tar of `files` (archive path, source) and `blobs` (archive path, bytes) atomically; returns (size, sha256).
fn write_tar(
    dir: &Path,
    name: &str,
    files: &[(String, PathBuf)],
    blobs: &[(String, Vec<u8>)],
) -> Result<(u64, String)> {
    let part = dir.join(format!(".{name}.part"));
    let mut builder = tar::Builder::new(Hashing {
        inner: BufWriter::with_capacity(1 << 20, File::create(&part)?),
        hash: Sha256::new(),
        bytes: 0,
    });
    for (path, bytes) in blobs {
        builder.append(&header(path, bytes.len() as u64), bytes.as_slice())?;
    }
    for (path, source) in files {
        let f = File::open(source).with_context(|| source.display().to_string())?;
        builder.append(&header(path, f.metadata()?.len()), f)?;
    }
    let mut w = builder.into_inner()?;
    w.flush()?;
    w.inner.get_ref().sync_all()?;
    let (size, sha) = (w.bytes, hex(&w.hash.finalize()));
    fs::rename(&part, dir.join(name))?;
    Ok((size, sha))
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Counts of a group of games: games, frames, bytes, per format and per format/class (one per seat trajectory, with the scale sum).
fn counts(games: &[&Game], plan: &Value) -> Value {
    let mut by_format: BTreeMap<String, [u64; 3]> = BTreeMap::new();
    let mut by_class: BTreeMap<String, (u64, f64)> = BTreeMap::new();
    for g in games {
        let f = by_format.entry(g.format.clone()).or_default();
        f[0] += 1;
        f[1] += g.frames;
        f[2] += g.size;
        for &p in &g.pilots {
            let c = by_class
                .entry(format!("{}/{}", g.format, class_name(plan, p)))
                .or_default();
            c.0 += 1;
            c.1 += g.scale;
        }
    }
    json!({
        "games": games.len(),
        "frames": games.iter().map(|g| g.frames).sum::<u64>(),
        "bytes": games.iter().map(|g| g.size).sum::<u64>(),
        "by_format": by_format.into_iter().map(|(k, v)| (k, json!({"games": v[0], "frames": v[1], "bytes": v[2]}))).collect::<serde_json::Map<_, _>>(),
        "by_class": by_class.into_iter().map(|(k, v)| (k, json!({"trajectories": v.0, "scale_sum": v.1}))).collect::<serde_json::Map<_, _>>(),
    })
}

fn tar_entries(games: &[&Game], split: &str) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    for g in games {
        files.push((format!("{split}/game-{:06}.bst4", g.id), g.shard.clone()));
        files.push((format!("ready/game-{:06}.json", g.id), g.marker.clone()));
    }
    files
}

/// Pack `opts.data` into `opts.out`; returns the manifest that was written.
pub fn pack(opts: &Options) -> Result<Value> {
    ensure!(
        opts.starter_fraction >= 0.0 && opts.starter_fraction < 1.0,
        "starter fraction must be in [0, 1)"
    );
    if opts.out.exists() {
        ensure!(
            fs::read_dir(opts.out)?.next().is_none(),
            "{} is not empty",
            opts.out.display()
        );
    }
    fs::create_dir_all(opts.out)?;
    let mut meta = read_json(&opts.data.join("meta.json"))?;
    let mut plan = read_json(opts.plan)?;
    let train = games_of(opts, &meta, &plan, "train")?;
    let val = games_of(opts, &meta, &plan, "val")?;
    if train.is_empty() || val.is_empty() {
        bail!("no train or no val game after the format filter");
    }
    let total: u64 = train.iter().map(|g| g.size).sum();
    let borders = borders(total, opts.shard_bytes, opts.starter_fraction);
    let shard_of = assign(&train, opts.seed, &borders);
    let n_shards = borders.len() - 1;
    let mut members: Vec<Vec<&Game>> = vec![Vec::new(); n_shards];
    for (g, &s) in train.iter().zip(&shard_of) {
        members[s].push(g);
    }
    // A shard must not be empty (tiny datasets): drop empty ones, keeping the order.
    members.retain(|m| !m.is_empty());

    let mut entries = Vec::new();
    for (index, games) in members.iter().enumerate() {
        let name = format!("train-{index:03}.tar");
        let (size, sha256) = write_tar(opts.out, &name, &tar_entries(games, "train"), &[])?;
        let mut e = counts(games, &plan);
        let o = e.as_object_mut().unwrap();
        o.insert("index".into(), json!(index));
        o.insert("file".into(), json!(name));
        o.insert("size".into(), json!(size));
        o.insert("sha256".into(), json!(sha256));
        o.insert(
            "starter".into(),
            json!(index == 0 && opts.starter_fraction > 0.0),
        );
        entries.push(e);
    }
    let val_refs: Vec<&Game> = val.iter().collect();
    let (size, sha256) = write_tar(opts.out, "val.tar", &tar_entries(&val_refs, "val"), &[])?;
    let mut val_entry = counts(&val_refs, &plan);
    let o = val_entry.as_object_mut().unwrap();
    o.insert("file".into(), json!("val.tar"));
    o.insert("size".into(), json!(size));
    o.insert("sha256".into(), json!(sha256));

    // Common: shared tables, meta without the shard lists, the plan of the packed games.
    let kept: BTreeSet<String> = train.iter().chain(&val).map(|g| g.id.to_string()).collect();
    plan["games"]
        .as_object_mut()
        .context("plan games")?
        .retain(|id, _| kept.contains(id));
    plan["report"] = json!({"packed_from": opts.plan.display().to_string(), "format": opts.format, "games": kept.len()});
    let steps = |gs: &[Game]| gs.iter().map(|g| g.frames).sum::<u64>();
    let meta_obj = meta.as_object_mut().context("meta")?;
    meta_obj.insert("train_shards".into(), json!([]));
    meta_obj.insert("val_shards".into(), json!([]));
    meta_obj.insert("train_steps".into(), json!(steps(&train)));
    meta_obj.insert("val_steps".into(), json!(steps(&val)));
    meta_obj.insert("games_converted".into(), json!(kept.len()));
    meta_obj.insert(
        "stream".into(),
        json!({"seed": opts.seed, "format": opts.format}),
    );
    if opts.format.is_some() {
        for key in ["live_bc_weight_sum", "live_bc_weighted_decisions"] {
            meta_obj.remove(key);
        }
    }
    let mut blobs = vec![
        ("meta.json".to_owned(), serde_json::to_vec_pretty(&meta)?),
        ("plan.json".to_owned(), serde_json::to_vec(&plan)?),
    ];
    let mut files = Vec::new();
    for name in SHARED {
        if opts.data.join(name).exists() {
            files.push((name.to_owned(), opts.data.join(name)));
        }
    }
    blobs.sort();
    let (size, sha256) = write_tar(opts.out, "common.tar", &files, &blobs)?;

    let train_refs: Vec<&Game> = train.iter().collect();
    let manifest = json!({
        "version": MANIFEST_VERSION,
        "seed": opts.seed,
        "format": opts.format,
        "classes": plan["classes"],
        "common": {"file": "common.tar", "size": size, "sha256": sha256},
        "val": val_entry,
        "train": entries,
        "totals": {"train": counts(&train_refs, &plan), "val": counts(&val_refs, &plan)},
    });
    let part = opts.out.join(".manifest.json.part");
    fs::write(&part, serde_json::to_vec_pretty(&manifest)?)?;
    fs::rename(part, opts.out.join("manifest.json"))?;
    Ok(manifest)
}

/// sha256 of a file, for the tests.
#[cfg(test)]
fn sha_of(path: &Path) -> String {
    use std::io::Read;
    let mut h = Sha256::new();
    let mut f = File::open(path).unwrap();
    let mut buf = vec![0; 1 << 16];
    loop {
        let n = f.read(&mut buf).unwrap();
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    hex(&h.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    /// A synthetic dataset: `n` train and `v` val games over two formats and three classes; sizes vary.
    fn dataset(dir: &Path, n: u32, v: u32) -> (PathBuf, PathBuf) {
        let data = dir.join("data");
        for d in ["train", "val", "ready"] {
            fs::create_dir_all(data.join(d)).unwrap();
        }
        let mut meta = json!({"encoder_version": 11, "train_shards": [], "val_shards": [], "live_bc_weight_sum": 1.0});
        let mut games = serde_json::Map::new();
        let (mut tr, mut va) = (vec![], vec![]);
        let mut rng = Rng(7);
        for id in 1..=(n + v) {
            let split = if id <= n { "train" } else { "val" };
            let format = ["standard", "highlander"][(id % 2) as usize];
            let name = format!("game-{id:06}.bst4");
            let size = 100 + rng.below(900);
            let bytes: Vec<u8> = (0..size).map(|_| rng.below(256) as u8).collect();
            fs::write(data.join(split).join(&name), bytes).unwrap();
            fs::write(
                data.join("ready").join(format!("game-{id:06}.json")),
                json!({"deal": {"format": format}, "game_id": id, "split": split, "steps": 10 + id}).to_string(),
            )
            .unwrap();
            (if split == "train" { &mut tr } else { &mut va }).push(json!(name));
            let pilots = [rng.below(3), rng.below(3)];
            games.insert(
                id.to_string(),
                json!({"pilots": pilots, "scale": 0.5 + f64::from(id % 4) * 0.25, "split": split}),
            );
        }
        meta["train_shards"] = json!(tr);
        meta["val_shards"] = json!(va);
        fs::write(data.join("meta.json"), meta.to_string()).unwrap();
        fs::write(data.join("card_dsl.bin"), [1, 2, 3]).unwrap();
        let plan = dir.join("plan.json");
        fs::write(
            &plan,
            json!({"version": 1, "classes": ["a", "b", "c"], "games": games}).to_string(),
        )
        .unwrap();
        (data, plan)
    }

    fn pack_to(
        dir: &Path,
        name: &str,
        data: &Path,
        plan: &Path,
        seed: u64,
        format: Option<&str>,
    ) -> Value {
        pack(&Options {
            data,
            plan,
            out: &dir.join(name),
            format,
            seed,
            shard_bytes: 20_000,
            starter_fraction: 0.05,
        })
        .unwrap()
    }

    fn members(out: &Path, file: &str) -> Vec<String> {
        let mut a = tar::Archive::new(File::open(out.join(file)).unwrap());
        let mut names: Vec<String> = a
            .entries()
            .unwrap()
            .map(|e| e.unwrap().path().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn every_game_exactly_once_and_bytes_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let (data, plan) = dataset(dir.path(), 400, 40);
        let m = pack_to(dir.path(), "out", &data, &plan, 3, None);
        let out = dir.path().join("out");
        let shards = m["train"].as_array().unwrap();
        assert!(
            shards.len() > 3,
            "several shards expected, got {}",
            shards.len()
        );
        let mut seen = BTreeMap::new();
        for s in shards {
            let mut a =
                tar::Archive::new(File::open(out.join(s["file"].as_str().unwrap())).unwrap());
            for e in a.entries().unwrap() {
                let mut e = e.unwrap();
                let path = e.path().unwrap().to_string_lossy().into_owned();
                if let Some(name) = path.strip_prefix("train/") {
                    let mut got = Vec::new();
                    e.read_to_end(&mut got).unwrap();
                    assert_eq!(
                        got,
                        fs::read(data.join("train").join(name)).unwrap(),
                        "{name} differs from the input"
                    );
                    assert!(
                        seen.insert(name.to_owned(), s["index"].as_u64().unwrap())
                            .is_none(),
                        "{name} twice"
                    );
                }
            }
        }
        assert_eq!(seen.len(), 400);
        let mut v = members(&out, "val.tar");
        v.retain(|n| n.starts_with("val/"));
        assert_eq!(v.len(), 40);
    }

    #[test]
    fn counts_per_class_sum_to_the_input() {
        let dir = tempfile::tempdir().unwrap();
        let (data, plan) = dataset(dir.path(), 400, 40);
        let m = pack_to(dir.path(), "out", &data, &plan, 3, None);
        let plan_json = read_json(&plan).unwrap();
        let mut want: BTreeMap<String, (u64, f64)> = BTreeMap::new();
        let meta = read_json(&data.join("meta.json")).unwrap();
        for name in meta["train_shards"].as_array().unwrap() {
            let id = game_id(name.as_str().unwrap()).unwrap();
            let marker = read_json(&data.join("ready").join(format!("game-{id:06}.json"))).unwrap();
            let line = &plan_json["games"][id.to_string()];
            for p in line["pilots"].as_array().unwrap() {
                let c = want
                    .entry(format!(
                        "{}/{}",
                        marker["deal"]["format"].as_str().unwrap(),
                        class_name(&plan_json, p.as_u64().unwrap() as usize)
                    ))
                    .or_default();
                c.0 += 1;
                c.1 += line["scale"].as_f64().unwrap();
            }
        }
        let mut got: BTreeMap<String, (u64, f64)> = BTreeMap::new();
        for s in m["train"].as_array().unwrap() {
            for (k, v) in s["by_class"].as_object().unwrap() {
                let c = got.entry(k.clone()).or_default();
                c.0 += v["trajectories"].as_u64().unwrap();
                c.1 += v["scale_sum"].as_f64().unwrap();
            }
        }
        assert_eq!(want.len(), 6);
        assert_eq!(
            want.keys().collect::<Vec<_>>(),
            got.keys().collect::<Vec<_>>()
        );
        for (k, (n, w)) in &want {
            assert_eq!(got[k].0, *n, "{k}");
            assert!(
                (got[k].1 - w).abs() < 1e-9 * w.max(1.0),
                "{k}: {} vs {w}",
                got[k].1
            );
        }
        assert_eq!(
            m["totals"]["train"]["by_class"].as_object().unwrap().len(),
            6
        );
    }

    #[test]
    fn stratified_every_shard_holds_its_share_of_every_stratum() {
        let dir = tempfile::tempdir().unwrap();
        let (data, plan) = dataset(dir.path(), 1200, 40);
        let m = pack_to(dir.path(), "out", &data, &plan, 11, None);
        let shards = m["train"].as_array().unwrap();
        let total_bytes = m["totals"]["train"]["bytes"].as_f64().unwrap();
        let classes: Vec<String> = m["totals"]["train"]["by_class"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        for s in shards {
            let share = s["bytes"].as_f64().unwrap() / total_bytes;
            for c in &classes {
                let all = m["totals"]["train"]["by_class"][c]["trajectories"]
                    .as_f64()
                    .unwrap();
                let here = s["by_class"][c]["trajectories"].as_f64().unwrap_or(0.0);
                // Within a few games of the proportional share (each game counts in two seats' strata).
                assert!(
                    (here - all * share).abs() <= 12.0,
                    "shard {} class {c}: {here} vs {}",
                    s["index"],
                    all * share
                );
            }
        }
        // The starter is small and holds more than one format.
        assert!(shards[0]["starter"].as_bool().unwrap());
        assert!(shards[0]["bytes"].as_f64().unwrap() < 0.1 * total_bytes);
        assert!(shards[0]["by_format"].as_object().unwrap().len() == 2);
    }

    #[test]
    fn same_seed_same_bytes_other_seed_other_cut() {
        let dir = tempfile::tempdir().unwrap();
        let (data, plan) = dataset(dir.path(), 300, 30);
        let a = pack_to(dir.path(), "a", &data, &plan, 5, None);
        let b = pack_to(dir.path(), "b", &data, &plan, 5, None);
        let c = pack_to(dir.path(), "c", &data, &plan, 6, None);
        assert_eq!(a, b);
        assert_ne!(a["train"], c["train"]);
        for s in a["train"].as_array().unwrap() {
            let f = s["file"].as_str().unwrap();
            assert_eq!(
                fs::read(dir.path().join("a").join(f)).unwrap(),
                fs::read(dir.path().join("b").join(f)).unwrap()
            );
        }
    }

    #[test]
    fn checksums_and_sizes_match_the_files() {
        let dir = tempfile::tempdir().unwrap();
        let (data, plan) = dataset(dir.path(), 200, 20);
        let m = pack_to(dir.path(), "out", &data, &plan, 1, None);
        let out = dir.path().join("out");
        let mut all: Vec<&Value> = m["train"].as_array().unwrap().iter().collect();
        all.push(&m["val"]);
        all.push(&m["common"]);
        for e in all {
            let p = out.join(e["file"].as_str().unwrap());
            assert_eq!(sha_of(&p), e["sha256"].as_str().unwrap());
            assert_eq!(fs::metadata(&p).unwrap().len(), e["size"].as_u64().unwrap());
        }
        assert!(members(&out, "common.tar").contains(&"plan.json".to_owned()));
        assert!(
            fs::read_dir(&out).unwrap().all(|e| !e
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".part"))
        );
    }

    #[test]
    fn format_filter_keeps_one_format() {
        let dir = tempfile::tempdir().unwrap();
        let (data, plan) = dataset(dir.path(), 200, 20);
        let m = pack_to(dir.path(), "out", &data, &plan, 1, Some("highlander"));
        assert_eq!(m["totals"]["train"]["games"], 100);
        assert_eq!(m["totals"]["val"]["games"], 10);
        assert_eq!(
            m["totals"]["train"]["by_format"].as_object().unwrap().len(),
            1
        );
    }

    #[test]
    fn refuses_a_dirty_output_directory() {
        let dir = tempfile::tempdir().unwrap();
        let (data, plan) = dataset(dir.path(), 20, 4);
        fs::create_dir_all(dir.path().join("out")).unwrap();
        fs::write(dir.path().join("out/x"), "x").unwrap();
        assert!(
            pack(&Options {
                data: &data,
                plan: &plan,
                out: &dir.path().join("out"),
                format: None,
                seed: 1,
                shard_bytes: 1000,
                starter_fraction: 0.1
            })
            .is_err()
        );
    }
}
