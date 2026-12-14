//! `cargo tools gate-play`: the mirror-pair play gate as eval4 chunks, resumable, on this machine.
//!
//! The flags of one chunk are those of the H2 play gate (`tools/trainer/h2_kernel.py` `eval_chunk`: FP16 argmax, numbers only, test decks,
//! round robin, two seats, first seed per format and policy seed first seed + 116), with seeds of the caller's choosing. Deals `2k` and `2k+1`
//! of a chunk are one table with the sides swapped, so chunks of an even size from an even offset are whole tables. Layout written, which
//! `mirror_score --root` and `h2_pair` read: `OUT/<format>/<opponent>/<net>/c<offset>/{eval.json,games.jsonl}`. A chunk that is on disk is
//! never played again; a file `OUT/HOLD` pauses the run before the next chunk (the GPU is needed elsewhere).
//!
//! ```text
//! cargo tools gate-play --eval4 bin/eval4 --decks live-decks --out gate --net terra12b=refs/terra12b --net terra12=refs/terra12 \
//!     --net terra11-main=refs/terra11-main:highlander,commander --formats highlander,commander,standard --deals 2048 --chunk 256
//! ```
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail, ensure};

/// A format's `--shape` and its default first seed (the span of the statistics gate of terra12b, 98,300,001 to 98,400,000).
const FORMATS: [(&str, &str, u64); 3] =
    [("standard", "constructed", 98_330_001), ("highlander", "highlander", 98_310_001), ("commander", "commander", 98_320_001)];

#[derive(Debug)]
struct Options {
    eval4: PathBuf,
    decks: PathBuf,
    out: PathBuf,
    /// name, model dir, formats it plays (empty: all)
    nets: Vec<(String, PathBuf, Vec<String>)>,
    formats: Vec<String>,
    opponent: String,
    deals: u64,
    chunk: u64,
    seeds: Vec<(String, u64)>,
    threads: usize,
    nice: Option<i32>,
    env: Vec<(String, String)>,
}

fn parse(args: &[String]) -> Result<Options> {
    let mut o = Options {
        eval4: PathBuf::new(),
        decks: PathBuf::new(),
        out: PathBuf::new(),
        nets: Vec::new(),
        formats: FORMATS.iter().map(|f| f.0.to_owned()).collect(),
        opponent: "expert".into(),
        deals: 2048,
        chunk: 256,
        seeds: Vec::new(),
        threads: 16,
        nice: None,
        env: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let mut value = || it.next().with_context(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--eval4" => o.eval4 = value()?.into(),
            "--decks" => o.decks = value()?.into(),
            "--out" => o.out = value()?.into(),
            "--net" => {
                let v = value()?;
                let (name, rest) = v.split_once('=').with_context(|| format!("--net {v}: NAME=DIR[:format,format]"))?;
                let (dir, only) = rest.split_once(':').unwrap_or((rest, ""));
                o.nets.push((name.into(), dir.into(), only.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect()));
            }
            "--formats" => o.formats = value()?.split(',').map(str::to_owned).collect(),
            "--opponent" => o.opponent.clone_from(value()?),
            "--deals" => o.deals = value()?.parse()?,
            "--chunk" => o.chunk = value()?.parse()?,
            "--seed" => {
                let v = value()?;
                let (f, n) = v.split_once('=').with_context(|| format!("--seed {v}: FORMAT=N"))?;
                o.seeds.push((f.into(), n.parse()?));
            }
            "--threads" => o.threads = value()?.parse()?,
            "--nice" => o.nice = Some(value()?.parse()?),
            "--env" => {
                let v = value()?;
                let (k, val) = v.split_once('=').with_context(|| format!("--env {v}: KEY=VALUE"))?;
                o.env.push((k.into(), val.into()));
            }
            other => bail!("gate-play: unknown flag {other}"),
        }
    }
    ensure!(!o.nets.is_empty() && !o.out.as_os_str().is_empty() && !o.eval4.as_os_str().is_empty(), "gate-play: --eval4, --out and at least one --net");
    ensure!(o.chunk % 2 == 0 && o.deals % o.chunk == 0, "chunks are whole tables: an even size that divides --deals");
    for f in &o.formats {
        ensure!(FORMATS.iter().any(|x| x.0 == f), "format {f}");
    }
    Ok(o)
}

fn seed_of(o: &Options, format: &str) -> u64 {
    o.seeds.iter().find(|(f, _)| f == format).map_or_else(|| FORMATS.iter().find(|x| x.0 == format).map_or(0, |x| x.2), |(_, n)| *n)
}

