//! Benevolent Blessing: protection from the chosen color, which leaves the
//! Auras and Equipment its controller has on the creature and takes off an
//! opponent's.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9472c96a-2827-4af6-a6a1-b6749a5e9069")
}

#[test]
fn your_auras_stay_and_an_opponents_falls_off() {
    let hand = [card(), index::HOLY_STRENGTH];
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &hand,
        &[index::PACIFISM],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::HOLY_STRENGTH, &[bears], &[]);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P1, index::PACIFISM, &[bears], &[]);
    kit::next_main(&mut e, P0);
    assert!(!kit::attackers_offered(&mut e).contains(&bears), "Pacifism");
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[bears], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::White))
        .unwrap();
    kit::settle(&mut e);
    assert!(
        on_battlefield(&e, P0, card()).is_some(),
        "it is white and yours"
    );
    assert_eq!(pt(&e, bears), (3, 4), "Holy Strength too");
    assert!(on_battlefield(&e, P1, index::PACIFISM).is_none());
}
