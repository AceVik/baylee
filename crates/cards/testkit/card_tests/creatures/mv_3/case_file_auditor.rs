//! Case File Auditor, played: a file on arrival, another for each Case closed, and any colour pays for a Case.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("8c612741-2b30-43b3-bd3f-7df19662d298")
}

#[test]
fn a_case_solved_brings_the_next_file() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[
            card(),
            index::CASE_OF_THE_CRIMSON_PULSE,
            index::CASE_OF_THE_CRIMSON_PULSE,
            index::CASE_OF_THE_CRIMSON_PULSE,
        ],
        &[],
    );
    let second = kit::put_on_top(&mut e, P0, index::CASE_OF_THE_CRIMSON_PULSE);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, card());
    let (who, offered) = kit::card_choice(&mut e);
    assert_eq!((who, offered.contains(&second)), (P0, true));
    kit::choose(&mut e, &[second]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, second), Zone::Hand);
    // Blue mana for a red Case. Its own trigger discards a card and draws two.
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    assert!(kit::castable(&e, P0, index::CASE_OF_THE_CRIMSON_PULSE));
    cast_with_floating(&mut e, P0, index::CASE_OF_THE_CRIMSON_PULSE);
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, index::CASE_OF_THE_CRIMSON_PULSE).is_some());
    let hand = e.state().zones.list(ZoneLocation::Hand(P0)).to_vec();
    for id in hand {
        e.dev_state_mut(P0)
            .unwrap()
            .move_object(
                id,
                ZoneLocation::Library(P0),
                baylee_engine::zone::ZonePosition::Top,
                baylee_engine::event::Cause::Setup,
            )
            .unwrap();
    }
    e.refresh_offer();
    // The hand is empty at the end step: the Case is solved.
    let (who, _) = kit::card_choice(&mut e);
    assert_eq!(who, P0);
    assert_eq!(e.state().turn.step, Step::End);
}

#[test]
fn only_cases_are_paid_with_any_colour() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[index::CASE_OF_THE_CRIMSON_PULSE, gray_ogre()],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    assert!(kit::castable(&e, P0, index::CASE_OF_THE_CRIMSON_PULSE));
    assert!(!kit::castable(&e, P0, gray_ogre()));
}
