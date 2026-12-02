//! `cards/creatures/promo_w1a/iridescent_drake.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn iridescent_drake() -> CardIndex {
    card_index("f8cf31db-6c33-4bfb-a24c-f22644ccd377")
}

/// Iridescent Drake ({3}{U} 2/2 Drake, Flying):
/// "When this creature enters, put target Aura card from a graveyard onto the
/// battlefield under your control attached to this creature."
#[test]
fn iridescent_drake_reanimates_an_opponents_graveyard_aura_under_your_control() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[iridescent_drake()],
        &[index::HOLY_STRENGTH],
    );
    let aura = in_hand(&e, lk::P1, index::HOLY_STRENGTH).unwrap();
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            aura,
            ZoneLocation::Graveyard(lk::P1),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);

    cast_with_floating(&mut e, lk::P0, iridescent_drake());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let options = aim_at(&mut e, lk::P0, aura);
    assert_eq!(options, vec![aura]);
    lk::settle(&mut e);

    let drake = lk::obj(&e, lk::P0, iridescent_drake());
    assert!(keywords(&e, drake).contains(KeywordSet::FLYING));
    let aura_obj = e.state().object(aura).unwrap();
    assert_eq!(aura_obj.zone, Zone::Battlefield);
    assert_eq!(
        aura_obj.controller,
        lk::P0,
        "enters under Iridescent Drake's controller's control"
    );
    assert_eq!(aura_obj.attached_to, Some(drake));
    assert_eq!(pt(&e, drake), (3, 4));
}

#[test]
fn iridescent_drake_leaves_illegal_aura_in_graveyard_per_cr_303_4g() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[iridescent_drake(), index::WILD_GROWTH],
        &[],
    );
    let wild_growth = in_hand(&e, lk::P0, index::WILD_GROWTH).unwrap();
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            wild_growth,
            ZoneLocation::Graveyard(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);

    cast_with_floating(&mut e, lk::P0, iridescent_drake());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let options = aim_at(&mut e, lk::P0, wild_growth);
    assert_eq!(options, vec![wild_growth]);
    lk::settle(&mut e);

    let drake = lk::obj(&e, lk::P0, iridescent_drake());
    assert_eq!(pt(&e, drake), (2, 2));
    assert!(
        in_graveyard(&e, lk::P0, index::WILD_GROWTH).is_some(),
        "an Aura that cannot legally enchant Iridescent Drake stays in the graveyard"
    );
}
