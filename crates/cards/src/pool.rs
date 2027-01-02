//! The cards a deck may be built from, as a deck builder needs to see them.
//!
//! Two sets, and `Coverage` travels with every row to tell them apart.
//! [`rows`] is the **compiled registry**: what this build has a definition
//! for, `Coverage` saying how much of each card it plays. [`every_row`] adds
//! the cards it has none for ([`crate::unbuilt`]): a player finds them, sees
//! them and may keep them in a deck, and the row says that no game takes them
//! (`unimplemented`) and, where that is settled, that none ever will
//! ([`PoolCard::never`]). A caller that offers cards to play with reads the
//! first and asks [`PoolCard::plays`].
//!
//! It lives here rather than in the gateway because it is a fact about the
//! *registry*, and two things need it: `GET /pool` serves it to a client with
//! an account, and offline play reads it straight out of this process. Two
//! copies of this mapping would be two answers to "what may I put in a deck",
//! and the one a player never sees is the one that would rot.
//!
//! Nothing here needs a database. Names, costs, types, colors and stats all
//! come from `CardDef`, so a gateway without `DATABASE_URL` still has a
//! working deck builder and so does a client with no gateway at all. What
//! neither can do without a catalog is translate a name.

use baylee_cards_dsl::{CardDef, Coverage};
use baylee_core::types::{SupertypeSet, TypeSet};
use serde::Serialize;
use std::sync::OnceLock;

