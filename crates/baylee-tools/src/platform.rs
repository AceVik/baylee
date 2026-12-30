//! `cargo tools platform`: where the client is not the same code everywhere.
//!
//! The owner's aim (22.12.2026) is one client for the desktop, the browser and
//! Android. Every `cfg` that separates them is a place where the three can
//! come apart, so this tool counts them, and a test holds a ceiling per crate
//! that only sinks (`docs/client.md` §"One client on every platform").
#[cfg(test)]
mod page_tests;
mod predicate;
mod quick;
mod scan;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result, ensure};
use scan::{Marker, Place};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The crates the client is made of that know a browser or a phone, and what
/// each may have.
const CEILINGS: &str = "crates/baylee-tools/src/platform/ceilings.toml";

#[derive(clap::Args)]
pub(super) struct Args {
    #[command(subcommand)]
    task: Option<Task>,
}

#[derive(clap::Subcommand)]
enum Task {
    /// How many places each crate has and may have, and what is wrong with
    /// it (the default): what the test in `cargo dev gate` says.
    Check {
        /// Also inspect a non-macOS package or staging directory.
        #[arg(long)]
        artifact: Vec<PathBuf>,
    },
    /// Every place, one a line and tab separated: file and line, where the
    /// code stands, what it is, whether it stands for itself (`own`) or goes
    /// with another place, its marker, its name.
    List {
        /// Only this crate.
        #[arg(long)]
        krate: Option<String>,
        /// Only the places that lack the marker they need.
        #[arg(long)]
        unmarked: bool,
    },
    /// Write today's numbers into the ceilings where they are lower.
    Lower,
}

/// What one crate has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Tally {
    /// Places that stand for themselves, marked or not.
    places: usize,
    /// Those of them without a marker.
    unmarked: usize,
}

/// What one crate may have.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ceiling {
    places: usize,
    unmarked: usize,
    /// Why it is higher than on `main`. Only a raise needs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    raised: Option<String>,
}

impl Ceiling {
    fn tally(&self) -> Tally {
        Tally {
            places: self.places,
            unmarked: self.unmarked,
        }
    }
}

/// One crate, read.
#[derive(Default)]
struct Crate {
    /// By file, from the checkout's root.
    places: Vec<(PathBuf, Place)>,
    /// Markers that name no platform we know or give no reason.
    malformed: Vec<(PathBuf, usize)>,
}

impl Crate {
    fn tally(&self) -> Tally {
        let own = || self.places.iter().filter(|(_, place)| !place.follows());
        Tally {
            places: own().count(),
            unmarked: own().filter(|(_, place)| place.marker.is_none()).count(),
        }
    }
}

pub(super) fn run(root: &Path, args: &Args) -> Result<()> {
    let mut ceilings = read_ceilings(root)?;
    match args.task.as_ref().unwrap_or(&Task::Check {
        artifact: Vec::new(),
    }) {
        Task::Check { artifact } => {
            for path in artifact {
                quick::package(path)?;
            }
            let wrong = check(root, &ceilings, |name, have, all| {
                let may = ceilings.get(name).map_or_default(Ceiling::tally);
                println!(
                    "{name}: {} places (may have {}), {} without a marker ({}), {all} conditions in all",
                    have.places, may.places, have.unmarked, may.unmarked
                );
            })?;
            ensure!(wrong.is_empty(), "\n{wrong}");
        }
        Task::List { krate, unmarked } => {
            for name in ceilings
                .keys()
                .filter(|name| krate.as_ref().is_none_or(|wanted| *name == wanted))
            {
                for (file, place) in scan_crate(root, name)?.places {
                    if !unmarked || (!place.follows() && place.marker.is_none()) {
                        println!("{}", line(&file, &place));
                    }
                }
            }
        }
        Task::Lower => {
            let old = on_main(root).unwrap_or_default();
            for (name, ceiling) in &mut ceilings {
                let have = scan_crate(root, name)?.tally();
                ceiling.places = ceiling.places.min(have.places);
                ceiling.unmarked = ceiling.unmarked.min(have.unmarked);
                if old
                    .as_ref()
                    .is_some_and(|old| above(old.get(name), ceiling).is_none())
                {
                    ceiling.raised = None;
                }
            }
            write_ceilings(root, &ceilings)?;
        }
    }
    Ok(())
}

