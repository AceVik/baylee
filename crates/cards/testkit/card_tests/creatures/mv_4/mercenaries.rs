//! Mercenaries: whoever they hit may buy one blow off, whoever controls them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9d96671c-7a98-48ec-b479-bc451e18264d")
}

/// "{3}: The next time this creature would deal damage to you this turn, prevent that damage. Any
/// player may activate this ability."
#[test]
fn the_player_attacked_pays_and_takes_nothing() {
    for pays in [true, false] {
        let mut e = kit::game_now(SEED, &[card()], &[swamp()], &[], &[]);
        let mercenaries = kit::obj(&e, P0, card());
        let able = kit::attackers_offered(&mut e);
        assert_eq!(able, [mercenaries]);
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(mercenaries, Defender::Player(P1))],
            },
        )
        .unwrap();
        kit::to_step(&mut e, P1, Step::DeclareAttackers);
        if pays {
            kit::float(&mut e, P1, &[(ManaColor::Colorless, 3)]);
            kit::use_ability(&mut e, P1, card(), 0, &[], &[]);
        }
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), if pays { 20 } else { 17 });
    }
}

/// It guards the one who paid, not the creature's controller.
#[test]
fn its_controller_guards_nobody_else() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let mercenaries = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(mercenaries, Defender::Player(P1))],
        },
    )
    .unwrap();
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
