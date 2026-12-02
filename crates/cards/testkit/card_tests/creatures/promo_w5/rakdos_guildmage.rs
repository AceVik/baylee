//! `dis/rakdos_guildmage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::turn::Step;

fn rakdos_guildmage() -> CardIndex {
    card_index("650949ca-609b-46c5-bc6b-6f782cdcb6d2")
}

/// `{3}{B}`, Discard gives target creature -2/-2 until end of turn; `{3}{R}`
/// creates a 2/1 red Goblin token with haste that is exiled at the next end step.
#[test]
fn rakdos_guildmage_shrinks_creature_and_creates_ephemeral_haste_goblin() {
    let mut e = lk::game(
        SEED,
        &[rakdos_guildmage()],
        &[scathe_zombies()],
        &[forest()],
        &[],
    );
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    let card_in_hand = in_hand(&e, lk::P0, forest()).expect("Forest in hand");

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 6),
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
        ],
    );
    activate(&mut e, lk::P0, rakdos_guildmage(), 0);
    lk::drive(&mut e, &[zombies, card_in_hand], true, 0);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, zombies), Zone::Graveyard);
    assert!(in_graveyard(&e, lk::P0, forest()).is_some());

    lk::use_ability(&mut e, lk::P0, rakdos_guildmage(), 1, &[], &[]);
    let tokens = tokens_of(&e, lk::P0);
    assert_eq!(tokens.len(), 1);
    let goblin = tokens[0];
    assert_eq!(pt(&e, goblin), (2, 1));
    assert!(keywords(&e, goblin).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[goblin]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    pass_until(&mut e, |e| {
        e.state().turn.step == Step::End && stack_is_empty(e)
    });
    assert!(
        tokens_of(&e, lk::P0).is_empty(),
        "Goblin token exiled at beginning of end step"
    );
}