/// Holds the client's crates against their ceilings and returns what is wrong.
/// A crate of the shipped client that starts to know a browser or a phone is
/// wrong until it joins the file.
fn check(
    root: &Path,
    ceilings: &Ceilings,
    mut each: impl FnMut(&str, Tally, usize),
) -> Result<String> {
    let mut names: BTreeSet<_> = ceilings.keys().cloned().collect();
    quick::check(root)?;
    names.extend(shipped_client(root)?);
    let old = on_main(root).unwrap_or_else(|why| {
        eprintln!("The ceilings were NOT compared with main's, so a raise passes unseen: {why}");
        None
    });
    let mut wrong = raises(ceilings, old.as_ref());
    for name in names {
        let read = scan_crate(root, &name)?;
        let may = ceilings.get(&name).map(Ceiling::tally);
        if may.is_some() || !read.places.is_empty() {
            each(&name, read.tally(), read.places.len());
        }
        wrong.extend(complaint(&name, &read, may.unwrap_or_default()));
    }
    Ok(wrong)
}

/// The crates of the shipped client that carry any platform `cfg`: the
/// `check-client` alias, which `client_check_covers_every_platform_cfg` keeps
/// complete.
fn shipped_client(root: &Path) -> Result<Vec<String>> {
    let config = fs::read_to_string(root.join(".cargo/config.toml")).context("read the aliases")?;
    let alias = config
        .lines()
        .find(|line| line.starts_with("check-client = "))
        .context("no cargo alias check-client")?;
    let words: Vec<_> = alias.split([' ', '"']).collect();
    Ok(words
        .windows(2)
        .filter(|pair| pair[0] == "-p")
        .map(|pair| pair[1].to_owned())
        .collect())
}

/// What is wrong with a crate's numbers, in words for whoever changed them.
fn complaint(name: &str, read: &Crate, may: Tally) -> Option<String> {
    let have = read.tally();
    let mut says = String::new();
    for (file, line) in &read.malformed {
        let _ = writeln!(
            says,
            "{}:{line}: a marker names one or more of {} and gives a reason: \
             `// PLATFORM(browser): <why it must differ>`",
            file.display(),
            scan::MARKED.join(", ")
        );
    }
    if have.unmarked > may.unmarked {
        let _ = writeln!(
            says,
            "{name}: {} places without a marker, {} allowed. A new `cfg` that gives the browser \
             or a phone other code needs one line directly above it:\n\
             \x20 // PLATFORM(browser): <why it must differ>\n\
             \x20 // PLATFORM-TODO(browser): <what is missing or doubled, and what would unite it>\n\
             `cargo tools platform list --unmarked --krate {name}` shows them all; yours is the \
             one your diff added.",
            have.unmarked, may.unmarked
        );
    }
    if have.places > may.places {
        let _ = writeln!(
            says,
            "{name}: {} places where the desktop, the browser and a phone get different code, {} \
             allowed, and that number only sinks. Take the same path on every platform, put the \
             difference behind a platform module that has one already, or remove an old place for \
             the new one.",
            have.places, may.places
        );
    }
    if says.is_empty() && have != may {
        let _ = writeln!(
            says,
            "{name}: {} places and {} without a marker, fewer than the {} and {} it may have. \
             Well done; `cargo tools platform lower` keeps it that way.",
            have.places, have.unmarked, may.places, may.unmarked
        );
    }
    (!says.is_empty())
        .then(|| format!("{says}The rule: docs/client.md, \"One client on every platform\".\n"))
}

fn line(file: &Path, place: &Place) -> String {
    let role = if place.test {
        "test"
    } else if place.twin {
        "twin"
    } else if place.follows() {
        "follows"
    } else {
        "own"
    };
    let marker = match place.marker {
        Some(Marker::Needed) => "PLATFORM",
        Some(Marker::Todo) => "PLATFORM-TODO",
        None => "-",
    };
    format!(
        "{}:{}\t{}\t{}\t{role}\t{marker}\t{}",
        file.display(),
        place.line,
        place.predicate.stands(),
        place.kind.word(),
        place.name
    )
}

