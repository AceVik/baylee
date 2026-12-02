//! `crates/cards/sets/2005/src/rav/hunted_phantasm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn hunted_phantasm() -> CardIndex {
    card_index("ef4b334b-8407-4147-b434-602e59806906")
}

/// Hunted Phantasm ({1}{U}{U} 4/6 Spirit):
/// "This creature can't be blocked."
/// "When this creature enters, target opponent creates five 1/1 red Goblin
/// creature tokens."
#[test]
fn hunted_phantasm_gives_opponent_five_goblins_and_cannot_be_blocked() {
    let mut e = lk::game(SEED, &[], &[index::WIND_DRAKE], &[hunted_phantasm()], &[]);
    let drake = lk::obj(&e, lk::P1, index::WIND_DRAKE);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, hunted_phantasm());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    let goblins: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P1
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::GOBLIN)
            })
        })
        .collect();
    assert_eq!(goblins.len(), 5);
    for g in &goblins {
        assert_eq!(pt(&e, *g), (1, 1));
        assert_eq!(
            e.state().object(*g).unwrap().characteristics().colors,
            ColorSet::of(Color::Red)
        );
    }

    // Next turn: neither Goblins nor flying Wind Drake can block Hunted Phantasm.
    let phantasm = lk::obj(&e, lk::P0, hunted_phantasm());
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[phantasm]);
    assert!(!lk::may_block(&offer, goblins[0], phantasm));
    assert!(!lk::may_block(&offer, drake, phantasm));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);
}
