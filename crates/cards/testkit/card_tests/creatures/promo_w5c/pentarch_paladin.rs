//! `cards/sets/2006/src/tsp/pentarch_paladin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn pentarch_paladin() -> CardIndex {
    card_index("f27f91fb-009a-4cbd-858e-15db88b65b9f")
}

#[test]
fn pentarch_paladin_chooses_color_flanks_and_destroys_chosen_color_permanent() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), serra_angel(), sol_ring()],
        &[pentarch_paladin()],
        &[],
    );
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    let angel = lk::obj(&e, lk::P1, serra_angel());
    let ring = lk::obj(&e, lk::P1, sol_ring());

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, lk::P0, pentarch_paladin());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    lk::settle(&mut e);

    let paladin = lk::obj(&e, lk::P0, pentarch_paladin());
    assert!(keywords(&e, paladin).contains(KeywordSet::FLANKING));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
    activate(&mut e, lk::P0, pentarch_paladin(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bear));
    assert!(!options.contains(&angel));
    assert!(!options.contains(&ring));

    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
}
