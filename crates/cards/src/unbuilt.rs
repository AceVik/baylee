//! The cards this build has no definition for, as they are printed.
//!
//! A player has to find every real card, see it and keep it in a deck before
//! anybody has written how it plays: a deck imported with such a card is still
//! that deck, and which cards decks are waiting for is worth knowing. So their
//! printed facts travel with the build (`data/unbuilt.tsv`, written by
//! `cargo xtask unbuilt`, packed by `build.rs`), and this module reads them
//! into the same [`CardDef`] a playable card has, without one ability and with
//! [`Coverage::Unimplemented`]. Names, formats, statistics and pictures then
//! need no second way of asking.
//!
//! **No game may hold one.** [`crate::by_index`], which the engine and every
//! preset read, never answers with a card of this table; [`crate::known`]
//! does, for whoever builds, shows or checks a deck. A definition always wins
//! over a row, so a card added to the pool leaves this table by itself.
//!
//! Cards played for ante are not here at all (CR 407.3): to this build they
//! are no cards.

use std::collections::HashMap;
use std::io::Read as _;
use std::sync::OnceLock;

use baylee_cards_dsl::{CardDef, CommanderRule, CopyLimit, Coverage, FaceDef, PartnerKind};
use baylee_cardtext::Rarity;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes;
use baylee_core::ids::{CardIndex, SubtypeId};
use baylee_core::mana::ManaCost;
use baylee_core::types::{SupertypeSet, TypeSet};

/// The table as `build.rs` packed it.
const PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/unbuilt.deflate"));

/// How many bytes the table adds to a build.
pub const PACKED_BYTES: usize = PACKED.len();

/// Why a card is not only missing today but will stay out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Never {
    /// It is played with the hands: dropped, flipped, thrown.
    Dexterity,
    /// It starts a game within the game.
    Subgame,
    /// It is printed for fun and outside the rules.
    UnSet,
    /// It was only ever released for online play.
    Digital,
}

impl Never {
    /// The word the wire says it with.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Dexterity => "dexterity",
            Self::Subgame => "subgame",
            Self::UnSet => "unset",
            Self::Digital => "digital",
        }
    }
}

/// One card without a definition: what is printed on it.
#[derive(Debug)]
pub struct Unbuilt {
    /// The printed characteristics in the shape of a playable card, with no
    /// ability and [`Coverage::Unimplemented`].
    pub def: CardDef,
    /// Scryfall's whole name, which is the front face's for most cards.
    pub name: &'static str,
    /// Why it will stay out, if it will.
    pub never: Option<Never>,
    /// The reference printing's rarity.
    pub rarity: Rarity,
    /// Whether the reference printing has a second picture.
    pub back_image: bool,
    /// Whether it is double-faced in the sense of CR 712.1.
    pub double_faced: bool,
    /// How each face's picture is turned to be read
    /// ([`crate::sides::quarter_turns`]).
    pub turns: &'static [u8],
    /// What each face prints beside its rules characteristics.
    pub faces: Vec<Printed>,
}

/// A face's words, where the definition keeps less than the card prints.
#[derive(Clone, Copy, Debug)]
pub struct Printed {
    /// The type line, a word this build has no type for included.
    pub type_line: &'static str,
    /// `2/3`, `*/*` or `4`; empty for a face that prints neither.
    pub stats: &'static str,
    /// The English Oracle text with its line breaks written as `\n`.
    escaped: &'static str,
}

impl Printed {
    /// The English Oracle text.
    #[must_use]
    pub fn text(&self) -> String {
        self.escaped.replace("\\n", "\n")
    }
}

impl Unbuilt {
    /// The English text of every face, joined as the catalog joins them.
    #[must_use]
    pub fn text(&self) -> String {
        let faces: Vec<String> = self.faces.iter().map(Printed::text).collect();
        faces.join("\n//\n")
    }

