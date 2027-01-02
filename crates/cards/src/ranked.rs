//! Frozen ranked registrations, shared by the originating client and the host.
//! Only the host can accept one for play, using its trusted legality catalog.

use std::collections::BTreeMap;

use baylee_core::deckrow;
use baylee_core::ids::CardIndex;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::decks::{DeckCard, LoadedDeck};
use crate::formats::{self, PoolFacts, Standing};

#[cfg(test)]
mod tests;

/// The actual engine deck, its zone-sensitive commitment, and the copy counts
/// used for Elo. A commander is a different role from a library card.
#[derive(Debug)]
pub struct Registration {
    /// Exactly the resolved deck used to compute the commitment.
    pub deck: LoadedDeck,
    /// Versioned SHA-256 commitment. Alternate physical prints can have rules
    /// effects, so their UUID and per-copy choices must also be committed.
    pub digest: [u8; 32],
    /// Oracle identity, commander role, and multiplicity, in canonical order.
    pool: BTreeMap<(Uuid, bool), u16>,
}

/// The ordered pool consumed by Central's deck-rating history and previews.
/// Each key identifies an Oracle card and its commander role across gateways.
#[must_use]
pub fn rating_pool(registration: &Registration) -> Vec<([u8; 32], u16)> {
    let mut pool: Vec<_> = registration
        .pool
        .iter()
        .map(|(&(oracle, leader), &copies)| {
            let mut hash = Sha256::new();
            hash.update(b"baylee-ranked-pool-card-v1\0");
            hash.update(oracle.as_bytes());
            hash.update([u8::from(leader)]);
            (hash.finalize().into(), copies)
        })
        .collect();
    pool.sort_unstable_by_key(|&(card, _)| card);
    pool
}

/// Project the fields bound by the playable commitment plus the copy's
/// presentation-only finish. Only a closed set of finish markers travels to
/// the hosts. Shelf notes, personal labels and printing hints stay private.
///
/// # Errors
/// A card is absent from the installed registry.
pub fn playable_rows(deck: &LoadedDeck) -> Result<[Vec<String>; 3], String> {
    fn name(copy: &DeckCard) -> Result<&'static str, String> {
        crate::decks::whole_name(copy.index)
            .or_else(|| {
                crate::by_index(copy.index)?
                    .faces
                    .first()
                    .map(|face| face.name)
            })
            .ok_or_else(|| "unknown ranked card".to_owned())
    }
    fn rows(copies: &[DeckCard]) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        for group in copies.chunk_by(|a, b| {
            a.index == b.index
                && a.print.scryfall_id == b.print.scryfall_id
                && a.print.finish == b.print.finish
                && a.choices == b.choices
        }) {
            let copy = &group[0];
            let mut row = deckrow::Row::plain(
                u32::try_from(group.len()).map_err(|_| "deck too large")?,
                name(copy)?,
            );
            row.print.scryfall_id = Some(copy.print.scryfall_id.to_string());
            row.print.finish = Some(copy.print.finish);
            row.print.choices = copy.choices;
            out.push(row.to_string());
        }
        Ok(out)
    }
    // registration takes the first matching copy for each commander. Keep
    // that copy ahead of any matching card in the library.
    let mut main = rows(&deck.commanders)?;
    main.extend(rows(&deck.main)?);
    let names = deck
        .commanders
        .iter()
        .map(|c| name(c).map(str::to_owned))
        .collect::<Result<_, _>>()?;
    Ok([main, rows(&deck.sideboard)?, names])
}

