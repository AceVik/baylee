//! Justice, played: red harm comes home, from a creature and from a spell.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0586fdc7-3025-4040-8eaf-f8a57a21aff0")
}

#[test]
fn red_creatures_and_red_spells_are_answered_in_kind() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[gray_ogre(), grizzly_bears()],
        &[],
        &[lightning_bolt()],
    );
    let [ogre, bears] = [gray_ogre(), grizzly_bears()].map(|c| kit::obj(&e, P1, c));
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(P0)), (bears, Defender::Player(P0))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
    });
    assert_eq!(
        (kit::life(&e, P0), kit::life(&e, P1)),
        (16, 18),
        "the Ogre is red, the Bears are not"
    );
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, lightning_bolt(), &[], &[P0]);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (13, 15));
}
