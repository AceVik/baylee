//! "Other Goblins" includes a kindred permanent that is no creature
//! (CR 308.2). Read the current printing even when the description of
//! the ability still says "Goblin creatures".

use super::{CardScript, is_creature_type, printed, printed_with_the_noun};

pub(in crate::scriptgen) fn plural(noun: &str) -> String {
    match noun {
        "elf" => "elves".into(),
        "wolf" => "wolves".into(),
        "werewolf" => "werewolves".into(),
        "mouse" => "mice".into(),
        "dwarf" => "dwarves".into(),
        "ally" => "allies".into(),
        "hero" => "heroes".into(),
        "octopus" => "octopuses".into(),
        "sheep" | "fish" | "samurai" | "ninja" | "merfolk" => noun.into(),
        _ => format!("{noun}s"),
    }
}

fn stands_alone(words: &str, name: &str) -> bool {
    if name != "Outlaw" && !is_creature_type(name) {
        return false;
    }
    let noun = name.to_lowercase();
    // A type can occur in two clauses, one of them with the noun. Do
    // not widen both when the wording can refer to different sets.
    if printed_with_the_noun(words, &noun) != 0 || is_a_kind_of_creature(words, &noun) {
        return false;
    }
    let many = plural(&noun);
    words
        .split(|c: char| !c.is_alphabetic() && c != '-')
        .any(|word| word == many)
        || words.match_indices(&noun).any(|(i, _)| {
            let before = &words[..i];
            let after = &words[i + noun.len()..];
            !after.starts_with(char::is_alphabetic)
                && !after.starts_with(" creature")
                && !after.starts_with(" token")
                && [
                    "target ",
                    "each ",
                    "another ",
                    "a ",
                    "an ",
                    "every ",
                    "other ",
                    "nontoken ",
                    ", ",
                    " or ",
                    " and ",
                ]
                .iter()
                .any(|s| before.ends_with(s))
        })
}

/// "Each creature you control that's a Food or a Golem": the types are said
/// of a creature, however far they stand from the noun.
fn is_a_kind_of_creature(words: &str, noun: &str) -> bool {
    words.match_indices("creature").any(|(at, _)| {
        let sentence = words[at..].split('.').next().unwrap_or_default();
        let Some((between, kinds)) = ["that's ", "that are ", "that is "]
            .iter()
            .filter_map(|said| sentence.split_once(said))
            .min_by_key(|(between, _)| between.len())
        else {
            return false;
        };
        // Another clause starts a selection of its own.
        if between.contains([',', ';', ':']) {
            return false;
        }
        let mut listed = true;
        for word in kinds.split_whitespace() {
            let name = word.trim_end_matches(',');
            if matches!(name, "a" | "an" | "or" | "and" | "and/or") {
                listed = true;
                continue;
            }
            if !listed {
                break;
            }
            if name == noun || name == plural(noun) {
                return true;
            }
            listed = word.ends_with(',');
        }
        false
    })
}

/// A selection or the same selection in a count. Keep the other atoms,
/// including whose permanent it is and whether it must be another one.
fn selector(value: &str, words: &str, destroy_all: bool) -> Option<String> {
    let mut changed = false;
    let parts: Vec<_> = value
        .split(',')
        .map(|part| {
            if let Some(atoms) = part.strip_prefix("Creature.")
                && atoms.split(['+', '/', '$']).any(|s| {
                    stands_alone(words, s)
                        || (destroy_all
                            && is_creature_type(s)
                            && words
                                .contains(&format!("destroy all {}.", plural(&s.to_lowercase()))))
                })
            {
                changed = true;
                format!("Card.{atoms}")
            } else {
                part.to_owned()
            }
        })
        .collect();
    changed.then(|| parts.join(","))
}