/// One card, as a deck builder needs to see it.
///
/// @description One card of the pool a deck may be built from: its
/// registry index, its printed characteristics, how much of it this build
/// plays, and its names and rules text in the served language.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
// Five flags, and clippy would rather have a state machine. They are not
// states: a pool row is a *wire record* of independent printed facts, and
// `commander`, `basic_land`, `has_back_image` and `double_faced` are true
// and false in every combination there is. Folding them into an enum would
// invent a taxonomy the cards do not have — and #115 is what happens when
// two of these are folded into one.
#[allow(clippy::struct_excessive_bools)]
pub struct PoolCard {
    /// @description The card's registry index (`CardIndex`): its rules
    /// identity in this build, which `GET /printings?card=` takes.
    /// @internal
    /// Registry index — the rules identity, and what a saved deck names.
    pub index: u32,
    /// @description The name in the served language; the English name where
    /// the catalog has none.
    /// @internal
    /// Name in the served language, which is the English name until a catalog
    /// says otherwise.
    pub name: String,
    /// @description The English name, always: the name a deck line stores
    /// it under, whatever language the player reads.
    /// @internal
    /// English name, always. A deck is stored by name, and the name it is
    /// stored under is this one whatever language the player reads in.
    pub english_name: String,
    /// @description The front face's mana cost in Scryfall's notation
    /// (`{2}{W/U}`); empty for a card without one, such as a land.
    /// @internal
    /// Mana cost in the notation `docs/mana-notation.md` describes; empty for
    /// a land.
    pub mana_cost: String,
    /// @description The mana value of that cost.
    /// @internal
    /// Mana value (CR 202.3).
    pub cmc: u32,
    /// @description The colours of that cost as `WUBRG` letters, empty for
    /// colourless.
    /// @internal
    /// Colors of the card itself, as `WUBRG` letters.
    pub colors: String,
    /// @description The card's colour identity as `WUBRG` letters, empty for
    /// colourless: what a commander deck is bounded by.
    /// @internal
    /// Color identity (CR 903.4) — what a commander deck is bounded by.
    pub identity: String,
    /// @description The front face's whole type line, supertypes through
    /// subtypes, in the served language where the catalog has it.
    /// @internal
    /// Full printed type line, supertypes through subtypes, in the served
    /// language.
    pub type_line: String,
    /// @description The front face's card types as English words
    /// (`Creature`, `Land`, …), whatever the served language.
    /// @internal
    /// The card types as English words (`Creature`, `Land`, …).
    ///
    /// Separate from `type_line` because a builder groups and filters on
    /// these, and a localized type line is not something to parse: the words
    /// move, and in German they are not even the same words.
    pub kinds: Vec<&'static str>,
    /// @description The front face's power/toughness (`2/3`) or starting
    /// loyalty (`4`); `null` for a card that prints neither.
    /// @internal
    /// Power/toughness, or a planeswalker's loyalty. `None` for everything
    /// that prints neither.
    pub stats: Option<String>,
    /// @description The rules text of every face, in printed order, joined
    /// by a line `//`; empty without a catalog, while it is down, or for a
    /// card it lacks.
    /// @internal
    /// Rules text, when a catalog is configured. Empty otherwise — the engine
    /// never carries card text.
    pub oracle_text: String,
    /// @description How much of the card this build plays: `implemented`
    /// (all of it, and tested), `generated` (all of it, read from a card
    /// script and not yet tested), `partial` (some of it; `note` says what
    /// is missing) or `unimplemented` (none of it: it cannot be played).
    /// @openapi enum: [implemented, generated, partial, unimplemented]
    /// @internal
    /// `implemented`, `partial` or `unimplemented`.
    pub coverage: &'static str,
    /// @description Why a `partial` card is only partly there, in its
    /// author's words; `null` for every other card.
    /// @internal
    /// Why a `partial` card is only partly there, in its author's words.
    pub note: Option<&'static str>,
    /// @description Why an `unimplemented` card will stay one: `dexterity`
    /// (played with the hands), `subgame`, `unset` (printed for fun, outside
    /// the rules) or `digital` (only ever released for online play). Left out
    /// for a card that may still come.
    /// @openapi enum: [dexterity, subgame, unset, digital]
    /// @internal
    /// [`crate::unbuilt::Never`], as the wire says it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub never: Option<&'static str>,
    /// @description Whether the card may lead a commander deck.
    /// @internal
    /// Whether the card may lead a commander deck.
    pub commander: bool,
    /// @description The registry indexes of the commanders this one may
    /// lead a deck together with; left out when there are none.
    /// @internal
    /// Registry identities this card may legally partner with, from the shared rules.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub partners: Vec<u32>,
    /// @description Whether it is a basic land, the one card a deck may hold
    /// any number of.
    /// @internal
    /// Basic lands are the one card a deck may hold any number of.
    pub basic_land: bool,
    /// @description Whether its printing has a second picture (a back
    /// face) to turn to; left out when it has none. Not the same as
    /// `double_faced`: a meld card is double-faced with no back picture.
    /// @internal
    /// Whether there is a second picture to show.
    ///
    /// The client cannot work this out for itself: a back-face image URL can
    /// be *built* for any printing, and Scryfall answers 404 for the ones
    /// that have no back. Sending the bit saves the builder from offering to
    /// turn a card that has nothing on the other side.
    ///
    /// Deliberately **not** the same field as [`Self::double_faced`], and the
    /// two were one bit until #115. A meld card is double-faced and has no
    /// back image; an Adventure prints two names on one piece of card and has
    /// neither. Omitted from the wire when false, like `alt_names` when
    /// empty: it is true for about one card in twenty-five.
    #[serde(skip_serializing_if = "is_false")]
    pub has_back_image: bool,
    /// @description Whether it is a double-faced card (an adventurer or
    /// split card is not); left out when it is not.
    /// @internal
    /// Whether the card is a double-faced card under CR 712.1.
    ///
    /// What the builder's `double-faced` filter means — a claim about the
    /// printed card rather than about what this client can draw. CR 716.1
    /// makes an adventurer card a two-part *frame* and CR 709.1 says the back
    /// of a split card is the normal Magic card back, so neither is one.
    #[serde(skip_serializing_if = "is_false")]
    pub double_faced: bool,
    /// @description The Scryfall id of the printing this build references,
    /// for its picture.
    /// @internal
    /// The printing codegen referenced, for art and for the catalog.
    pub scryfall_id: &'static str,
    /// @description The card's Scryfall oracle id, shared by every printing
    /// in every language.
    /// @internal
    /// Rules identity, shared by every printing and every language.
    ///
    /// This is what a printing lookup is keyed on: a player picking the art
    /// they own is asking about the *card*, and the answer crosses every set
    /// it was ever printed in.
    pub oracle_id: &'static str,
    /// @description Its other names to search by: in the served language
    /// and in English, and the whole `A // B` spelling of a card with two
    /// faces. Left out when there are none.
    /// @internal
    /// Its other names in the served language and English, and the whole
    /// `A // B` spelling of a card with two faces. A search reads these and
    /// no others (`foreign_names`).
    ///
    /// The builder shows one row per card and lets a player find it by typing
    /// any of its names — a German player types "Blitzschlag" and gets the
    /// row that a deck stores as "Lightning Bolt". The search is a substring
    /// match, so the whole spelling earns the **back** face as well: a player
    /// who knows Agadeem's Awakening as the land types "Agadeem, the
    /// Undercrypt" and finds it, without that name being carried separately.
    ///
    /// The translations need a catalog and the whole spelling does not —
    /// it comes off the registry, so it is here on a gateway that has never
    /// ingested and in the client's offline harness, for the same reason
    /// `POST /decks` takes that spelling either way. Omitted from the wire
    /// when empty: for two hundred cards in a dozen languages this is the
    /// largest field in the answer.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub alt_names: Vec<String>,
    /// @description Names the card is printed under in languages that are
    /// neither the served one nor English: read when a pasted deck line names
    /// the card, and by no search. Omitted when empty.
    /// @internal
    /// A search answers in the client's language and English and no other,
    /// so these stay out of `alt_names`; a deck list pasted in another
    /// language is still a deck list. Filled by the gateway's catalog.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub foreign_names: Vec<String>,
    /// @description Flavor names a printing of the card carries instead of
    /// its own (Scryfall's `flavor_name`, as on Universes Beyond and Secret
    /// Lair prints) that no other card prints and no card is called: a
    /// search or a pasted deck line that names one reaches this card, which
    /// is still shown by its own name. Left out when there are none.
    /// @internal
    /// A way in, never a way the card is shown: the row keeps its Oracle
    /// name and the picture of [`Self::scryfall_id`]. The gateway's catalog
    /// fills it (`Catalog::flavor_names`) and has already dropped every
    /// flavor name that spells a real card's name, catalog-wide, so an alias
    /// never takes a name away from the card that owns it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub flavor_names: Vec<String>,
    /// @description Flavor names this card shares with another card: a
    /// search offers both, a pasted deck line names neither and is told so.
    /// Left out when there are none.
    /// @internal
    /// Kept apart from [`Self::flavor_names`] because the other card may be
    /// one the pool lacks, so no client could tell the name is ambiguous
    /// from the rows alone.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shared_flavor_names: Vec<String>,
    /// @description The kinds of mana its printed mana abilities make, as
    /// `WUBRGC` letters: what a deck's colour sources are counted by. Left
    /// out when there are none.
    /// @internal
    /// The kinds of mana its printed mana abilities name, as `WUBRGC`
    /// letters ([`crate::produces`], WG-4): what a deck's colour sources are
    /// counted by. Omitted from the wire when empty, which is most cards.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub produces: String,
}

