//! Selenia, the Cursed Heart (MBC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;

fn selenia() -> CardIndex {
    card_index("7126be80-cebc-4868-b39d-8b215410f575")
}

/// "Flying, lifelink. If you would gain life, you gain twice that much life
/// instead. When Selenia dies, create a legendary black Aura Curse enchantment
/// token named Selenia's Curse attached to target opponent. The token has
/// enchant player and 'If enchanted player would lose life, they lose twice
/// that much life instead.'"
#[test]
fn selenia_doubles_your_gains_and_leaves_a_curse_that_doubles_a_loss() {
    let mut e = lk::game_now(
        SEED,
        &[selenia()],
        &[],
        &[index::MURDER, index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[],
    );
    let angel = lk::obj(&e, lk::P0, selenia());
    assert!(keywords(&e, angel).contains(KeywordSet::FLYING.union(KeywordSet::LIFELINK)));
    let before = [lk::life(&e, lk::P0), lk::life(&e, lk::P1)];
    lk::attack(&mut e, &[angel]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), before[1] - 2);
    assert_eq!(lk::life(&e, lk::P0), before[0] + 2 * 2, "lifelink, twice");

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    lk::cast_at(&mut e, lk::P0, index::MURDER, &[angel], &[]);
    pass_until(&mut e, |e| {
        stack_is_empty(e)
            || matches!(
                e.pending(),
                Pending::ChooseTargets { .. } | Pending::ChoosePlayer { .. }
            )
    });
    match e.pending() {
        Pending::ChooseTargets { .. } => lk::aim(&mut e, &[], &[lk::P1]),
        Pending::ChoosePlayer { .. } => lk::aim_player(&mut e, lk::P1),
        _ => {}
    }
    lk::settle(&mut e);
    let curse = e
        .state()
        .battlefield_seen()
        .find(|id| {
            e.state()
                .object(*id)
                .is_some_and(|object| object.attached_player() == Some(lk::P1))
        })
        .expect("a Curse on the opponent");
    let object = e.state().object(curse).expect("a token");
    assert_eq!(object.controller, lk::P0);
    let chars = object.characteristics();
    assert!(chars.supertypes.contains(SupertypeSet::LEGENDARY));
    assert_eq!(chars.colors, ColorSet::of(Color::Black));

    for (host, lost) in [(lk::P1, 3 * 2), (lk::P0, 3)] {
        let before = lk::life(&e, host);
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
        lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[host]);
        assert_eq!(before - lk::life(&e, host), lost, "{host:?}");
    }
}
