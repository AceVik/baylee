//! The War Doctor, played: what phases out or is exiled counts time, and the attack spends none of it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d97553bf-6763-4a7b-8d82-1b438a22aa62")
}

#[test]
fn phasing_and_exile_each_count_once_and_the_shot_exiles() {
    let mut e = kit::game_now(
        SEED,
        &[card(), grizzly_bears(), index::HAYSTACK],
        &[gray_ogre(), index::CENTAUR_COURSER],
        &[swords_to_plowshares()],
        &[],
    );
    let doctor = kit::obj(&e, P0, card());
    let bears = kit::obj(&e, P0, grizzly_bears());
    let ogre = kit::obj(&e, P1, gray_ogre());
    let courser = kit::obj(&e, P1, index::CENTAUR_COURSER);
    let time = baylee_cards_dsl::CounterKind::Time;
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::cast_at(&mut e, P0, swords_to_plowshares(), &[courser], &[]);
    assert_eq!(counters_on(&e, doctor, time), 1, "one card into exile");
    kit::use_ability(&mut e, P0, index::HAYSTACK, 0, &[bears], &[]);
    assert_eq!(counters_on(&e, doctor, time), 2, "one permanent phased out");
    kit::attack(&mut e, &[doctor]);
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, ogre),
        Zone::Exile,
        "two damage would have killed it"
    );
    assert_eq!(
        counters_on(&e, doctor, time),
        3,
        "and it is one more card in exile"
    );
}
