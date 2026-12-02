//! `crates/cards/sets/2019/src/pwar/teyo_the_shieldmage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn teyo_the_shieldmage() -> CardIndex {
    card_index("cda93cf5-da51-4117-b461-f4448aa2d16c")
}

#[test]
fn teyo_the_shieldmage_gives_hexproof_and_creates_wall_token() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[teyo_the_shieldmage()])
            .hand(1, &[lightning_bolt()]),
    );
    let teyo = on_battlefield(&e, p0, teyo_the_shieldmage()).expect("Teyo");

    activate(&mut e, p0, teyo_the_shieldmage(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, teyo, CounterKind::Loyalty), 3);
    let wall = tokens_of(&e, p0)[0];
    assert_eq!(pt(&e, wall), (0, 3));
    assert!(keywords(&e, wall).contains(KeywordSet::DEFENDER));

    reach_their_main_phase(&mut e, p1);
    float_all_mana(&mut e, p1, 2);
    cast_with_floating(&mut e, p1, lightning_bolt());
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", e.pending());
    };
    assert!(!player_options.contains(&p0));
    assert!(player_options.contains(&p1));
    assert!(options.contains(&teyo));
    choose_targets(&mut e, p1, vec![teyo], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(teyo).expect("Teyo killed").zone,
        Zone::Graveyard
    );
}
