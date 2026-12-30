//! Emperor at six permanent chairs. The first emperor sits between 0 and 2.
use super::{Engine, GamePreset, PlayerAction, PlayerId, RegistryLookup, Side, table_preset};
use crate::engine::{checkpoint::Checkpoint, testkit::keep_mulligans};
use baylee_core::ids::{CardIndex, SeatSet};
use baylee_core::preset::{EmperorRange, EmperorSettings, LoopPolicy, SpecialGameType};

type Game = Engine<RegistryLookup>;
mod choices;
mod combat;
mod families;
mod results;
mod scope;
mod wide;
const fn p(n: u8) -> PlayerId {
    PlayerId::new(n)
}

fn preset(seed: u64, board: &[CardIndex]) -> GamePreset {
    let mut preset = table_preset(&[None; 6], &[board; 6], seed);
    preset.house_rules.starting_player = None;
    preset.house_rules.loop_policy = LoopPolicy::CompRulesDraw;
    preset.house_rules.game_type = Some(SpecialGameType::Emperor(EmperorSettings {
        range: EmperorRange::Official,
    }));
    preset
}

fn game(board: &[CardIndex]) -> Game {
    let seed = (0..100)
        .find(|&n| crate::rng::GameRng::new(n).below(2) == 0)
        .unwrap();
    let mut engine = Engine::new(&preset(seed, board), RegistryLookup).unwrap();
    keep_mulligans(&mut engine);
    engine
}

#[test]
fn cr809_starter_individual_turns_and_directional_reach() {
    let mut starts = SeatSet::new();
    for seed in 0..12 {
        let engine = Engine::new(&preset(seed, &[]), RegistryLookup).unwrap();
        let first = engine.state.starting_player;
        assert_eq!(
            first,
            p(if crate::rng::GameRng::new(seed).below(2) == 0 {
                1
            } else {
                4
            })
        );
        starts.insert(first);
    }
    assert_eq!(starts.len(), 2);
    let mut g = game(&[]);
    for i in 0..6 {
        let me = p(i);
        assert_eq!(g.state.side_of(me), Side::Team(1 + i / 3));
        assert_eq!(g.state.other_head(me), None);
        for j in 0..6 {
            let distance = i.abs_diff(j);
            assert_eq!(g.state.is_opponent(p(j), me), i / 3 != j / 3);
            assert_eq!(
                g.state.in_range(me, p(j)),
                distance.min(6 - distance) <= if i % 3 == 1 { 2 } else { 1 }
            );
        }
        assert_eq!(g.state.turn.active, p((1 + i) % 6));
        g.begin_turn(false);
    }
}

#[test]
fn cr801_departures_change_range_only_as_the_next_actual_turn_begins() {
    let mut g = game(&[]);
    g.apply(p(2), PlayerAction::Concede).unwrap();
    assert!(!g.state.in_range(p(1), p(2)));
    assert!(!g.state.in_range(p(1), p(4)));
    assert!(!g.state.in_range(p(3), p(1)));
    let checkpoint = Checkpoint::capture(&g);
    let hashes = (g.state.snapshot_hash(), g.state.loop_signature());
    g.state.freeze_influence();
    assert_ne!(g.state.snapshot_hash(), hashes.0);
    assert_ne!(g.state.loop_signature(), hashes.1);
    checkpoint.restore(&mut g);
    assert_eq!(g.state.snapshot_hash(), hashes.0);
    assert!(!g.state.in_range(p(1), p(4)));
    g.state.extra_turns.push_back(p(5));
    g.begin_turn(false);
    assert_eq!(g.state.turn.active, p(5));
    assert!(g.state.in_range(p(1), p(4)));
    assert!(g.state.in_range(p(3), p(1)));
    g.begin_turn(false);
    assert_eq!(g.state.turn.active, p(3));
}
