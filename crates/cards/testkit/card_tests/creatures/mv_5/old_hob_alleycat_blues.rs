//! Old Hob: a recruit for one combat, unless somebody saves it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const HOB: CardIndex = index::OLD_HOB_ALLEYCAT_BLUES;

/// Seat 0's Hob has brought a token into combat; attackers are asked for.
#[track_caller]
fn combat() -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[HOB], &[], &[], &[]);
    let hob = kit::obj(&e, P0, HOB);
    let mut able = kit::attackers_offered(&mut e);
    able.retain(|id| *id != hob);
    assert_eq!(able.len(), 1, "a token that has haste");
    assert_eq!(pt(&e, able[0]), (2, 2));
    (e, able[0])
}

/// "It gains haste until end of turn. Destroy it at the beginning of the next
/// end step."
#[test]
fn the_recruit_attacks_at_once_and_is_gone_with_the_turn() {
    let (mut e, token) = combat();
    kit::declare(&mut e, &[token]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
    assert!(e.state().object(token).is_some());
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(e.state().object(token).is_none());
}

/// "{1}{W}: Target attacking creature token gains indestructible until end of
/// turn": Hob attacks too and is no token. A recruit that was saved stays,
/// for only the next end step looks for it.
#[test]
fn an_indestructible_recruit_stays() {
    let (mut e, token) = combat();
    let hob = kit::obj(&e, P0, HOB);
    kit::declare(&mut e, &[hob, token]);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: hob,
            ability_index: 1,
        },
    )
    .expect("it attacks");
    assert_eq!(pass_until_targets(&mut e, P0), vec![token]);
    kit::aim(&mut e, &[token], &[]);
    kit::next_main(&mut e, P1);
    kit::next_main(&mut e, P0);
    assert!(e.state().object(token).is_some());
}
