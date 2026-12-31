//! Set `BAYLEE_BALANCE_DECKS` to comma-separated offered precon keys or
//! house list paths relative to data/decks, without .txt. A semicolon
//! separates pools. Feed one game per line on stdin, e.g. `0 T5 80 3 42`
//! for pool zero, five seats, Baron at 80, three rounds of truce, seed 42.
//! A3 and A4 ignore the truce. D2 checks the pool in equal-life duels.
//! Output gives the deck indices in role order, outcome, turn, reveal,
//! cause of loss, whether the boss and anyone else attacked, and refusals.
use super::{Case, Kind, outcome};
use baylee_cards::{
    decks::{LoadedDeck, apply_room_setup, from_lines, house_deck, preset_for_all},
    formats::{Shape, check},
};
use baylee_core::{
    preset::{GameType, HouseRules, Role, SpecialGameType},
    types::TypeSet,
};
use baylee_engine::{choice::Pending, engine::NoLoopDetection, rng::GameRng};
use baylee_gamehost::Session;

fn load(key: &str) -> LoadedDeck {
    let deck = if let Some(list) = baylee_db::precons::OFFERED.iter().find(|p| p.key == key) {
        let mut main = Vec::new();
        let mut commanders = Vec::new();
        for row in list.text.lines() {
            if let Some(cmd) = row.strip_prefix("CMD: ") {
                commanders.push(baylee_core::deckrow::parse(cmd).unwrap().name);
            } else if !row.is_empty() && !row.starts_with('#') && !row.starts_with("SB:") {
                main.push(row.to_owned());
            }
        }
        from_lines(key, &main, &[], &commanders)
    } else {
        house_deck(&std::fs::read_to_string(format!("../../data/decks/{key}.txt")).unwrap())
    }
    .unwrap_or_else(|e| panic!("{key}: {e}"));
    let shape = if deck.commanders.is_empty() {
        assert_eq!(deck.main.len(), 60, "{key}");
        Shape::Constructed
    } else {
        Shape::Commander
    };
    let main = deck.main.iter().map(|card| card.index).collect::<Vec<_>>();
    let leaders = deck
        .commanders
        .iter()
        .map(|card| card.index)
        .collect::<Vec<_>>();
    let problems = check(shape, &main, &leaders);
    assert!(problems.is_empty(), "{key}: {problems:?}");
    let mut lands = 0;
    let mut creatures = 0;
    for &card in main.iter().chain(&leaders) {
        let def = baylee_cards::by_index(card).unwrap();
        assert!(def.is_fully_read(), "{key}: {card:?}");
        lands += i32::from(def.faces[0].types.contains(TypeSet::LAND));
        creatures += i32::from(def.faces[0].types.contains(TypeSet::CREATURE));
    }
    println!("list {key} {lands} {creatures}");
    deck
}

// A random rotation for each block. Within a block each deck sees each
// role once, including each position in the remaining group.
fn deal(count: usize, seats: usize, traitor: bool, seed: u64) -> (Vec<usize>, Vec<usize>) {
    assert!(seats <= count);
    let size = u64::try_from(count).unwrap();
    let mut shuffle = GameRng::new((seed / size) ^ 0xb41a_ce55).for_seat(11);
    let mut decks: Vec<_> = (0..count).collect();
    shuffle.shuffle(&mut decks);
    decks.rotate_left(usize::try_from(seed % size).unwrap());
    decks.truncate(seats);
    let mut roles: Vec<_> = (0..seats).collect();
    if traitor {
        // Stream 9 deals the roles, independent of the shuffles for play.
        GameRng::new(seed).for_seat(8).shuffle(&mut roles);
    }
    (decks, roles)
}