/// A choice of type does not imply a choice of card type. The noun
/// belongs to the instruction that uses the choice (CR 205.3m).
fn explicit_noun(key: &str, value: &str, words: &str, body: &str) -> Option<String> {
    let (from, to) = match key {
        // "Enchant creature or Vehicle" goes on with "enchanted permanent".
        "Affected"
            if value == "Creature"
                && body.contains("AffectedDefined$ Enchanted ")
                && words.contains("enchanted permanent ") =>
        {
            ("Creature", "Card")
        }
        "Affected" if words.contains("enchanted permanent ") => {
            ("Creature.EnchantedBy", "Card.EnchantedBy")
        }
        "ChangeValid"
            if words.contains("cards of the chosen type")
                && !words.contains("creature cards of the chosen type") =>
        {
            ("Creature.ChosenType", "Card.ChosenType")
        }
        "ChangeValid" if words.contains("a card that shares a creature type") => (
            "Creature.sharesCreatureTypeWith",
            "Card.sharesCreatureTypeWith",
        ),
        "ValidSource" if words.contains("a creature of the chosen type") => {
            ("Card.ChosenType", "Creature.ChosenType")
        }
        "ValidTgts" if words.contains("target creature card of the chosen type") => {
            ("Card.ChosenType", "Creature.ChosenType")
        }
        "ValidCreature" if words.contains("creatures of the creature type of your choice") => {
            ("Card.ChosenType", "Creature.ChosenType")
        }
        "ValidCards"
            if words.contains("other creatures you control that share a creature type") =>
        {
            (
                "Card.sharesCreatureTypeWith",
                "Creature.sharesCreatureTypeWith",
            )
        }
        _ => return None,
    };
    value.strip_prefix(from).map(|rest| format!("{to}{rest}"))
}

