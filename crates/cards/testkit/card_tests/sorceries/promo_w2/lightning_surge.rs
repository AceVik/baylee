//! `Lightning Surge` (`JUD`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn lightning_surge() -> CardIndex {
    card_index("dc55e69e-e1b8-4129-902c-c71bcb952418")
}

/// Below threshold (6 cards in graveyard), `Lightning Surge` deals 4
/// preventable damage (`Healing Salve` prevents 3 -> 1 dealt). At threshold
/// (7+ cards remaining in graveyard while resolving via Flashback `{5}{R}{R}`),
/// it deals 6 unpreventable damage (`Healing Salve` cannot prevent it) and is
/// exiled.
#[test]
fn lightning_surge_deals_four_preventable_or_six_unpreventable_at_threshold() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 12])
        .battlefield(1, &[plains(), plains()])
        .hand(0, &[lightning_surge()])
        .hand(1, &[index::HEALING_SALVE, index::HEALING_SALVE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 6 cards in graveyard -> below threshold -> 4 damage, preventable by Healing Salve (3).
    seed_graveyard(&mut engine, p0, 6);
    let lands = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| lands[..5].contains(&id));
    cast_with_floating(&mut engine, p0, lightning_surge());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();

    // P1 responds with Healing Salve mode 1 (prevent next 3 damage to P1).
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    let p1_lands = all_on_battlefield(&engine, p1, plains());
    tap_mana_where(&mut engine, p1, |id| id == p1_lands[0]);
    cast_with_floating(&mut engine, p1, index::HEALING_SALVE);
    let prevent_mode = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine
        .apply(p1, PlayerAction::ChooseMode(prevent_mode))
        .unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        life_of(&engine, p1),
        19,
        "below threshold: 4 damage minus 3 prevented by Healing Salve = 1"
    );

    // Add 1 more card to graveyard (8 total including Lightning Surge) so 7 cards
    // remain in graveyard during Flashback resolution -> 6 unpreventable damage.
    seed_graveyard(&mut engine, p0, 1);
    let surge = in_graveyard(&engine, p0, lightning_surge()).unwrap();
    tap_mana_where(&mut engine, p0, |id| lands[5..12].contains(&id));
    engine
        .apply(p0, PlayerAction::CastSpell { card: surge })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
    }
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();

    // P1 casts a second Healing Salve (mode 1) trying to prevent 3 damage.
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    tap_mana_where(&mut engine, p1, |id| id == p1_lands[1]);
    cast_with_floating(&mut engine, p1, index::HEALING_SALVE);
    let prevent_mode = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine
        .apply(p1, PlayerAction::ChooseMode(prevent_mode))
        .unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        life_of(&engine, p1),
        13,
        "at threshold: 6 unpreventable damage ignores Healing Salve (19 -> 13)"
    );
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
    assert_eq!(
        engine.state().object(surge).unwrap().zone,
        Zone::Exile,
        "Flashback exiles Lightning Surge"
    );
}
