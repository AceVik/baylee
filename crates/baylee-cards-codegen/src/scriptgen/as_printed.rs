//! Where a script leaves out a word its card prints, or has one it does not.
//!
//! The reference plays some sentences a little wider than they are: "another
//! target creature" without the "another", "Human Soldier" tokens without the
//! Soldier. [`correct`] reads such a word off the description of the very line
//! it is missing from and writes it into the line, before any rule reads the
//! script; where the sentence leaves a doubt whom the word belongs to, the
//! script stays as it is. A few sentences it plays narrower: "target creature"
//! as one of the player's own. There the word is taken out.

use super::printed_creature::{line_described, printed};
use super::targets::strip_atom_from_alt;
use super::{CardScript, Tx};

mod types;

/// A token script that lacks a word of the token some card prints: the
/// script, what the sentence says, and the script that has all of it.
const TOKENS: &[(&str, &str, &str)] = &[(
    "w_1_1_human",
    "1/1 white human soldier creature token",
    "w_1_1_human_soldier",
)];

/// A line of the script: a rules line by its place, or an `SVar` by its name.
#[derive(Clone, PartialEq, Eq)]
pub(super) enum Line {
    Rule(usize),
    SVar(String),
}

/// The two versions of the activation name the same target and have the
/// same costs. The kind of counter is chosen only on resolution (CR 608.2d).
fn one_counter_choice(script: &mut CardScript) {
    let [('A', first), ('A', second)] = script.rules.as_slice() else {
        return;
    };
    if script
        .oracle
        .ends_with("Put a +0/+1 counter or a +1/+0 counter on target creature.")
        && param(first, "AB") == Some("PutCounter")
        && param(first, "ValidTgts") == Some("Creature")
        && param(first, "CounterType") == Some("P1P0")
        && param(second, "CounterType") == Some("P0P1")
        && param(first, "Cost") == param(second, "Cost")
        && param(second, "AB") == Some("PutCounter")
        && param(second, "ValidTgts") == Some("Creature")
    {
        script.rules.pop();
        let line = &mut script.rules[0].1;
        *line = line.replace("CounterType$ P1P0", "CounterTypes$ P0P1,P1P0");
    }
}

/// Writes the missing words into the lines of `script`.
pub(super) fn correct(script: &mut CardScript) {
    one_counter_choice(script);
    for at in 0..script.rules.len() {
        let Some(sentence) = sentence(&script.rules[at]) else {
            continue;
        };
        let lines = lines_of(script, at);
        let (kind, body) = &mut script.rules[at];
        if *kind == 'A'
            && param(body, "AB").is_some()
            && param(body, "SorcerySpeed").is_none()
            && sentence.trim_end().ends_with("activate only as a sorcery.")
        {
            body.push_str(" | SorcerySpeed$ True");
        }
        if *kind == 'R'
            && sentence.starts_with("if a red instant or sorcery spell you control ")
            && param(body, "ValidSource") == Some("Instant.YouCtrl,Sorcery.YouCtrl")
        {
            set_param(
                body,
                "ValidSource",
                "Instant.Red+YouCtrl,Sorcery.Red+YouCtrl",
            );
        }
        another_target(script, at, &sentence, &lines);
        correct_combat_and_damage(script, at, &sentence, &lines);
        // Eligibility for surge does not establish that it was paid.
        if sentence.contains("surge cost was paid") {
            for line in &lines {
                if param(text(script, line), "Condition") == Some("Surge") {
                    edit(script, line, "Condition", "AltCost");
                }
            }
        }
        if sentence.contains("with lesser power") {
            for line in &lines {
                if let Some(valid) = param(text(script, line), "ValidTgts")
                    && valid.contains("powerLE")
                {
                    let strict = valid.replace("powerLE", "powerLT");
                    edit(script, line, "ValidTgts", &strict);
                }
            }
        }
        token_words(script, &sentence, &lines);
        return_control(script, &sentence, &lines);
    }
    haste_ends(script);
    types::correct(script);
    anybodys_target(script);
}

