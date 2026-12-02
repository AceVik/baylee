//! Tests for `Raking Canopy` (`75f381a6-49f9-4caf-a96a-91c75640b9b0`).
use super::*;

fn raking_canopy() -> CardIndex {
    card_index("75f381a6-49f9-4caf-a96a-91c75640b9b0")
}

#[test]
fn raking_canopy_deals_four_to_attacking_flyers_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(544, forest())
        .battlefield(0, &[raking_canopy()])
        .battlefield(1, &[thunder_spirit(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let flyer = on_battlefield(&engine, p1, thunder_spirit()).unwrap();
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    attack_with_all(&mut engine, &[flyer, bears], p0);
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, thunder_spirit()).is_some());
    assert!(on_battlefield(&engine, p1, grizzly_bears()).is_some());
    assert_eq!(life_of(&engine, p0), 18);
}
