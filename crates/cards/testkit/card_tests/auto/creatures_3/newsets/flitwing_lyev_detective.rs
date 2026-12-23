//! Flitwing, Lyev Detective (MBC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn flitwing() -> CardIndex {
    card_index("e8a9dddd-4527-46cd-8b7e-4f83c5b51e48")
}

fn alarm(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    lk::float(e, seat, &[(ManaColor::White, 2)]);
    lk::cast_until_asked(e, seat, index::RAISE_THE_ALARM);
}

/// "Flying. If you would create one or more tokens, you may create that many
/// Clue tokens instead": asked before the tokens exist and every time, and a
/// Clue made this way is a Clue.
#[test]
fn flitwing_turns_two_soldiers_into_two_clues_if_you_like() {
    let mut e = lk::game_now(
        SEED,
        &[flitwing()],
        &[],
        &[index::RAISE_THE_ALARM, index::RAISE_THE_ALARM],
        &[],
    );
    let flitwing_id = lk::obj(&e, lk::P0, flitwing());
    let chars = e.state().object(flitwing_id).unwrap().characteristics();
    assert!(chars.keywords.contains(KeywordSet::FLYING));

    alarm(&mut e, lk::P0);
    assert_eq!(lk::token_names(&e, lk::P0), Vec::<String>::new());
    lk::may(&mut e, lk::P0, true);
    assert_eq!(lk::token_names(&e, lk::P0), ["Clue"; 2]);

    alarm(&mut e, lk::P0);
    lk::may(&mut e, lk::P0, false);
    assert_eq!(
        lk::token_names(&e, lk::P0),
        ["Clue", "Clue", "Soldier", "Soldier"]
    );

    // "{2}, Sacrifice this token: Draw a card."
    let clue = *e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .find(|id| {
            e.state().object(**id).is_some_and(|o| {
                o.card.is_none() && o.characteristics().types.contains(TypeSet::ARTIFACT)
            })
        })
        .expect("a Clue");
    let hand = |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Hand(lk::P0)).len();
    let before = hand(&e);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: clue,
            ability_index: 0,
        },
    )
    .expect("two mana and the Clue");
    lk::settle(&mut e);
    assert_eq!(hand(&e), before + 1);
    assert_eq!(lk::token_names(&e, lk::P0), ["Clue", "Soldier", "Soldier"]);
}

/// "If *you* would create": an opponent's tokens are theirs to make.
#[test]
fn flitwing_leaves_an_opponents_tokens_alone() {
    let mut e = lk::game_now(SEED, &[flitwing()], &[], &[], &[index::RAISE_THE_ALARM]);
    lk::to_step(&mut e, lk::P1, baylee_engine::turn::Step::Upkeep);
    alarm(&mut e, lk::P1);
    assert_eq!(lk::token_names(&e, lk::P1), ["Soldier"; 2]);
}
