//! Names of card types in the client's language, from the shared catalog vocabulary.
use crate::i18n::Lang;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::OnceLock;

type Names = BTreeMap<&'static str, &'static str>;

fn dictionary(lang: Lang) -> &'static Names {
    static LANGUAGES: [OnceLock<Names>; Lang::SUPPORTED.len()] =
        [const { OnceLock::new() }; Lang::SUPPORTED.len()];
    LANGUAGES[lang as usize].get_or_init(|| {
        let code = lang.catalog_code();
        include_str!("../../../data/type-names.tsv")
            .lines()
            .filter_map(|row| {
                let mut fields = row.split('\t');
                let key = fields.next()?;
                let language = fields.next()?;
                let value = fields.next()?;
                (language == code).then_some((key, value))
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
        dictionary(lang).get(english).copied().unwrap_or(english)
    }
}

/// Join fallback names in the same scripts the catalogue reads in mine-types.
fn separator(lang: Lang) -> &'static str {
    match lang {
        Lang::Ja => "・",
        Lang::ZhHans | Lang::ZhHant => "／",
        Lang::Fr => " et ",
        Lang::Es | Lang::It | Lang::PtBr | Lang::Ko => " ",
        _ => ", ",
    }
}

/// Translates a full English type line (e.g. `"Artifact Creature — Soldier"`)
/// into `lang` using the checked-in vocabulary; lines already localized or not
/// in the vocabulary are returned unchanged.
#[must_use]
pub fn type_line(line: &str, lang: Lang) -> String {
    translated_line(line, lang).into_owned()
}

/// Replaying cached text over a large pool should not allocate for entries
/// already in the selected language or without a matching type.
pub(crate) fn translated_line(line: &str, lang: Lang) -> Cow<'_, str> {
    if lang == Lang::En {
        return Cow::Borrowed(line);
    }
    let names = dictionary(lang);
    let (source, subtypes) = line
        .split_once('—')
        .map_or((line.trim(), None), |(a, b)| (a.trim(), Some(b.trim())));
    let Some(&head) = names.get(source) else {
        return Cow::Borrowed(line);
    };
    let Some(subtypes) = subtypes else {
        return Cow::Borrowed(head);
    };
    // “Land” is identical in German and English. Do not insert commas
    // into an already localised compound or an unfamiliar name on replay.
    let whole = names.get(subtypes);
    if source == head
        && whole.is_none()
        && !subtypes
            .split_whitespace()
            .map(|word| word.trim_end_matches(','))
            .any(|word| names.get(word).is_some_and(|&value| word != value))
    {
        return Cow::Borrowed(line);
    }
    let divider = match lang {
        Lang::Fr => " : ",
        Lang::ZhHans | Lang::ZhHant => "～",
        _ => " — ",
    };
    let mut translated = String::with_capacity(line.len());
    translated.push_str(head);
    translated.push_str(divider);
    if let Some(whole) = whole {
        translated.push_str(whole);
    } else {
        for (i, word) in subtypes.split_whitespace().enumerate() {
            if i != 0 {
                translated.push_str(separator(lang));
            }
            let word = word.trim_end_matches(',');
            translated.push_str(names.get(word).copied().unwrap_or(word));
        }
    }
    Cow::Owned(translated)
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
/// in `data/type-names.tsv`. German has extra names in [`token_de`].
/// Keep a proper name intact if any part is unknown.
#[must_use]
pub fn token_name(english: &str, lang: Lang) -> String {
    if lang == Lang::En {
        return english.to_string();
    }
    let dict = dictionary(lang);
    let lookup = |word: &str| {
        dict.get(word).copied().or_else(|| match lang {
            Lang::De => token_de(word),
            _ => None,
        })
    };
    if let Some(exact) = lookup(english) {
        return exact.to_string();
    }
    let mut translated = String::new();
    for word in english.split_whitespace() {
        let Some(value) = lookup(word) else {
            return english.to_owned();
        };
        if !translated.is_empty() {
            translated.push_str(separator(lang));
        }
        translated.push_str(value);
    }
    translated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_client_uses_each_catalogue_column_for_subtypes_and_token_names() {
        for (lang, cat, treasure) in [
            (Lang::En, "Cat", "Treasure"),
            (Lang::De, "Katze", "Schatz"),
            (Lang::Es, "Felino", "Tesoro"),
            (Lang::It, "Felino", "Tesoro"),
            (Lang::PtBr, "Felino", "Tesouro"),
            (Lang::Fr, "chat", "trésor"),
            (Lang::Ru, "Кошка", "Клад"),
            (Lang::Ja, "猫", "宝物"),
            (Lang::Ko, "고양이", "보물"),
            (Lang::ZhHans, "猫", "珍宝"),
            (Lang::ZhHant, "貓", "珍寶"),
        ] {
            assert_eq!(name("Cat", lang), cat);
            assert_eq!(token_name("Treasure", lang), treasure);
            assert_eq!(token_name("Marit Lage", lang), "Marit Lage");
            assert_eq!(token_name("Cat Unknown", lang), "Cat Unknown");
        }
    }

    #[test]
    fn translated_subtypes_keep_local_separators_and_known_printings_are_left_alone() {
        let unchanged = "Land — Verborgener Ort";
        assert!(matches!(
            translated_line(unchanged, Lang::De),
            Cow::Borrowed(_)
        ));
        assert_eq!(type_line(unchanged, Lang::De), unchanged);
        for (lang, words, expected) in [
            (Lang::Fr, "humain et soldat", "Créature : humain et soldat"),
            (Lang::Ja, "人間・兵士", "クリーチャー — 人間・兵士"),
            (Lang::ZhHans, "人类／士兵", "生物～人类／士兵"),
            (Lang::ZhHant, "人類／士兵", "生物～人類／士兵"),
        ] {
            assert_eq!(type_line("Creature — Human Soldier", lang), expected);
            assert_eq!(type_line(expected, lang), expected);
            assert_eq!(token_name("Human Soldier", lang), words);
        }
    }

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
