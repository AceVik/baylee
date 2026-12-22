//! `--blockers`: everything that keeps the refused scripts from being read,
//! and how the gaps rank over the cards that have them.

use std::fmt::{self, Display};

use crate::catalog::SubtypeCatalogs;
use crate::scriptgen::{self, CardScript, Diagnosis, Evidence};
use crate::tokengen::TokenLookup;
use crate::{BTreeMap, BTreeSet};

/// One card's diagnosis as a tree: line, then `SVar`, then the gap.
pub(crate) struct Tree<'a>(pub(crate) &'a Diagnosis);

impl Display for Tree<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = |unit: &str, svar: &Option<String>| match svar {
            Some(svar) => format!("{unit} > {svar}"),
            None => unit.to_string(),
        };
        for b in &self.0.blockers {
            writeln!(f, "  {}", place(&b.unit, &b.svar))?;
            write!(f, "      [{}] {}", b.class, b.cause)?;
            match &b.value {
                Some(value) => writeln!(f, "  at `{value}`")?,
                None => writeln!(f)?,
            }
        }
        for u in &self.0.unjudged {
            writeln!(f, "  {}", place(&u.unit, &u.svar))?;
            writeln!(f, "      not judged, behind: {}", u.behind)?;
        }
        Ok(())
    }
}

/// What the refused scripts of one run lack.
#[derive(Default)]
pub(crate) struct Tally {
    /// Per card its different causes, and whether a part was not judged.
    cards: Vec<(BTreeSet<String>, bool)>,
    classes: BTreeMap<String, &'static str>,
    /// How the first blocker is known, by what the reader alone reported.
    first: BTreeMap<&'static str, BTreeMap<Evidence, usize>>,
    /// Cards whose first blocker is another gap than the reader reported.
    another: usize,
}

const NAMED: &str = "a reason of its own";

/// What kind of reason the reader alone gave for a refusal.
fn reported(refusal: &str) -> &'static str {
    [
        ("unreadable value in `", "unreadable value in an effect"),
        ("an unreadable `", "an unreadable ability chain"),
        ("refused with no reason recorded", "no reason recorded"),
    ]
    .into_iter()
    .find_map(|(head, kind)| refusal.starts_with(head).then_some(kind))
    .unwrap_or(NAMED)
}

#[derive(Default)]
struct Count {
    anywhere: usize,
    only: usize,
    only_unjudged: usize,
}

impl Tally {
    /// Diagnoses one script and counts it. It has to agree with the reader,
    /// which gave `refusal` as its cause, about whether anything is in the way.
    pub(crate) fn judge(
        &mut self,
        script: &CardScript,
        cats: &SubtypeCatalogs,
        tokens: Option<&TokenLookup>,
        refusal: Option<&str>,
    ) -> anyhow::Result<Diagnosis> {
        let diagnosis = scriptgen::diagnose(script, cats, tokens);
        anyhow::ensure!(
            diagnosis.blockers.is_empty() == refusal.is_none(),
            "the diagnosis contradicts the reader\n{}",
            Tree(&diagnosis)
        );
        for b in &diagnosis.blockers {
            self.classes.entry(b.cause.clone()).or_insert(b.class);
        }
        if let (Some(refusal), Some(first)) = (refusal, diagnosis.blockers.first()) {
            let reported = reported(refusal);
            *self
                .first
                .entry(reported)
                .or_default()
                .entry(first.evidence)
                .or_default() += 1;
            self.another += usize::from(reported == NAMED && !first.cause.starts_with(refusal));
            let causes = diagnosis.blockers.iter().map(|b| b.cause.clone());
            self.cards
                .push((causes.collect(), !diagnosis.unjudged.is_empty()));
        }
        Ok(diagnosis)
    }

    fn counts(&self) -> BTreeMap<&str, Count> {
        let mut counts: BTreeMap<&str, Count> = BTreeMap::new();
        for (causes, unjudged) in &self.cards {
            for cause in causes {
                let count = counts.entry(cause).or_default();
                count.anywhere += 1;
                if causes.len() == 1 {
                    count.only += 1;
                    count.only_unjudged += usize::from(*unjudged);
                }
            }
        }
        counts
    }

