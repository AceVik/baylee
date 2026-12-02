//! `crates/cards/sets/2006/src/gpt/smogsteed_rider.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn smogsteed_rider() -> CardIndex {
    card_index("a23cb875-2ef8-4457-81eb-e66b67a3c477")
}

/// Smogsteed Rider ({2}{B}{B} 2/2 Human Wizard):
/// "Whenever this creature attacks, each other attacking creature gains fear
/// until end of turn."
#[test]
fn smogsteed_rider_grants_fear_to_other_attackers_only_until_eot() {
    let mut e = lk::game(
        SEED,
        &[
            smogsteed_rider(),
            index::GRIZZLY_BEARS,
            index::SAVANNAH_LIONS,
        ],
        &[index::HILL_GIANT, index::SCATHE_ZOMBIES],
        &[],
        &[],
    );
    let rider = lk::obj(&e, lk::P0, smogsteed_rider());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    // Attack with Rider and Bears, leave Lions home.
    let offer = lk::attack(&mut e, &[rider, bears]);

    assert!(keywords(&e, bears).contains(KeywordSet::FEAR));
    assert!(
        !keywords(&e, rider).contains(KeywordSet::FEAR),
        "grants fear only to OTHER attacking creatures"
    );
    assert!(
        !keywords(&e, lions).contains(KeywordSet::FEAR),
        "non-attacking creature does not gain fear"
    );

    // Red Hill Giant cannot block Bears (has Fear), but CAN block Rider; black Zombies can block.
    assert!(!lk::may_block(&offer, giant, bears));
    assert!(lk::may_block(&offer, zombies, bears));
    assert!(lk::may_block(&offer, giant, rider));

    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, bears).contains(KeywordSet::FEAR));
}
