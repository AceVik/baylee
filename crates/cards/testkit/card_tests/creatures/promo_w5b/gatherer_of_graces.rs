//! `crates/cards/sets/2006/src/gpt/gatherer_of_graces.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gatherer_of_graces() -> CardIndex {
    card_index("3b19054c-ba33-44b4-b328-bb8ea3f52dab")
}

/// Gatherer of Graces ({1}{G} 1/2 Human Druid):
/// "This creature gets +1/+1 for each Aura attached to it."
/// "Sacrifice an Aura: Regenerate this creature."
#[test]
fn gatherer_of_graces_scales_with_attached_auras_and_sacrifices_aura_to_regenerate() {
    let mut e = lk::game(
        SEED,
        &[gatherer_of_graces(), index::GRIZZLY_BEARS],
        &[],
        &[
            index::HOLY_STRENGTH,
            index::UNHOLY_STRENGTH,
            index::LIGHTNING_BOLT,
        ],
        &[],
    );
    let gatherer = lk::obj(&e, lk::P0, gatherer_of_graces());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    assert_eq!(pt(&e, gatherer), (1, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
        ],
    );
    // Attach Holy Strength (+1/+2) to Gatherer -> +1/+1 static bonus too -> 3/5.
    lk::cast_at(&mut e, lk::P0, index::HOLY_STRENGTH, &[gatherer], &[]);
    assert_eq!(pt(&e, gatherer), (3, 5));

    // Attach Unholy Strength to Bears (not Gatherer) -> Gatherer stays 3/5.
    lk::cast_at(&mut e, lk::P0, index::UNHOLY_STRENGTH, &[bears], &[]);
    assert_eq!(pt(&e, gatherer), (3, 5));

    let holy = lk::obj(&e, lk::P0, index::HOLY_STRENGTH);
    let unholy = lk::obj(&e, lk::P0, index::UNHOLY_STRENGTH);

    // Ability 1: Sacrifice Holy Strength -> Gatherer drops back to 1/2 with regen shield.
    activate(&mut e, lk::P0, gatherer_of_graces(), 1);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&holy) && options.contains(&unholy));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![holy],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(pt(&e, gatherer), (1, 2));
    assert_eq!(lk::zone_of(&e, holy), Zone::Graveyard);

    // Lethal 3-damage Lightning Bolt is prevented by the regeneration shield.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[gatherer], &[]);
    assert_eq!(lk::zone_of(&e, gatherer), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, gatherer), 0);
}
