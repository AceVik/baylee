//! Vivien, Monsters' Advocate, played: the top of the library, the Beast, and the smaller friend.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("7256b03e-4fd5-4a0a-9b20-7b88870edfec")
}

#[test]
fn a_creature_on_top_may_be_cast_and_a_sorcery_may_not() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[gray_ogre(), index::MIND_ROT], &[]);
    let rot = kit::put_on_top(&mut e, P0, index::MIND_ROT);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3), (ManaColor::Black, 3)]);
    let may = |e: &Engine<RegistryLookup>, id: ObjectId| match e.pending() {
        Pending::Priority { legal, .. } => legal.castable.contains(&id),
        other => panic!("priority, got {other:?}"),
    };
    assert!(!may(&e, rot));
    let ogre = kit::put_on_top(&mut e, P0, gray_ogre());
    assert!(may(&e, ogre));
    e.apply(P0, PlayerAction::CastSpell { card: ogre }).unwrap();
    kit::settle(&mut e);
    kit::obj(&e, P0, gray_ogre());
}

#[test]
fn the_beast_gets_the_counter_you_choose() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    activate(&mut e, P0, card(), 2);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCounterKind { .. })
    });
    e.apply(
        P0,
        PlayerAction::ChooseCounterKind(baylee_cards_dsl::CounterKind::Trample),
    )
    .unwrap();
    kit::settle(&mut e);
    let beasts = tokens_of(&e, P0);
    assert_eq!(beasts.len(), 1);
    assert_eq!(pt(&e, beasts[0]), (3, 3));
    assert_eq!(
        counters_on(&e, beasts[0], baylee_cards_dsl::CounterKind::Trample),
        1
    );
    assert!(keywords(&e, beasts[0]).contains(baylee_cards_dsl::KeywordSet::TRAMPLE));
}

#[test]
fn the_next_creature_spell_fetches_a_smaller_creature() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[gray_ogre(), ornithopter(), index::HILL_GIANT],
        &[],
    );
    let thopter = kit::put_on_top(&mut e, P0, ornithopter());
    let giant = kit::put_on_top(&mut e, P0, index::HILL_GIANT);
    kit::use_ability(&mut e, P0, card(), 3, &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, gray_ogre());
    let (_, offer) = kit::card_choice(&mut e);
    assert!(
        offer.contains(&thopter) && !offer.contains(&giant),
        "less than three"
    );
    kit::choose(&mut e, &[thopter]);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, kit::obj(&e, P0, ornithopter())),
        Zone::Battlefield
    );
    assert_eq!(
        kit::zone_of(&e, kit::obj(&e, P0, gray_ogre())),
        Zone::Battlefield
    );
}
