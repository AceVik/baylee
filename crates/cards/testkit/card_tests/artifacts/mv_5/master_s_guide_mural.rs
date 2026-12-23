//! Master's Guide-Mural, played: a Golem, then a workshop that works while artifacts arrive.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("2dfdd358-e3cd-4bf5-871b-37689b7951e9")
}

#[test]
fn the_manufactory_works_only_on_a_turn_an_artifact_arrived() {
    let mut e = kit::game_now(
        SEED,
        &[sol_ring()],
        &[],
        &[card(), index::SLEEK_SCHOONER],
        &[],
    );
    let ring = kit::obj(&e, P0, sol_ring());
    kit::float(&mut e, P0, &[(ManaColor::White, 8), (ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(tokens_of(&e, P0).len(), 1);
    assert_eq!(pt(&e, tokens_of(&e, P0)[0]), (4, 4));
    let mural = kit::obj(&e, P0, card());
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: mural,
            ability_index: 1,
        },
    )
    .unwrap();
    kit::resolve_with(&mut e, &[&[ring]]);
    assert_eq!(kit::zone_of(&e, ring), Zone::Exile);
    assert_eq!(kit::zone_of(&e, mural), Zone::Battlefield);
    let make = PlayerAction::ActivateAbility {
        source: mural,
        ability_index: 0,
    };
    e.apply(P0, make.clone()).unwrap();
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 2, "it entered this turn itself");
    kit::next_main(&mut e, P0);
    assert!(
        e.clone().apply(P0, make.clone()).is_err(),
        "nothing arrived this turn"
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::cast_at(&mut e, P0, index::SLEEK_SCHOONER, &[], &[]);
    e.apply(P0, make).unwrap();
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 3);
}
