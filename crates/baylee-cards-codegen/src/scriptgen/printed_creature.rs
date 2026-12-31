//! "Each Ally **creature** you control": the noun a selector leaves out.
//!
//! The reference writes a creature type alone, `Ally.YouCtrl`, where the card
//! prints "Ally creature". A kindred card has the type and is no creature
//! (CR 308.2), so the two are different sets. [`correct`] writes the noun
//! into the selector where the sentence of its line has it.

use std::cmp::Ordering;

use super::CardScript;
use super::as_printed::{Line, edit, lines_of, param, sentence, text, without_reminders};
use baylee_core::generated::subtypes;

mod kindred;
pub(crate) use kindred::as_printed;
pub(super) use kindred::plural;

/// The parameters that select what a line is about.
const SELECTORS: &[&str] = &[
    "Affected",
    "CardChoices",
    "ChangeType",
    "ValidCard",
    "ValidCards",
    "ValidTgts",
];

/// The parameters that say what has to be there.
const CONDITIONS: &[&str] = &["ConditionPresent", "IsPresent"];

/// Writes the noun into the selectors of `script`.
pub(super) fn correct(script: &mut CardScript) {
    // A script writes the end of a line as `\n`.
    let card = printed(&script.oracle).replace("\\n", "\n");
    for at in 0..script.rules.len() {
        let Some(said) = sentence(&script.rules[at]) else {
            continue;
        };
        let said = without_quotes(as_the_card_says(&card, &said));
        let lines = lines_of(script, at);
        // A trigger's own selector is in the words before the comma, those of
        // what it does are in the words after it. Between the two stands what
        // it asks for: "if you control a Griffin creature,".
        match said.split_once(", ") {
            Some((event, does)) if script.rules[at].0 == 'T' => {
                let (asks, does) = does
                    .strip_prefix("if ")
                    .and_then(|rest| rest.split_once(", "))
                    .unwrap_or(("", does));
                name_the_creature(script, &card, event, SELECTORS, &lines[..1]);
                name_the_creature(script, &card, asks, CONDITIONS, &lines[..1]);
                name_with_conditions(script, &card, does, &lines[1..]);
            }
            _ => name_with_conditions(script, &card, &said, &lines),
        }
        counts_yours(script, &said, &lines);
    }
    // A chapter is an `SVar` with a sentence of its own.
    let chapters: Vec<_> = script
        .svars
        .iter()
        .filter_map(|(name, body)| {
            let said = param(body, "SpellDescription")?;
            Some((name.clone(), without_quotes(&printed(said))))
        })
        .collect();
    for (name, said) in chapters {
        name_the_creature(script, &card, &said, SELECTORS, &[Line::SVar(name)]);
    }
}

/// The line of the card's text (`card`) that a script describes as `said`, or
/// the description where no line is it.
fn as_the_card_says<'a>(card: &'a str, said: &'a str) -> &'a str {
    line_described(card, said).unwrap_or(said)
}

/// The line of the card's text (`card`) that a script describes as `said`. A
/// description may use other words, "all Wizards" for "Wizard creatures": the
/// line is the one that shares most of its words, two in three at least.
pub(super) fn line_described<'a>(card: &'a str, said: &str) -> Option<&'a str> {
    let described = said.split_whitespace().collect::<Vec<_>>();
    let mut nearest = ("", 0, false);
    for line in card.lines() {
        let mut left = line.split_whitespace().collect::<Vec<_>>();
        let all = described.len() + left.len();
        let shared = described
            .iter()
            .filter(|word| {
                let at = left.iter().position(|other| other == *word);
                at.map(|at| left.swap_remove(at)).is_some()
            })
            .count();
        // In thousandths of all words of the two.
        let share = 2_000 * shared / all.max(1);
        match share.cmp(&nearest.1) {
            Ordering::Greater => nearest = (line, share, false),
            Ordering::Equal => nearest.2 = true,
            Ordering::Less => {}
        }
    }
    match nearest {
        (line, 667.., false) => Some(line),
        _ => None,
    }
}

