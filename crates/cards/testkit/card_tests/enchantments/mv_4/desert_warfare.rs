//! Desert Warfare, played: sacrificed Deserts come back with the evening, and five of them raise an army.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("de301ef8-8ba0-423d-9117-a8492a58d01b")
}

#[test]
fn a_desert_sacrificed_or_discarded_is_back_at_your_end_step() {
    let mut e = kit::game_now(
        SEED,
        &[card(), scavenger_grounds(), forest()],
        &[],
        &[index::PAINTED_BLUFFS, index::RAGING_GOBLIN],
        &[],
    );
    let grounds = kit::obj(&e, P0, scavenger_grounds());
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    let discarded = {
        let id = in_hand(&e, P0, index::PAINTED_BLUFFS).unwrap();
        let state = e.dev_state_mut(P0).unwrap();
        state
            .move_object(
                id,
                ZoneLocation::Graveyard(P0),
                baylee_engine::zone::ZonePosition::Top,
                baylee_engine::event::Cause::Discard,
            )
            .unwrap();
        e.refresh_offer();
        id
    };
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, discarded), Zone::Graveyard);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(
        kit::zone_of(&e, discarded),
        Zone::Battlefield,
        "at the beginning of your next end step"
    );
    assert_eq!(kit::zone_of(&e, grounds), Zone::Battlefield);
}

#[test]
fn five_deserts_make_five_hasty_warriors_and_four_make_none() {
    for deserts in [4_usize, 5] {
        let mut mine = vec![card()];
        mine.extend(std::iter::repeat_n(index::PAINTED_BLUFFS, deserts));
        let mut e = kit::game_now(SEED, &mine, &[], &[], &[]);
        pass_until(&mut e, |e| {
            e.state().turn.phase == Phase::Combat && stack_is_empty(e)
        });
        let warriors = tokens_of(&e, P0);
        assert_eq!(warriors.len(), if deserts == 5 { 5 } else { 0 });
        for warrior in warriors {
            assert_eq!(pt(&e, warrior), (1, 1));
            assert!(keywords(&e, warrior).contains(baylee_cards_dsl::KeywordSet::HASTE));
        }
    }
}
