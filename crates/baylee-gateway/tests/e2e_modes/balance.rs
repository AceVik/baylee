//! Offline house games. By default use the same lists and totals as the
//! small Archenemy games in gamehost. For a seeded sample see `life`.
use super::cases::{Case, Kind};
use baylee_cards::decks::{DeckCard, LoadedDeck, apply_room_setup, preset_for_all};
use baylee_core::{
    generated::index::{FOREST, GRIZZLY_BEARS},
    preset::{GameType, HouseRules},
};
use baylee_engine::{
    choice::Pending,
    engine::{DetectLoops, LoopDetection, NoLoopDetection},
};
use baylee_gamehost::Session;
use std::collections::BTreeMap;

mod life;

pub(super) fn bears() -> LoadedDeck {
    LoadedDeck {
        name: "Bears".into(),
        main: std::iter::repeat_n(FOREST, 24)
            .chain(std::iter::repeat_n(GRIZZLY_BEARS, 36))
            .map(DeckCard::plain)
            .collect(),
        sideboard: Vec::new(),
        commanders: Vec::new(),
    }
}

fn play<D: LoopDetection>(case: Case, seed: u64) -> String {
    let deck = bears();
    let mut preset = preset_for_all(seed, &vec![&deck; case.seats]);
    preset.house_rules = HouseRules::new_table();
    apply_room_setup(&mut preset, &case.setup()).unwrap();
    let mut session = Session::<D>::with_detection(&preset).unwrap();
    session.pump_at_most(40_000);
    assert_eq!(session.house_refusals(), 0, "{case:?} seed {seed}");
    outcome(case, &session).unwrap_or_else(|| {
        panic!(
            "{case:?} seed {seed} stopped on turn {}",
            session.state().turn.number
        );
    })
}

fn outcome<D: LoopDetection>(case: Case, session: &Session<D>) -> Option<String> {
    let Pending::GameOver(result) = *session.pending() else {
        return None;
    };
    let winners = session.winning_seats(result);
    let Some(first) = winners.first() else {
        return Some("draw".into());
    };
    Some(match case.kind.game() {
        GameType::Duel => first.get().to_string(),
        GameType::Traitor => {
            let baron = session.state().traitor_table().unwrap().baron;
            if winners.contains(&baron) {
                "crown"
            } else if winners.contains(&session.state().final_traitor().unwrap()) {
                "traitor"
            } else {
                "peasants"
            }
            .into()
        }
        GameType::Archenemy => if first.get() == 0 { "boss" } else { "allies" }.into(),
        GameType::Emperor => if first.get() < 3 { "left" } else { "right" }.into(),
        GameType::Star => winners
            .iter()
            .map(|p| p.get().to_string())
            .collect::<Vec<_>>()
            .join("+"),
        _ => unreachable!(),
    })
}

#[test]
#[ignore = "200 equal-deck games per row, no servers"]
fn equal_decks() {
    if let Ok(lists) = std::env::var("BAYLEE_BALANCE_DECKS") {
        return life::measure(&lists);
    }
    let rows = [
        (Kind::Room(GameType::Archenemy), 3),
        (Kind::Room(GameType::Archenemy), 4),
        (Kind::Room(GameType::Traitor), 5),
        (Kind::Room(GameType::Star), 5),
        (Kind::Room(GameType::Emperor), 6),
        (Kind::Official, 6),
    ];
    std::thread::scope(|scope| {
        for (kind, seats) in rows {
            scope.spawn(move || {
                let case = Case {
                    kind,
                    seats,
                    mask: 0,
                    format: "freeform",
                };
                let mut counts = BTreeMap::new();
                for seed in 0..200 {
                    let result = if kind == Kind::Official {
                        play::<DetectLoops>(case, seed)
                    } else {
                        play::<NoLoopDetection>(case, seed)
                    };
                    *counts.entry(result).or_insert(0_u32) += 1;
                }
                println!("balance {} {seats} {counts:?}", kind.name());
            });
        }
    });
}