impl PoolCard {
    /// Whether a game may hold the card ([`crate::plays`]).
    #[must_use]
    pub fn plays(&self) -> bool {
        matches!(self.coverage, "implemented" | "generated")
    }
}

/// `serde`'s `skip_serializing_if` wants a predicate, and `bool` has none.
///
/// By reference because that is the signature serde calls it with, not
/// because a `bool` is expensive to copy.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(flag: &bool) -> bool {
    !*flag
}

/// The registry as builder rows, built once.
///
/// Nothing here depends on a request, a language or a database, and walking a
/// few hundred `CardDef`s to format type lines is work that would otherwise
/// repeat on every visit to the deck builder.
#[must_use]
pub fn rows() -> &'static [PoolCard] {
    static ROWS: OnceLock<Vec<PoolCard>> = OnceLock::new();
    ROWS.get_or_init(|| crate::all().map(row).collect())
}

/// Every real card as a builder row, built once: [`rows`], then the cards this
/// build cannot play, each group in index order.
#[must_use]
pub fn every_row() -> &'static [PoolCard] {
    static ROWS: OnceLock<Vec<PoolCard>> = OnceLock::new();
    ROWS.get_or_init(|| {
        rows()
            .iter()
            .cloned()
            .chain(crate::unbuilt::all().iter().map(unbuilt_row))
            .collect()
    })
}

/// The row of one card, playable or not, without walking the list.
#[must_use]
pub fn row_of(index: baylee_core::ids::CardIndex) -> Option<&'static PoolCard> {
    let (built, unbuilt) = every_row().split_at(rows().len());
    [built, unbuilt].into_iter().find_map(|group| {
        let at = group
            .binary_search_by_key(&index.get(), |row| row.index)
            .ok()?;
        group.get(at)
    })
}

