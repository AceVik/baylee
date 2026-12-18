//! Adventure Commander uses the ordinary registry and command zone. The
//! realm's progression rules govern deck size, ownership and extra copies.

use baylee_cards::{
    decks::{self, DeckCard, LoadedDeck},
    dsl::Coverage,
    formats::{self, Problem, Shape},
};
use baylee_world_protocol::{Entrant, decks::expedition as ex};

pub(super) fn player(player: &Entrant, permit: ex::Permit) -> Result<LoadedDeck, &'static str> {
    let counts: &ex::Counts = player
        .deck
        .as_slice()
        .try_into()
        .map_err(|_| "invalid Expedition catalogue length")?;
    if !ex::valid(
        counts,
        player.starter,
        permit,
        player.earned,
        player.victories,
        &player.cards,
    ) {
        return Err("invalid Expedition deck or collection");
    }
    load(player.starter, counts, permit.extras > 0)
}

/// Mirror the size of the corresponding hero before any starting permanent
/// leaves the library. Party members may have different progression levels.
pub(super) fn opponent(slot: u8, hero: &LoadedDeck) -> Result<LoadedDeck, &'static str> {
    let size = u8::try_from(hero.main.len() + hero.commanders.len())
        .map_err(|_| "invalid Expedition size")?;
    let stock = ex::starter(slot, size).ok_or("missing Expedition house deck")?;
    let deck = load(slot, &stock, false)?;
    if deck.main.len() != hero.main.len() {
        return Err("incorrect Expedition house deck size");
    }
    Ok(deck)
}

fn load(slot: u8, counts: &ex::Counts, extra_copies: bool) -> Result<LoadedDeck, &'static str> {
    let leader = usize::from(ex::commander(slot).ok_or("unknown Expedition leader")?);
    if counts.get(leader) != Some(&1) {
        return Err("Expedition needs exactly one leader");
    }
    let size = ex::size(counts).ok_or("invalid Expedition size")?;
    let mut deck = LoadedDeck {
        name: ex::CARDS[leader].to_owned(),
        main: Vec::with_capacity(usize::from(size) - 1),
        commanders: Vec::with_capacity(1),
        sideboard: Vec::new(),
    };
    for (i, (&name, &count)) in ex::CARDS.iter().zip(counts).enumerate() {
        if count == 0 {
            continue;
        }
        let index = decks::by_name(name).ok_or("missing Expedition card")?;
        if !baylee_cards::by_index(index)
            .is_some_and(|def| matches!(def.coverage, Coverage::Implemented | Coverage::Generated))
            || baylee_cards::print_rules::reference(index).is_none()
        {
            return Err("incomplete Expedition card");
        }
        if i == leader {
            deck.commanders.push(DeckCard::plain(index));
        } else {
            deck.main.extend(std::iter::repeat_n(
                DeckCard::plain(index),
                usize::from(count),
            ));
        }
    }
    // Keep every registry check including eligibility and identity on all
    // faces. Only the exact size and the extra copies already admitted by
    // ex::valid differ from ordinary Commander. House decks stay singleton.
    let main: Vec<_> = deck.main.iter().map(|c| c.index).collect();
    let [commander] = deck.commanders.as_slice() else {
        return Err("missing Expedition leader");
    };
    let allowed = |problem| match problem {
        Problem::WrongSize { .. } => true,
        Problem::TooManyCopies {
            card, have: 2 | 3, ..
        } => extra_copies && card != commander.index.get(),
        _ => false,
    };
    if !formats::check(Shape::Commander, &main, &[commander.index])
        .into_iter()
        .all(allowed)
    {
        return Err("invalid Expedition commander or color identity");
    }
    Ok(deck)
}
