//! Soul Tithe: the enchanted permanent's controller pays its mana value in
//! their upkeep or sacrifices it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("60ff5af4-eb95-4544-9f63-d42c22112486")
}

/// "At the beginning of the upkeep of enchanted permanent's controller, that
/// player sacrifices it unless they pay {X}, where X is its mana value."
#[test]
fn the_controller_owes_its_mana_value_or_sacrifices_it() {
    let (giant, forest) = (index::HILL_GIANT, index::FOREST);
    let mut e = kit::game_now(SEED, &[], &[giant, forest], &[card()], &[]);
    let (host, land) = (kit::obj(&e, P1, giant), kit::obj(&e, P1, forest));
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a nonland permanent is the target: {:?}", e.pending());
    };
    assert_eq!(options.as_slice(), &[host], "not {land:?}");
    kit::aim(&mut e, &[host], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::until_asked(&mut e), P1);
    assert_eq!(e.state().turn.active, P1);
    assert!(matches!(
        e.pending(),
        Pending::YesNo {
            prompt: baylee_engine::choice::YesNoPrompt::PayTax { mana: 4 },
            ..
        }
    ));
    kit::yes_no(&mut e, false);
    assert_eq!(kit::zone_of(&e, host), Zone::Graveyard);
}
