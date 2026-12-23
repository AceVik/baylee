//! `cards/creatures/mv_4/brine_seer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::seer_kit;
use baylee_core::generated::index;

fn brine_seer() -> CardIndex {
    card_index("64c88c94-3a9d-4fd4-b58c-4d2167c2b8d5")
}

/// Player 0 casts a Gray Ogre with `spare` mana left over; player 1's Seer
/// answers it and reveals `shown` of three blue cards. Returns the game with
/// the counter's payment (if any) still to be answered, and the Ogre.
fn answer_the_ogre(shown: usize, spare: u32) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[brine_seer()],
        &[gray_ogre()],
        &[
            counterspell(),
            counterspell(),
            index::MERFOLK_OF_THE_PEARL_TRIDENT,
            lightning_bolt(),
        ],
    );
    let blue: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Hand(lk::P1))
        .iter()
        .copied()
        .filter(|id| {
            e.state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index != lightning_bolt()))
        })
        .collect();
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2 + spare)],
    );
    cast_with_floating(&mut e, lk::P0, gray_ogre());
    let ogre = on_stack(&e, gray_ogre()).expect("the Ogre is a spell");
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 3)]);
    activate(&mut e, lk::P1, brine_seer(), 0);
    lk::aim(&mut e, &[ogre], &[]);
    seer_kit::reveal(&mut e, lk::P1, &blue, &blue[..shown]);
    (e, ogre)
}

/// "{2}{U}, {T}: Reveal any number of blue cards in your hand. Counter target
/// spell unless its controller pays {1} for each card revealed this way." Two
/// revealed cards ask the spell's controller for two mana, no more and no
/// less.
#[test]
fn brine_seer_taxes_the_spell_for_each_blue_card_revealed() {
    let (mut e, ogre) = answer_the_ogre(2, 3);
    assert_eq!(lk::until_asked(&mut e), lk::P0, "its controller pays");
    lk::yes_no(&mut e, true);
    assert_eq!(lk::pool_total(&e, lk::P0), 1, "two of the three");
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Battlefield);

    let (mut e, ogre) = answer_the_ogre(2, 3);
    lk::until_asked(&mut e);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard, "not paid");
    assert_eq!(lk::pool_total(&e, lk::P0), 3);
}

/// Three revealed cards are more than two mana can pay. Below revision 6
/// there was no ability.
#[test]
fn brine_seer_counters_what_cannot_be_paid_for() {
    let (mut e, ogre) = answer_the_ogre(3, 2);
    pass_until(&mut e, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::YesNo { .. })
    });
    if matches!(e.pending(), Pending::YesNo { .. }) {
        lk::yes_no(&mut e, true);
        lk::settle(&mut e);
    }
    assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard);

    let mut e = lk::game_at(5, SEED, &[], &[brine_seer()], &[gray_ogre()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, lk::P0, gray_ogre());
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 3)]);
    assert!(!lk::offered(&e, brine_seer(), lk::P1, 0));
}
