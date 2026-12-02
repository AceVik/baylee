//! `cards/instants/mv_4/harmless_assault.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "bfcc3a16-1ca8-4112-a10e-d4e52d3daa8d"
fn harmless_assault() -> CardIndex {
    card_index("bfcc3a16-1ca8-4112-a10e-d4e52d3daa8d")
}

/// Harmless Assault (`{2}{W}{W}`): prevents all combat damage dealt by
/// attacking creatures (to both players and blockers), while blocking
/// creatures still deal combat damage normally.
#[test]
fn harmless_assault_prevents_attackers_combat_damage_but_not_blockers() {
    let mut engine = lk::game(
        SEED,
        &[index::SERRA_ANGEL],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[harmless_assault()],
        &[],
    );
    let angel = lk::obj(&engine, P0, index::SERRA_ANGEL);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    // P1 attacks with Bears (unblocked) and Hill Giant (blocked by 4/4 Angel).
    reach_their_main_phase(&mut engine, P1);
    let _ = lk::attack(&mut engine, &[bears, giant]);
    lk::block(&mut engine, &[(angel, giant)]);
    lk::to_step(&mut engine, P0, Step::DeclareBlockers);

    lk::float(&mut engine, P0, &[(ManaColor::White, 4)]);
    cast_with_floating(&mut engine, P0, harmless_assault());
    lk::settle(&mut engine);
    lk::through_combat(&mut engine);

    assert_eq!(
        lk::life(&engine, P0),
        20,
        "unblocked Bears dealt 0 combat dmg"
    );
    assert_eq!(
        lk::damage_on(&engine, angel),
        0,
        "attacking Hill Giant dealt 0 combat dmg to blocking Angel"
    );
    assert_eq!(
        lk::zone_of(&engine, giant),
        Zone::Graveyard,
        "blocking Angel still dealt 4 combat dmg and killed Hill Giant"
    );
}
