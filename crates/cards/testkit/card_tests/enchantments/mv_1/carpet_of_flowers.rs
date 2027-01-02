//! `cards/enchantments/mv_1/carpet_of_flowers.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;

const P2: PlayerId = PlayerId::new(2);

fn carpet() -> CardIndex {
    card_index("2ffc6372-f63b-4f32-8dd0-2d7938aeb412")
}

/// A duel from its first upkeep on: player 0 has the Carpet and `mine`.
fn duel(
    mine: &[CardIndex],
    theirs: &[CardIndex],
    hands: [&[CardIndex]; 2],
) -> Engine<RegistryLookup> {
    let mut board = vec![carpet()];
    board.extend_from_slice(mine);
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &board)
        .battlefield(1, theirs)
        .hand(0, hands[0])
        .hand(1, hands[1])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    e
}

/// Goes on to the next time an ability asks whom it targets and names `at`.
/// The ability is on the stack then.
#[track_caller]
fn name(e: &mut Engine<RegistryLookup>, at: PlayerId) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    assert!(matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == P0));
    assert_eq!(e.state().turn.step, Step::Main);
    assert_eq!(e.state().turn.active, P0, "your main phases");
    kit::aim(e, &[], &[at]);
}

/// Lets the ability resolve and answers its "you may".
#[track_caller]
fn answer(e: &mut Engine<RegistryLookup>, yes: bool) {
    assert_eq!(kit::until_asked(e), P0);
    kit::yes_no(e, yes);
}

#[track_caller]
fn pick(e: &mut Engine<RegistryLookup>, color: ManaColor) {
    let Pending::ChooseColor { options, .. } = e.pending() else {
        panic!("one color is chosen, got {:?}", e.pending());
    };
    assert_eq!(options.len(), 5);
    e.apply(P0, PlayerAction::ChooseColor(color)).unwrap();
}

/// On to `phase` of player 0's turn. Anything the Carpet asked on the way
/// would stop the test.
#[track_caller]
fn quietly_to(e: &mut Engine<RegistryLookup>, phase: Phase) {
    pass_until(e, |e| {
        assert!(
            !matches!(e.pending(), Pending::YesNo { .. }),
            "{:?}",
            e.pending()
        );
        e.state().turn.phase == phase && stack_is_empty(e)
    });
}

/// X mana of one color for the opponent's Islands, whatever other types they
/// have and not for your own; once it has added mana, not again that turn, and
/// next turn again. On the opponent's turn it does nothing.
#[test]
fn a_yes_in_the_first_main_phase_is_the_turns_only_one() {
    let mut e = duel(
        &[index::ISLAND],
        &[
            index::ISLAND,
            index::TROPICAL_ISLAND,
            index::ISLAND,
            index::FOREST,
        ],
        [&[], &[]],
    );
    name(&mut e, P1);
    assert_eq!(
        kit::pool_total(&e, P0),
        0,
        "no mana ability: it uses the stack"
    );
    answer(&mut e, true);
    pick(&mut e, ManaColor::Red);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Red), 3);
    assert_eq!(kit::pool_total(&e, P0), 3);
    assert_eq!(e.state().turn.phase, Phase::FirstMain);

    quietly_to(&mut e, Phase::SecondMain);
    assert_eq!(kit::pool_total(&e, P0), 0);
    let turn = e.state().turn.number;
    name(&mut e, P1);
    assert_eq!(
        e.state().turn.number,
        turn + 2,
        "nothing on the opponent's turn"
    );
    assert_eq!(e.state().turn.phase, Phase::FirstMain);
    answer(&mut e, true);
    pick(&mut e, ManaColor::Blue);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Blue), 3);
}

/// "You may", and only mana that was added counts: after a no the next main
/// phase asks again, a third one of the turn too.
#[test]
fn a_no_leaves_it_to_the_next_main_phase() {
    let mut e = duel(&[index::AGGRAVATED_ASSAULT], &[index::ISLAND], [&[], &[]]);
    name(&mut e, P1);
    answer(&mut e, false);
    assert_eq!(kit::pool_total(&e, P0), 0);
    name(&mut e, P1);
    assert_eq!(e.state().turn.phase, Phase::SecondMain);
    answer(&mut e, false);
    let turn = e.state().turn.number;
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    activate(&mut e, P0, index::AGGRAVATED_ASSAULT, 0);
    name(&mut e, P1);
    assert_eq!(e.state().turn.number, turn, "the additional main phase");
    answer(&mut e, true);
    pick(&mut e, ManaColor::Green);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 1);
}

