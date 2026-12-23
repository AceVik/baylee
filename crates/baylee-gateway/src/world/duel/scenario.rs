//! The realm freezes the active deck, unlocks and equipment at reservation.
//! The gateway resolves every card locally and owns the house and table.

use crate::blocks::Blocks;
use crate::lobby::{LobbySeat, SeatKind};
use baylee_cards::decks::{self, LoadedDeck};
use baylee_cards::formats::{self, Shape};
use baylee_core::preset::{
    AIProfile, AdventureStart, GamePreset, HouseRules, SeatController, SeatSpec,
};
use baylee_world_protocol::{
    Entrant, Opening, PARTY_LIMIT, Reinforcement,
    decks::{CARDS, STARTERS, enemy_starter, valid_with_cards},
    rpg::MAX_LIFE,
};
use time::OffsetDateTime;

mod expedition;

// Bosses use the strongest fair profile. Only Seer would see hidden cards.
const TIERS: [(&str, i32); 3] = [("novice", 5), ("sharp", 8), ("expert", 13)];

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
        let held = copies.clone().count();
        if formats::copy_limit(Shape::Constructed, card).is_some_and(|limit| held >= limit) {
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
    if let Some(permit) = player.expedition {
        return expedition::player(player, permit);
    }
    if !valid_with_cards(&player.deck, player.earned, player.victories, &player.cards) {
        return Err("invalid Adventure collection");
    }
    if player.deck.is_empty() {
        return starter(player.starter, player.earned);
    }
    let &(name, _, _) = STARTERS
        .get(usize::from(player.starter))
        .ok_or("unknown starter")?;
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

// Resolve catalogue choices only after deck validation and ban checks, so
// a relocated permanent can neither evade those checks nor create a copy.
fn opening(
    index: usize,
    seat: &mut SeatSpec,
    rules: &mut HouseRules,
    effects: Opening,
) -> Result<(), &'static str> {
    let id = u8::try_from(index).map_err(|_| "invalid opening seat")?;
    if effects.extra_hand || effects.extra_card || effects.free_mulligan {
        let mut rule = rules.opening_for(id);
        rule.cards += u8::from(effects.extra_card);
        rule.maximum_hand += u8::from(effects.extra_hand);
        rule.free_mulligans += u8::from(effects.free_mulligan);
        rules.opening.push(rule);
    }

    let locate = |card: u8| {
        let name = CARDS
            .get(usize::from(card))
            .ok_or("invalid opening choice")?;
        let selected = decks::by_name(name).ok_or("missing opening card")?;
        seat.deck
            .iter()
            .position(|copy| copy.card == selected)
            .ok_or("opening card is absent from the active deck")
    };
    let signature = effects
        .signature
        .map(locate)
        .transpose()?
        .map(|i| seat.deck[i].card);
    if let Some(permanent) = effects.permanent {
        let position = locate(permanent)?;
        seat.starting_battlefield.push(seat.deck.remove(position));
    }
    if signature.is_some()
        || effects.scry > 0
        || effects.companion
        || effects.treasure
        || effects.food
    {
        rules.adventure.push(AdventureStart {
            seat: id,
            signature,
            scry: effects.scry,
            companion: effects.companion,
            treasure: effects.treasure,
            food: effects.food,
        });
    }
    Ok(())
}

pub(super) fn table(
    players: &[Entrant],
    foes: &[Reinforcement],
    seed: u64,
    reconnect_secs: u32,
    blocks: &Blocks,
) -> Result<(GamePreset, Vec<LobbySeat>), &'static str> {
    if !(1..=PARTY_LIMIT).contains(&foes.len()) {
        return Err("invalid enemy party size");
    }
    assemble(players, foes, seed, reconnect_secs, blocks)
}

pub(super) fn practice(
    players: &[Entrant],
    seed: u64,
    reconnect_secs: u32,
    blocks: &Blocks,
) -> Result<(GamePreset, Vec<LobbySeat>), &'static str> {
    let [a, b] = players else {
        return Err("a duel needs two players");
    };
    if a.session == b.session || a.expedition.is_none() || b.expedition.is_none() {
        return Err("invalid Adventure duel");
    }
    assemble(players, &[], seed, reconnect_secs, blocks)
}

fn load_decks(
    players: &[Entrant],
    foes: &[Reinforcement],
) -> Result<Vec<LoadedDeck>, &'static str> {
    if !(1..=PARTY_LIMIT).contains(&players.len()) {
        return Err("invalid party size");
    }
    let is_expedition = players[0].expedition.is_some();
    let mut decks = Vec::with_capacity(players.len() + foes.len());
    for player in players {
        if player.expedition.is_some() != is_expedition {
            return Err("mixed Adventure formats");
        }
        if !(1..=MAX_LIFE).contains(&player.life) || !player.opening.valid() {
            return Err("invalid Adventure opening");
        }
        decks.push(player_deck(player)?);
    }
    // Keep every hero first in reservation order. When outnumbered,
    // heroes lend their starter and deck size to foes in rotation.
    for (i, foe) in foes.iter().enumerate() {
        if !foe.enemy.valid() {
            return Err("invalid Adventure enemy setup");
        }
        let hero = i % players.len();
        let slot = enemy_starter(foe.tier, players[hero].starter).ok_or("missing house deck")?;
        let opponent = if is_expedition {
            expedition::opponent(slot, &decks[hero])?
        } else {
            starter(slot, false)?
        };
        decks.push(opponent);
    }
    Ok(decks)
}

fn assemble(
    players: &[Entrant],
    foes: &[Reinforcement],
    seed: u64,
    reconnect_secs: u32,
    blocks: &Blocks,
) -> Result<(GamePreset, Vec<LobbySeat>), &'static str> {
    let decks = load_decks(players, foes)?;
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
            spec.starting_life = Some(i32::from(player.life));
            opening(i, spec, &mut preset.house_rules, player.opening)?;
            spec.team = Some(u8::from(foes.is_empty() && i == 1));
        } else {
            let foe = foes.get(i - players.len()).ok_or("unexpected house seat")?;
            let &(house, life) = TIERS
                .get(usize::from(foe.tier))
                .ok_or("unknown enemy tier")?;
            seat.kind = SeatKind::Ai;
            seat.ai = Some(house.into());
            spec.controller = SeatController::Ai(AIProfile::named(house).ok_or("unknown house")?);
            spec.starting_life = Some(foe.enemy.life.map_or(life, i32::from));
            opening(i, spec, &mut preset.house_rules, foe.enemy.effects())?;
            spec.team = Some(1);
        }
        seat.team = spec.team;
        seats.push(seat);
    }
    preset.validate().map_err(|_| "invalid encounter preset")?;
    Ok((preset, seats))
}
