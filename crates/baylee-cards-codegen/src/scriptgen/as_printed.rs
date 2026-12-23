//! Where a script leaves out a word its card prints.
//!
//! The reference plays some sentences a little wider than they are: "another
//! target creature" without the "another", "Human Soldier" tokens without the
//! Soldier. [`correct`] reads such a word off the description of the very line
//! it is missing from and writes it into the line, before any rule reads the
//! script; where the sentence leaves a doubt whom the word belongs to, the
//! script stays as it is.

use super::{CardScript, Tx};

/// A token script that lacks a word of the token some card prints: the
/// script, what the sentence says, and the script that has all of it.
const TOKENS: &[(&str, &str, &str)] = &[(
    "w_1_1_human",
    "1/1 white human soldier creature token",
    "w_1_1_human_soldier",
)];

/// A line of the script: a rules line by its place, or an `SVar` by its name.
#[derive(Clone)]
pub(super) enum Line {
    Rule(usize),
    SVar(String),
}

/// Writes the missing words into the lines of `script`.
pub(super) fn correct(script: &mut CardScript) {
    for at in 0..script.rules.len() {
        let Some(sentence) = sentence(&script.rules[at]) else {
            continue;
        };
        let lines = lines_of(script, at);
        another_target(script, at, &sentence, &lines);
        token_words(script, &sentence, &lines);
    }
    haste_ends(script);
}

pub(super) fn param<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split(" | ")
        .find_map(|part| part.trim().strip_prefix(key)?.strip_prefix("$ "))
        .map(str::trim)
}

fn set_param(line: &mut String, key: &str, value: &str) {
    *line = line
        .split(" | ")
        .map(|part| match part.trim().strip_prefix(key) {
            Some(rest) if rest.starts_with("$ ") => format!("{key}$ {value}"),
            _ => part.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" | ");
}

/// What the line's own description says, in lower case and without reminder
/// text.
pub(super) fn sentence((kind, body): &(char, String)) -> Option<String> {
    let raw = param(
        body,
        match kind {
            'A' => "SpellDescription",
            'T' => "TriggerDescription",
            'S' => "Description",
            _ => return None,
        },
    )?;
    Some(without_reminders(raw).to_lowercase())
}

/// A text without what stands in parentheses.
pub(super) fn without_reminders(text: &str) -> String {
    let mut depth = 0_u8;
    text.chars()
        .filter(|c| {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth = depth.saturating_sub(1);
                    return false;
                }
                _ => {}
            }
            depth == 0
        })
        .collect()
}

/// The lines that play the rules line at `at`: itself, what a trigger
/// executes, and each `SubAbility$` after that. A line another rules line
/// plays too is left out, because its words would be those of both.
pub(super) fn lines_of(script: &CardScript, at: usize) -> Vec<Line> {
    let mut lines = vec![Line::Rule(at)];
    let body = &script.rules[at].1;
    let mut next = param(body, "Execute").or_else(|| param(body, "SubAbility"));
    while let Some(name) = next
        && let Some(body) = script.svars.get(name)
        && lines.len() < 9
    {
        let shared = script.rules.iter().enumerate().any(|(other, (_, line))| {
            other != at
                && ["Execute", "SubAbility"]
                    .iter()
                    .any(|key| param(line, key) == Some(name))
        });
        if shared {
            break;
        }
        lines.push(Line::SVar(name.to_string()));
        next = param(body, "SubAbility");
    }
    lines
}

pub(super) fn text<'a>(script: &'a CardScript, line: &Line) -> &'a str {
    match line {
        Line::Rule(at) => &script.rules[*at].1,
        Line::SVar(name) => &script.svars[name],
    }
}

pub(super) fn edit(script: &mut CardScript, line: &Line, key: &str, value: &str) {
    let body = match line {
        Line::Rule(at) => Some(&mut script.rules[*at].1),
        Line::SVar(name) => script.svars.get_mut(name),
    };
    if let Some(body) = body {
        set_param(body, key, value);
    }
}

/// "It gains haste **until end of turn**": a line that copies a permanent has
/// a parameter for the end and does not always use it, so that the line alone
/// reads like a haste without one.
fn haste_ends(script: &mut CardScript) {
    let ends = |text: &str| {
        let said = without_reminders(text).to_lowercase();
        let mut gains = said
            .split(['.', '\n'])
            .filter(|sentence| sentence.contains("gain") && sentence.contains("haste"))
            .peekable();
        gains.peek().is_some() && gains.all(|sentence| sentence.contains("until end of turn"))
    };
    let on_the_card = ends(&script.oracle);
    let bodies = script.rules.iter_mut().map(|(_, body)| body);
    for body in bodies.chain(script.svars.values_mut()) {
        if param(body, "PumpKeywords") != Some("Haste") || param(body, "PumpDuration").is_some() {
            continue;
        }
        let said = param(body, "SpellDescription").filter(|said| said.contains("haste"));
        if said.map_or(on_the_card, ends) {
            body.push_str(" | PumpDuration$ EOT");
        }
    }
}

