use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{CLOUDSHIFT, DRYAD_ARBOR, GRIZZLY_BEARS, UNSUMMON};

fn battlefield() -> (Engine<RegistryLookup>, ObjectId, ObjectId, ObjectId) {
    let grenadiers = card_index("be83a518-cfab-46b1-9fe9-7e3d54311c37");
    let (p0, p1) = (lk::P0, lk::P1);
    let engine = lk::game(
        SEED,
        &[grenadiers],
        &[GRIZZLY_BEARS, mountain()],
        &[CLOUDSHIFT],
        &[UNSUMMON],
    );
    let source = lk::obj(&engine, p0, grenadiers);
    let creature = lk::obj(&engine, p1, GRIZZLY_BEARS);
    let land = lk::obj(&engine, p1, mountain());
    (engine, source, creature, land)
}

fn choose_targets(
    engine: &mut Engine<RegistryLookup>,
    source: ObjectId,
    creature: ObjectId,
    land: ObjectId,
) {
    lk::attack(engine, &[source]);
    lk::block(engine, &[]);
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    aim_at(engine, lk::P0, creature);
    aim_at(engine, lk::P0, land);
}

fn choose_sacrifice(engine: &mut Engine<RegistryLookup>, source: ObjectId, pay: bool) {
    pass_until(engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::CostSacrifice,
                ..
            }
        )
    });
    let Pending::ChooseCards {
        player,
        options,
        min: 0,
        max: 1,
        ..
    } = engine.pending()
    else {
        panic!("expected an optional sacrifice of the source");
    };
    assert_eq!((*player, options.as_slice()), (lk::P0, &[source][..]));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: if pay { vec![source] } else { vec![] },
            },
        )
        .unwrap();
}

#[test]
fn goblin_grenadiers_offer_no_sacrifice_when_blocked() {
    let (mut engine, source, creature, land) = battlefield();
    lk::attack(&mut engine, &[source]);
    lk::block(&mut engine, &[(creature, source)]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::zone_of(&engine, land), Zone::Battlefield);
}

#[test]
fn goblin_grenadiers_destroy_their_legal_targets_only_if_sacrificed() {
    let p1 = lk::P1;
    for (pay, return_creature) in [(false, false), (true, false), (true, true)] {
        let (mut engine, source, creature, land) = battlefield();
        choose_targets(&mut engine, source, creature, land);
        if return_creature {
            pass_until(
                &mut engine,
                |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
            );
            lk::float(&mut engine, p1, &[(ManaColor::Blue, 1)]);
            cast_with_floating(&mut engine, p1, UNSUMMON);
            aim_at(&mut engine, p1, creature);
        }
        choose_sacrifice(&mut engine, source, pay);
        lk::through_combat(&mut engine);

        let expected = if pay {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(lk::zone_of(&engine, source), expected);
        assert_eq!(lk::zone_of(&engine, land), expected);
        assert_eq!(
            lk::zone_of(&engine, creature),
            if return_creature {
                Zone::Hand
            } else {
                expected
            }
        );
    }
}

#[test]
fn goblin_grenadiers_cannot_pay_their_trigger_with_a_new_incarnation() {
    let p0 = lk::P0;
    let (mut engine, source, creature, land) = battlefield();
    choose_targets(&mut engine, source, creature, land);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    let before = identity(&engine, source);
    lk::float(&mut engine, p0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut engine, p0, CLOUDSHIFT, &[source], &[]);

    assert_ne!(identity(&engine, source), before);
    for card in [source, creature, land] {
        assert_eq!(lk::zone_of(&engine, card), Zone::Battlefield);
    }
}

#[test]
fn goblin_grenadiers_can_choose_a_single_creature_land_for_both_targets() {
    let grenadiers = card_index("be83a518-cfab-46b1-9fe9-7e3d54311c37");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(SEED, &[grenadiers], &[DRYAD_ARBOR], &[], &[]);
    let source = lk::obj(&engine, p0, grenadiers);
    let land = lk::obj(&engine, p1, DRYAD_ARBOR);
    choose_targets(&mut engine, source, land, land);
    choose_sacrifice(&mut engine, source, true);
    lk::through_combat(&mut engine);
    assert_eq!(lk::zone_of(&engine, land), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, source), Zone::Graveyard);
}
