use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{COUNTERSPELL, HOLY_STRENGTH, PRODIGAL_SORCERER};
use baylee_engine::turn::Phase;

#[test]
fn fugitive_druid_draws_for_its_controller_from_either_players_aura_spell() {
    let druid = card_index("e05f3236-dc82-4353-87ab-d26ae7caa0e7");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(SEED, &[druid], &[], &[HOLY_STRENGTH], &[HOLY_STRENGTH]);
    let target = lk::obj(&engine, p0, druid);
    for caster in [p0, p1] {
        pass_until(&mut engine, |e| {
            e.state().turn.active == caster
                && at_rest(e, caster)
                && e.state().turn.phase == Phase::FirstMain
        });
        let ours = engine.state().zones.list(ZoneLocation::Library(p0)).len();
        let theirs = engine.state().zones.list(ZoneLocation::Library(p1)).len();
        lk::float(&mut engine, caster, &[(ManaColor::White, 1)]);
        lk::cast_at(&mut engine, caster, HOLY_STRENGTH, &[target], &[]);
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Library(p0)).len(),
            ours - 1
        );
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Library(p1)).len(),
            theirs
        );
    }
}

#[test]
fn fugitive_druid_draws_when_the_targeting_aura_is_countered() {
    let druid = card_index("e05f3236-dc82-4353-87ab-d26ae7caa0e7");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(SEED, &[druid], &[], &[HOLY_STRENGTH], &[COUNTERSPELL]);
    let target = lk::obj(&engine, p0, druid);
    let ours = engine.state().zones.list(ZoneLocation::Library(p0)).len();
    lk::float(&mut engine, p0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, p0, HOLY_STRENGTH);
    aim_at(&mut engine, p0, target);
    let aura = on_stack(&engine, HOLY_STRENGTH).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
    );
    lk::float(&mut engine, p1, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, p1, COUNTERSPELL, &[aura], &[]);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).len(),
        ours - 1
    );
    assert_eq!(engine.state().object(aura).unwrap().zone, Zone::Graveyard);
    assert_eq!(on_battlefield(&engine, p0, HOLY_STRENGTH), None);
}

#[test]
fn fugitive_druid_does_not_draw_when_an_activated_ability_targets_it() {
    let druid = card_index("e05f3236-dc82-4353-87ab-d26ae7caa0e7");
    let p0 = lk::P0;
    let mut engine = lk::game(SEED, &[druid, PRODIGAL_SORCERER], &[], &[], &[]);
    let target = lk::obj(&engine, p0, druid);
    let before = engine.state().zones.list(ZoneLocation::Library(p0)).len();
    lk::use_ability(&mut engine, p0, PRODIGAL_SORCERER, 0, &[target], &[]);
    assert_eq!(lk::damage_on(&engine, target), 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).len(),
        before
    );
}