    /// The colours its mana abilities name, as `WUBRGC` letters: read off the
    /// words, as [`crate::produces`] reads a playable card's abilities.
    #[must_use]
    pub fn produces(&self) -> String {
        let mut made = String::new();
        let front = &self.def.faces[0];
        for (subtype, letter) in [
            (subtypes::land::PLAINS, 'W'),
            (subtypes::land::ISLAND, 'U'),
            (subtypes::land::SWAMP, 'B'),
            (subtypes::land::MOUNTAIN, 'R'),
            (subtypes::land::FOREST, 'G'),
        ] {
            if front.subtypes.contains(&subtype) {
                made.push(letter);
            }
        }
        for sentence in self.faces[0].escaped.split(['.', '\\']) {
            let Some((_, added)) = sentence.split_once(": Add ") else {
                continue;
            };
            if added.contains("mana of any color") || added.contains("mana in any combination") {
                made.push_str("WUBRG");
            }
            for symbol in added.split('{').skip(1) {
                made.push_str(symbol.split('}').next().unwrap_or_default());
            }
        }
        "WUBRGC".chars().filter(|c| made.contains(*c)).collect()
    }
}

/// The table and the two ways into it.
struct Table {
    /// In index order.
    cards: Vec<Unbuilt>,
    /// Where a name is in `cards`: whole names, and the front face of a card
    /// with two unless another card is called that.
    names: HashMap<&'static str, usize>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut text = String::new();
        flate2::read::DeflateDecoder::new(PACKED)
            .read_to_string(&mut text)
            .expect("the table `build.rs` packed unpacks");
        // Kept for as long as the program runs, as a compiled card is.
        read(Box::leak(text.into_boxed_str()), |index| {
            crate::by_index(index).is_some()
        })
        .expect("`cargo xtask unbuilt` writes lines this reads")
    })
}

/// Every card without a definition, in index order.
#[must_use]
pub fn all() -> &'static [Unbuilt] {
    &table().cards
}

/// The card with this number, if it is one without a definition.
#[must_use]
pub fn by_index(index: CardIndex) -> Option<&'static Unbuilt> {
    // Asked first, so that a game never unpacks the table.
    if crate::by_index(index).is_some() {
        return None;
    }
    let cards = all();
    cards
        .binary_search_by_key(&index, |card| card.def.index)
        .ok()
        .map(|at| &cards[at])
}

/// The card of this exact name, whole or as its front face prints it.
///
/// Ask [`crate::decks::known_by_name`] unless only these cards are meant: a
/// playable card of the same name comes first.
#[must_use]
pub fn by_name(name: &str) -> Option<&'static Unbuilt> {
    let table = table();
    table.names.get(name).map(|at| &table.cards[*at])
}

/// Reads the table, passing over what is compiled by now.
fn read(text: &'static str, compiled: impl Fn(CardIndex) -> bool) -> Result<Table, String> {
    let mut cards = Vec::new();
    for line in text.lines() {
        let card = card(line).ok_or_else(|| format!("not a card: {line}"))?;
        if !compiled(card.def.index) {
            cards.push(card);
        }
    }
    cards.sort_by_key(|card| card.def.index);
    let mut names: HashMap<&'static str, usize> = cards
        .iter()
        .enumerate()
        .map(|(at, card)| (card.name, at))
        .collect();
    for (at, card) in cards.iter().enumerate() {
        names.entry(card.def.name()).or_insert(at);
    }
    // "Partner with" names a card that may itself be in this table.
    let pairs: Vec<(usize, CardIndex)> = cards
        .iter()
        .enumerate()
        .filter_map(|(at, card)| {
            let other = partner_named(card.faces[0].escaped)?;
            let index = names
                .get(other)
                .map(|at| cards[*at].def.index)
                .or_else(|| crate::decks::by_name(other))?;
            Some((at, index))
        })
        .collect();
    for (at, other) in pairs {
        cards[at].def.partner = PartnerKind::PartnerWith(other);
    }
    Ok(Table { cards, names })
}

