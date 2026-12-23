//! Captain Benjamin Sisko (TRK), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "At the beginning of your end step, create a 1/1 red Officer creature token
/// for each dilemma you've faced this turn. {2}{W}{U}{B}{R}{G}, {T}: Exile the
/// top five cards of your library. You may cast any number of spells with mana
/// value less than or equal to the number of Officers you control from among
/// those cards without paying their mana costs."
#[test]
fn sisko_gets_an_officer_per_dilemma_and_casts_by_their_number() {
    let sisko = index::CAPTAIN_BENJAMIN_SISKO;
    let charm = index::IZZET_CHARM;
    let mut e = lk::game_now(
        SEED,
        &[sisko, index::HILL_GIANT],
        &[],
        &[
            charm,
            index::SHOCK,
            index::MEMNITE,
            index::GRIZZLY_BEARS,
            index::RAGING_GOBLIN,
            index::GRAY_OGRE,
        ],
        &[],
    );
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 2)]);
    lk::cast_modal(&mut e, lk::P0, charm, 1, 0, &[giant], &[]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[], &[lk::P1]);
    assert_eq!(lk::damage_on(&e, giant), 2, "the Charm's second mode");
    lk::to_step(&mut e, lk::P1, Step::Upkeep);
    assert_eq!(
        tokens_of(&e, lk::P0).len(),
        1,
        "one dilemma, one spell without"
    );

    lk::next_main(&mut e, lk::P0);
    let library: Vec<_> = [
        index::GRAY_OGRE,
        index::GRIZZLY_BEARS,
        index::MEMNITE,
        index::RAGING_GOBLIN,
    ]
    .into_iter()
    .map(|card| lk::put_on_top(&mut e, lk::P0, card))
    .collect();
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::White, 3),
            (ManaColor::Blue, 1),
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
        ],
    );
    let top = lk::top_of(&e, lk::P0, 5);
    activate(&mut e, lk::P0, sisko, 1);
    lk::resolve_with(&mut e, &library);
    let zones = |e: &Engine<RegistryLookup>, cards: &[ObjectId]| -> Vec<Zone> {
        cards.iter().map(|card| lk::zone_of(e, *card)).collect()
    };
    assert_eq!(
        zones(&e, &library),
        [
            Zone::Exile,
            Zone::Battlefield,
            Zone::Battlefield,
            Zone::Battlefield
        ],
        "two Officers, the token and Sisko himself: three is too much"
    );
    assert_eq!(zones(&e, &top[4..]), [Zone::Exile], "a land");
}