fn correct_combat_and_damage(script: &mut CardScript, at: usize, said: &str, lines: &[Line]) {
    let rule = &script.rules[at].1;
    if said.contains("you were dealt ")
        && said.contains(" damage this turn")
        && let Some(check) = param(rule, "CheckSVar")
        && let Some(amount) = script.svars.get_mut(check)
        && amount == "Count$LifeYouLostThisTurn"
    {
        *amount = "Count$DamageYouTookThisTurn".to_string();
    }
    // The granted trigger belongs to the attacker. Its damage can be
    // increased or prevented before it causes any loss of life.
    if said.contains("it deals 1 damage to defending player")
        && let Some(trigger) = param(rule, "Triggers").and_then(|name| script.svars.get(name))
        && param(trigger, "Mode") == Some("Attacks")
        && let Some(action) = param(trigger, "Execute").map(str::to_string)
        && let Some(effect) = script.svars.get_mut(&action)
        && param(effect, "DB") == Some("LoseLife")
        && param(effect, "Defined") == Some("TriggeredDefendingPlayer")
        && param(effect, "LifeAmount") == Some("1")
    {
        set_param(effect, "DB", "DealDamage");
        *effect = effect.replace("LifeAmount$", "NumDmg$");
    }
    for line in lines {
        let body = text(script, line);
        if param(body, "DB") == Some("UntapAll")
            && param(body, "ValidCards") == Some("Creature.YouCtrl+attacking")
            && said.contains("untap all attacking creatures")
        {
            edit(script, line, "ValidCards", "Creature.attacking");
        } else if param(body, "DB") == Some("CopyPermanent")
            && param(body, "AddTypes") == Some("Creature & Construct")
            && said.contains("construct artifact creature")
        {
            edit(script, line, "AddTypes", "Artifact & Creature & Construct");
        }
    }
}

/// A card put onto the battlefield by an effect enters under its
/// controller's control unless the text specifies another player (CR 110.2a).
fn return_control(script: &mut CardScript, said: &str, lines: &[Line]) {
    for line in lines {
        let body = text(script, line);
        if param(body, "Destination") != Some("Battlefield") {
            continue;
        }
        if param(body, "Defined") == Some("Remembered")
            && param(body, "GainControl") == Some("True")
            && said.contains("return that card to the battlefield under its owner's control")
        {
            edit(script, line, "GainControl", "False");
        } else if param(body, "DB") == Some("ChangeZoneAll")
            && param(body, "ChangeType") == Some("Card.ExiledWithSource")
            && param(body, "GainControl").is_none()
            && said.contains("to the battlefield under your control")
            && let Line::SVar(name) = line
            && let Some(back) = script.svars.get_mut(name)
        {
            back.push_str(" | GainControl$ True");
        }
    }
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
            'S' | 'R' => "Description",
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

/// Whether a printed line says of its target what `atom` asks for: that the
/// player controls it, or that an opponent does. True for every other atom.
fn says_whose(line: &str, atom: &str) -> bool {
    let words: &[&str] = match atom {
        // A spell is somebody's who casts it: "target spell you cast".
        "YouCtrl" => &["control", "you own", "you cast", "your graveyard"],
        // "Another player controls", "each other player's".
        "OppCtrl" | "YouDontCtrl" => &[
            "opponent",
            "other player",
            "don't control",
            "nor control",
            "defending player",
            "that player",
            "they control",
        ],
        _ => return true,
    };
    line.split(['.', ':', ';']).any(|sentence| {
        let Some((before, rest)) = sentence.split_once("target ") else {
            return false;
        };
        // "Return from your graveyard ... target cards."
        if atom == "YouCtrl" && before.contains("your graveyard") {
            return true;
        }
        rest.split("target ").any(|part| {
            // Stop where the effect begins. In "gets +1/+1 for each Forest
            // you control" the Forest is yours, the target need not be.
            let end = [
                " gets ",
                " get ",
                " gains ",
                " gain ",
                " for each ",
                " where ",
            ]
            .iter()
            .filter_map(|word| part.find(word))
            .min()
            .unwrap_or(part.len());
            words.iter().any(|word| part[..end].contains(word))
        })
    })
}

/// The lines a description is about: each line of the script that has one, and
/// what it goes on to do up to the next that has its own.
fn described_lines(script: &CardScript) -> Vec<(String, Vec<Line>)> {
    let own = |line: &Line| param(text(script, line), "SpellDescription").is_some();
    let rules = (0..script.rules.len()).filter_map(|at| {
        let mut lines = lines_of(script, at);
        let next = lines.iter().skip(1).position(own);
        lines.truncate(next.map_or(lines.len(), |next| next + 1));
        Some((sentence(&script.rules[at])?, lines))
    });
    // A mode and a chapter have a sentence of their own, and no rules line.
    let modes = script.svars.iter().filter_map(|(name, body)| {
        let said = printed(param(body, "SpellDescription")?);
        let mut lines = vec![Line::SVar(name.clone())];
        let mut next = param(body, "SubAbility");
        while let Some((name, body)) = next.and_then(|name| script.svars.get_key_value(name))
            && !own(&Line::SVar(name.clone()))
            && lines.len() < 9
        {
            lines.push(Line::SVar(name.clone()));
            next = param(body, "SubAbility");
        }
        Some((said, lines))
    });
    rules.chain(modes).collect()
}

/// The printed line a description is about: the one that has it word for word, else
/// the one that shares most of its words. A script may describe one line in two
/// halves, and half a line shares too few words with the whole.
fn printed_line<'a>(card: &'a str, described: &str) -> Option<&'a str> {
    let mut whole = card.lines().filter(|line| line.contains(described));
    match (whole.next(), whole.next()) {
        (Some(line), None) if !described.is_empty() => Some(line),
        _ => line_described(card, described),
    }
}