/// The eval4 line of one chunk.
fn chunk_args(o: &Options, format: &str, model: &Path, offset: u64, deals: u64, dir: &Path) -> Vec<String> {
    let shape = FORMATS.iter().find(|x| x.0 == format).map_or("", |x| x.1);
    let first = seed_of(o, format);
    let s = |v: &dyn ToString| v.to_string();
    let mut a: Vec<String> = Vec::new();
    for (k, v) in [
        ("--model", s(&model.display())), ("--against", o.opponent.clone()), ("--precision", "float16".into()), ("--temperature", "0".into()),
        ("--thinking-steps", "2".into()), ("--seats", "2".into()), ("--deals", s(&deals)), ("--deal-offset", s(&offset)), ("--generated", "0".into()),
        ("--shape", shape.into()), ("--decks-manifest", s(&o.decks.join(format).join("manifest.colab.json").display())), ("--deck-split", "test".into()),
        ("--deck-schedule", "round-robin".into()), ("--first-seed", s(&first)), ("--policy-seed", s(&(first + 116))), ("--max-decisions", "5000".into()),
        ("--threads", s(&o.threads)), ("--inference-batch", "32".into()), ("--record-out", s(&dir.join("records").display())),
        ("--out", s(&dir.join("eval.json").display())),
    ] {
        a.push(k.into());
        a.push(v);
    }
    a.extend(["--raw-policy", "--numbers-only", "--no-baseline"].map(String::from));
    a
}

pub fn run(args: &[String]) -> Result<()> {
    let o = parse(args)?;
    for format in &o.formats {
        for offset in (0..o.deals).step_by(usize::try_from(o.chunk)?) {
            for (name, model, only) in &o.nets {
                if !only.is_empty() && !only.contains(format) {
                    continue;
                }
                let done = o.out.join(format).join(&o.opponent).join(name).join(format!("c{offset:05}"));
                if done.join("games.jsonl").is_file() {
                    continue;
                }
                while o.out.join("HOLD").exists() {
                    eprintln!("gate-play: HOLD present, waiting");
                    std::thread::sleep(Duration::from_secs(60));
                }
                let work = o.out.join(".work").join(format!("{format}-{name}-{offset}"));
                let _ = std::fs::remove_dir_all(&work);
                std::fs::create_dir_all(&work)?;
                let started = Instant::now();
                let eval_args = chunk_args(&o, format, model, offset, o.chunk, &work);
                let mut cmd = match o.nice {
                    Some(n) => {
                        let mut c = Command::new("nice");
                        c.arg("-n").arg(n.to_string()).arg(&o.eval4);
                        c
                    }
                    None => Command::new(&o.eval4),
                };
                cmd.args(&eval_args).envs(o.env.iter().map(|(k, v)| (k, v)));
                let log = std::fs::File::create(work.join("log.txt"))?;
                let status = cmd.stdout(log.try_clone()?).stderr(log).status().context("start eval4")?;
                ensure!(status.success(), "eval4 failed on {format} {name} offset {offset}: see {}", work.join("log.txt").display());
                std::fs::create_dir_all(&done)?;
                std::fs::copy(work.join("eval.json"), done.join("eval.json"))?;
                // games.jsonl last: its presence is "chunk done"
                std::fs::copy(work.join("records/games.jsonl"), done.join("games.jsonl.part"))?;
                std::fs::rename(done.join("games.jsonl.part"), done.join("games.jsonl"))?;
                std::fs::remove_dir_all(&work)?;
                println!("gate-play {format} {} {name} deals {offset}+{}: {} s", o.opponent, o.chunk, started.elapsed().as_secs());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_chunk_is_the_h2_gate_line_with_the_formats_own_seed() {
        let o = parse(&strs(&["--eval4", "e", "--decks", "d", "--out", "o", "--net", "a=m", "--seed", "highlander=5"])).unwrap();
        let a = chunk_args(&o, "highlander", Path::new("m"), 256, 256, Path::new("w"));
        let at = |f: &str| a.iter().position(|x| x == f).map(|i| a[i + 1].as_str());
        assert_eq!((at("--first-seed"), at("--policy-seed"), at("--deal-offset"), at("--shape")), (Some("5"), Some("121"), Some("256"), Some("highlander")));
        assert_eq!((at("--deck-split"), at("--temperature"), at("--precision"), at("--against")), (Some("test"), Some("0"), Some("float16"), Some("expert")));
        assert!(a.contains(&"--numbers-only".to_owned()) && !a.contains(&"--collection-purpose".to_owned()));
        let c = chunk_args(&o, "commander", Path::new("m"), 0, 256, Path::new("w"));
        assert_eq!(c[c.iter().position(|x| x == "--first-seed").unwrap() + 1], "98320001");
    }

    #[test]
    fn chunks_are_whole_tables() {
        assert!(parse(&strs(&["--eval4", "e", "--out", "o", "--net", "a=m", "--chunk", "255", "--deals", "2040"])).is_err());
        assert!(parse(&strs(&["--eval4", "e", "--out", "o", "--net", "a=m", "--chunk", "300"])).is_err());
        let o = parse(&strs(&["--eval4", "e", "--out", "o", "--net", "t=m:highlander,commander"])).unwrap();
        assert_eq!(o.nets[0].2, vec!["highlander", "commander"]);
    }
}