/// Without an Island there is no mana to add and nothing to ask, and the turn's
/// go isn't spent: a land that became an Island by the next main phase counts.
#[test]
fn no_islands_add_nothing_and_spend_nothing() {
    let mut e = duel(&[], &[index::FOREST], [&[index::SPREADING_SEAS], &[]]);
    let land = kit::obj(&e, P1, index::FOREST);
    name(&mut e, P1);
    quietly_to(&mut e, Phase::FirstMain);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, index::SPREADING_SEAS, &[land], &[]);
    name(&mut e, P1);
    assert_eq!(e.state().turn.phase, Phase::SecondMain);
    answer(&mut e, true);
    pick(&mut e, ManaColor::White);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::White), 1);
}

/// The Islands are counted as the ability resolves.
#[test]
fn an_island_that_left_in_response_is_not_counted() {
    let mut e = duel(
        &[],
        &[index::ISLAND, index::ISLAND],
        [&[index::BOOMERANG], &[]],
    );
    let island = kit::obj(&e, P1, index::ISLAND);
    name(&mut e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, index::BOOMERANG);
    kit::aim(&mut e, &[island], &[]);
    answer(&mut e, true);
    assert_eq!(kit::zone_of(&e, island), Zone::Hand);
    pick(&mut e, ManaColor::Black);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Black), 1);
}

/// It can be countered, and a countered one added no mana.
#[test]
fn a_countered_ability_leaves_the_second_main_phase() {
    let mut e = duel(&[], &[index::ISLAND], [&[], &[index::STIFLE]]);
    name(&mut e, P1);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P1, index::STIFLE);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("Stifle names the ability, got {:?}", e.pending());
    };
    kit::aim(&mut e, &options[..1], &[]);
    quietly_to(&mut e, Phase::FirstMain);
    name(&mut e, P1);
    assert_eq!(e.state().turn.phase, Phase::SecondMain);
    answer(&mut e, true);
    pick(&mut e, ManaColor::Green);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 1);
}

/// "With this ability": a second Carpet has its own go, and a Carpet that left
/// and came back is a new one.
#[test]
fn each_carpet_has_its_own_go() {
    let mut e = duel(
        &[carpet()],
        &[index::ISLAND],
        [&[index::FELIDAR_GUARDIAN], &[]],
    );
    // Both abilities are put on the stack, each naming its target.
    for _ in 0..2 {
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            kit::aim(&mut e, &[], &[P1]);
        } else {
            name(&mut e, P1);
        }
    }
    answer(&mut e, true);
    pick(&mut e, ManaColor::Green);
    answer(&mut e, true);
    pick(&mut e, ManaColor::White);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 1);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::White), 1);

    let first = kit::obj(&e, P0, carpet());
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, index::FELIDAR_GUARDIAN);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[first], &[]);
    pass_until(&mut e, stack_is_empty);
    // One asks again in the second main phase, the other has had its go.
    name(&mut e, P1);
    assert_eq!(e.state().turn.phase, Phase::SecondMain);
    answer(&mut e, true);
    pick(&mut e, ManaColor::Green);
    assert!(stack_is_empty(&e));
}

/// Any opponent, another one each turn (ruling), and only that player's Islands.
#[test]
fn another_opponent_may_be_named_the_next_time() {
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[carpet(), index::ISLAND])
        .battlefield(1, &[index::ISLAND, index::ISLAND])
        .battlefield(2, &[index::ISLAND])
        .at_revision(baylee_core::preset::RULES_REVISION)
        .start();
    keep_mulligans(&mut e);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player_options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(
        (player_options.as_slice(), min, max),
        ([P1, P2].as_slice(), 1, 1)
    );
    name(&mut e, P2);
    answer(&mut e, true);
    pick(&mut e, ManaColor::Green);
    assert_eq!(kit::pool_total(&e, P0), 1);
    quietly_to(&mut e, Phase::SecondMain);
    name(&mut e, P1);
    answer(&mut e, true);
    pick(&mut e, ManaColor::Green);
    assert_eq!(kit::pool_total(&e, P0), 2);
}

/// Without a legal target there is no ability on the stack and nothing to ask.
#[test]
fn a_hexproof_opponent_is_no_target() {
    let mut e = duel(
        &[],
        &[index::ISLAND, index::LEYLINE_OF_SANCTITY],
        [&[], &[]],
    );
    quietly_to(&mut e, Phase::FirstMain);
    quietly_to(&mut e, Phase::SecondMain);
    assert_eq!(kit::pool_total(&e, P0), 0);
}