/// Loads the three lists in the form returned by the gateway's deck route.
/// Leader rows already present in the main list move to the command zone.
///
/// # Errors
/// Refuses malformed, unavailable or oversized decks and unknown formats.
pub fn registration(
    format: &str,
    cards: &[String],
    sideboard: &[String],
    commanders: &[String],
) -> Result<Registration, String> {
    let format_byte = match format {
        "standard" => 0,
        "highlander" => 1,
        "commander" => 2,
        _ => return Err("unknown ranked format".into()),
    };
    if cards.is_empty()
        || cards.len() > 250
        || sideboard.len() > formats::SIDEBOARD_MAX
        || commanders.len() > 2
        || commanders.iter().any(|name| name.len() > 500)
    {
        return Err("invalid ranked deck size".into());
    }
    let mut main = zone(cards, 250)?;
    let sideboard = zone(sideboard, formats::SIDEBOARD_MAX)?;
    let mut leaders = Vec::with_capacity(commanders.len());
    for name in commanders {
        let index = crate::decks::known_by_name(name).ok_or("unknown ranked commander")?;
        if leaders.iter().any(|c: &DeckCard| c.index == index) {
            return Err("a commander can only be registered once".into());
        }
        let card = main
            .iter()
            .position(|c| c.index == index)
            .map_or_else(|| DeckCard::plain(index), |at| main.remove(at));
        leaders.push(card);
    }
    let mut deck = LoadedDeck {
        name: String::new(),
        main,
        sideboard,
        commanders: leaders,
    };
    if deck.main.len() + deck.sideboard.len() + deck.commanders.len() > 250 {
        return Err(
            "ranked decks hold at most 250 cards including sideboard and commanders".into(),
        );
    }
    // Named here and not met one by one as an unknown card: the deck's player
    // has to replace all of them.
    let missing = deck.unplayable();
    if !missing.is_empty() {
        return Err(crate::decks::unplayable_in_english(&missing));
    }
    let mut hash = Sha256::new();
    hash.update(b"baylee-ranked-registration-v1\0");
    hash.update([format_byte]);
    let mut pool = BTreeMap::new();
    for (zone, copies) in [
        (0, &mut deck.main),
        (1, &mut deck.sideboard),
        (2, &mut deck.commanders),
    ] {
        // Also canonicalize the engine's starting library: reordering the
        // submitted rows must not select a different shuffle for the same seed.
        copies.sort_by_cached_key(|copy| {
            (
                crate::by_index(copy.index).and_then(|def| Uuid::parse_str(def.oracle_id).ok()),
                copy.print.scryfall_id,
                copy.choices.colors().bits(),
                // Group equal finishes of otherwise identical copies. This
                // tie-breaker cannot change the digest or the rating pool.
                copy.print.finish as u8,
            )
        });
        hash.update([zone]);
        hash.update(
            u16::try_from(copies.len())
                .map_err(|_| "deck too large")?
                .to_be_bytes(),
        );
        for copy in copies.iter() {
            let def = crate::by_index(copy.index).ok_or("unknown ranked card")?;
            let oracle = Uuid::parse_str(def.oracle_id).map_err(|_| "missing Oracle identity")?;
            *pool.entry((oracle, zone == 2)).or_insert(0) += 1;
            hash.update(oracle.as_bytes());
            hash.update(copy.print.scryfall_id.as_bytes());
            hash.update([copy.choices.colors().bits()]);
        }
    }
    Ok(Registration {
        deck,
        digest: hash.finalize().into(),
        pool,
    })
}

fn zone(rows: &[String], limit: usize) -> Result<Vec<DeckCard>, String> {
    let mut copies = Vec::new();
    for line in rows {
        if line.len() > 4096 {
            return Err("ranked deck row too long".into());
        }
        let row = deckrow::parse(line).map_err(|error| error.to_string())?;
        let count = usize::try_from(row.count).map_err(|_| "invalid ranked card count")?;
        if count == 0 || count > limit - copies.len() {
            return Err("invalid ranked card count".into());
        }
        if row
            .print
            .scryfall_id
            .as_deref()
            .is_some_and(|id| Uuid::parse_str(id).is_err())
        {
            return Err("invalid printing UUID".into());
        }
        let index = crate::decks::known_by_name(&row.name).ok_or("unknown ranked card")?;
        crate::print_rules::validate_choices(index, row.print.choices)?;
        copies.extend(std::iter::repeat_n(
            DeckCard::chosen(index, &row.print),
            count,
        ));
    }
    Ok(copies)
}

/// First card the engine cannot fully play. A partial script is a ranked
/// blocker even when the format itself permits the card.
#[must_use]
pub fn incomplete(deck: &LoadedDeck) -> Option<CardIndex> {
    deck.main
        .iter()
        .chain(&deck.sideboard)
        .chain(&deck.commanders)
        .map(|copy| copy.index)
        .find(|&index| {
            !crate::by_index(index).is_some_and(|def| {
                matches!(
                    def.coverage,
                    crate::dsl::Coverage::Implemented | crate::dsl::Coverage::Generated
                )
            })
        })
}

/// Applies catalog legality and all shape checks to the deck the host will
/// use. `highlander` is European Highlander, whose list the gateway keeps
/// ([`formats::card_legality`]).
///
/// # Errors
/// Names what is wrong with an illegal deck, an unknown catalog verdict or an
/// incomplete card script. It names cards: only the deck's own player may
/// read it.
pub fn admit(format: &str, deck: &LoadedDeck, facts: &PoolFacts) -> Result<(), String> {
    if !matches!(format, "standard" | "commander" | formats::HIGHLANDER) {
        return Err("unknown ranked format".into());
    }
    let report = formats::validate_loaded(
        deck,
        formats::Rules {
            format,
            facts: Some(facts),
            list: None,
        },
    );
    match report.standing() {
        Standing::Legal => {}
        Standing::Illegal => {
            return Err(format!(
                "the deck does not fit {}: {}",
                formats::english_name(format),
                formats::in_english(&report.problems)
            ));
        }
        Standing::Unknown => {
            return Err(format!(
                "the catalog has no {} verdict for every card of the deck",
                formats::english_name(format)
            ));
        }
    }
    if let Some(card) = incomplete(deck) {
        let def = crate::by_index(card).ok_or("unknown ranked card")?;
        return Err(format!(
            "{} has incomplete ranked rules coverage",
            def.name()
        ));
    }
    Ok(())
}
