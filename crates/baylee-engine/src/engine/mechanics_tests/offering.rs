//! Offering (CR 702.48): a permanent sacrificed for its mana cost, and the
//! spell cast whenever an instant could be.

use super::*;
use crate::choice::CastModeKind;
use crate::zone::Zone;
use baylee_cards_dsl::Filter;
use baylee_core::mana::ManaColor;

const PATRON: u32 = 99_770;
const RED: u32 = 99_771;
const GREEN: u32 = 99_772;
const BEAR: u32 = 99_773;

/// "Artifact offering" on a {4}{R}{R} creature, artifacts of {1}{R} and of
/// {G}{G}, and a creature that is none.
fn table(mine: &[u32], mana: &[(ManaColor, u32)]) -> Bench {
    let artifact = |index, name, cost| {
        card(
            index,
            face(name, cost, TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        )
    };
    let mut engine = bench_now(
        770,
        vec![
            card(
                PATRON,
                FaceDef {
                    offering: Some(&Filter::ARTIFACT),
                    ..creature_face("Patron", "{4}{R}{R}", 5, 5)
                },
                KeywordSet::EMPTY,
                &[],
            ),
            artifact(RED, "Red", "{1}{R}"),
            artifact(GREEN, "Green", "{G}{G}"),
            card(
                BEAR,
                creature_face("Bear", "{1}{R}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [Seat::with(mine).holding(&[PATRON]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    fill(&mut engine, mana);
    engine
}

fn fill(engine: &mut Bench, mana: &[(ManaColor, u32)]) {
    for (color, amount) in mana {
        engine.state.players[0].mana_pool.add(*color, *amount);
    }
    engine.refresh_offer();
}

fn patron(engine: &Bench) -> ObjectId {
    the(engine, ZoneLocation::Hand(me()), PATRON)
}

fn castable(engine: &Bench) -> bool {
    offer(engine).1.castable.contains(&patron(engine))
}

/// Casts the Patron by sacrificing `victim`, naming it where there is a
/// choice.
fn cast_with(engine: &mut Bench, victim: u32) {
    let victim = the(engine, ZoneLocation::Battlefield, victim);
    let card = patron(engine);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("it was offered");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let with = options
            .iter()
            .position(|o| o.kind == CastModeKind::Emerge)
            .expect("offering is one of the ways");
        engine
            .apply(me(), PlayerAction::ChooseMode(with))
            .expect("a way");
    }
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        assert!(options.contains(&victim), "{options:?}");
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![victim],
                },
            )
            .expect("one of them");
    }
    assert!(
        !engine.state().zones.stack_is_empty(),
        "it is cast: {:?}",
        engine.pending()
    );
    assert_eq!(engine.state().object(victim).unwrap().zone, Zone::Graveyard);
}

fn left(engine: &Bench) -> u64 {
    engine.state().players[0].mana_pool.total()
}

/// {4}{R}{R} less {1}{R} is {3}{R}, and no creature serves.
#[test]
fn the_mana_cost_of_the_sacrifice_comes_off_color_for_color() {
    use ManaColor::{Colorless, Green, Red};
    assert!(castable(&table(&[RED], &[(Red, 1), (Colorless, 3)])));
    assert!(!castable(&table(&[RED], &[(Colorless, 4)])));
    assert!(!castable(&table(&[RED], &[(Red, 1), (Colorless, 2)])));
    assert!(!castable(&table(&[BEAR], &[(Red, 1), (Colorless, 3)])));
    let mut engine = table(&[RED, BEAR], &[(Red, 1), (Colorless, 3)]);
    cast_with(&mut engine, RED);
    assert_eq!(left(&engine), 0);
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, PATRON).len(), 1);

    // Two green mana it does not cost come off its generic mana.
    assert!(!castable(&table(&[GREEN], &[(Red, 1), (Green, 3)])));
    let mut engine = table(&[GREEN], &[(Red, 2), (Green, 2)]);
    cast_with(&mut engine, GREEN);
    assert_eq!(left(&engine), 0);
}

/// With mana for either way both are offered; the full price sacrifices
/// nothing.
#[test]
fn offering_is_a_choice() {
    use ManaColor::Red;
    let mut engine = table(&[RED, GREEN], &[(Red, 6)]);
    let card = patron(&engine);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("offered");
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("which way, not {:?}", engine.pending());
    };
    let kinds: Vec<_> = options.iter().map(|o| o.kind).collect();
    assert_eq!(kinds, [CastModeKind::Normal, CastModeKind::Emerge]);
    engine
        .apply(me(), PlayerAction::ChooseMode(0))
        .expect("its mana cost");
    assert_eq!(left(&engine), 0);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, RED).len(), 1);

    let mut engine = table(&[RED, GREEN], &[(Red, 6)]);
    cast_with(&mut engine, GREEN);
    assert_eq!(left(&engine), 2);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, RED).len(), 1);
}

/// In an opponent's turn it is cast with offering or not at all.
#[test]
fn offering_is_cast_whenever_an_instant_could_be() {
    use ManaColor::Red;
    let theirs = |mine: &[u32]| {
        let mut engine = table(mine, &[]);
        walk_until(&mut engine, |e| {
            e.state().is_active_player(PlayerId::new(1))
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
        });
        fill(&mut engine, &[(Red, 6)]);
        engine
    };
    assert!(!castable(&theirs(&[BEAR])));
    let mut engine = theirs(&[RED]);
    assert!(castable(&engine));
    cast_with(&mut engine, RED);
    assert_eq!(left(&engine), 2, "nobody could pay the whole cost instead");
}
