//! Kheru Lich Lord: one random creature card comes back for a turn, on wings.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7e4cbfd1-2393-4643-bc05-022d06b30210")
}

/// At P0's upkeep, with Hill Giant and Shock in the graveyard: pays or does
/// not. The game and the Giant.
fn upkeep(pays: bool) -> (Engine<RegistryLookup>, ObjectId) {
    let hand = [index::HILL_GIANT, index::SHOCK];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let giant = kit::into_graveyard(&mut e, P0, index::HILL_GIANT);
    let shock = kit::into_graveyard(&mut e, P0, index::SHOCK);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && e.state().turn.step == Step::Upkeep
    });
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, pays);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, shock), Zone::Graveyard, "a creature card");
    (e, giant)
}

#[test]
fn it_hits_from_the_air_and_is_exiled_at_the_end_of_your_turn() {
    let (mut e, giant) = upkeep(true);
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield);
    let gained = [KeywordSet::FLYING, KeywordSet::TRAMPLE, KeywordSet::HASTE];
    assert!(gained.into_iter().all(|k| keywords(&e, giant).contains(k)));
    kit::attack(&mut e, &[giant]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::zone_of(&e, giant), Zone::Exile);
}

/// It does not die: whatever takes it from the battlefield exiles it.
#[test]
fn it_cannot_come_back_a_second_time() {
    let (mut e, giant) = upkeep(true);
    bury(&mut e, &[giant]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Exile);
    let (e, giant) = upkeep(false);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard, "you may pay");
}