/// The row of a card without a definition: what its definition would say, with
/// the words the definition has no room for.
fn unbuilt_row(card: &'static crate::unbuilt::Unbuilt) -> PoolCard {
    let front = &card.faces[0];
    PoolCard {
        type_line: front.type_line.to_owned(),
        stats: (!front.stats.is_empty()).then(|| front.stats.to_owned()),
        oracle_text: card.text(),
        never: card.never.map(crate::unbuilt::Never::word),
        produces: card.produces(),
        ..row(&card.def)
    }
}

fn partners(index: baylee_core::ids::CardIndex) -> Vec<u32> {
    static PAIRS: OnceLock<std::collections::BTreeMap<u32, Vec<u32>>> = OnceLock::new();
    PAIRS
        .get_or_init(|| {
            let leaders: Vec<_> = crate::all()
                .chain(crate::unbuilt::all().iter().map(|card| &card.def))
                .filter_map(|d| crate::decks::leader_of(d.index))
                .filter(crate::decks::Leader::eligible)
                .collect();
            leaders
                .iter()
                .map(|a| {
                    (
                        a.index.get(),
                        leaders
                            .iter()
                            .filter(|b| a.index != b.index && crate::decks::may_lead_together(a, b))
                            .map(|b| b.index.get())
                            .collect(),
                    )
                })
                .collect()
        })
        .get(&index.get())
        .cloned()
        .unwrap_or_default()
}

/// One card's row, from the registry alone.
#[must_use]
pub fn row(def: &'static CardDef) -> PoolCard {
    let mut card = row_without_partners(def);
    card.partners = partners(def.index);
    card
}

/// One registry row for a surface that permits a single commander. Reuses all
/// printed metadata without initializing the global pairwise partner catalog.
/// Ordinary builders must use [`row`] to retain their partner choices.
#[must_use]
pub fn row_without_partners(def: &'static CardDef) -> PoolCard {
    let face = def.faces.first();
    let cost = face.map_or_default(|f| f.mana_cost);
    let name = def.name().to_string();
    let (coverage, note) = match def.coverage {
        Coverage::Implemented => ("implemented", None),
        Coverage::Generated => ("generated", None),
        Coverage::Partial(why) => ("partial", Some(why)),
        Coverage::Unimplemented => ("unimplemented", None),
    };
    PoolCard {
        index: def.index.get(),
        english_name: name.clone(),
        name,
        mana_cost: cost.to_string(),
        cmc: cost.cmc(),
        colors: letters(cost.colors()),
        identity: letters(def.color_identity),
        type_line: face.map_or_default(type_line),
        kinds: face.map_or_default(|f| f.types.words().collect()),
        stats: face.and_then(stats),
        oracle_text: String::new(),
        coverage,
        note,
        never: None,
        commander: !matches!(def.commander, baylee_cards_dsl::CommanderRule::NotEligible),
        partners: Vec::new(),
        basic_land: face.is_some_and(|f| {
            f.supertypes.contains(SupertypeSet::BASIC) && f.types.contains(TypeSet::LAND)
        }),
        // Both off the printing, never off `def.faces.len()`: the compiled
        // face count is a fact about this build and neither of these is
        // (#115). See `crate::sides`.
        has_back_image: crate::sides::has_back_image(def.index),
        double_faced: crate::sides::double_faced(def.index),
        scryfall_id: def.scryfall_id,
        oracle_id: def.oracle_id,
        // Scryfall's whole spelling, where the pool's own is one face of it.
        // Seeded here rather than joined on later, so it is there on a
        // gateway with no catalog ingest and in the client's offline
        // harness — the same reason `POST /decks` accepts that spelling
        // whether or not a catalog exists.
        alt_names: crate::decks::whole_name(def.index)
            .map(ToString::to_string)
            .into_iter()
            .collect(),
        foreign_names: Vec::new(),
        flavor_names: Vec::new(),
        shared_flavor_names: Vec::new(),
        produces: crate::produces::produces(def),
    }
}

/// A color set as `WUBRG` letters, in that order.
#[must_use]
pub fn letters(colors: baylee_core::color::ColorSet) -> String {
    colors
        .iter()
        .map(baylee_core::color::Color::symbol)
        .collect()
}

