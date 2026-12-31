//! `shader-lab`: `docs/client/perf-client.md` §"One shader at a time".
//!
//! ```text
//! shader-lab cost   [--tree NAME=CHECKOUT]...
//! shader-lab budget
//! shader-lab time   [--tree ...]... [--scene PART]... [--card NAME] [--screen WxH] [--rounds N]
//! shader-lab draw   --out FOLDER [the same] [--at SECONDS] [--against FOLDER]
//! shader-lab dice   --out FOLDER [--tree ...] [--card NAME]
//! shader-lab sheet  --out FILE --title WORDS --pair WORDS=OLD,NEW...
//! ```
//!
//! `budget` writes every shader's ceiling anew. Two or more trees are drawn
//! beside each other: `draw` then says how far the first one's pictures are
//! from the others', `time` how the times stand. `--against` holds the
//! pictures to those an earlier `draw` left in a folder instead, for a change
//! that gives a shader other uniforms or pictures than its forerunner had.
//! `--with params.ambient=0.2,0.3,0.6,0.4` gives a uniform of every scene
//! another value: a night, another seat. `dice` draws the gallery of
//! `baylee-dice`: every shape in every material. `sheet` lays drawn pictures
//! side by side for people. All four need the feature `card`.

use std::path::PathBuf;

use anyhow::{Context as _, Result, anyhow, bail};
use baylee_shader_lab::compose::{Library, pipelines};
use baylee_shader_lab::{budget, cost};

#[cfg(feature = "card")]
mod card;

/// What only `time` and `draw` read is still parsed without them.
#[cfg_attr(not(feature = "card"), allow(dead_code))]
struct Asked {
    trees: Vec<(String, PathBuf)>,
    scenes: Vec<String>,
    card: String,
    screen: [u32; 2],
    time: Option<f32>,
    rounds: usize,
    out: Option<PathBuf>,
    against: Option<PathBuf>,
    with: Vec<(&'static str, Vec<f32>)>,
    title: String,
    pairs: Vec<[String; 3]>,
}

fn asked(arguments: &[String]) -> Result<Asked> {
    let mut asked = Asked {
        trees: Vec::new(),
        scenes: Vec::new(),
        card: "nvidia".into(),
        screen: [3840, 2160],
        time: None,
        rounds: 15,
        out: None,
        against: None,
        with: Vec::new(),
        title: String::new(),
        pairs: Vec::new(),
    };
    let mut rest = arguments.iter();
    while let Some(flag) = rest.next() {
        let value = rest
            .next()
            .with_context(|| format!("{flag} wants a value"))?;
        match flag.as_str() {
            "--tree" => {
                let (name, path) = value.split_once('=').context("--tree NAME=CHECKOUT")?;
                asked.trees.push((name.to_owned(), path.into()));
            }
            "--scene" => asked.scenes.push(value.clone()),
            "--card" => asked.card.clone_from(value),
            "--screen" => {
                let (w, h) = value.split_once('x').context("--screen WxH")?;
                asked.screen = [w.parse()?, h.parse()?];
            }
            "--at" => asked.time = Some(value.parse()?),
            "--rounds" => asked.rounds = value.parse()?,
            "--out" => asked.out = Some(value.into()),
            "--against" => asked.against = Some(value.into()),
            "--with" => {
                let (name, numbers) = value.split_once('=').context("--with FIELD=A,B")?;
                let numbers = numbers
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<_, _>>()?;
                // Scenes name their fields for the program's whole life.
                asked.with.push((name.to_owned().leak(), numbers));
            }
            "--title" => asked.title.clone_from(value),
            "--pair" => {
                let files = value.rsplit_once('=');
                let (words, files) = files.context("--pair WORDS=OLD,NEW")?;
                let (old, new) = files.split_once(',').context("--pair WORDS=OLD,NEW")?;
                asked.pairs.push([words, old, new].map(str::to_owned));
            }
            _ => bail!("unknown option {flag}"),
        }
    }
    if asked.trees.is_empty() {
        asked.trees.push(("now".into(), ".".into()));
    }
    Ok(asked)
}

impl Asked {
    fn libraries(&self) -> Result<Vec<(String, PathBuf, Library)>> {
        self.trees
            .iter()
            .map(|(name, path)| Ok((name.clone(), path.clone(), Library::read(path)?)))
            .collect()
    }
}

fn counted(asked: &Asked) -> Result<()> {
    let libraries = asked.libraries()?;
    println!(
        "{:<55} {:>8} {:>8} {:>6}",
        "shader", "work", "steady", "reads"
    );
    for (name, _, library) in &libraries {
        if libraries.len() > 1 {
            println!("-- {name}");
        }
        let mut rows = Vec::new();
        for entry in library.entries() {
            for (mark, constants) in pipelines(entry) {
                let name = format!("{}{mark}", entry.trim_end_matches(".wesl"));
                match library.module(entry, constants) {
                    Ok((_, module)) => rows.push((name, cost::of_fragment(&module))),
                    Err(error) => println!("{name}: {error}"),
                }
            }
        }
        rows.sort_by(|a, b| b.1.work.total_cmp(&a.1.work));
        for (name, cost) in rows {
            println!(
                "{name:<55} {:>8.0} {:>8.0} {:>6.0}",
                cost.work, cost.steady, cost.reads
            );
        }
    }
    Ok(())
}

/// Every shader's ceiling, from what it asks for now.
fn budget(asked: &Asked) -> Result<()> {
    let (_, _, library) = &asked.libraries()?[0];
    std::fs::write(budget::FILE, budget::written(&budget::counted(library)?))?;
    println!("wrote {}", budget::FILE);
    Ok(())
}

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (what, rest) = arguments
        .split_first()
        .ok_or_else(|| anyhow!("cost, budget, time, draw or sheet"))?;
    let asked = asked(rest)?;
    match what.as_str() {
        "cost" => counted(&asked),
        "budget" => budget(&asked),
        #[cfg(feature = "card")]
        "time" => card::time(&asked),
        #[cfg(feature = "card")]
        "draw" => card::draw(&asked),
        #[cfg(feature = "card")]
        "dice" => card::dice(&asked),
        #[cfg(feature = "card")]
        "sheet" => card::lay_out(&asked),
        #[cfg(not(feature = "card"))]
        "time" | "draw" | "dice" | "sheet" => bail!("{what} needs a build with `--features card`"),
        other => bail!("{other}: cost, budget, time, draw, dice or sheet"),
    }
}