/// "Target creature" and no word about whose: a line that lets a player choose
/// only among their own creatures, or only among an opponent's, asks for more
/// than the card does (CR 115.1). It is held against the printed line that its
/// description describes. Where there is none, and where one of the descriptions
/// that lead to it says whose, the script stays as it is.
fn anybodys_target(script: &mut CardScript) {
    // A script writes the end of a line as `\n`.
    let card = printed(&script.oracle).replace("\\n", "\n");
    let mut said: Vec<(Line, Vec<Option<&str>>)> = Vec::new();
    for (described, lines) in described_lines(script) {
        let line_of_the_card =
            printed_line(&card, described.trim()).filter(|line| line.contains("target "));
        for line in lines {
            if param(text(script, &line), "ValidTgts").is_none() {
                continue;
            }
            match said.iter_mut().find(|(other, _)| *other == line) {
                Some((_, printed)) => printed.push(line_of_the_card),
                None => said.push((line, vec![line_of_the_card])),
            }
        }
    }
    for (line, printed) in said {
        let Some(printed) = printed.into_iter().collect::<Option<Vec<_>>>() else {
            continue;
        };
        let valid = param(text(script, &line), "ValidTgts").unwrap_or_default();
        let mut anybodys = valid.to_string();
        for atom in ["YouCtrl", "OppCtrl", "YouDontCtrl"] {
            if !printed.iter().any(|line| says_whose(line, atom)) {
                anybodys = anybodys
                    .split(',')
                    .map(|alternative| {
                        strip_atom_from_alt(alternative, atom)
                            .unwrap_or_else(|| alternative.to_string())
                    })
                    .collect::<Vec<_>>()
                    .join(",");
            }
        }
        if anybodys != valid {
            edit(script, &line, "ValidTgts", &anybodys);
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
    /// Just the current ability's description, without reminder text.
    pub(super) fn rule_sentence(&self) -> Option<String> {
        sentence(self.rules.get(self.current_rule_idx?)?)
    }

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
