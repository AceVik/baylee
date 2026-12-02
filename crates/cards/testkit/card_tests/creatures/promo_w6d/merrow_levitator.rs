//! Behavioral tests for Merrow Levitator.

#[allow(clippy::wildcard_imports)]
use super::*;

fn merrow_levitator() -> CardIndex {
    card_index("a4154dac-3f6d-4f8f-a769-9f5b8acecda7")
}

#[test]
fn merrow_levitator_grants_flying_and_untaps_on_blue_spell() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[merrow_levitator(), gray_ogre(), island()])
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[unsummon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lev = on_battlefield(&engine, p0, merrow_levitator()).expect("levitator on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre on board");
    let opp_elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf on board");
    assert!(!keywords(&engine, ogre).contains(KeywordSet::FLYING));

    activate(&mut engine, p0, merrow_levitator(), 0);
    aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, lev));
    assert!(keywords(&engine, ogre).contains(KeywordSet::FLYING));

    // Cast blue spell (Unsummon) to trigger untap.
    cast_from_hand(&mut engine, p0, unsummon());
    aim_at(&mut engine, p0, opp_elf);
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, lev));
    assert!(in_hand(&engine, p1, llanowar_elves()).is_some());

    // Granted flying expires at end of turn.
    pass_until(&mut engine, |e| e.state().turn.number >= 2);
    assert!(!keywords(&engine, ogre).contains(KeywordSet::FLYING));
}
