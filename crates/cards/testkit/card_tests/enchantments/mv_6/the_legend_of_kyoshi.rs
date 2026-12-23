//! The Legend of Kyoshi // Avatar Kyoshi — {4}{G}{G} — Enchantment — Saga
//! A land raised by a full hand, and the lands she leaves behind.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e41e8754-028c-4399-b530-de9e134d04b0")
}

/// "Draw cards equal to the greatest power among creatures you control.",
/// "Earthbend X, where X is the number of cards in your hand. That land becomes
/// an Island in addition to its other types." and "Exile this Saga, then return
/// it to the battlefield transformed under your control."
#[test]
fn the_chapters_draw_raise_a_land_and_turn_the_saga_over() {
    let (giant, bears, forest) = (index::HILL_GIANT, index::GRIZZLY_BEARS, forest());
    let mut e = kit::game_now(SEED, &[giant, bears, forest], &[], &[card()], &[]);
    let land = kit::obj(&e, P0, forest);
    let saga = in_hand(&e, P0, card()).unwrap();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 4)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        3,
        "the giant's three, not two and not five"
    );

    // The next lore counter comes on P0's next turn, after the draw.
    let started = e.state().turn.number;
    let mut held = 0;
    drive(
        &mut e,
        |e| {
            e.state().turn.number > started
                && e.state().turn.active == P0
                && e.state().turn.phase == Phase::FirstMain
                && counters_on(e, saga, CounterKind::Lore) == 2
                && stack_is_empty(e)
                && matches!(e.pending(), Pending::Priority { .. })
        },
        |e, pending| match pending {
            Pending::ChooseTargets { options, .. } => {
                assert!(options.contains(&land));
                held = kit::cards_in_hand(e, P0);
                Some(PlayerAction::ChooseTargets {
                    objects: vec![land],
                    players: vec![],
                })
            }
            _ => None,
        },
    );
    assert_eq!(held, 4);
    assert_eq!(usize::from(counters_on(&e, land, CounterKind::P1P1)), held);
    assert_eq!(pt(&e, land), (4, 4));
    let kinds = e
        .state()
        .object(land)
        .unwrap()
        .characteristics()
        .subtypes
        .clone();
    assert!(kinds.contains(baylee_core::generated::subtypes::land::ISLAND));
    assert!(kinds.contains(baylee_core::generated::subtypes::land::FOREST));

    kit::next_main(&mut e, P0);
    let avatar = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, avatar), (5, 4));
    let have = keywords(&e, land);
    assert!(have.contains(KeywordSet::TRAMPLE) && have.contains(KeywordSet::HEXPROOF));
}

/// Avatar Kyoshi's "{T}: Add X mana of any one color, where X is the greatest
/// power among creatures you control."
#[test]
fn the_avatar_makes_mana_of_one_color_by_the_greatest_power() {
    let mut e = kit::game_now(SEED, &[index::HILL_GIANT], &[], &[card()], &[]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 4)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    // Two turns for the last two chapters, one more for the summoning
    // sickness. Without a land of her own the second chapter has no target.
    for _ in 0..3 {
        kit::next_main(&mut e, P0);
    }
    activate(&mut e, P0, card(), 1);
    let Pending::ChooseColor { player, options } = e.pending().clone() else {
        panic!("any one color is a question, got {:?}", e.pending());
    };
    assert_eq!((player, options.len()), (P0, 5));
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert_eq!(
        kit::pool_of(&e, P0, ManaColor::Blue),
        5,
        "her own five, and no sum"
    );
}
