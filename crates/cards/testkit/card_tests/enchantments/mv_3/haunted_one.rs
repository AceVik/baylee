#[test]
fn haunted_one_includes_a_kindred_artifact_only_if_it_is_a_creature() {
    #[allow(clippy::wildcard_imports)]
    use super::*;
    use baylee_core::generated::index;
    use legends_kit::{self as lk, P0};
    let mut e = Duel::new(SEED, forest())
        .at_revision(baylee_core::preset::RULES_REVISION)
        .commander(0, &[index::LLANOWAR_ELVES])
        .battlefield(
            0,
            &[
                index::HAUNTED_ONE,
                index::FIRDOCH_CORE,
                index::ELVISH_MYSTIC,
            ],
        )
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let commander = e.state().zones.list(ZoneLocation::Command(P0))[0];
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    e.apply(P0, PlayerAction::CastSpell { card: commander })
        .unwrap();
    lk::settle(&mut e);
    lk::next_main(&mut e, lk::P1);
    lk::next_main(&mut e, P0);
    lk::attack(&mut e, &[commander]);
    let undying = |card| keywords(&e, lk::obj(&e, P0, card)).contains(KeywordSet::UNDYING);
    assert!(undying(index::ELVISH_MYSTIC));
    assert!(!undying(index::FIRDOCH_CORE));
}
