//! `cards/1996/src/all/casting_of_bones.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn casting_of_bones() -> CardIndex {
    card_index("5a747256-4215-4334-98ab-0c2e4ed92e47")
}

/// `Casting of Bones` ({2}{B}, Enchantment — Aura):
/// When enchanted creature dies, draw three cards, then discard one of them
/// (pre-existing cards in hand are not offered in the discard choice).
#[test]
fn casting_of_bones_draws_three_and_discards_one_of_them_on_death() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[swamp(), swamp(), swamp(), grizzly_bears()])
        .battlefield(1, &[mountain()])
        .hand(0, &[casting_of_bones(), plains()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let prior_plains = in_hand(&engine, p0, plains()).unwrap();

    cast_from_hand(&mut engine, p0, casting_of_bones());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    let aura = on_battlefield(&engine, p0, casting_of_bones()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, aura), Some(bears));

    let lib_before = library_size(&engine, p0);
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 3);
    assert!(
        !options.contains(&prior_plains),
        "only the three newly drawn cards may be discarded"
    );
    let discarded = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discarded],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, casting_of_bones()).is_some());
    assert_eq!(library_size(&engine, p0), lib_before - 3);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .contains(&discarded)
    );
    assert!(in_hand(&engine, p0, plains()).is_some());
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 3);
}
