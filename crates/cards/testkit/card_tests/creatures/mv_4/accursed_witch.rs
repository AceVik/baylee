//! Accursed Witch: cheap to aim at, and dead a Curse that makes aiming at its
//! player cheap.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("80b07882-e144-4815-8b6f-04b3ab343d97")
}

/// "Spells your opponents cast that target this creature cost {1} less to
/// cast. When this creature dies, return it to the battlefield transformed
/// under your control attached to target opponent."
#[test]
fn a_spell_at_the_witch_costs_one_less_for_an_opponent_only() {
    let (bears, blast) = (index::GRIZZLY_BEARS, index::VOLCANIC_HAMMER);
    let mut e = kit::game_now(SEED, &[], &[card(), bears], &[blast], &[blast]);
    let witch = kit::obj(&e, P1, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(kit::castable(&e, P0, blast), "at the witch");
    let offered = {
        cast_with_floating(&mut e, P0, blast);
        pass_until_targets(&mut e, P0)
    };
    assert!(offered.contains(&witch));
    kit::aim(&mut e, &[witch], &[]);
    kit::resolve_with(&mut e, &[]);
    let curse = e.state().object(witch).unwrap();
    assert_eq!((curse.attached_player(), curse.face_index), (Some(P0), 1));
}

/// "Spells you cast that target enchanted player cost {1} less to cast. At the
/// beginning of enchanted player's upkeep, that player loses 1 life and you
/// gain 1 life."
#[test]
fn its_curse_makes_spells_at_that_player_cheaper() {
    let blast = index::VOLCANIC_HAMMER;
    let mut e = kit::game_now(SEED, &[card()], &[], &[blast], &[]);
    let witch = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(
        !kit::castable(&e, P0, blast),
        "{{1}}{{R}}, and nobody is cursed"
    );
    bury(&mut e, &[witch]);
    kit::pass_once(&mut e);
    kit::resolve_with(&mut e, &[]);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && e.state().turn.phase == Phase::FirstMain
    });
    assert_eq!((kit::life(&e, P1), kit::life(&e, P0)), (19, 21));
    kit::next_main(&mut e, P0);
    assert_eq!(
        (kit::life(&e, P1), kit::life(&e, P0)),
        (19, 21),
        "their upkeep only"
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(kit::castable(&e, P0, blast));
    kit::cast_at(&mut e, P0, blast, &[], &[P1]);
    assert_eq!((kit::life(&e, P1), kit::pool_total(&e, P0)), (16, 0));
}
