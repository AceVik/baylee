//! `crates/cards/sets/2005/src/psal/skyrider_trainee.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn skyrider_trainee() -> CardIndex {
    card_index("d8b6d9be-11a6-402c-a847-ec6cababe560")
}

/// Skyrider Trainee ({4}{W} 3/3 Human Soldier):
/// "This creature has flying as long as it's enchanted."
#[test]
fn skyrider_trainee_gains_flying_only_while_enchanted() {
    let mut e = lk::game(
        SEED,
        &[skyrider_trainee()],
        &[index::GRIZZLY_BEARS],
        &[index::HOLY_STRENGTH],
        &[],
    );
    let trainee = lk::obj(&e, lk::P0, skyrider_trainee());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Unenchanted: no Flying.
    assert!(!keywords(&e, trainee).contains(KeywordSet::FLYING));

    // Enchant with Holy Strength -> gains Flying (and +1/+2 -> 4/5) so ground Bears can't block.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, index::HOLY_STRENGTH, &[trainee], &[]);

    assert!(keywords(&e, trainee).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, trainee), (4, 5));

    let offer = lk::attack(&mut e, &[trainee]);
    assert!(
        !lk::may_block(&offer, bears, trainee),
        "enchanted Skyrider Trainee flies over ground blockers"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);
}