/// The ceilings where this branch left `main`; `None` before the file existed
/// there, and an error where no `main` can be asked (a shallow clone, a source
/// archive).
fn on_main(root: &Path) -> Result<Option<Ceilings>> {
    let git = |args: &[&str]| -> Result<String> {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()?;
        ensure!(
            out.status.success(),
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
        Ok(String::from_utf8(out.stdout)?)
    };
    let base = git(&["merge-base", "HEAD", "origin/main"])?;
    let base = base.trim();
    if git(&["ls-tree", "--name-only", base, "--", CEILINGS])?.is_empty() {
        return Ok(None);
    }
    Ok(Some(toml::from_str(&git(&[
        "show",
        &format!("{base}:{CEILINGS}"),
    ])?)?))
}

/// What `main` has for the crate when `new` stands above it. A crate `main`
/// does not name rises from zero.
fn above(old: Option<&Ceiling>, new: &Ceiling) -> Option<Tally> {
    let old = old.map_or_else(Tally::default, Ceiling::tally);
    (new.places > old.places || new.unmarked > old.unmarked).then_some(old)
}

/// The ceilings that rose without saying why: the number that should stop a
/// change can be lifted by the same change, and a reader has to see it. The
/// reason `main` already has speaks for an earlier raise and not for this one.
fn raises(ceilings: &Ceilings, main: Option<&Ceilings>) -> String {
    let mut says = String::new();
    let Some(main) = main else {
        return says;
    };
    for (name, new) in ceilings {
        let there = main.get(name);
        let Some(old) = above(there, new) else {
            continue;
        };
        let earlier = there.and_then(|there| there.raised.as_ref());
        let why = new.raised.as_ref().filter(|why| !why.trim().is_empty());
        if why.is_none() || why == earlier {
            let _ = writeln!(
                says,
                "{name}: its ceiling rose from {} places and {} without a marker on main to {} \
                 and {}. These numbers only sink. If it has to be, {CEILINGS} says why, in words \
                 of this raise: `raised = \"<reason>\"` under [{name}].",
                old.places, old.unmarked, new.places, new.unmarked
            );
        }
    }
    says
}

type Ceilings = BTreeMap<String, Ceiling>;

fn read_ceilings(root: &Path) -> Result<Ceilings> {
    let path = root.join(CEILINGS);
    let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("parse {}", path.display()))
}

/// Writes the numbers below the file's own opening comment.
fn write_ceilings(root: &Path, ceilings: &Ceilings) -> Result<()> {
    let path = root.join(CEILINGS);
    let mut text = String::new();
    for line in fs::read_to_string(&path)?
        .lines()
        .take_while(|line| line.starts_with('#'))
    {
        text.push_str(line);
        text.push('\n');
    }
    text.push('\n');
    text.push_str(&toml::to_string(ceilings)?);
    fs::write(&path, text).with_context(|| format!("write {}", path.display()))
}

/// Every place in one crate's sources, tests included.
fn scan_crate(root: &Path, name: &str) -> Result<Crate> {
    let base = root.join("crates").join(name);
    let mut files = Vec::new();
    rust_files(&base, &mut files)?;
    ensure!(!files.is_empty(), "no Rust source in {}", base.display());
    let mut read = Crate::default();
    for file in files {
        let source =
            fs::read_to_string(&file).with_context(|| format!("read {}", file.display()))?;
        let shown = file.strip_prefix(root).unwrap_or(&file).to_owned();
        read.malformed.extend(
            scan::malformed_markers(&source)
                .into_iter()
                .map(|line| (shown.clone(), line)),
        );
        if !source.contains("cfg") {
            continue;
        }
        let in_tests = is_test_file(&shown);
        let places = scan::places(&source).with_context(|| format!("scan {}", shown.display()))?;
        read.places.extend(places.into_iter().map(|mut place| {
            place.test |= in_tests;
            (shown.clone(), place)
        }));
    }
    let manifest = base.join("Cargo.toml");
    let shown = manifest.strip_prefix(root).unwrap_or(&manifest).to_owned();
    let text =
        fs::read_to_string(&manifest).with_context(|| format!("read {}", manifest.display()))?;
    read.places.extend(
        scan::target_tables(&text)
            .into_iter()
            .map(|place| (shown.clone(), place)),
    );
    Ok(read)
}

/// `tests/…`, `tests.rs`, `…_tests.rs`, `…_test.rs`: files a shipped build
/// never compiles.
fn is_test_file(path: &Path) -> bool {
    path.components().any(|part| part.as_os_str() == "tests")
        || path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| {
                stem == "tests" || stem.ends_with("_tests") || stem.ends_with("_test")
            })
}

fn rust_files(directory: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(directory)
        .with_context(|| format!("read {}", directory.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()?;
    entries.sort();
    for path in entries {
        if path.is_dir() {
            // A build directory inside the crate (trunk's, a stray target).
            if path
                .file_name()
                .is_none_or(|name| name != "target" && name != "dist")
            {
                rust_files(&path, files)?;
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    Ok(())
}
