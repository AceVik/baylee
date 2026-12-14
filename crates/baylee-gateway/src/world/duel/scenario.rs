//! The realm freezes the active deck, unlocks and equipment at reservation.
//! The gateway resolves every card locally and owns the house and table.

use crate::blocks::Blocks;
use crate::lobby::{LobbySeat, SeatKind};
use baylee_cards::decks::{self, LoadedDeck};
use baylee_cards::formats::{self, Shape};
use baylee_core::preset::{AIProfile, GamePreset, HouseRules, SeatController};
use baylee_world_protocol::{
    BASE_LIFE, Entrant, MAX_BONUS, PARTY_LIMIT,
    decks::{CARDS, STARTERS, valid_counts},
};
use time::OffsetDateTime;

// Difficulty, starting life and opposing starter for each player starter.
// Each starter faces all three deck types over the three encounter tiers.
const TIERS: [(&str, i32, [u8; 3]); 3] = [
    ("novice", 8, [0, 2, 1]),
    ("casual", 10, [1, 0, 2]),
    ("steady", 13, [2, 1, 0]),
];

fn starter(index: u8, earned: bool) -> Result<LoadedDeck, &'static str> {
    let &(name, list, reward) = STARTERS.get(usize::from(index)).ok_or("unknown starter")?;
    let mut deck = decks::house_deck(list).map_err(|error| {
        tracing::error!(name, %error, "invalid embedded Adventure starter");
        "starter unavailable"
    })?;
    if deck.name != name
        || deck.main.len() != 60
        || !deck.sideboard.is_empty()
        || !deck.commanders.is_empty()
    {
        return Err("unexpected starter composition");
    }
    if earned {
        let card = decks::by_name(reward).ok_or("unknown earned card")?;
        let mut copies = deck.main.iter().filter(|c| c.index == card);
        if copies.clone().count() >= 4 {
            return Err("earned card exceeds copy limit");
        }
        let extra = copies
            .next()
            .ok_or("earned card missing from starter")?
            .clone();
        deck.main.push(extra);
    }
    Ok(deck)
}

fn player_deck(player: &Entrant) -> Result<LoadedDeck, &'static str> {
    if player.deck.is_empty() {
        return starter(player.starter, player.earned);
    }
    let &(name, _, _) = STARTERS
        .get(usize::from(player.starter))
        .ok_or("unknown starter")?;
    if !valid_counts(&player.deck, player.earned, player.victories) {
        return Err("invalid Adventure collection");
    }
    let rows: Vec<_> = CARDS
        .iter()
        .zip(&player.deck)
        .filter(|&(_, &count)| count != 0)
        .map(|(card, count)| format!("{count} {card}"))
        .collect();
    let deck = decks::from_lines(name, &rows, &[], &[]).map_err(|_| "invalid Adventure cards")?;
    let main: Vec<_> = deck.main.iter().map(|copy| copy.index).collect();
    if !formats::check(Shape::Constructed, &main, &[]).is_empty() {
        return Err("invalid Adventure deck");
    }
    Ok(deck)
}

pub(super) fn table(
    players: &[Entrant],
    tier: u8,
    seed: u64,
    reconnect_secs: u32,
    blocks: &Blocks,
) -> Result<(GamePreset, Vec<LobbySeat>), &'static str> {
    if !(1..=PARTY_LIMIT).contains(&players.len()) {
        return Err("invalid party size");
    }
    let &(house, life, opposing) = TIERS.get(usize::from(tier)).ok_or("unknown enemy tier")?;
    let mut decks = Vec::with_capacity(players.len() * 2);
    for player in players {
        if player.bonus_life > MAX_BONUS {
            return Err("invalid equipment bonus");
        }
        decks.push(player_deck(player)?);
    }
    for player in players {
        let foe = opposing
            .get(usize::from(player.starter))
            .ok_or("missing house deck")?;
        decks.push(starter(*foe, false)?);
    }
    let now = OffsetDateTime::now_utc();
    for deck in &decks {
        blocks.check_loaded(deck, now).map_err(|_| "blocked card")?;
    }
    let mut preset = decks::preset_for_all(seed, &decks.iter().collect::<Vec<_>>());
    preset.house_rules = HouseRules {
        reconnect_window_secs: reconnect_secs,
        takebacks: false,
        time_extension_votes: false,
        ..HouseRules::new_table()
    };
    let mut seats = Vec::with_capacity(decks.len());
    for (i, (spec, deck)) in preset.seats.iter_mut().zip(decks).enumerate() {
        // These embedded lists always use the registry's reference printing.
        // Every entry needs verified rules metadata before launch.
        for entry in spec
            .deck
            .iter()
            .chain(&spec.sideboard)
            .chain(&spec.commanders)
        {
            if entry.rule_print.is_none() {
                return Err("unresolved starter printing");
            }
            baylee_cards::print_rules::validate_choices(entry.card, entry.choices)
                .map_err(|_| "invalid starter choices")?;
        }
        let mut seat = LobbySeat::open(i);
        seat.deck_name = deck.name;
        if let Some(player) = players.get(i) {
            spec.controller = SeatController::Open;
            spec.starting_life = Some(i32::from(BASE_LIFE) + i32::from(player.bonus_life));
            spec.team = Some(0);
        } else {
            seat.kind = SeatKind::Ai;
            seat.ai = Some(house.into());
            spec.controller = SeatController::Ai(AIProfile::named(house).ok_or("unknown house")?);
            spec.starting_life = Some(life);
            spec.team = Some(1);
        }
        seat.team = spec.team;
        seats.push(seat);
    }
    preset.validate().map_err(|_| "invalid encounter preset")?;
    Ok((preset, seats))
}