/// Writes the noun into the selectors and the conditions of `lines`. "You may
/// put a Goblin creature card onto the battlefield. Then if you control ten
/// or more Goblins" prints it for the first and not for the second, so each
/// is held against its own words.
fn name_with_conditions(script: &mut CardScript, card: &str, said: &str, lines: &[Line]) {
    let asks_for_something = lines.iter().any(|line| {
        let body = text(script, line);
        CONDITIONS.iter().any(|key| param(body, key).is_some())
    });
    if !asks_for_something {
        name_the_creature(script, card, said, SELECTORS, lines);
        return;
    }
    let (asked, rest) = asked_and_rest(said);
    name_the_creature(script, card, &rest, SELECTORS, lines);
    name_the_creature(script, card, &asked, CONDITIONS, lines);
}

/// The clauses of `said` that ask for something, from "if" or "as long as" to
/// the next comma or full stop, and all its other words.
fn asked_and_rest(said: &str) -> (String, String) {
    let (mut asked, mut rest) = (String::new(), String::new());
    for clause in said.split_inclusive(['.', ',', ';', '\n']) {
        let at = ["if ", "as long as "]
            .iter()
            .flat_map(|word| clause.match_indices(word))
            .map(|(at, _)| at)
            .filter(|at| *at == 0 || clause[..*at].ends_with(' '))
            .min();
        let (says, asks) = clause.split_at(at.unwrap_or(clause.len()));
        rest.push_str(says);
        asked.push_str(asks);
    }
    (asked, rest)
}

/// A printed text in lower case and without its reminders.
pub(super) fn printed(text: &str) -> String {
    without_reminders(text).to_lowercase()
}

/// A sentence without the abilities it quotes: their nouns are about what
/// those abilities select.
fn without_quotes(said: &str) -> String {
    said.split('"').step_by(2).collect::<Vec<_>>().join("\"")
}

/// How often `said` names a creature of this type: "Zombie creature", "Elf,
/// Orc, and Zombie creatures". Not counted: "non-Zombie creature", a token it
/// creates, and what something becomes ("are 1/1 green Saproling creatures").
fn printed_with_the_noun(said: &str, creature_type: &str) -> usize {
    let creature_type = creature_type.to_lowercase();
    said.match_indices(" creature")
        .filter(|(at, noun)| {
            let after = said[at + noun.len()..].trim_start_matches('s');
            let clause = said[..*at]
                .rsplit(['.', ':', ';', '"', '\n', '\u{2022}'])
                .next()
                .unwrap_or_default();
            !after.trim_start().starts_with("token")
                && !is_what_it_becomes(clause)
                && ends_in_a_list_with(clause, &creature_type)
        })
        .count()
}

/// Whether the words after the clause's last verb say what something is.
fn is_what_it_becomes(clause: &str) -> bool {
    [" are ", " is a ", " is an ", " become ", " becomes "]
        .iter()
        .filter_map(|verb| Some(&clause[clause.rfind(verb)? + verb.len() - 1..]))
        .any(|said| {
            ![" each ", " all ", " target ", " of ", " control", ","]
                .iter()
                .any(|word| said.contains(word))
        })
}

/// Whether `clause` ends in a list of types and `creature_type` is one.
fn ends_in_a_list_with(clause: &str, creature_type: &str) -> bool {
    let mut rest = clause;
    loop {
        if let Some(before) = rest.strip_suffix(creature_type)
            && (before.is_empty() || before.ends_with(' '))
        {
            return true;
        }
        let Some((before, listed)) = rest.rsplit_once(' ') else {
            return false;
        };
        // "Target player and each creature" is no list of types, and "Saga or
        // enchantment creature" says the noun of the second alone.
        if !is_creature_type(listed) {
            return false;
        }
        let Some(before) = [" and/or", " and", " or", ","]
            .iter()
            .find_map(|between| before.strip_suffix(between))
        else {
            return false;
        };
        rest = before.trim_end_matches(',');
    }
}

fn is_creature_type(word: &str) -> bool {
    subtypes::by_name(word).is_some_and(|id| subtypes::ALL_CREATURE_TYPES.contains(id))
}