    /// Prints the rankings, `top` entries each (0 for all).
    pub(crate) fn print(&self, top: usize) {
        let top = if top == 0 { usize::MAX } else { top };
        let counts = self.counts();
        let single = self.cards.iter().filter(|(c, _)| c.len() == 1).count();
        let unjudged = self.cards.iter().filter(|(_, u)| *u).count();
        println!(
            "blockers of {} refused scripts: {single} have one known cause, {} have several; \
             {unjudged} have a part that could not be judged behind an unread one",
            self.cards.len(),
            self.cards.len() - single,
        );
        println!(
            "  only = cards with no other known blocker, an estimate and no promise that the card \
             reads once it is gone; (n) = of these, cards with a part not judged"
        );
        println!(
            "first blocker, by what the reader alone reported:\n   named  stopped at  after  reported"
        );
        for (reported, known) in &self.first {
            let n = |evidence| known.get(&evidence).copied().unwrap_or(0);
            println!(
                "  {:>6}  {:>10}  {:>5}  {reported}",
                n(Evidence::Named),
                n(Evidence::StoppedAt),
                n(Evidence::StoppedAfter),
            );
        }
        println!(
            "  stopped at, after = a silent refusal, located by the last parameter looked at; \
             {} cards start with another gap than the reason of their own",
            self.another
        );
        let table = |title: &str, key: &dyn Fn(&Count) -> usize| {
            println!("{title}\n    only    (n)  anywhere  class             cause");
            let mut ranked: Vec<_> = counts.iter().filter(|(_, c)| key(c) > 0).collect();
            ranked.sort_by_key(|(_, c)| std::cmp::Reverse((key(c), c.anywhere)));
            for (cause, c) in ranked.iter().take(top) {
                println!(
                    "  {:>6}  {:>5}  {:>8}  {:<16}  {cause}",
                    c.only,
                    format!("({})", c.only_unjudged),
                    c.anywhere,
                    self.classes[**cause],
                );
            }
            if let Some(rest) = ranked.len().checked_sub(top).filter(|rest| *rest > 0) {
                println!("  {rest} more causes not shown (--causes 0 for all)");
            }
        };
        table("by cards whose only known blocker it is:", &|c| c.only);
        table("by cards that have it anywhere:", &|c| c.anywhere);
        self.print_pairs(top);
        self.print_order(top);
    }

    fn print_pairs(&self, top: usize) {
        let mut pairs: BTreeMap<Vec<&str>, usize> = BTreeMap::new();
        for (causes, _) in self.cards.iter().filter(|(c, _)| c.len() == 2) {
            *pairs
                .entry(causes.iter().map(String::as_str).collect())
                .or_default() += 1;
        }
        let mut ranked: Vec<_> = pairs.into_iter().collect();
        ranked.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        println!("cards with exactly these two known blockers:");
        for (pair, n) in ranked.iter().take(top) {
            println!("  {n:>6}  {}", pair.join("  +  "));
        }
    }

    /// The order that leaves cards without a known blocker soonest: each
    /// step takes the cause that is the last one left on the most cards.
    fn print_order(&self, top: usize) {
        let mut left: Vec<BTreeSet<&str>> = self
            .cards
            .iter()
            .map(|(causes, _)| causes.iter().map(String::as_str).collect())
            .collect();
        let mut done = 0;
        println!("greedy order (cards left without a known blocker, an estimate):");
        for step in 1..=top.min(self.classes.len()) {
            let mut last: BTreeMap<&str, usize> = BTreeMap::new();
            for causes in left.iter().filter(|c| c.len() == 1) {
                *last.entry(causes.first().unwrap_or(&"")).or_default() += 1;
            }
            let Some((cause, n)) = last.into_iter().max_by_key(|(_, n)| *n) else {
                break;
            };
            for causes in &mut left {
                causes.remove(cause);
            }
            done += n;
            println!("  {step:>4}. +{n:<4} {done:>6}  {cause}");
        }
    }
}