fn card(line: &'static str) -> Option<Unbuilt> {
    let columns: Vec<&'static str> = line.split('\t').collect();
    let (head, faces) = columns.split_at_checked(8)?;
    let &[
        index,
        flags,
        rarity,
        scryfall_id,
        oracle_id,
        identity,
        turns,
        whole,
    ] = head
    else {
        return None;
    };
    let (faces, rest) = faces.as_chunks::<5>();
    if faces.is_empty() || !rest.is_empty() {
        return None;
    }
    let mut defs = Vec::new();
    let mut printed = Vec::new();
    for &[name, cost, type_line, stats, text] in faces {
        defs.push(face_def(name, cost, type_line, stats));
        printed.push(Printed {
            type_line,
            stats,
            escaped: text,
        });
    }
    let defs: &'static [FaceDef] = Vec::leak(defs);
    let text: String = printed
        .iter()
        .flat_map(|face| [face.escaped, "\\n"])
        .collect();
    let turns: Vec<u8> = turns.bytes().map(|turn| turn.wrapping_sub(b'0')).collect();
    Some(Unbuilt {
        name: if whole.is_empty() {
            defs[0].name
        } else {
            whole
        },
        never: if flags.contains('x') {
            Some(Never::Dexterity)
        } else if flags.contains('g') {
            Some(Never::Subgame)
        } else if flags.contains('u') {
            Some(Never::UnSet)
        } else if flags.contains('D') {
            Some(Never::Digital)
        } else {
            None
        },
        rarity: match rarity {
            "c" => Rarity::Common,
            "u" => Rarity::Uncommon,
            "r" => Rarity::Rare,
            "m" => Rarity::Mythic,
            "s" => Rarity::Special,
            "b" => Rarity::Bonus,
            _ => return None,
        },
        back_image: flags.contains('b'),
        double_faced: flags.contains('d'),
        turns: Vec::leak(turns),
        def: CardDef {
            index: CardIndex::new(index.parse().ok()?),
            oracle_id,
            scryfall_id,
            faces: defs,
            color_identity: colors(identity),
            commander: commander(&defs[0], printed[0].stats, &text),
            partner: partner(&text),
            coverage: Coverage::Unimplemented,
            copies: copies(&text),
            ..CardDef::DEFAULT
        },
        faces: printed,
    })
}

fn face_def(name: &'static str, cost: &str, type_line: &str, stats: &str) -> FaceDef {
    let (kinds, subtypes) = type_line
        .split_once(" \u{2014} ")
        .unwrap_or((type_line, ""));
    let mut types = TypeSet::EMPTY;
    let mut supertypes = SupertypeSet::EMPTY;
    for word in kinds.split(' ') {
        for (set, name) in TYPES {
            if name == word {
                types = types.union(set);
            }
        }
        for (set, name) in SUPERTYPES {
            if name == word {
                supertypes = supertypes.union(set);
            }
        }
    }
    let (power, toughness, loyalty) = match stats.split_once('/') {
        Some((power, toughness)) => (Some(number(power)), Some(number(toughness)), None),
        None => (None, None, stats.parse().ok()),
    };
    FaceDef {
        name,
        // An un-set prints costs no engine reads ({HW}, {½}): the card still
        // has a name and a picture.
        mana_cost: ManaCost::try_parse(cost).unwrap_or(ManaCost::ZERO),
        types,
        supertypes,
        subtypes: Vec::leak(named_subtypes(subtypes)),
        power,
        toughness,
        loyalty: loyalty.filter(|_| types.contains(TypeSet::PLANESWALKER)),
        defense: loyalty.filter(|_| types.contains(TypeSet::BATTLE)),
        ..FaceDef::DEFAULT
    }
}

const TYPES: [(TypeSet, &str); 9] = [
    (TypeSet::ARTIFACT, "Artifact"),
    (TypeSet::BATTLE, "Battle"),
    (TypeSet::CREATURE, "Creature"),
    (TypeSet::ENCHANTMENT, "Enchantment"),
    (TypeSet::INSTANT, "Instant"),
    (TypeSet::KINDRED, "Kindred"),
    (TypeSet::LAND, "Land"),
    (TypeSet::PLANESWALKER, "Planeswalker"),
    (TypeSet::SORCERY, "Sorcery"),
];

