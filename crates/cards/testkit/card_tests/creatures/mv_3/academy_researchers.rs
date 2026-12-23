//! Academy Researchers: they enter, and an Aura of the hand goes onto them.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use kit::P0;

fn academy_researchers() -> CardIndex {
    card_index("df2d2c52-475b-4057-9cf8-7886700f0fae")
}

/// The Researchers cast at `revision` with an Aura and a creature in hand.
fn cast_beside_an_aura(revision: u16) -> Engine<RegistryLookup> {
    let hand = [
        academy_researchers(),
        index::HOLY_STRENGTH,
        index::HILL_GIANT,
    ];
    let mut e = kit::game_at(revision, SEED, &[], &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, academy_researchers());
    e
}

/// The Aura is the only card offered, and it enters attached to them.
#[test]
fn academy_researchers_puts_an_aura_from_hand_onto_itself() {
    let mut e = cast_beside_an_aura(RULES_REVISION);
    let aura = in_hand(&e, P0, index::HOLY_STRENGTH).expect("in hand");
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!((player, offer), (P0, vec![aura]));
    kit::choose(&mut e, &[aura]);
    kit::settle(&mut e);
    let researchers = kit::obj(&e, P0, academy_researchers());
    let aura = kit::obj(&e, P0, index::HOLY_STRENGTH);
    assert_eq!(
        e.state().object(aura).unwrap().attached_to,
        Some(researchers)
    );
    assert_eq!(pt(&e, researchers), (3, 4));
}

/// "You may": the Aura can stay in the hand.
#[test]
fn academy_researchers_may_leave_the_aura_in_hand() {
    let mut e = cast_beside_an_aura(RULES_REVISION);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    let researchers = kit::obj(&e, P0, academy_researchers());
    assert_eq!(pt(&e, researchers), (2, 2));
    assert_eq!(on_battlefield(&e, P0, index::HOLY_STRENGTH), None);
}

/// Below revision 6 they enter and nothing is asked, as those games played it.
#[test]
fn academy_researchers_had_no_ability_before_revision_6() {
    let mut e = cast_beside_an_aura(RULES_REVISION - 1);
    kit::settle(&mut e);
    let researchers = kit::obj(&e, P0, academy_researchers());
    assert_eq!(pt(&e, researchers), (2, 2));
    assert_eq!(on_battlefield(&e, P0, index::HOLY_STRENGTH), None);
}
