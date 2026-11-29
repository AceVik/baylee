//! `cards/creatures/mv_6/kogla_the_titan_ape.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

/// C69: Kogla, the Titan Ape's `{1}{G}` ability targets a Human you control to
/// return to hand AND grants indestructible to Kogla via
/// `Effect::PumpFilter { filter: &Filter::This, .. }`.
///
/// Kogla attacks, is blocked by a deathtouch creature (Acidic Slime), and
/// activates `{1}{G}` targeting Yavimaya Elder (Human). Yavimaya Elder returns
/// to hand, Kogla gains indestructible until end of turn, kills Acidic Slime in
/// combat, and survives the deathtouch combat damage (`CR 702.12b`, `CR 704.5h`).
#[test]
fn kogla_gains_indestructible_and_survives_deathtouch_blocker() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                index::KOGLA_THE_TITAN_APE,
                index::YAVIMAYA_ELDER,
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[acidic_slime()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let kogla = on_battlefield(&engine, p0, index::KOGLA_THE_TITAN_APE)
        .expect("Kogla is on the battlefield");
    let elder = on_battlefield(&engine, p0, index::YAVIMAYA_ELDER)
        .expect("Yavimaya Elder (Human) is on the battlefield");

    let blocked = attack_and_collect_blocks(&mut engine, kogla, p1);
    let slime = blocked
        .iter()
        .find(|opt| opt.attackers.contains(&kogla))
        .expect("Acidic Slime can block Kogla")
        .blocker;
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(slime, kogla)],
            },
        )
        .expect("Acidic Slime blocks Kogla");

    // In Declare Blockers priority, P0 taps two Forests and activates Kogla's
    // `{1}{G}` ability (ability index 2) targeting Yavimaya Elder.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, index::KOGLA_THE_TITAN_APE, 2);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elder],
                players: vec![],
            },
        )
        .expect("Yavimaya Elder is a legal Human target");
    pass_until(&mut engine, stack_is_empty);

    assert!(
        in_hand(&engine, p0, index::YAVIMAYA_ELDER).is_some(),
        "Yavimaya Elder returned to its owner's hand"
    );
    assert!(
        on_battlefield(&engine, p0, index::YAVIMAYA_ELDER).is_none(),
        "Yavimaya Elder left the battlefield"
    );
    assert!(
        keywords(&engine, kogla).contains(KeywordSet::INDESTRUCTIBLE),
        "Kogla gained indestructible until end of turn"
    );

    // Advance past combat damage into postcombat main / ending phase.
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::Ending);

    assert!(
        in_graveyard(&engine, p1, acidic_slime()).is_some(),
        "Acidic Slime died to Kogla's 7 combat damage"
    );
    assert!(
        on_battlefield(&engine, p0, index::KOGLA_THE_TITAN_APE).is_some(),
        "indestructible Kogla survived deathtouch combat damage (CR 702.12b, 704.5h)"
    );
}

/// C69 sibling check: when a targeted ability uses
/// `Effect::PumpFilter { filter: &Filter::This, .. }` and the target stays on
/// the battlefield (Drana, Kalastria Bloodchief: target gets -0/-X and Drana
/// gets +X/+0), the source — not the target — receives the `PumpFilter` bonus.
#[test]
fn targeted_pump_filter_this_pumps_source_not_staying_target() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                index::DRANA_KALASTRIA_BLOODCHIEF,
                swamp(),
                swamp(),
                swamp(),
                swamp(),
            ],
        )
        .battlefield(1, &[craw_wurm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let drana = on_battlefield(&engine, p0, index::DRANA_KALASTRIA_BLOODCHIEF)
        .expect("Drana is on the battlefield");
    let wurm = on_battlefield(&engine, p1, craw_wurm()).expect("Craw Wurm is on the battlefield");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, index::DRANA_KALASTRIA_BLOODCHIEF, 0);
    engine
        .apply(p0, PlayerAction::ChooseNumber(2))
        .expect("choose X = 2 for {X}{B}{B}");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![wurm],
                players: vec![],
            },
        )
        .expect("target Craw Wurm");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        pt(&engine, wurm),
        (6, 2),
        "target Craw Wurm gets -0/-2 only (stays 6/2, NOT 8/2)"
    );
    assert_eq!(
        pt(&engine, drana),
        (6, 4),
        "source Drana gets +2/+0 (4/4 -> 6/4)"
    );
}

/// C69 sibling `Effect::TapSelf` check: Dragon Turtle's ETB targets an
/// opponent's creature AND executes `Effect::TapSelf` + `Effect::TapTarget`.
/// Both Dragon Turtle (source) and the targeted opponent creature must tap.
#[test]
fn dragon_turtle_etb_taps_itself_and_target_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island()])
        .hand(0, &[index::DRAGON_TURTLE])
        .battlefield(1, &[craw_wurm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let wurm = on_battlefield(&engine, p1, craw_wurm()).expect("Craw Wurm on battlefield");
    cast_from_hand(&mut engine, p0, index::DRAGON_TURTLE);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![wurm],
                players: vec![],
            },
        )
        .expect("target opponent's Craw Wurm");
    pass_until(&mut engine, stack_is_empty);

    let turtle =
        on_battlefield(&engine, p0, index::DRAGON_TURTLE).expect("Dragon Turtle on battlefield");
    assert!(is_tapped(&engine, turtle), "Dragon Turtle tapped itself");
    assert!(is_tapped(&engine, wurm), "targeted Craw Wurm was tapped");
}
