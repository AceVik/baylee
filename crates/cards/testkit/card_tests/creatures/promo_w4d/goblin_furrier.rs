#[allow(clippy::wildcard_imports)]
use super::*;

fn goblin_furrier() -> CardIndex {
    card_index("3f086b72-6e7c-40d4-b995-d5f94c494462")
}

fn boreal_centaur() -> CardIndex {
    card_index("2b548f9a-c160-427d-9bb4-1fe940f8ab28")
}

#[test]
fn goblin_furrier_damage_to_snow_creature_is_prevented() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[goblin_furrier()])
        .battlefield(1, &[boreal_centaur()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let furrier = on_battlefield(&engine, p0, goblin_furrier()).expect("Goblin Furrier out");
    let centaur = on_battlefield(&engine, p1, boreal_centaur()).expect("Boreal Centaur out");

    let blockers = attack_and_collect_blocks(&mut engine, furrier, p1);
    assert!(blockers.iter().any(|b| b.blocker == centaur));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(centaur, furrier)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(on_battlefield(&engine, p1, boreal_centaur()).is_some());
    assert!(in_graveyard(&engine, p0, goblin_furrier()).is_some());
}

#[test]
fn goblin_furrier_deals_normal_combat_damage_to_nonsnow_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[goblin_furrier()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let furrier = on_battlefield(&engine, p0, goblin_furrier()).expect("Goblin Furrier out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");

    let blockers = attack_and_collect_blocks(&mut engine, furrier, p1);
    assert!(blockers.iter().any(|b| b.blocker == bear));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, furrier)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, goblin_furrier()).is_some());
}
