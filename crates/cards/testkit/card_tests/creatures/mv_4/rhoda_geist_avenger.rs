//! Rhoda, Geist Avenger, played: a creature of theirs tapped by anything but its own attack is a counter.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3579e40c-6ec5-4927-8252-5a188db400ab")
}

#[test]
fn tapping_for_an_ability_counts_and_attacking_does_not() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[index::PRODIGAL_PYROMANCER, grizzly_bears()],
        &[],
        &[],
    );
    let [rhoda, ogre] = [card(), gray_ogre()].map(|c| kit::obj(&e, P0, c));
    let bears = kit::obj(&e, P1, grizzly_bears());
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    kit::attack(&mut e, &[ogre]);
    assert!(kit::tapped(&e, ogre));
    kit::next_main(&mut e, P1);
    assert_eq!(counters_on(&e, rhoda, p1p1), 0, "your own creature");
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    kit::use_ability(&mut e, P1, index::PRODIGAL_PYROMANCER, 0, &[], &[P0]);
    assert_eq!(counters_on(&e, rhoda, p1p1), 1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bears, Defender::Player(P0))],
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert!(kit::tapped(&e, bears));
    assert_eq!(counters_on(&e, rhoda, p1p1), 1, "declared as an attacker");
}
