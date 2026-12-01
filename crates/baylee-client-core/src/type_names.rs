//! Names of card types in the client's language, from the shared catalog vocabulary.
use crate::i18n::Lang;
use std::collections::BTreeMap;
use std::sync::OnceLock;

fn german() -> &'static BTreeMap<&'static str, &'static str> {
    static GERMAN: OnceLock<BTreeMap<&str, &str>> = OnceLock::new();
    GERMAN.get_or_init(|| {
        include_str!("../../../data/type-names.tsv")
            .lines()
            .filter_map(|row| {
                let mut fields = row.split('\t');
                let key = fields.next()?;
                let lang = fields.next()?;
                let value = fields.next()?;
                (lang == "de").then_some((key, value))
            })
            .collect()
    })
}

/// Translate one type or subtype, falling back to its canonical name.
#[must_use]
pub fn name(english: &str, lang: Lang) -> &str {
    if lang == Lang::En {
        english
    } else {
        german().get(english).copied().unwrap_or(english)
    }
}

/// The shared dictionary for assembling full type lines.
pub(crate) fn dictionary() -> &'static BTreeMap<&'static str, &'static str> {
    german()
}

/// Translates a full English type line (e.g. `"Artifact Creature — Soldier"`)
/// into `lang` using the checked-in vocabulary; lines already localized or not
/// in the vocabulary are returned unchanged.
#[must_use]
pub fn type_line(line: &str, lang: Lang) -> String {
    if lang == Lang::En {
        return line.into();
    }
    let names = german();
    let (head, subtypes) = line
        .split_once('—')
        .map_or((line.trim(), None), |(a, b)| (a.trim(), Some(b.trim())));
    let Some(head) = names.get(head) else {
        return line.into();
    };
    let Some(subtypes) = subtypes else {
        return (*head).into();
    };
    let translated = if let Some(whole) = names.get(subtypes) {
        (*whole).into()
    } else {
        subtypes
            .split_whitespace()
            .map(|word| {
                let word = word.trim_end_matches(',');
                names.get(word).copied().unwrap_or(word)
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!("{head} — {translated}")
}

/// German translations for common Magic token names that are not themselves
/// creature/artifact subtypes in `data/type-names.tsv`.
fn token_de(english: &str) -> Option<&'static str> {
    Some(match english {
        "Axe" => "Axt",
        "Banana" => "Banane",
        "Blood" => "Blut",
        "Butterfly" => "Schmetterling",
        "Cadet" => "Kadett",
        "Carnivore" => "Fleischfresser",
        "Copy" => "Kopie",
        "Cursed" => "Verflucht",
        "Deserter" => "Deserteur",
        "Eldrazi Scion" => "Eldrazi-Spross",
        "Eldrazi Spawn" => "Eldrazi-Ausgeburt",
        "Etherium Cell" => "Etheriumzelle",
        "Feather" => "Feder",
        "Goblin Army" => "Goblin-Armee",
        "Gold" => "Gold",
        "Graveborn" => "Grabgeborener",
        "Hero" => "Held",
        "Hornet" => "Hornisse",
        "Incubator" => "Inkubator",
        "Inkling" => "Tintling",
        "Junk" | "Scrap" => "Schrott",
        "Map" => "Karte",
        "Mask" => "Maske",
        "Minor Demon" => "Niederer Dämon",
        "Munitions" => "Munition",
        "Officer" => "Offizier",
        "Orb" => "Kugel",
        "Orc Army" => "Ork-Armee",
        "Phyrexian Germ" => "Phyrexianer-Keim",
        "Powerstone" => "Kraftstein",
        "Prism" => "Prisma",
        "Rock" => "Fels",
        "Royal" => "Königlich",
        "Sand Warrior" => "Sand-Krieger",
        "Sculpture" => "Skulptur",
        "Serf" => "Leibeigener",
        "Settlement" => "Siedlung",
        "Shard" | "Splinter" => "Splitter",
        "Sliver Army" => "Remasuri-Armee",
        "Spawn" => "Ausgeburt",
        "Stone Boulder" => "Felsbrocken",
        "Sturdy Shield" => "Stabiler Schild",
        "Sword" => "Schwert",
        "Tentacle" => "Tentakel",
        "Villain" => "Schurke",
        "Virtuous" => "Tugendhaft",
        "Wasp" => "Wespe",
        "Wicked" => "Boshaft",
        "Wolves of the Hunt" => "Wölfe der Jagd",
        "Wood" => "Holz",
        "Young Hero" => "Junger Held",
        "Zombie Army" => "Zombie-Armee",
        _ => return None,
    })
}

/// Localizes a token's projected English name into `lang`.
///
/// Most tokens are named after their subtype(s) (CR 111.4, e.g. `Soldier`,
/// `Treasure`, `Food`, `Clue`, `Ally`, `Human Soldier`), which already live
/// in `data/type-names.tsv`; non-subtype standard Magic tokens (`Blood`,
/// `Powerstone`, `Eldrazi Spawn`, `Zombie Army`, Roles, etc.) are translated
/// via [`token_de`]; proper legendary token names (`Marit Lage`, `Ragavan`,
/// `Smaug`) stay unchanged.
#[must_use]
pub fn token_name(english: &str, lang: Lang) -> String {
    if lang == Lang::En {
        return english.to_string();
    }
    let dict = german();
    if let Some(exact) = dict.get(english).copied().or_else(|| token_de(english)) {
        return exact.to_string();
    }
    let words: Vec<&str> = english.split_whitespace().collect();
    if words.len() >= 2 {
        let mut translated = Vec::with_capacity(words.len());
        let mut all_known = true;
        for word in words {
            if let Some(de) = dict.get(word).copied().or_else(|| token_de(word)) {
                translated.push(de);
            } else {
                all_known = false;
                break;
            }
        }
        if all_known {
            return translated.join(", ");
        }
    }
    english.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_names_localize_to_german_and_keep_proper_names() {
        assert_eq!(token_name("Soldier", Lang::De), "Soldat");
        assert_eq!(token_name("Treasure", Lang::De), "Schatz");
        assert_eq!(token_name("Food", Lang::De), "Speise");
        assert_eq!(token_name("Clue", Lang::De), "Hinweis");
        assert_eq!(token_name("Ally", Lang::De), "Verbündeter");
        assert_eq!(token_name("Blood", Lang::De), "Blut");
        assert_eq!(token_name("Powerstone", Lang::De), "Kraftstein");
        assert_eq!(token_name("Eldrazi Spawn", Lang::De), "Eldrazi-Ausgeburt");
        assert_eq!(token_name("Human Soldier", Lang::De), "Mensch, Soldat");
        assert_eq!(token_name("Marit Lage", Lang::De), "Marit Lage");
        assert_eq!(token_name("Soldier", Lang::En), "Soldier");
        assert_eq!(token_name("Treasure", Lang::En), "Treasure");
    }
}