fn play(pool: &[LoadedDeck], name: &str, life: i32, truce: u16, seed: u64) {
    let game = match name.as_bytes()[0] {
        b'D' => GameType::Duel,
        b'A' => GameType::Archenemy,
        b'T' => GameType::Traitor,
        _ => panic!("unknown table {name}"),
    };
    let traitor = game == GameType::Traitor;
    let seats = name[1..].parse().unwrap();
    let base = if pool[0].commanders.is_empty() {
        20
    } else {
        40
    };
    let format = if base == 20 { "freeform" } else { "commander" };
    let case = Case {
        kind: Kind::Room(game),
        seats,
        mask: 0,
        format,
    };
    let mut setup = case.setup();
    match setup.game_type.as_mut() {
        Some(SpecialGameType::Traitor(settings)) => {
            settings.baron_life = Some(life);
            settings.truce_rounds = truce;
        }
        Some(SpecialGameType::Archenemy(settings)) => settings.boss_life = Some(life),
        None => assert_eq!(seats, 2),
        _ => unreachable!(),
    }
    let (decks, roles) = deal(pool.len(), seats, traitor, seed);
    let mut lists = vec![&pool[0]; seats];
    for (&seat, &deck) in roles.iter().zip(&decks) {
        lists[seat] = &pool[deck];
    }
    let mut preset = preset_for_all(seed, &lists);
    preset.house_rules = HouseRules::new_table();
    apply_room_setup(&mut preset, &setup).unwrap();
    let mut session = Session::<NoLoopDetection>::with_detection(&preset).unwrap();
    session.discard_frames();
    let boss = session.state().players[roles[0]].id;
    let partner = session.state().players[roles[1]].id;
    if traitor {
        assert_eq!(session.state().own_role(boss), Some(Role::Baron));
        assert_eq!(session.state().own_role(partner), Some(Role::Traitor));
    }
    for p in &session.state().players {
        assert_eq!(p.starting_life, if p.id == boss { life } else { base });
    }
    let mut attacks = 0_u16;
    let mut reveal = "-";
    for _ in 0..40_000 {
        session.pump_at_most(1);
        let state = session.state();
        for a in state.combat.attackers() {
            if let Some(obj) = state.object(a.creature) {
                attacks |= 1 << obj.controller.get();
            }
        }
        if reveal == "-"
            && let Some(t) = state.traitor_table()
            && t.revealed.is_some()
        {
            reveal = if t.shared { "vol" } else { "forced" };
        }
        if matches!(session.pending(), Pending::GameOver(_)) {
            break;
        }
    }
    let result = match outcome(case, &session).as_deref() {
        Some("boss" | "crown" | "0") => "win",
        Some("allies" | "peasants" | "1") => "loss",
        Some("traitor") => "solo",
        Some("draw") => "draw",
        None => "limit",
        _ => unreachable!(),
    };
    let death = session.state().players[roles[0]]
        .loss
        .map_or_else(|| "-".to_owned(), |reason| format!("{reason:?}"));
    let turns = session.state().turn.number;
    let boss_attack = u8::from(attacks & (1 << boss.get()) != 0);
    let other_attack = u8::from(attacks & !(1 << boss.get()) != 0);
    let order = decks
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",");
    println!(
        "game {base} {name} {life} {truce} {seed} {order} {result} {turns} {reveal} {death} {boss_attack} {other_attack} {}",
        session.house_refusals()
    );
}

pub(super) fn measure(lists: &str) {
    let pools: Vec<Vec<_>> = lists
        .split(';')
        .map(|pool| {
            let decks: Vec<_> = pool.split(',').map(load).collect();
            assert!(
                decks
                    .iter()
                    .all(|d| d.commanders.is_empty() == decks[0].commanders.is_empty())
            );
            decks
        })
        .collect();
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let words = line.split_whitespace().collect::<Vec<_>>();
        let [pool, name, life, truce, seed] = words[..] else {
            panic!("{line}");
        };
        let pool = &pools[pool.parse::<usize>().unwrap()];
        play(
            pool,
            name,
            life.parse().unwrap(),
            truce.parse().unwrap(),
            seed.parse().unwrap(),
        );
    }
}
