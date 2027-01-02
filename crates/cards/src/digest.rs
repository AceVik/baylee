//! Reads a stored deck's rows into what the lobby's deck list says about it
//! (#254): [`baylee_core::deckdigest`]'s types, against this registry.
//!
//! The gateway answers `GET /decks` with this, and the client's offline
//! lobby answers the same request with it, so a deck reads the same with and
//! without a gateway. Nothing here touches a database or a catalog. A row
//! this build cannot parse or name is counted where it can be and otherwise
//! skipped, because a summary that refused a whole deck over one row would
//! be a sidebar that went blank.

use baylee_cards_dsl::CardDef;
use baylee_core::color::ColorSet;
use baylee_core::deckdigest::{Digest, Leader};
use baylee_core::deckrow;
use baylee_core::types::TypeSet;

use crate::pool::letters;

/// The card of a name, whether or not this build can play it.
fn named(name: &str) -> Option<&'static CardDef> {
    crate::decks::known_by_name(name).and_then(crate::known)
}

/// The colours any of these cards' identities holds (CR 903.4), as `WUBRG`
/// letters.
fn identity<'a>(cards: impl Iterator<Item = &'a str>) -> String {
    letters(cards.filter_map(named).fold(ColorSet::EMPTY, |held, card| {
        held.union(card.color_identity)
    }))
}

/// Describes one stored deck: its rows, its sideboard's rows and the names
/// of its commanders, the three lists the store keeps.
#[must_use]
pub fn digest(cards: &[String], sideboard: &[String], commanders: &[String]) -> Digest {
    let main: Vec<deckrow::Row> = cards
        .iter()
        .filter_map(|r| deckrow::parse(r).ok())
        .collect();
    // Saturating: the gateway caps a deck at 250 cards, but the offline
    // lobby reads a file anyone can edit, and a row may claim a million.
    let copies = main.iter().fold(0u32, |n, r| n.saturating_add(r.count));
    let side: Vec<deckrow::Row> = sideboard
        .iter()
        .filter_map(|r| deckrow::parse(r).ok())
        .collect();
    let side_copies = side.iter().fold(0u32, |n, r| n.saturating_add(r.count));

    // Copies, as the deck counts them, wherever they lie: a game may hold none
    // of them, in the sideboard or in the command zone either.
    let plays = |name: &str| named(name).is_some_and(CardDef::is_fully_read);
    let mut unplayable = main
        .iter()
        .chain(&side)
        .filter(|r| !plays(&r.name))
        .fold(0u32, |n, r| n.saturating_add(r.count));

    let mut missing = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let leading = commanders.iter().map(String::as_str);
    for name in leading.chain(main.iter().chain(&side).map(|r| r.name.as_str())) {
        if let Some(card) = named(name).filter(|card| !card.is_fully_read()) {
            let index = card.index.get();
            if seen.insert(index) {
                missing.push(index);
            }
        }
    }

    let mut missing_leaders = 0u32;
    let leaders = commanders
        .iter()
        .map(|name| {
            let card = named(name);
            // The commander's own row, for the printing the player chose. By
            // the card it names, not its spelling: a row may spell a
            // two-faced card as the pool does or as Scryfall does.
            let chosen = main
                .iter()
                .find(|r| {
                    r.name == *name
                        || card.is_some_and(|c| named(&r.name).is_some_and(|n| n.index == c.index))
                })
                .map(|r| &r.print);
            if chosen.is_none() {
                missing_leaders = missing_leaders.saturating_add(1);
                if !plays(name) {
                    unplayable = unplayable.saturating_add(1);
                }
            }
            picture(name, card, chosen)
        })
        .collect();
    let copies = copies.saturating_add(missing_leaders);

    // A commander is a deck's picture; without one, its signature spell
    // (weighting mana value, planeswalker/legendary status, and playset copy
    // count). `max_by_key` keeps the last of equals, so the rows are walked
    // backwards to keep the first.
    let signature = if commanders.is_empty() {
        main.iter()
            .rev()
            .filter_map(|r| named(&r.name).map(|card| (r, card)))
            .filter(|(_, card)| !is_land(card))
            .max_by_key(|(r, card)| signature_score(r, card))
            .map(|(r, card)| picture(&r.name, Some(card), Some(&r.print)))
    } else {
        None
    };

    // A commander bounds the deck; without one the deck is what it plays.
    let identity = if commanders.is_empty() {
        identity(main.iter().map(|r| r.name.as_str()))
    } else {
        identity(commanders.iter().map(String::as_str))
    };

    Digest {
        copies,
        side_copies,
        identity,
        leaders,
        unplayable,
        missing,
        signature,
    }
}

