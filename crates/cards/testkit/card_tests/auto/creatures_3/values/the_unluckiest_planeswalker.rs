//! The Unluckiest Planeswalker (MBC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "+1: Add one mana of any color. When you spend this mana to cast an Aura
/// spell this turn, create a 1/1 red Gremlin creature token. −3: Discard your
/// hand, then draw cards equal to twice the number of Auras you control. For
/// each Aura attached to you, attach it to an opponent of your choice."
#[test]
fn the_unluckiest_planeswalker_pays_for_an_aura_and_passes_a_curse_on() {
    let walker_card = index::THE_UNLUCKIEST_PLANESWALKER;
    let mut e = lk::game_now(
        SEED,
        &[walker_card, index::GRIZZLY_BEARS],
        &[],
        &[
            index::HOLY_STRENGTH,
            index::CURSE_OF_OBSESSION,
            index::HILL_GIANT,
        ],
        &[],
    );
    let walker = lk::obj(&e, lk::P0, walker_card);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 5)]);
    lk::cast_at(&mut e, lk::P0, index::CURSE_OF_OBSESSION, &[], &[lk::P0]);
    let curse = lk::obj(&e, lk::P0, index::CURSE_OF_OBSESSION);
    let cursed = |e: &Engine<RegistryLookup>| {
        e.state()
            .object(curse)
            .expect("on the battlefield")
            .attached_player()
    };
    assert_eq!(cursed(&e), Some(lk::P0));

    activate(&mut e, lk::P0, walker_card, 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::White))
        .expect("any colour");
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, walker, CounterKind::Loyalty), 5);
    assert!(tokens_of(&e, lk::P0).is_empty());
    lk::cast_at(&mut e, lk::P0, index::HOLY_STRENGTH, &[bears], &[]);
    assert_eq!(pt(&e, bears), (3, 4));
    let gremlin = tokens_of(&e, lk::P0);
    assert_eq!(gremlin.len(), 1);
    assert_eq!(pt(&e, gremlin[0]), (1, 1));

    lk::next_main(&mut e, lk::P0);
    activate(&mut e, lk::P0, walker_card, 1);
    lk::resolve_with(&mut e, &[]);
    assert_eq!(counters_on(&e, walker, CounterKind::Loyalty), 2);
    assert_eq!(lk::cards_in_hand(&e, lk::P0), 2 * 2, "two Auras");
    assert_eq!(cursed(&e), Some(lk::P1));
    assert_eq!(pt(&e, bears), (3, 4), "that one stays");
}
