//! `cards/sorceries/mv_6/kindred_charge.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::turn::Step;

/// "For each creature you control of the chosen type, create a token that's a
/// copy of that creature. Those tokens gain haste. Exile them at the beginning
/// of the next end step": every copy has it, and the originals do not.
#[test]
fn kindred_charge_gives_every_copy_haste() {
    let board = [
        index::GRIZZLY_BEARS,
        index::GRIZZLY_BEARS,
        index::ORNITHOPTER,
    ];
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &board,
        &[],
        &[index::KINDRED_CHARGE],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut e, lk::P0, index::KINDRED_CHARGE);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::BEAR),
    )
    .unwrap();
    lk::settle(&mut e);

    let haste = |id| keywords(&e, id).contains(KeywordSet::HASTE);
    let copies = tokens_of(&e, lk::P0);
    assert_eq!(copies.len(), 2, "one for each Bear, none for the Thopter");
    assert!(copies.into_iter().all(haste));
    let bears = all_on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS);
    assert!(bears.len() == 2 && !bears.into_iter().any(haste));

    lk::to_step(&mut e, lk::P1, Step::Upkeep);
    assert_eq!(tokens_of(&e, lk::P0), []);
}

#[test]
fn create_the_bears_together_before_granting_haste() {
    let card = card_index("eb0b5b5f-54d3-49c6-9ad8-d44a5551acdb");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let board = [
            index::PEREGRIN_TOOK,
            index::GRIZZLY_BEARS,
            index::GRIZZLY_BEARS,
        ];
        let mut e = lk::game_at(revision, SEED, &board, &[], &[card], &[]);
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
        cast_with_floating(&mut e, lk::P0, card);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseSubtype { .. })
        });
        e.apply(
            lk::P0,
            PlayerAction::ChooseSubtype(baylee_core::generated::subtypes::creature::BEAR),
        )
        .unwrap();
        lk::settle(&mut e);
        assert_eq!(lk::foods(&e, lk::P0), food);
        assert_eq!(lk::attackers_offered(&mut e).len(), 5);
        lk::next_main(&mut e, lk::P1);
        assert!(tokens_of(&e, lk::P0).is_empty());
    }
}
