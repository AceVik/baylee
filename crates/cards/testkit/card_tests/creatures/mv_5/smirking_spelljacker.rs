//! Smirking Spelljacker: a stolen spell, cast on the next attack.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b23c28ec-dc4d-4072-8fd8-6640a104335a")
}

/// "When this creature enters, exile target spell an opponent controls." and
/// "Whenever this creature attacks, if a card is exiled with it, you may cast
/// the exiled card without paying its mana cost."
#[test]
fn the_exiled_spell_is_cast_when_it_attacks() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[bears]);
    let jacker = in_hand(&e, P0, card()).unwrap();
    let spell = in_hand(&e, P1, bears).unwrap();
    kit::next_main(&mut e, P1);
    kit::float(
        &mut e,
        P1,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, P1, bears);
    kit::pass_once(&mut e);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[spell], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);

    kit::next_main(&mut e, P0);
    strike(&mut e, &[jacker]);
    kit::resolve_with(&mut e, &[spell]);
    assert_eq!(kit::zone_of(&e, spell), Zone::Battlefield);
    assert_eq!(e.state().object(spell).unwrap().controller, P0);
}

/// "If a card is exiled with it": otherwise the attack triggers nothing.
#[test]
fn with_nothing_exiled_the_attack_asks_nothing() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let jacker = kit::obj(&e, P0, card());
    strike(&mut e, &[jacker]);
    assert!(stack_is_empty(&e));
}

/// Attacks with these creatures. Nothing can block, so no block is asked for.
#[track_caller]
fn strike(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|a| able.contains(a)));
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}