/// "Another target creature", "up to one other target creature": the ability
/// has one target and the only thing it can be other than is the permanent
/// the ability is of. That is so for an activated ability, whose sentence
/// names nothing before it, and for a trigger whose sentence has named this
/// permanent and nothing else that is "other".
fn another_target(script: &mut CardScript, at: usize, sentence: &str, lines: &[Line]) {
    let Some(other) = sentence.find("other target ") else {
        return;
    };
    if sentence.matches("target").count() != 1 || sentence.matches("other ").count() != 1 {
        return;
    }
    let (kind, body) = &script.rules[at];
    let about_this = match kind {
        'A' => body.starts_with("AB$ "),
        _ => ["cardname", "nickname"]
            .iter()
            .any(|name| sentence[..other].contains(name)),
    };
    let mut aimed = lines
        .iter()
        .filter(|line| param(text(script, line), "ValidTgts").is_some());
    let (true, Some(line), None) = (about_this, aimed.next(), aimed.next()) else {
        return;
    };
    let line = line.clone();
    let Some(valid) = param(text(script, &line), "ValidTgts").and_then(with_other) else {
        return;
    };
    edit(script, &line, "ValidTgts", &valid);
}

/// Every alternative of a selector with `Other` in it; `None` where one has
/// the word already or is no object.
fn with_other(valid: &str) -> Option<String> {
    valid
        .split(',')
        .map(|alternative| {
            let alternative = alternative.trim();
            let (base, atoms) = alternative
                .split_once('.')
                .map_or((alternative, None), |(base, atoms)| (base, Some(atoms)));
            if matches!(base, "Any" | "Player" | "Opponent" | "Spell")
                || atoms.is_some_and(|atoms| atoms.contains("Other"))
            {
                return None;
            }
            Some(match atoms {
                Some(atoms) => format!("{base}.{atoms}+Other"),
                None => format!("{base}.Other"),
            })
        })
        .collect::<Option<Vec<_>>>()
        .map(|alternatives| alternatives.join(","))
}

/// Names the token script that has every word of the printed token.
fn token_words(script: &mut CardScript, sentence: &str, lines: &[Line]) {
    for (short, said, whole) in TOKENS {
        if !sentence.contains(said) {
            continue;
        }
        for line in lines {
            if param(text(script, line), "TokenScript") == Some(*short) {
                edit(script, line, "TokenScript", whole);
            }
        }
    }
}

impl Tx<'_> {
    /// "Each Skeleton you control gets +X/+0, where X is the number of other
    /// Skeletons you control". The count is each grown creature's own (the
    /// script's `AffectedX`), and "other" is other than that creature, not
    /// than the permanent this ability is of. Every grown creature is itself
    /// one of those counted, so it is their number less one.
    ///
    /// `None` where the bonus counts no others; the inner `None` where it
    /// does and the grown creatures are not all among the counted.
    #[allow(clippy::option_option)] // the caller tells "not this rule" from "refused"
    pub(super) fn counts_the_others(
        &mut self,
        affected: &str,
        power: Option<&str>,
        toughness: Option<&str>,
    ) -> Option<Option<String>> {
        let others = |raw: Option<&str>| {
            let name = raw?.trim().trim_start_matches('+');
            let valid = self.svars.get(name)?.trim().strip_prefix("Count$Valid ")?;
            let (base, atoms) = valid.split_once('.')?;
            let mut kept = atoms.split('+').filter(|atom| *atom != "Other").peekable();
            (name.starts_with("Affected") && atoms.split('+').any(|atom| atom == "Other")).then(
                || {
                    if kept.peek().is_none() {
                        base.to_string()
                    } else {
                        format!("{base}.{}", kept.collect::<Vec<_>>().join("+"))
                    }
                },
            )
        };
        let counted = [others(power), others(toughness)];
        if affected == "Filter::This" || counted.iter().all(Option::is_none) {
            return None;
        }
        let mut stats = Vec::new();
        for (raw, counted) in [power, toughness].into_iter().zip(counted) {
            stats.push(match (raw.map(str::trim), counted) {
                (None | Some("0" | "+0"), _) => "Amount::Fixed(0)".to_string(),
                (Some(_), Some(valid)) if self.filter_expr(&valid).as_deref() == Some(affected) => {
                    let name = self.body.filter_static("COUNTED", affected);
                    format!(
                        "Amount::Difference {{ left: &Amount::CountOf {{ filter: &{name}, \
                         zone: ZoneSel::Battlefield }}, right: &Amount::Fixed(1) }}"
                    )
                }
                _ => {
                    return Some(
                        self.deny("a count of others than the creature that grows".to_string()),
                    );
                }
            });
        }
        Some(Some(format!(
            "Modifier::ModifyPTByAmount {{ power: {}, toughness: {} }}",
            stats[0], stats[1]
        )))
    }
}
