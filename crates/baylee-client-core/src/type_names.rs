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
    // A head no printing ever had is composed of the ones some printing did
    // (report 01a280a4: "Basic Artifact Land — Forest" under a Mycosynth
    // Lattice stood in English, its subtype with it, beside "Artefakt,
    // Land"); a head that is not English type words at all is left alone.
    let known = names.get(source).copied();
    let composed = match known {
        Some(_) => None,
        None => match composed_head(source, names, lang) {
            Some(made) => Some(made),
            None => return Cow::Borrowed(line),
        },
    };
    let head: &str = composed.as_deref().or(known).unwrap_or_default();
    let Some(subtypes) = subtypes else {
        return composed.map_or(Cow::Borrowed(known.unwrap_or_default()), Cow::Owned);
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

/// An English type line's head (its supertypes and card types) that no
/// printing has, put together from heads some printing does have: what an
/// effect makes of a card no card is printed as (a Forest under a Mycosynth
/// Lattice is a "Basic Artifact Land", which German prints nowhere, while
/// "Basic Land" and "Artifact" it does). The supertypes stand with the
/// longest run of card types they are printed with ("Standardland"), or
/// alone where the vocabulary has them alone; the runs are joined as the
/// language joins two names. `None` where a word is no English supertype or
/// card type (a line already in the player's language) or a piece has no
/// name in it: then the line stays as it came.
fn composed_head(source: &str, names: &Names, lang: Lang) -> Option<String> {
    use baylee_core::types::{SupertypeSet, TypeSet};
    let supertypes = [
        SupertypeSet::BASIC,
        SupertypeSet::LEGENDARY,
        SupertypeSet::ONGOING,
        SupertypeSet::SNOW,
        SupertypeSet::WORLD,
        SupertypeSet::HOST,
    ]
    .into_iter()
    .fold(SupertypeSet::EMPTY, SupertypeSet::union);
    let card_types = [
        TypeSet::ARTIFACT,
        TypeSet::BATTLE,
        TypeSet::CREATURE,
        TypeSet::ENCHANTMENT,
        TypeSet::INSTANT,
        TypeSet::KINDRED,
        TypeSet::LAND,
        TypeSet::PLANESWALKER,
        TypeSet::SORCERY,
    ]
    .into_iter()
    .fold(TypeSet::EMPTY, TypeSet::union);
    let words: Vec<&str> = source.split_whitespace().collect();
    let first_type = words
        .iter()
        .position(|w| !supertypes.words().any(|s| s == *w))?;
    let (supers, types) = words.split_at(first_type);
    if !types.iter().all(|w| card_types.words().any(|t| t == *w)) {
        return None;
    }
    // Card types into the fewest runs the vocabulary names, longest first.
    let runs = |types: &[&str]| -> Option<Vec<&'static str>> {
        let mut out = Vec::new();
        let mut at = 0;
        while at < types.len() {
            let (end, name) = (at + 1..=types.len()).rev().find_map(|end| {
                names
                    .get(types[at..end].join(" ").as_str())
                    .map(|n| (end, *n))
            })?;
            out.push(name);
            at = end;
        }
        Some(out)
    };
    let mut pieces: Vec<&'static str> = Vec::new();
    if supers.is_empty() {
        pieces = runs(types)?;
    } else {
        let lead = supers.join(" ");
        // The longest run of card types the supertypes are printed with,
        // the rightmost of equal length (the noun a supertype stands on).
        let with = (1..=types.len()).rev().find_map(|len| {
            (0..=types.len() - len).rev().find_map(|from| {
                let key = format!("{lead} {}", types[from..from + len].join(" "));
                names
                    .get(key.as_str())
                    .map(|name| (from, from + len, *name))
            })
        });
        if let Some((from, to, name)) = with {
            pieces.extend(runs(&types[..from])?);
            pieces.push(name);
            pieces.extend(runs(&types[to..])?);
        } else {
            pieces.push(*names.get(lead.as_str())?);
            pieces.extend(runs(types)?);
        }
    }
    Some(pieces.join(separator(lang)))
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

    /// Report 01a280a4: a Forest under a Mycosynth Lattice read "Basic
    /// Artifact Land — Forest" in a German client, beside "Artefakt, Land",
    /// because no printing has that head. It is composed of heads printings
    /// have, and its subtype is translated with it.
    #[test]
    fn a_head_no_card_prints_is_composed_of_heads_that_cards_do() {
        assert_eq!(
            type_line("Basic Artifact Land — Forest", Lang::De),
            "Artefakt, Standardland — Wald"
        );
        assert_eq!(
            type_line("Enchantment Artifact", Lang::De),
            "Verzauberung, Artefakt"
        );
        // A head some printing has keeps that printing's words.
        assert_eq!(
            type_line("Legendary Enchantment Artifact", Lang::De),
            "Legendäres Verzauberungsartefakt"
        );
        // A line already in the player's language, or with a word that is no
        // English type, is left as it came.
        for line in ["Legendäre Kreatur — Elf", "Artifact Gizmo — Forest"] {
            assert_eq!(type_line(line, Lang::De), line);
        }
    }

    /// Every language turns the heads an effect makes (a Lattice over basics,
    /// lands animated under it, enchantments made artifacts) into its own
    /// words, subtypes included: none of them comes back in English.
    #[test]
    fn every_language_composes_the_heads_effects_make() {
        let heads = [
            "Basic Artifact Land — Forest",
            "Basic Artifact Land Creature — Forest",
            "Basic Snow Artifact Land — Island",
            "Artifact Land Creature — Forest Island",
            "Enchantment Artifact",
            "Legendary Artifact Land Creature",
        ];
        for lang in Lang::SUPPORTED.into_iter().filter(|l| *l != Lang::En) {
            for line in heads {
                let said = type_line(line, lang);
                assert_ne!(said, line, "{lang:?}");
                let english = [
                    "Basic",
                    "Artifact",
                    "Snow",
                    "Enchantment",
                    "Legendary",
                    "Forest",
                ];
                assert!(
                    !said
                        .split(|c: char| !c.is_alphabetic())
                        .any(|word| english.contains(&word)),
                    "{lang:?}: {said}"
                );
            }
        }
    }
}