const SUPERTYPES: [(SupertypeSet, &str); 5] = [
    (SupertypeSet::BASIC, "Basic"),
    (SupertypeSet::LEGENDARY, "Legendary"),
    (SupertypeSet::SNOW, "Snow"),
    (SupertypeSet::WORLD, "World"),
    (SupertypeSet::HOST, "Host"),
];

/// The subtypes this build has a number for; "Time Lord" is the one of two
/// words.
fn named_subtypes(words: &str) -> Vec<SubtypeId> {
    words
        .replace("Time Lord", "Time-Lord")
        .split_whitespace()
        .filter_map(|word| {
            subtypes::by_name(if word == "Time-Lord" {
                "Time Lord"
            } else {
                word
            })
        })
        .collect()
}

/// A printed number, with everything else (`*`, `1+*`, `?`) as the 0 a
/// characteristic-defining card starts from.
fn number(printed: &str) -> i16 {
    printed.parse().unwrap_or(0)
}

fn colors(letters: &str) -> ColorSet {
    letters
        .chars()
        .filter_map(|letter| {
            Color::ALL
                .into_iter()
                .find(|color| color.symbol() == letter)
        })
        .fold(ColorSet::EMPTY, |all, color| {
            all.union(ColorSet::from_slice(&[color]))
        })
}

/// Who may lead a deck (CR 903.3), read as codegen reads it for a card file.
fn commander(front: &FaceDef, stats: &str, text: &str) -> CommanderRule {
    let vessel = front.subtypes.contains(&subtypes::artifact::VEHICLE)
        || front.subtypes.contains(&subtypes::artifact::SPACECRAFT);
    if text.contains("can be your commander") {
        CommanderRule::ExplicitlyAllowed
    } else if front.supertypes.contains(SupertypeSet::LEGENDARY)
        && (front.types.contains(TypeSet::CREATURE) || (vessel && stats.contains('/')))
    {
        CommanderRule::Legendary
    } else {
        CommanderRule::NotEligible
    }
}

/// The partner family (CR 702.124); "Partner with" waits for the names.
fn partner(text: &str) -> PartnerKind {
    let line = |words: &str| text.split("\\n").any(|line| line.starts_with(words));
    if text.contains("Doctor's companion") {
        PartnerKind::DoctorsCompanion
    } else if text.contains("Choose a Background") {
        PartnerKind::ChooseABackground
    } else if text.contains("Friends forever") {
        PartnerKind::FriendsForever
    } else if line("Partner\u{2014}Survivors") {
        PartnerKind::Survivors
    } else if line("Partner\u{2014}Father & son") {
        PartnerKind::FatherAndSon
    } else if line("Partner\u{2014}Character select") {
        PartnerKind::CharacterSelect
    } else if line("Partner (") || text.split("\\n").any(|line| line == "Partner") {
        PartnerKind::Partner
    } else {
        PartnerKind::None
    }
}

/// The card a "Partner with" line names.
fn partner_named(text: &'static str) -> Option<&'static str> {
    let line = text
        .split("\\n")
        .find_map(|line| line.strip_prefix("Partner with "))?;
    Some(line.split(" (").next().unwrap_or(line).trim())
}

/// How many copies the card itself allows.
fn copies(text: &str) -> CopyLimit {
    const NUMBERS: [(&str, u8); 4] = [("seven", 7), ("nine", 9), ("two", 2), ("one", 1)];
    if text.contains("A deck can have any number of cards named") {
        return CopyLimit::Any;
    }
    text.split_once("A deck can have up to ")
        .and_then(|(_, rest)| rest.split(' ').next())
        .and_then(|word| NUMBERS.iter().find(|(name, _)| *name == word))
        .map_or(CopyLimit::Format, |(_, limit)| CopyLimit::UpTo(*limit))
}

#[cfg(test)]
mod tests;
