//! A new creature type, a new card type and a new colour replace different
//! things (CR 205.1a–b, 105.3). Read each from the words after “becomes”.

use super::{CardScript, Line, described_lines, param, set_param, text};
use baylee_core::generated::subtypes;

pub(super) fn correct(script: &mut CardScript) {
    for (said, lines) in described_lines(script) {
        for line in lines {
            let body = text(script, &line);
            let change = if param(body, "Mode") == Some("Continuous") {
                static_types(body, &said)
            } else if ["AB", "SP", "DB"]
                .iter()
                .any(|key| param(body, key) == Some("Animate"))
            {
                animate(body, &said)
            } else {
                None
            };
            if let Some(change) = change {
                match line {
                    Line::Rule(i) => script.rules[i].1 = change,
                    Line::SVar(name) => {
                        script.svars.insert(name, change);
                    }
                }
            }
        }
    }
}

fn creature(word: &str) -> bool {
    subtypes::by_name(word).is_some_and(|id| subtypes::ALL_CREATURE_TYPES.contains(id))
}

/// “Is a blue Fish” replaces creature types, while “is a blue Fish
/// creature” sets card types too.
fn static_types(body: &str, said: &str) -> Option<String> {
    if param(body, "RemoveCardTypes") != Some("True")
        || param(body, "RemoveCreatureTypes") != Some("True")
    {
        return None;
    }
    let subtype = param(body, "AddType")?.strip_prefix("Creature & ")?;
    let (_, description) = said.rsplit_once(" is a ")?;
    if !creature(subtype)
        || !description
            .split([' ', '.', ','])
            .any(|word| word.eq_ignore_ascii_case(subtype))
        || description
            .split([' ', '.', ','])
            .any(|word| word == "creature")
    {
        return None;
    }
    let mut result = body
        .split(" | ")
        .filter(|field| field.trim() != "RemoveCardTypes$ True")
        .collect::<Vec<_>>()
        .join(" | ");
    set_param(&mut result, "AddType", subtype);
    Some(result)
}

fn animate(body: &str, said: &str) -> Option<String> {
    let (_, change) = said.split_once(" becomes ")?;
    if change.contains(" in addition to ") || change.contains(" becomes ") {
        return None;
    }
    let types = param(body, "Types")?;
    let mut result = body.to_owned();
    let words = change.split([' ', ',', '.']).collect::<Vec<_>>();
    if let Some(color) = param(body, "Colors")
        && param(body, "OverwriteColors").is_none()
        && words.iter().any(|w| w.eq_ignore_ascii_case(color))
    {
        result.push_str(" | OverwriteColors$ True");
    }
    // “Artifact creature” and “still a …” retain earlier types (CR 205.1b).
    if !said.contains("still ") && !change.contains("artifact creature") {
        let names = types.split(',').map(str::trim).collect::<Vec<_>>();
        let named =
            |name: &&str| creature(name) && words.iter().any(|w| w.eq_ignore_ascii_case(name));
        if names.iter().all(named) && param(body, "RemoveCreatureTypes").is_none() {
            result.push_str(" | RemoveCreatureTypes$ True");
        }
        if names.contains(&"Creature")
            && words.contains(&"creature")
            && names.iter().any(named)
            && names
                .iter()
                .all(|n| matches!(*n, "Creature" | "Legendary") || named(n))
            && param(body, "RemoveCreatureTypes") == Some("True")
            && param(body, "RemoveCardTypes").is_none()
        {
            result.push_str(" | RemoveCardTypes$ True");
        }
    }
    (result != body).then_some(result)
}
