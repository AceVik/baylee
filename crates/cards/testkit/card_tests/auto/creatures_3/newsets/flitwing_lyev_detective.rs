//! Flitwing, Lyev Detective (MBC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::engine::{NotedToken, TokenOfferOrder};

fn flitwing() -> CardIndex {
    card_index("e8a9dddd-4527-46cd-8b7e-4f83c5b51e48")
}

/// The registry's names of what a note lists.
fn names(tokens: &[(NotedToken, u32)]) -> Vec<(&'static str, u32)> {
    let name = |kind| match kind {
        NotedToken::Token(id) => baylee_cards::tokens::by_token_id(id).map_or("?", |t| t.name),
        NotedToken::Card(..) | NotedToken::Chosen | NotedToken::Unnamed => "?",
    };
    tokens.iter().map(|&(kind, n)| (name(kind), n)).collect()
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
    let note = e.decision_note_for(lk::P0).expect("asked");
    assert_eq!(note.source, Some(flitwing_id));
    assert_eq!(note.printed, Some((flitwing(), 0)));
    let offer = note.tokens_instead.expect("what it comes to");
    assert_eq!(names(&offer.declined), [("Soldier", 2)]);
    assert_eq!(names(&offer.accepted), [("Clue", 2)]);
    assert_eq!(offer.order, TokenOfferOrder::Only);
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

/// The names of the tokens player 0 controls, sorted.
fn sorted(e: &Engine<RegistryLookup>) -> Vec<String> {
    let mut names = lk::token_names(e, lk::P0);
    names.sort();
    names
}

/// A creature that dies in combat is exiled and leaves Kalitas's controller a
/// Zombie, which is a token they would create like any other.
#[test]
fn flitwing_offers_a_clue_for_the_zombie_of_a_creature_killed_in_combat() {
    for (answer, token) in [(true, "Clue"), (false, "Zombie")] {
        let kalitas = card_index("e1cfd1cb-44a5-429f-a5c1-e6d29bad1c71");
        let mut e = lk::game_now(
            SEED,
            &[flitwing(), kalitas],
            &[index::GRIZZLY_BEARS],
            &[],
            &[],
        );
        let attacker = lk::obj(&e, lk::P0, kalitas);
        let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
        lk::attack(&mut e, &[attacker]);
        lk::block(&mut e, &[(bears, attacker)]);
        while matches!(e.pending(), Pending::Priority { .. })
            && e.state().turn.step != baylee_engine::turn::Step::CombatEnd
        {
            lk::pass_once(&mut e);
        }
        assert_eq!(sorted(&e), Vec::<String>::new(), "asked before it exists");
        assert_eq!(
            e.state().zones.list(ZoneLocation::Exile(lk::P1)).len(),
            1,
            "the Bears are exiled"
        );
        lk::may(&mut e, lk::P0, answer);
        assert_eq!(sorted(&e), [token]);
    }
}

/// With Chatterfang the Clues are taken before the Squirrels come or instead
/// of them, whichever of the two permanents is older.
#[test]
fn flitwing_and_chatterfang_apply_in_the_order_their_player_likes() {
    let chatterfang = card_index("f15b3b76-d38a-48db-bb44-3296183c8641");
    for board in [[flitwing(), chatterfang], [chatterfang, flitwing()]] {
        let start = || lk::game_now(SEED, &board, &[], &[index::RAISE_THE_ALARM], &[]);
        let count = |e: &Engine<RegistryLookup>, name: &str| {
            let names = lk::token_names(e, lk::P0);
            names.iter().filter(|token| *token == name).count()
        };
        let mut e = start();
        alarm(&mut e, lk::P0);
        lk::may(&mut e, lk::P0, true);
        assert_eq!((count(&e, "Clue"), count(&e, "Soldier")), (2, 0));
        assert!(count(&e, "Squirrel") > 0);

        let mut e = start();
        alarm(&mut e, lk::P0);
        lk::may(&mut e, lk::P0, false);
        lk::may(&mut e, lk::P0, true);
        assert!(count(&e, "Clue") > 2, "one for each Squirrel as well");
        assert_eq!((count(&e, "Squirrel"), count(&e, "Soldier")), (0, 0));

        let mut e = start();
        alarm(&mut e, lk::P0);
        lk::may(&mut e, lk::P0, false);
        lk::may(&mut e, lk::P0, false);
        assert_eq!((count(&e, "Clue"), count(&e, "Soldier")), (0, 2));
        assert!(count(&e, "Squirrel") > 0);
    }
}