/// The creature type a selector's alternative names without the noun, and the
/// alternative with it: `Goblin.YouCtrl`, `Card.Goblin+YouCtrl` or
/// `Card.Other+Goblin`.
fn with_the_noun(alternative: &str) -> Option<(&str, String)> {
    let (base, atoms) = alternative.split_once('.').unwrap_or((alternative, ""));
    let mut atoms: Vec<_> = atoms.split('+').filter(|atom| !atom.is_empty()).collect();
    let creature_type = if base == "Card" {
        let at = atoms.iter().position(|atom| is_creature_type(atom))?;
        atoms.remove(at)
    } else {
        Some(base).filter(|base| is_creature_type(base))?
    };
    if atoms.contains(&"Creature") {
        return None;
    }
    atoms.insert(0, creature_type);
    Some((creature_type, format!("Creature.{}", atoms.join("+"))))
}

/// Whether an alternative names a creature of this type, noun and all.
fn has_the_noun(alternative: &str, creature_type: &str) -> bool {
    alternative
        .strip_prefix("Creature.")
        .is_some_and(|atoms| atoms.split('+').any(|atom| atom == creature_type))
}

/// Writes the noun into the selectors of `lines`, described by `said`, for the
/// types the card itself (`card`) prints with it: a script's own description
/// may use another wording.
fn name_the_creature(
    script: &mut CardScript,
    card: &str,
    said: &str,
    keys: &[&'static str],
    lines: &[Line],
) {
    let mut found: Vec<(&Line, &str, String, String)> = Vec::new();
    let mut named: Vec<String> = Vec::new();
    for line in lines {
        for key in keys {
            let Some(selector) = param(text(script, line), key) else {
                continue;
            };
            for alternative in selector.split(',') {
                named.push(alternative.to_string());
                if let Some((creature_type, _)) = with_the_noun(alternative)
                    && printed_with_the_noun(said, creature_type) > 0
                    && (card.is_empty() || printed_with_the_noun(card, creature_type) > 0)
                {
                    let creature_type = creature_type.to_string();
                    found.push((line, *key, alternative.to_string(), creature_type));
                }
            }
        }
    }
    for (line, key, alternative, creature_type) in &found {
        // One phrase for two selectors does not say which of them it is, and
        // one that has the noun already takes a phrase too.
        let without = found.iter().filter(|other| other.3 == *creature_type);
        let with = named.iter().filter(|one| has_the_noun(one, creature_type));
        if without.count() + with.count() > printed_with_the_noun(said, creature_type) {
            continue;
        }
        let Some((_, whole)) = with_the_noun(alternative) else {
            continue;
        };
        let Some(selector) = param(text(script, line), key) else {
            continue;
        };
        let selector = selector
            .split(',')
            .map(|part| {
                if part == alternative {
                    whole.as_str()
                } else {
                    part
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        edit(script, line, key, &selector);
        // A count of the same objects in the same line is about them too.
        if let Some(count) = param(text(script, line), "ChoiceAmount")
            && let Some(counted) = count.strip_prefix("Count$Valid ")
            && counted == alternative
        {
            edit(
                script,
                line,
                "ChoiceAmount",
                &format!("Count$Valid {whole}"),
            );
        }
    }
}

/// "For each equipped attacking creature **you control**": the count has no
/// word about who controls what it counts.
fn counts_yours(script: &mut CardScript, said: &str, lines: &[Line]) {
    let Some((_, counted)) = said.split_once("for each ") else {
        return;
    };
    let counted = counted.split(['.', ',']).next().unwrap_or_default();
    if !counted.ends_with(" creature you control") || said.matches("for each ").count() != 1 {
        return;
    }
    let names: Vec<_> = lines
        .iter()
        .flat_map(|line| text(script, line).split(" | "))
        .filter_map(|part| part.trim().split_once("$ "))
        .map(|(_, value)| value.trim().to_string())
        .collect();
    let mut counts = script.svars.iter_mut().filter(|(name, body)| {
        names.contains(*name)
            && body
                .strip_prefix("Count$Valid Creature.")
                .is_some_and(|atoms| !atoms.contains("Ctrl") && !atoms.contains(['/', ',', ' ']))
    });
    if let (Some((_, body)), None) = (counts.next(), counts.next()) {
        body.push_str("+YouCtrl");
    }
}
