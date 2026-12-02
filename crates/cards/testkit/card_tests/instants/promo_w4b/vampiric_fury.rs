//! `Vampiric Fury` — `{1}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn vampiric_fury() -> CardIndex {
    card_index("1e23457f-1ed9-4597-9f73-6f5b7206f5a1")
}

/// Oracle: "Vampire creatures you control get +2/+0 and gain first strike until end of turn."
#[test]
fn vampiric_fury_buffs_only_your_vampires_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[vampiric_fury()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                index::SENGIR_VAMPIRE,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::SENGIR_VAMPIRE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_vamp = on_battlefield(&engine, p0, index::SENGIR_VAMPIRE).unwrap();
    let own_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let opp_vamp = on_battlefield(&engine, p1, index::SENGIR_VAMPIRE).unwrap();

    cast_from_hand(&mut engine, p0, vampiric_fury());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, own_vamp), (6, 4));
    assert!(keywords(&engine, own_vamp).contains(KeywordSet::FIRST_STRIKE));
    assert!(keywords(&engine, own_vamp).contains(KeywordSet::FLYING));

    assert_eq!(pt(&engine, own_bears), (2, 2));
    assert!(!keywords(&engine, own_bears).contains(KeywordSet::FIRST_STRIKE));

    assert_eq!(pt(&engine, opp_vamp), (4, 4));
    assert!(!keywords(&engine, opp_vamp).contains(KeywordSet::FIRST_STRIKE));

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, own_vamp), (4, 4));
    assert!(!keywords(&engine, own_vamp).contains(KeywordSet::FIRST_STRIKE));
}
