//! `cards/creatures/promo_w2a/shieldmage_elder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn shieldmage_elder() -> CardIndex {
    card_index("943bbe5b-76cd-478d-a1fe-d4e557df3469")
}

/// Shieldmage Elder ({5}{W} 2/3 Human Cleric Wizard):
/// "Tap two untapped Clerics you control: Prevent all damage target creature
/// would deal this turn."
/// "Tap two untapped Wizards you control: Prevent all damage target spell
/// would deal this turn."
#[test]
fn shieldmage_elder_taps_two_clerics_to_prevent_creature_damage() {
    let mut e = lk::game(
        SEED,
        &[shieldmage_elder(), index::KEEPERS_OF_THE_FAITH],
        &[craw_wurm()],
        &[],
        &[],
    );
    let elder = lk::obj(&e, lk::P0, shieldmage_elder());
    let cleric = lk::obj(&e, lk::P0, index::KEEPERS_OF_THE_FAITH);
    let wurm = lk::obj(&e, lk::P1, craw_wurm());

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[wurm]);
    lk::block(&mut e, &[]);
    lk::pass_once(&mut e);

    activate(&mut e, lk::P0, shieldmage_elder(), 0);
    lk::aim(&mut e, &[wurm], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![elder, cleric],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert!(lk::tapped(&e, elder) && lk::tapped(&e, cleric));
    assert_eq!(
        lk::life(&e, lk::P0),
        20,
        "all 6 combat damage from Craw Wurm was prevented"
    );
}

#[test]
fn shieldmage_elder_taps_two_wizards_to_prevent_spell_damage() {
    let mut e = lk::game(
        SEED,
        &[shieldmage_elder(), index::ELEMENTALIST_ADEPT],
        &[],
        &[],
        &[lightning_bolt()],
    );
    let elder = lk::obj(&e, lk::P0, shieldmage_elder());
    let wizard = lk::obj(&e, lk::P0, index::ELEMENTALIST_ADEPT);

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    lk::aim(&mut e, &[], &[lk::P0]);
    let bolt = on_stack(&e, lightning_bolt()).expect("Bolt on stack");

    lk::pass_once(&mut e);
    activate(&mut e, lk::P0, shieldmage_elder(), 1);
    lk::aim(&mut e, &[bolt], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![elder, wizard],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(lk::tapped(&e, elder) && lk::tapped(&e, wizard));
    assert_eq!(
        lk::life(&e, lk::P0),
        20,
        "all 3 damage from Lightning Bolt was prevented"
    );
}
