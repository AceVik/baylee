//! Tests for `Soaring Hope` (`0d09049a-6786-4b69-b448-35efaa926a71`).
use super::*;

fn soaring_hope() -> CardIndex {
    card_index("0d09049a-6786-4b69-b448-35efaa926a71")
}

#[test]
fn soaring_hope_gains_life_grants_flying_and_puts_itself_on_top() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(549, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[soaring_hope()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, soaring_hope());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 23);
    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));
    let aura = on_battlefield(&engine, p0, soaring_hope()).unwrap();

    activate(&mut engine, p0, soaring_hope(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, soaring_hope()).is_none());
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p0)).last(),
        Some(&aura)
    );
}
