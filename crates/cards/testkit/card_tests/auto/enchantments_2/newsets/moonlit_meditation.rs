//! Moonlit Meditation (EOE), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn meditation() -> CardIndex {
    card_index("df702b0c-e011-497f-ae29-9876efac4a4c")
}

fn alarm(e: &mut Engine<RegistryLookup>) {
    lk::float(e, lk::P0, &[(ManaColor::White, 2)]);
    lk::cast_until_asked(e, lk::P0, index::RAISE_THE_ALARM);
}

/// "Enchant artifact or creature you control. The first time you would create
/// one or more tokens each turn, you may instead create that many tokens that
/// are copies of enchanted permanent": here an artifact.
#[test]
fn moonlit_meditation_copies_the_enchanted_artifact_once_each_turn() {
    let mut e = lk::game_now(
        SEED,
        &[index::SOL_RING, index::GRIZZLY_BEARS],
        &[index::GRIZZLY_BEARS],
        &[
            meditation(),
            index::RAISE_THE_ALARM,
            index::RAISE_THE_ALARM,
            index::RAISE_THE_ALARM,
        ],
        &[],
    );
    let ring = lk::obj(&e, lk::P0, index::SOL_RING);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, lk::P0, meditation());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("an Aura names its host: {:?}", e.pending());
    };
    let mut options = options;
    options.sort_unstable();
    let mut mine = vec![ring, bears];
    mine.sort_unstable();
    assert_eq!(options, mine, "an artifact or creature you control");
    lk::aim(&mut e, &[ring], &[]);
    lk::settle(&mut e);
    let aura = lk::obj(&e, lk::P0, meditation());
    assert_eq!(e.state().object(aura).unwrap().attached_to, Some(ring));

    alarm(&mut e);
    lk::may(&mut e, lk::P0, true);
    assert_eq!(lk::token_names(&e, lk::P0), ["Sol Ring"; 2]);
    alarm(&mut e);
    assert!(stack_is_empty(&e), "once each turn");
    assert_eq!(lk::token_names(&e, lk::P0)[2..], ["Soldier", "Soldier"]);

    lk::to_step(&mut e, lk::P1, baylee_engine::turn::Step::Upkeep);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    alarm(&mut e);
    lk::may(&mut e, lk::P0, false);
    assert_eq!(lk::token_names(&e, lk::P0)[4..], ["Soldier", "Soldier"]);
}
