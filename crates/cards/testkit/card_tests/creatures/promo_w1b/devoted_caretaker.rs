//! `crates/cards/sets/2001/src/ody/devoted_caretaker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn devoted_caretaker() -> CardIndex {
    card_index("654bcf7f-9325-4a4b-8a50-41fdd2b7e514")
}

/// Devoted Caretaker ({W} 1/2 Human Cleric):
/// "{W}, {T}: Target permanent you control gains protection from instant
/// spells and from sorcery spells until end of turn."
#[test]
fn devoted_caretaker_protects_your_permanent_from_instants_but_not_creature_abilities() {
    let mut e = lk::game(
        SEED,
        &[devoted_caretaker(), index::GRIZZLY_BEARS, forest()],
        &[index::PRODIGAL_SORCERER],
        &[],
        &[swords_to_plowshares()],
    );
    let caretaker = lk::obj(&e, lk::P0, devoted_caretaker());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let my_forest = lk::obj(&e, lk::P0, forest());
    let sorcerer = lk::obj(&e, lk::P1, index::PRODIGAL_SORCERER);

    // Target menu includes any permanent you control (even a land) and excludes opponent's.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    activate(&mut e, lk::P0, devoted_caretaker(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&bears));
    assert!(options.contains(&caretaker));
    assert!(
        options.contains(&my_forest),
        "may target any permanent you control"
    );
    assert!(
        !options.contains(&sorcerer),
        "cannot target opponent's permanent"
    );

    lk::aim(&mut e, &[bears], &[]);
    assert!(lk::tapped(&e, caretaker));
    lk::settle(&mut e);

    // P0 passes priority so P1 can act on the same turn.
    lk::pass_once(&mut e);

    // Instant spell (Swords to Plowshares) cannot target the protected Bears.
    lk::float(&mut e, lk::P1, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P1, swords_to_plowshares());
    let Pending::ChooseTargets {
        options: instant_targets,
        ..
    } = e.pending().clone()
    else {
        panic!("expected Swords target choice, got {:?}", e.pending());
    };
    assert!(
        !instant_targets.contains(&bears),
        "protected permanent cannot be targeted by an instant spell"
    );
    assert!(instant_targets.contains(&caretaker));
    lk::aim(&mut e, &[caretaker], &[]);
    lk::settle(&mut e);

    // Creature activated ability (Prodigal Sorcerer) still targets and damages Bears.
    lk::pass_once(&mut e);
    lk::use_ability(&mut e, lk::P1, index::PRODIGAL_SORCERER, 0, &[bears], &[]);
    assert_eq!(
        lk::damage_on(&e, bears),
        1,
        "protection from instant/sorcery spells does not stop creature abilities"
    );
}

/// Protection also prevents damage and targeting from sorcery spells, and
/// expires at end of turn.
#[test]
fn devoted_caretaker_protects_from_sorcery_damage_and_targeting_until_eot() {
    let mut e = lk::game(
        SEED,
        &[devoted_caretaker(), index::GRIZZLY_BEARS],
        &[],
        &[],
        &[
            index::PYROCLASM,
            index::VOLCANIC_HAMMER,
            index::LIGHTNING_BOLT,
        ],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);

    reach_their_main_phase(&mut e, lk::P1);
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::use_ability(&mut e, lk::P0, devoted_caretaker(), 0, &[bears], &[]);

    // Pyroclasm (sorcery, 2 damage to each creature) kills Caretaker but deals 0 to Bears.
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P1, index::PYROCLASM);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, devoted_caretaker()).is_some());
    assert!(on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert_eq!(lk::damage_on(&e, bears), 0, "sorcery damage is prevented");

    // Volcanic Hammer (sorcery targeting any target) cannot target Bears.
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P1, index::VOLCANIC_HAMMER);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!(
            "expected Volcanic Hammer target choice, got {:?}",
            e.pending()
        );
    };
    assert!(
        !options.contains(&bears),
        "sorcery spell cannot target the protected permanent"
    );
    lk::aim(&mut e, &[], &[lk::P0]);
    lk::settle(&mut e);

    // Next turn: protection has ended, so Lightning Bolt can target and kill Bears.
    reach_their_main_phase(&mut e, lk::P0);
    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, index::LIGHTNING_BOLT, &[bears], &[]);
    assert!(in_graveyard(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
}
