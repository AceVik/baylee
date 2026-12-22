//! `oracle-check`: words of the printed text that no part of a definition
//! answers, before a card is admitted and after it.

use crate::check_text::printed_text;
use crate::check_text::words::{self, Asked, Definition, Finding, Vocabulary};
use crate::files::card_files;
use crate::printings::payload_in;
use crate::{
    BTreeMap, Path, batch::script_for, fs, layout, scriptgen, scripts_root, scryfall, tokengen,
};
use baylee_cards_codegen::stubgen::slug;
use std::collections::BTreeSet;
use std::time::Duration;

/// How many names one question to Scryfall may hold, and the pause between two.
const NAMES_AT_ONCE: usize = 75;
const BETWEEN_QUESTIONS: Duration = Duration::from_millis(500);

/// Rules whose findings on the pool were false alarms, all of them. They are
/// counted, and shown when asked for.
const QUIET: &[&str] = &["number", "target"];

/// Which cards to check, and where their definitions come from.
pub(crate) struct Selection<'a> {
    /// A file of names. A card of the pool is read from its own file, any
    /// other by the script reader.
    pub(crate) names: Option<&'a Path>,
    /// A dump of the script reader, for cards this tree does not read.
    pub(crate) dump: Option<&'a Path>,
    /// Every card of the pool with one of these coverages.
    pub(crate) pool: &'a [String],
    /// How many findings to print for each kind of gap; all of them for
    /// named cards.
    pub(crate) samples: Option<usize>,
    /// The findings of the quiet rules too.
    pub(crate) all: bool,
}

/// What was looked at and what came of it.
#[derive(Default)]
struct Tally {
    cards: usize,
    asked: Asked,
    /// Names nothing could be read for, and why.
    skipped: BTreeMap<&'static str, Vec<String>>,
    findings: Vec<(String, Finding)>,
    /// How many findings of a quiet rule there are; `None` shows them.
    quiet: Option<BTreeMap<&'static str, usize>>,
    /// Cards whose choice needs label rows once they are in the pool.
    rows: Vec<String>,
}

impl Tally {
    fn skip(&mut self, why: &'static str, name: &str) {
        self.skipped.entry(why).or_default().push(name.to_string());
    }

    fn check(&mut self, name: &str, printed: &str, card: &Definition, known: &Vocabulary) {
        self.cards += 1;
        let found = words::check(name, printed, card, known, &mut self.asked);
        for finding in found {
            match &mut self.quiet {
                Some(quiet) if QUIET.contains(&finding.rule) => {
                    *quiet.entry(finding.rule).or_default() += 1;
                }
                _ => self.findings.push((name.to_string(), finding)),
            }
        }
        if words::needs_label_rows(card) {
            self.rows.push(name.to_string());
        }
    }

    fn print(&self, asked_for: usize, samples: Option<usize>, pool: bool) {
        println!(
            "oracle-check: {asked_for} cards asked for, {} checked ({} printed abilities, {} \
             phrases); {} findings on {} cards",
            self.cards,
            self.asked.clauses,
            self.asked.phrases,
            self.findings.len(),
            self.findings
                .iter()
                .map(|(name, _)| name)
                .collect::<BTreeSet<_>>()
                .len(),
        );
        for (why, names) in &self.skipped {
            println!("  not checked, {why}: {}", names.len());
            if !pool {
                for name in names {
                    println!("    {name}");
                }
            }
        }
        for (rule, many) in self.quiet.iter().flatten() {
            println!("  not shown, as a rule false alarms: {rule} {many} (--all shows them)");
        }
        let mut kinds: BTreeMap<(&str, &str), Vec<&(String, Finding)>> = BTreeMap::new();
        for found in &self.findings {
            kinds
                .entry((found.1.rule, &found.1.missing))
                .or_default()
                .push(found);
        }
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by_key(|(kind, found)| (std::cmp::Reverse(found.len()), *kind));
        for ((rule, missing), found) in &kinds {
            println!("{:>6}  {rule}: {missing}", found.len());
        }
        for ((rule, missing), found) in &kinds {
            for (name, finding) in found.iter().take(samples.unwrap_or(usize::MAX)) {
                let of = match finding.phrase.as_str() {
                    "" => String::new(),
                    phrase => format!(" of \"{phrase}\""),
                };
                println!("{name}: {rule}: {missing}{of}\n    {}", finding.clause);
            }
        }
        if !pool && !self.rows.is_empty() {
            println!(
                "needs label rows for its choice once admitted: {}",
                self.rows.len()
            );
            for name in &self.rows {
                println!("    {name}");
            }
        }
    }
}

