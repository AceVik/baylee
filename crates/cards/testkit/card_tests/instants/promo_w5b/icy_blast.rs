//! `Icy Blast` — `{X}{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn icy_blast() -> CardIndex {
    card_index("f49302c5-8510-4360-841c-a59f53f87e0b")
}

/// Oracle: "Tap X target creatures.
/// Ferocious — If you control a creature with power 4 or greater, those creatures don't untap during their controllers' next untap steps."
#[test]
fn icy_blast_suppresses_untap_only_when_ferocious_holds() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Without Ferocious: tapped creatures untap on P1's next untap step.
    let mut no_fer = Duel::new(SEED, island())
        .hand(0, &[icy_blast()])
        .battlefield(0, &[island(), island(), island(), index::GRIZZLY_BEARS])
        .battlefield(1, &[index::LLANOWAR_ELVES, index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut no_fer);
    reach_main_phase(&mut no_fer, p0);

    let nf_elves = on_battlefield(&no_fer, p1, index::LLANOWAR_ELVES).unwrap();
    let nf_van = on_battlefield(&no_fer, p1, index::ELITE_VANGUARD).unwrap();
    tap_all_mana(&mut no_fer, p0);
    cast_with_floating(&mut no_fer, p0, icy_blast());
    no_fer.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    no_fer
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![nf_elves, nf_van],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut no_fer, stack_is_empty);
    assert!(is_tapped(&no_fer, nf_elves) && is_tapped(&no_fer, nf_van));

    reach_their_main_phase(&mut no_fer, p1);
    assert!(!is_tapped(&no_fer, nf_elves) && !is_tapped(&no_fer, nf_van));

    // With Ferocious (6/4 Craw Wurm): creatures remain tapped on P1's next untap step, then untap the following turn.
    let mut with_fer = Duel::new(SEED, island())
        .hand(0, &[icy_blast()])
        .battlefield(0, &[island(), island(), island(), index::CRAW_WURM])
        .battlefield(1, &[index::LLANOWAR_ELVES, index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut with_fer);
    reach_main_phase(&mut with_fer, p0);

    let elves = on_battlefield(&with_fer, p1, index::LLANOWAR_ELVES).unwrap();
    let van = on_battlefield(&with_fer, p1, index::ELITE_VANGUARD).unwrap();
    tap_all_mana(&mut with_fer, p0);
    cast_with_floating(&mut with_fer, p0, icy_blast());
    with_fer.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    with_fer
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves, van],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut with_fer, stack_is_empty);
    assert!(is_tapped(&with_fer, elves) && is_tapped(&with_fer, van));

    reach_their_main_phase(&mut with_fer, p1);
    assert!(is_tapped(&with_fer, elves) && is_tapped(&with_fer, van));

    reach_their_main_phase(&mut with_fer, p1);
    assert!(!is_tapped(&with_fer, elves) && !is_tapped(&with_fer, van));
}
