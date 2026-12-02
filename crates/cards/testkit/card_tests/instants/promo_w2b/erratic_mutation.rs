//! `cards/instants/promo_w2b/erratic_mutation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn erratic_mutation() -> CardIndex {
    card_index("26e01261-2cf1-4746-b066-c2e65e7882d7")
}

#[test]
fn erratic_mutation_reveals_until_nonland_pumps_and_bottoms_revealed_cards() {
    let mut engine = lk::game(
        SEED,
        &[index::CRAW_WURM],
        &[],
        &[
            erratic_mutation(),
            forest(),
            island(),
            index::HORNED_TURTLE,
            mountain(),
        ],
        &[],
    );
    let wurm = lk::obj(&engine, lk::P0, index::CRAW_WURM);
    let lib = kit::replace_library(
        &mut engine,
        lk::P0,
        &[forest(), island(), index::HORNED_TURTLE, mountain()],
    );

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, lk::P0, erratic_mutation());
    lk::aim(&mut engine, &[wurm], &[]);
    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::Arrange { cards, piles, .. } => {
                assert_eq!(cards.len(), 3, "two lands + Horned Turtle revealed");
                let arrangement =
                    baylee_engine::choice::default_arrangement(&cards, &piles).unwrap();
                engine
                    .apply(
                        lk::P0,
                        PlayerAction::Arrange {
                            piles: arrangement,
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }

    // Horned Turtle has MV 3 -> 6/4 Craw Wurm gets +3/-3 => 9/1 until EOT.
    assert_eq!(pt(&engine, wurm), (9, 1));
    assert_eq!(kit::library_of(&engine, lk::P0).last(), Some(&lib[3]));

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, wurm), (6, 4));
}

#[test]
fn erratic_mutation_kills_creature_when_revealed_mv_reduces_toughness_to_zero() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[erratic_mutation(), index::CRAW_WURM],
        &[],
    );
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    kit::replace_library(&mut engine, lk::P0, &[index::CRAW_WURM]);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 3)]);
    lk::cast_at(&mut engine, lk::P0, erratic_mutation(), &[bears], &[]);

    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
}