fn creature_count(raw: &str, words: &str) -> Option<String> {
    let (_, list) = words.split_once("for each creature you control that's ")?;
    let alternatives = raw
        .split(',')
        .map(|part| {
            let name = part.strip_suffix(".YouCtrl")?;
            (is_creature_type(name)
                && list
                    .split(|c: char| !c.is_alphabetic())
                    .any(|s| s == name.to_lowercase()))
            .then(|| format!("Creature.{name}+YouCtrl"))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(alternatives.join(","))
}

fn corrected(body: &str, words: &str) -> Option<String> {
    for prefix in ["Count$Valid ", "Count$ThisTurnEntered_Battlefield_"] {
        if let Some(raw) = body.strip_prefix(prefix) {
            return creature_count(raw, words)
                .or_else(|| selector(raw, words, false))
                .map(|fixed| format!("{prefix}{fixed}"));
        }
    }
    let mut changed = false;
    let parts: Vec<_> = body
        .split(" | ")
        .map(|part| {
            if let Some((key, value)) = part.split_once("$ ")
                && matches!(
                    key,
                    "Affected"
                        | "ValidCard"
                        | "ValidCards"
                        | "ValidTgts"
                        | "ValidSource"
                        | "ValidAttacker"
                        | "ValidCreature"
                        | "ChangeValid"
                        | "RepeatCards"
                        | "DiscardValid"
                        | "SacValid"
                        | "IsPresent"
                        | "ConditionPresent"
                        | "CardChoices"
                        | "ChangeType"
                        | "Defined"
                )
            {
                let prefix = if key == "Defined" { "Valid " } else { "" };
                if let Some(raw) = value.strip_prefix(prefix)
                    && let Some(fixed) = explicit_noun(key, raw, words, body)
                        .or_else(|| selector(raw, words, body.starts_with("DB$ DestroyAll ")))
                {
                    changed = true;
                    return format!("{key}$ {prefix}{fixed}");
                }
            }
            part.to_owned()
        })
        .collect();
    changed.then(|| parts.join(" | "))
}

pub(crate) fn as_printed(script: &CardScript, oracle: &str) -> Option<CardScript> {
    let mut out = None;
    // "Target [Wolf or Werewolf] creature": cleave's brackets are no words.
    let words = printed(oracle).replace(['[', ']'], "");
    for (i, (_, body)) in script.rules.iter().enumerate() {
        // "When you do" follows the sacrifice, including that of a
        // kindred permanent. Do not narrow that same event a second time.
        if body.starts_with("AB$ Sacrifice ")
            && let Some(kind) = body.split(" | ").find_map(|s| s.strip_prefix("SacValid$ "))
            && is_creature_type(kind)
            && words.contains(&format!(
                "sacrifice a {}. when you do,",
                kind.to_lowercase()
            ))
            && let Some(next) = body
                .split(" | ")
                .find_map(|s| s.strip_prefix("SubAbility$ "))
            && let Some(trigger) = script.svars.get(next)
            && trigger.starts_with("DB$ ImmediateTrigger ")
            && trigger.contains("ConditionDefined$ RememberedLKI | ConditionPresent$ Creature |")
        {
            out.get_or_insert_with(|| script.clone()).svars.insert(
                next.into(),
                trigger.replace("ConditionPresent$ Creature |", "ConditionPresent$ Card |"),
            );
        }
        if let Some(line) = corrected(body, &words) {
            out.get_or_insert_with(|| script.clone()).rules[i].1 = line;
        }
    }
    for (name, body) in &script.svars {
        if let Some(line) = corrected(body, &words) {
            out.get_or_insert_with(|| script.clone())
                .svars
                .insert(name.clone(), line);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{corrected, selector};

    #[test]
    fn the_type_alone_includes_kindred_cards_and_keeps_the_other_requirements() {
        assert_eq!(
            selector(
                "Creature.Other+Elf+YouCtrl",
                "other elves you control",
                false
            )
            .as_deref(),
            Some("Card.Other+Elf+YouCtrl")
        );
        assert_eq!(
            corrected(
                "Count$Valid Creature.Ally+YouCtrl",
                "for each ally you control"
            )
            .as_deref(),
            Some("Count$Valid Card.Ally+YouCtrl")
        );
        assert_eq!(
            selector(
                "Creature.Wolf,Creature.Bear",
                "wolves and bear creatures",
                false
            )
            .as_deref(),
            Some("Card.Wolf,Creature.Bear")
        );
    }

    #[test]
    fn an_explicit_creature_requirement_stays_on_its_clause() {
        let line = "goblin creatures you control get +1/+1. destroy all goblins.";
        assert_eq!(selector("Creature.Goblin+YouCtrl", line, false), None);
        assert_eq!(
            selector("Creature.Goblin", line, true).as_deref(),
            Some("Card.Goblin")
        );
        assert_eq!(
            selector("Creature.Elf", "create an elf creature token.", false),
            None
        );
        assert_eq!(
            selector("Creature.Ally", "other ally creatures you control", false),
            None
        );
    }

    /// "Cards of the chosen type" takes any card of it, "creature cards of
    /// the chosen type" only creatures.
    #[test]
    fn a_chosen_type_keeps_the_noun_in_front_of_it() {
        let dig = "DB$ Dig | DigNum$ 3 | ChangeValid$ Creature.ChosenType";
        assert_eq!(
            corrected(
                dig,
                "put all creature cards of the chosen type into your hand"
            ),
            None
        );
        assert_eq!(
            corrected(dig, "put all cards of the chosen type into your hand").as_deref(),
            Some("DB$ Dig | DigNum$ 3 | ChangeValid$ Card.ChosenType")
        );
    }

    /// "Enchanted permanent gets +1/+1" on an Aura for a creature or Vehicle.
    #[test]
    fn an_enchanted_permanent_need_not_be_a_creature() {
        let gets = "Mode$ Continuous | AffectedDefined$ Enchanted | Affected$ Creature";
        assert_eq!(
            corrected(gets, "enchanted permanent gets +1/+1.").as_deref(),
            Some("Mode$ Continuous | AffectedDefined$ Enchanted | Affected$ Card")
        );
        assert_eq!(corrected(gets, "enchanted creature gets +1/+1."), None);
    }

    /// "Each creature you control that's a Food or a Golem" and "a creature
    /// that's a Goblin" select creatures; "Goblins you control" does not.
    #[test]
    fn a_creature_that_is_a_golem_is_a_creature() {
        let filter = "Creature.Food+YouCtrl,Creature.Golem+YouCtrl";
        assert_eq!(
            selector(
                filter,
                "each creature you control that's a food or a golem gets +2/+2 and has trample.",
                false
            ),
            None
        );
        assert_eq!(
            selector(
                "Creature.Goblin+YouCtrl",
                "creatures you control that are goblins, elves, or dwarves have haste.",
                false
            ),
            None
        );
        // Another sentence of the card has a noun of its own.
        assert_eq!(
            selector(
                "Creature.Goblin+YouCtrl",
                "goblins you control have haste. target creature that's a dwarf gets +1/+0.",
                false
            )
            .as_deref(),
            Some("Card.Goblin+YouCtrl")
        );
    }
}