pub(crate) fn oracle_check(
    root: &Path,
    selection: &Selection<'_>,
    scripts_dir: &Path,
    cache: &Path,
) -> anyhow::Result<()> {
    let known = Vocabulary::load(root)?;
    let files = card_files(&root.join(layout::SETS_DIR))?;
    let mut tally = Tally {
        quiet: (!selection.all).then(BTreeMap::new),
        ..Tally::default()
    };
    let mut asked_for = 0;
    for (slug, path) in files.iter().filter(|_| !selection.pool.is_empty()) {
        let source = fs::read_to_string(path)?;
        let mut wanted = selection.pool.iter();
        if wanted.any(|coverage| source.contains(&format!("coverage = Coverage::{coverage},"))) {
            asked_for += 1;
            tally.check_file(slug, &source, &known);
        }
    }
    let cache = root.join(cache);
    let agent = ureq::Agent::new_with_defaults();
    let mut names = selection
        .names
        .map(listed_in)
        .transpose()?
        .unwrap_or_default();
    let dump = match selection.dump {
        Some(dump) => fs::read_to_string(dump)?,
        None => String::new(),
    };
    let texts = printed_texts(
        names
            .iter()
            .map(String::as_str)
            .chain(dump_names(&dump).filter(|_| selection.names.is_none())),
        &cache,
        &agent,
    )?;
    let printed = |name: &str| texts.get(front(name)).cloned();
    if !dump.is_empty() {
        for entry in dump.split("\n=== ") {
            let entry = entry.trim_start_matches("=== ");
            let Some((head, body)) = entry.split_once('\n') else {
                continue;
            };
            let name = head.split("  [").next().unwrap_or(head).trim();
            let listed = names
                .iter()
                .any(|own| own == name || own.split(" // ").next() == Some(name));
            if body.trim() == "vanilla" || selection.names.is_some() && !listed {
                continue;
            }
            names.retain(|own| own != name && own.split(" // ").next() != Some(name));
            asked_for += 1;
            let Some(printed) = printed(name) else {
                tally.skip("no printed text", name);
                continue;
            };
            tally.check(
                name,
                &printed,
                &Definition::of_reader(body, &known)?,
                &known,
            );
        }
    }
    if !names.is_empty() {
        asked_for += names.len();
        let dir = scripts_root(root, scripts_dir);
        let index = root.join("data/script-index.json");
        let index: BTreeMap<String, String> = serde_json::from_str(&fs::read_to_string(index)?)?;
        let lookup = scriptgen::ScriptLookup::new(dir.clone(), index);
        let cats = scryfall::fetch_subtype_catalogs(&agent, &cache)?;
        let tokens = tokengen::TokenLookup::beside(&dir)?;
        for name in &names {
            let front = front(name);
            if let Some(path) = files.get(&slug(front)) {
                let source = fs::read_to_string(path)?;
                if !source.contains("coverage = Coverage::Unimplemented") {
                    tally.check_file(front, &source, &known);
                    continue;
                }
            }
            let Some(script) = script_for(lookup.index(), name) else {
                tally.skip("no script", name);
                continue;
            };
            let script = lookup.parse(&fs::read_to_string(dir.join(script))?);
            let Some(body) = scriptgen::transcode(&script, &cats, tokens.as_ref()) else {
                tally.skip("the reader refuses it", name);
                continue;
            };
            let Some(printed) = printed(name) else {
                tally.skip("no printed text", name);
                continue;
            };
            let card = Definition::of_reader(&format!("{body:#?}"), &known)?;
            tally.check(name, &printed, &card, &known);
        }
    }
    tally.print(asked_for, selection.samples, !selection.pool.is_empty());
    Ok(())
}

/// The names of a list, one a line.
fn listed_in(list: &Path) -> anyhow::Result<Vec<String>> {
    let list = fs::read_to_string(list)?;
    let lines = list.lines().map(str::trim);
    let lines = lines.filter(|line| !line.is_empty() && !line.starts_with('#'));
    Ok(lines.map(str::to_string).collect())
}

fn front(name: &str) -> &str {
    name.split(" // ").next().unwrap_or(name)
}

fn dump_names(dump: &str) -> impl Iterator<Item = &str> {
    let heads = dump.lines().filter_map(|line| line.strip_prefix("=== "));
    heads.map(|head| head.split("  [").next().unwrap_or(head).trim())
}

/// The printed texts of cards the pool does not have, by front name: from the
/// cache, and what is not there asked for many at a time.
fn printed_texts<'a>(
    names: impl Iterator<Item = &'a str>,
    cache: &Path,
    agent: &ureq::Agent,
) -> anyhow::Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    let mut open = BTreeSet::new();
    for name in names {
        match payload_in(cache, name) {
            Some(held) => {
                out.insert(front(name).to_string(), printed_text(&held));
            }
            None => {
                open.insert(front(name));
            }
        }
    }
    let open: Vec<&str> = open.into_iter().collect();
    for names in open.chunks(NAMES_AT_ONCE) {
        std::thread::sleep(BETWEEN_QUESTIONS);
        let names: Vec<_> = names
            .iter()
            .map(|name| serde_json::json!({ "name": name }))
            .collect();
        let mut answer = agent
            .post("https://api.scryfall.com/cards/collection")
            .header("User-Agent", "card-text-check/1.0")
            .header("Accept", "application/json")
            .send_json(serde_json::json!({ "identifiers": names }))?;
        let answer: serde_json::Value = answer.body_mut().read_json()?;
        for card in answer["data"].as_array().into_iter().flatten() {
            if let Some(name) = card["name"].as_str() {
                out.insert(front(name).to_string(), printed_text(card));
            }
        }
    }
    Ok(out)
}

impl Tally {
    fn check_file(&mut self, slug: &str, source: &str, known: &Vocabulary) {
        let name = source
            .lines()
            .find_map(|line| line.strip_prefix("//! "))
            .and_then(|line| line.split(" \u{2014} ").next())
            .unwrap_or(slug);
        let printed: Vec<&str> = source
            .lines()
            .filter_map(|line| line.strip_prefix("//! Oracle:"))
            .collect();
        match Definition::of_card_file(source, known) {
            Ok(card) => self.check(name, &printed.join("\n"), &card, known),
            Err(_) => self.skip("its file does not parse", name),
        }
    }
}