/// The printed type line: supertypes, types, then subtypes after an em dash.
#[must_use]
pub fn type_line(face: &'static baylee_cards_dsl::FaceDef) -> String {
    let mut line = String::new();
    for word in face.supertypes.words().chain(face.types.words()) {
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    let subtypes: Vec<&str> = face
        .subtypes
        .iter()
        .filter_map(|id| baylee_core::generated::subtypes::name(*id))
        .collect();
    if !subtypes.is_empty() {
        line.push_str(" \u{2014} ");
        line.push_str(&subtypes.join(" "));
    }
    line
}

/// Power/toughness, or loyalty, or nothing.
#[must_use]
pub fn stats(face: &'static baylee_cards_dsl::FaceDef) -> Option<String> {
    match (face.power, face.toughness, face.loyalty) {
        (Some(p), Some(t), _) => Some(format!("{p}/{t}")),
        (_, _, Some(l)) => Some(l.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod whole_name_tests {
    use crate::decks::{by_name, whole_name};

    /// A two-faced card's row carries the spelling the pool does not call it
    /// by, and a single-faced card's carries nothing — the field is omitted
    /// from the wire when empty, so a row per card would cost every card.
    #[test]
    fn only_a_card_with_two_faces_carries_a_second_spelling() {
        let mut with = 0;
        for def in crate::all() {
            let row = super::row(def);
            match whole_name(def.index) {
                Some(whole) => {
                    with += 1;
                    assert_eq!(
                        row.alt_names,
                        vec![whole.to_string()],
                        "{} should carry its whole spelling",
                        def.name()
                    );
                    assert!(
                        whole.contains(" // ") && whole.starts_with(def.name()),
                        "{whole} is not {} plus a second face",
                        def.name()
                    );
                }
                None => assert!(
                    row.alt_names.is_empty(),
                    "{} has one spelling and should carry none",
                    def.name()
                ),
            }
        }
        assert!(
            with > 100,
            "only {with} rows carry a second spelling — the seed is not running"
        );
    }

    /// The claim the field exists for, stated the way the builder asks it.
    ///
    /// The search is a substring match over every name a row carries, so
    /// carrying `A // B` answers three different things a player might type:
    /// the front face, the back face, and the whole spelling a deck site
    /// exports. The back face is the one that had no answer at all before —
    /// somebody who knows Agadeem's Awakening as the land it turns into
    /// could not find it under that name.
    ///
    /// **A search may do this where a deck row may not**, and the asymmetry
    /// is deliberate: a deck row has to *resolve* to exactly one card, so an
    /// ambiguous spelling is fatal there and `Demonic Tutor` must stay
    /// Demonic Tutor. A search *offers* candidates, and showing both cards
    /// that print a name is what a search is for.
    #[test]
    fn a_row_can_be_found_by_the_front_face_the_back_face_or_the_whole_name() {
        let index = by_name("Agadeem's Awakening").expect("in the pool");
        let row = super::row(crate::by_index(index).expect("compiled"));
        let haystack: Vec<String> = std::iter::once(row.name.clone())
            .chain(row.alt_names.iter().cloned())
            .map(|n| n.to_lowercase())
            .collect();
        for needle in [
            "agadeem's awakening",
            "agadeem, the undercrypt",
            "agadeem's awakening // agadeem, the undercrypt",
        ] {
            assert!(
                haystack.iter().any(|n| n.contains(needle)),
                "{needle:?} finds nothing in {haystack:?}"
            );
        }
    }
}

#[cfg(test)]
mod type_line_tests {
    use baylee_cards_dsl::FaceDef;
    use baylee_core::types::{SupertypeSet, TypeSet};

    /// The printed order, which is the order a player reads: supertypes,
    /// then types, then an em dash, then subtypes. This is the renderer
    /// `xtask validate` holds against the printing Scryfall carries, so it
    /// is also the one that has to be spelled the way a card is spelled —
    /// a hyphen or a missing space here is 2716 wrong type lines and a
    /// wall of findings.
    #[test]
    fn a_type_line_reads_the_way_the_card_prints_it() {
        const LEGENDARY_LAND: FaceDef = FaceDef {
            name: "Karakas",
            types: TypeSet::LAND,
            supertypes: SupertypeSet::LEGENDARY,
            ..FaceDef::DEFAULT
        };
        const PLAIN: FaceDef = FaceDef {
            name: "Ornithopter",
            types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
            ..FaceDef::DEFAULT
        };
        assert_eq!(super::type_line(&LEGENDARY_LAND), "Legendary Land");
        assert_eq!(
            super::type_line(&PLAIN),
            "Artifact Creature",
            "no dash where the card prints no subtype"
        );
    }

    /// Every subtype on every face resolves to a word, and the line is the
    /// whole of what the face says.
    ///
    /// `type_line` drops a subtype it cannot name — a `filter_map` over the
    /// generated table — so an id the table has no word for leaves the line
    /// shorter and no louder. That is the exact shape of the drift this
    /// renderer exists to catch: the ids are a running index into one
    /// sorted range, so one new creature type renumbers every artifact,
    /// enchantment, land, planeswalker and spell subtype after it.
    #[test]
    fn every_subtype_in_the_pool_has_a_word_and_reaches_the_line() {
        let mut faces = 0;
        let mut with_subtypes = 0;
        for def in crate::all() {
            for face in def.faces {
                faces += 1;
                let line = super::type_line(face);
                let named = face
                    .subtypes
                    .iter()
                    .filter(|id| baylee_core::generated::subtypes::name(**id).is_some())
                    .count();
                assert_eq!(
                    named,
                    face.subtypes.len(),
                    "{}: a subtype id with no word vanishes from {line:?}",
                    face.name
                );
                if face.subtypes.is_empty() {
                    assert!(
                        !line.contains('\u{2014}'),
                        "{}: a dash with nothing after it — {line:?}",
                        face.name
                    );
                } else {
                    with_subtypes += 1;
                    assert_eq!(
                        line.matches(" \u{2014} ").count(),
                        1,
                        "{}: {line:?}",
                        face.name
                    );
                }
                assert!(
                    !line.is_empty() && line.trim() == line && !line.contains("  "),
                    "{}: {line:?} is not a line a card prints",
                    face.name
                );
            }
        }
        assert!(
            faces > 2_700 && with_subtypes > 900,
            "{faces} faces and {with_subtypes} with subtypes — the pool is not \
             being walked"
        );
    }

    /// What a face prints in its corner. Power and toughness win over
    /// loyalty rather than being added to it, because the one card that
    /// carries both would otherwise print two numbers where the card prints
    /// one — and a 0/0 is a body, not an absence.
    #[test]
    fn the_corner_of_a_card_is_a_body_or_a_number_or_nothing() {
        const BEAR: FaceDef = FaceDef {
            name: "Bear",
            power: Some(2),
            toughness: Some(2),
            ..FaceDef::DEFAULT
        };
        const EMPTY_BODY: FaceDef = FaceDef {
            name: "Nothing",
            power: Some(0),
            toughness: Some(0),
            ..FaceDef::DEFAULT
        };
        const WALKER: FaceDef = FaceDef {
            name: "Walker",
            loyalty: Some(3),
            ..FaceDef::DEFAULT
        };
        const BOTH: FaceDef = FaceDef {
            name: "Both",
            power: Some(1),
            toughness: Some(1),
            loyalty: Some(4),
            ..FaceDef::DEFAULT
        };
        assert_eq!(super::stats(&BEAR).as_deref(), Some("2/2"));
        assert_eq!(
            super::stats(&EMPTY_BODY).as_deref(),
            Some("0/0"),
            "a 0/0 has a body and dies to a state-based action for it"
        );
        assert_eq!(super::stats(&WALKER).as_deref(), Some("3"));
        assert_eq!(super::stats(&BOTH).as_deref(), Some("1/1"));
        assert_eq!(super::stats(&FaceDef::DEFAULT), None);
    }

    /// Colours as letters, in WUBRG order however the set was built. This
    /// is the *list* spelling and not the display one: a colourless card is
    /// an empty list here, where `ColorSet` prints itself as `C`.
    #[test]
    fn colours_come_out_as_letters_in_wubrg_order() {
        use baylee_core::color::{Color, ColorSet};
        let backwards = ColorSet::from_slice(&[Color::Green, Color::White, Color::Blue]);
        assert_eq!(super::letters(backwards), "WUG");
        assert_eq!(super::letters(ColorSet::ALL), "WUBRG");
        assert_eq!(
            super::letters(ColorSet::EMPTY),
            "",
            "colourless is no letters, not the letter C"
        );
    }
}
