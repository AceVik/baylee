use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{HILL_GIANT, SOUL_S_FIRE, WHITE_KNIGHT};
use baylee_engine::turn::Step;

#[test]
fn benalish_missionary_can_prevent_combat_damage_after_first_strike() {
    let missionary = card_index("84fdcfd3-2b22-4570-af34-7e3f55f97466");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[HILL_GIANT],
        &[plains(), plains(), WHITE_KNIGHT, missionary],
        &[SOUL_S_FIRE],
        &[],
    );
    let giant = lk::obj(&engine, p0, HILL_GIANT);
    let knight = lk::obj(&engine, p1, WHITE_KNIGHT);
    let cleric = lk::obj(&engine, p1, missionary);
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);

    lk::attack(&mut engine, &[giant]);
    lk::block(&mut engine, &[(knight, giant)]);
    lk::to_step(&mut engine, p1, Step::CombatDamageFirst);
    assert_eq!(lk::damage_on(&engine, giant), 2);

    tap_all_mana(&mut engine, p1);
    activate(&mut engine, p1, missionary, 0);
    aim_at(&mut engine, p1, giant);
    lk::settle(&mut engine);
    assert!(is_tapped(&engine, cleric));

    pass_until(&mut engine, |e| at_rest(e, p0));
    lk::float(&mut engine, p0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, p0, SOUL_S_FIRE);
    aim_at(&mut engine, p0, giant);
    lk::aim(&mut engine, &[], &[p1]);
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, p1), 17);

    lk::through_combat(&mut engine);
    assert_eq!(lk::damage_on(&engine, knight), 0);
    assert_eq!(lk::zone_of(&engine, knight), Zone::Battlefield);
}
