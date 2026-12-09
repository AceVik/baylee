//! Play Encouraging Aviator through combat and cast its prepared instant.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;
use baylee_engine::object::Rider;

const AVIATOR_ORACLE: &str = "d6accaed-ff35-4324-b31b-35e6837bc079";
const CLOUDSHIFT_ORACLE: &str = "6879f5ce-7a1b-4606-bad1-885779b0d456";

fn aviator_ready_to_attack() -> (Engine<RegistryLookup>, ObjectId) {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let aviator = card_index(AVIATOR_ORACLE);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[island(), island(), island(), plains(), index::GRIZZLY_BEARS],
        )
        .hand(0, &[aviator, card_index(CLOUDSHIFT_ORACLE)])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);
    cast_from_hand(&mut engine, caster, aviator);
    pass_until(&mut engine, |e| at_rest(e, caster));
    let source = on_battlefield(&engine, caster, aviator).expect("Aviator resolved");
    assert!(engine.state().prepared_copy(source).is_none());
    reach_their_main_phase(&mut engine, opponent);
    reach_their_main_phase(&mut engine, caster);
    (engine, source)
}

fn attack_with_aviator(engine: &mut Engine<RegistryLookup>, source: ObjectId) {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    pass_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            caster,
            PlayerAction::DeclareAttackers {
                attackers: vec![(source, Defender::Player(opponent))],
            },
        )
        .unwrap();
    assert!(!stack_is_empty(engine), "attack trigger is on the stack");
}

#[test]
fn encouraging_aviator_prepares_on_attack_and_casts_jump_from_exile() {
    let caster = PlayerId::new(0);
    let (mut engine, source) = aviator_ready_to_attack();
    let bears = on_battlefield(&engine, caster, index::GRIZZLY_BEARS).unwrap();
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));
    attack_with_aviator(&mut engine, source);
    pass_until(&mut engine, |e| at_rest(e, caster));

    let copy = engine.state().prepared_copy(source).expect("Jump prepared");
    assert!(
        engine
            .state()
            .object(source)
            .unwrap()
            .riders
            .contains(&Rider::Prepared)
    );
    let jump = engine.state().object(copy).unwrap();
    assert_eq!(jump.zone, Zone::Exile);
    assert_eq!(jump.face_index, 1);
    let white_land = on_battlefield(&engine, caster, plains()).unwrap();
    tap_mana_where(&mut engine, caster, |id| id == white_land);
    assert!(casting::can_cast(engine.state(), &RegistryLookup, caster, copy).is_err());
    let blue_land = on_battlefield(&engine, caster, island()).unwrap();
    tap_mana_where(&mut engine, caster, |id| id == blue_land);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Blue),
        1
    );
    engine
        .apply(caster, PlayerAction::CastSpell { card: copy })
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Blue),
        1
    );
    assert!(aim_at(&mut engine, caster, bears).contains(&bears));
    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(pool.available(ManaColor::Blue), 0);
    assert_eq!(pool.available(ManaColor::White), 1);
    assert!(engine.state().prepared_copy(source).is_none());
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));
    reach_their_main_phase(&mut engine, PlayerId::new(1));
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));
}

#[test]
fn encouraging_aviators_old_attack_trigger_cannot_prepare_it_after_cloudshift() {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let (mut engine, source) = aviator_ready_to_attack();
    let original = engine.state().source_identity(source).unwrap();
    attack_with_aviator(&mut engine, source);
    assert!(engine.state().prepared_copy(source).is_none());

    cast_from_hand(&mut engine, caster, card_index(CLOUDSHIFT_ORACLE));
    assert!(aim_at(&mut engine, caster, source).contains(&source));
    assert_eq!(engine.state().zones.list(ZoneLocation::Stack).len(), 2);
    pass_until(&mut engine, |e| {
        e.state().zones.list(ZoneLocation::Stack).len() == 1
    });
    assert_eq!(
        on_battlefield(&engine, caster, card_index(AVIATOR_ORACLE)),
        Some(source)
    );
    assert_ne!(engine.state().source_identity(source).unwrap(), original);
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert!(engine.state().prepared_copy(source).is_none());
    assert!(
        !engine
            .state()
            .object(source)
            .unwrap()
            .riders
            .contains(&Rider::Prepared)
    );

    reach_their_main_phase(&mut engine, opponent);
    reach_their_main_phase(&mut engine, caster);
    attack_with_aviator(&mut engine, source);
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert!(engine.state().prepared_copy(source).is_some());
}