/// A card as a deck pictures it: the printing its row chose, else the one
/// the registry references. The artist is the catalog's to fill in (the
/// gateway does); nothing here knows it.
fn picture(name: &str, card: Option<&CardDef>, chosen: Option<&deckrow::PrintChoice>) -> Leader {
    Leader {
        name: name.to_owned(),
        scryfall_id: chosen
            .and_then(|p| p.scryfall_id.clone())
            .or_else(|| card.map(|c| c.scryfall_id.to_string()))
            .unwrap_or_default(),
        lang: chosen.map_or("en", |p| p.lang_or_default()).to_string(),
        finish: chosen.map_or_default(deckrow::PrintChoice::finish_or_default),
        has_back_image: card.is_some_and(|c| crate::sides::has_back_image(c.index)),
        artist: String::new(),
    }
}

/// Whether a card's front face is a land, which is never a deck's picture.
fn is_land(card: &CardDef) -> bool {
    card.faces
        .first()
        .is_some_and(|face| face.types.contains(TypeSet::LAND))
}

/// A card's mana value, by its front face's printed cost.
fn mana_value(card: &CardDef) -> u32 {
    card.faces.first().map_or(0, |face| face.mana_cost.cmc())
}

/// Scores a non-land main-deck row as the deck's signature illustration when
/// the deck has no commander: curves toward centrepiece spells while giving
/// Planeswalkers, Legendary cards, and 4-of build-around playsets a boost over
/// 1-of utility cards.
fn signature_score(row: &deckrow::Row, card: &CardDef) -> u32 {
    let cmc = mana_value(card);
    let face = card.faces.first();
    let legendary = face.is_some_and(|f| {
        f.supertypes
            .contains(baylee_core::types::SupertypeSet::LEGENDARY)
    });
    let planeswalker = face.is_some_and(|f| f.types.contains(TypeSet::PLANESWALKER));
    let copies = row.count.min(4);
    cmc.saturating_mul(20)
        + if planeswalker { 18 } else { 0 }
        + if legendary { 14 } else { 0 }
        + copies.saturating_mul(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pool::{PoolCard, rows as registry_rows};
    use baylee_core::preset::Finish;

    /// The first registry card that can lead a deck and has this identity.
    fn leader_with(identity: &str) -> &'static PoolCard {
        registry_rows()
            .iter()
            .find(|c| c.commander && c.identity == identity)
            .unwrap_or_else(|| panic!("the pool has a {identity} commander"))
    }

    /// A card that is in the registry and has exactly this identity.
    fn card_with(identity: &str) -> &'static PoolCard {
        registry_rows()
            .iter()
            .find(|c| !c.commander && !c.basic_land && c.identity == identity)
            .unwrap_or_else(|| panic!("the pool has a {identity} card"))
    }

    fn rows(lines: &[&str]) -> Vec<String> {
        lines.iter().map(ToString::to_string).collect()
    }

    /// Copies, not lines: a four-of is four cards, and the sideboard is
    /// counted on its own.
    #[test]
    fn a_deck_is_counted_in_cards_not_lines() {
        let red = card_with("R");
        let green = card_with("G");
        let d = digest(
            &rows(&[
                &format!("4 {}", red.english_name),
                &format!("3 {}", green.english_name),
            ]),
            &rows(&[&format!("2 {}", red.english_name)]),
            &[],
        );
        assert_eq!((d.copies, d.side_copies), (7, 2));
    }

    /// Without a commander a deck's colours are its cards': the union in
    /// `WUBRG` order, whatever order the rows come in, and a row this build
    /// cannot name is skipped rather than refusing the deck.
    #[test]
    fn a_deck_without_a_commander_is_the_colours_of_its_cards() {
        let green = card_with("G");
        let white = card_with("W");
        let d = digest(
            &rows(&[
                &format!("1 {}", green.english_name),
                "1 A Card No Build Has Ever Heard Of",
                &format!("1 {}", white.english_name),
                "not a row at all",
            ]),
            &[],
            &[],
        );
        assert_eq!(d.identity, "WG");
        assert_eq!(d.copies, 3, "the unknown card is still a card");
        assert!(d.leaders.is_empty());
    }

    /// A commander deck is its commanders' identity (CR 903.4), a partner
    /// pair's together, whatever else the rows hold, and each commander is
    /// pictured by the printing its own row names.
    #[test]
    fn a_commander_deck_is_the_identity_of_both_its_commanders() {
        let first = leader_with("W");
        let second = leader_with("B");
        let stray = card_with("R");
        let chosen = "11111111-2222-3333-4444-555555555555";
        let d = digest(
            &rows(&[
                &format!("1 {} *F* scryfall={chosen}", first.english_name),
                &format!("1 {}", second.english_name),
                &format!("1 {}", stray.english_name),
            ]),
            &[],
            &[first.english_name.clone(), second.english_name.clone()],
        );
        assert_eq!(d.identity, "WB", "the leaders', not the stray red card's");
        assert_eq!(d.leaders.len(), 2);
        assert_eq!(d.leaders[0].name, first.english_name);
        assert_eq!(d.leaders[0].scryfall_id, chosen);
        assert_eq!(d.leaders[0].finish, Finish::Foil);
        assert_eq!(
            d.leaders[1].scryfall_id, second.scryfall_id,
            "no printing named: the registry's"
        );
        assert_eq!(d.leaders[1].finish, Finish::Normal);
        assert_eq!(d.leaders[1].lang, "en");
    }

    /// A deck reads the same whether or not its cards can be played: a card
    /// without a definition has its colours and its picture in it too.
    #[test]
    fn a_card_nobody_can_play_yet_counts_like_any_other() {
        let d = digest(&rows(&["1 Shahrazad", "1 Falling Star"]), &[], &[]);
        assert_eq!((d.identity.as_str(), d.unplayable), ("WR", 2));
        let signature = d.signature.expect("its dearest spell");
        assert_eq!(signature.name, "Falling Star");
        assert!(!signature.scryfall_id.is_empty());
    }

    /// A commander's row is found by the card it names, so a row in
    /// Scryfall's whole spelling of a two-faced card still gives the
    /// printing the player chose, and the picture knows it has a back.
    #[test]
    fn a_commanders_row_is_found_under_either_spelling() {
        let leader = registry_rows()
            .iter()
            .find(|c| c.commander && !c.alt_names.is_empty())
            .expect("the pool has a commander Scryfall spells otherwise");
        let whole = &leader.alt_names[0];
        let d = digest(
            &rows(&[&format!("1 {whole} *F*")]),
            &[],
            std::slice::from_ref(&leader.english_name),
        );
        let [pictured] = d.leaders.as_slice() else {
            panic!("one commander: {d:?}")
        };
        assert_eq!(pictured.finish, Finish::Foil, "the row named as {whole}");
        assert_eq!(pictured.has_back_image, leader.has_back_image);
        assert_eq!(d.identity, leader.identity);
    }

    /// A count too big for the number says the most it can, rather than
    /// taking the deck list down with it.
    #[test]
    fn a_deck_too_big_to_count_says_the_most_it_can() {
        let red = card_with("R");
        let huge = format!("{} {}", deckrow::MAX_COUNT, red.english_name);
        let many = vec![huge; 5_000];
        let d = digest(&many, &many, &[]);
        assert_eq!((d.copies, d.side_copies), (u32::MAX, u32::MAX));
    }

    /// A playable non-land, non-commander card at this mana value.
    fn spell_at(cmc: u32) -> &'static PoolCard {
        registry_rows()
            .iter()
            .find(|c| {
                c.coverage == "implemented"
                    && !c.commander
                    && c.cmc == cmc
                    && !c.kinds.contains(&"Land")
            })
            .unwrap_or_else(|| panic!("the pool has a {cmc}-drop"))
    }

    /// Copies of every card no game takes, wherever in the deck they lie: a
    /// stub, a card without a definition, a name that is no card. A playable
    /// card costs nothing.
    #[test]
    fn unplayable_counts_the_copies_this_build_cannot_play() {
        let stub = registry_rows()
            .iter()
            .find(|c| c.coverage == "unimplemented")
            .expect("the pool holds a stub");
        let fine = spell_at(2);
        let d = digest(
            &rows(&[
                &format!("3 {}", stub.english_name),
                &format!("4 {}", fine.english_name),
                "2 A Card No Build Has Ever Heard Of",
            ]),
            &rows(&["1 Chaos Orb"]),
            &["Falling Star".to_owned()],
        );
        assert_eq!(d.unplayable, 7, "{d:?}");
        // Named once each, the one that leads first, and no name of no card.
        let index = |name| crate::decks::known_by_name(name).unwrap().get();
        assert_eq!(
            d.missing,
            [
                index("Falling Star"),
                index(&stub.english_name),
                index("Chaos Orb")
            ]
        );
        let clean = digest(&rows(&[&format!("4 {}", fine.english_name)]), &[], &[]);
        assert_eq!((clean.unplayable, clean.missing.len()), (0, 0));
    }

    /// Without a commander a deck is pictured by its most expensive spell,
    /// the first of equals, never a land; with one, by its commander alone.
    #[test]
    fn a_deck_without_a_commander_is_pictured_by_its_most_expensive_spell() {
        let land = registry_rows()
            .iter()
            .find(|c| c.kinds.contains(&"Land") && !c.basic_land && c.cmc == 0)
            .expect("a nonbasic land");
        let (cheap, dear) = (spell_at(1), spell_at(5));
        let tied = registry_rows()
            .iter()
            .find(|c| {
                c.coverage == "implemented"
                    && !c.commander
                    && c.cmc == 5
                    && c.index != dear.index
                    && !c.kinds.contains(&"Land")
            })
            .expect("a second 5-drop");
        let chosen = "11111111-2222-3333-4444-555555555555";
        let d = digest(
            &rows(&[
                &format!("1 {}", land.english_name),
                &format!("4 {}", cheap.english_name),
                &format!("1 {} *F* scryfall={chosen}", dear.english_name),
                &format!("1 {}", tied.english_name),
            ]),
            &[],
            &[],
        );
        let signature = d.signature.expect("a picture");
        assert_eq!(signature.name, dear.english_name, "the first of equals");
        assert_eq!(signature.scryfall_id, chosen, "the printing its row chose");
        assert_eq!(signature.finish, Finish::Foil);
        assert!(signature.artist.is_empty(), "the catalog's to fill in");

        let lands = digest(&rows(&[&format!("1 {}", land.english_name)]), &[], &[]);
        assert_eq!(lands.signature, None, "a land is never the picture");

        let leader = leader_with("G");
        let led = digest(
            &rows(&[
                &format!("1 {}", leader.english_name),
                &format!("1 {}", dear.english_name),
            ]),
            &[],
            std::slice::from_ref(&leader.english_name),
        );
        assert_eq!(
            led.signature, None,
            "a commander deck's picture is its leader"
        );
    }
}
