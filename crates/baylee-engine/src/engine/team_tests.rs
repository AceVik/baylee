//! Teams: who is an opponent, and who has won.
//!
//! Team Free-for-all changes exactly two things in the rules kernel and
//! nothing else. "Opponent" (CR 102.3) stops meaning "another seat" and
//! starts meaning "a seat on another side", which is why every rule that
//! says opponent goes through [`GameState::is_opponent`]. And the game ends
//! when one *side* is left rather than one player (CR 104.2c), which is why
//! a lone survivor with two dead teammates still wins for the team.
//!
//! Turns stay individual and life totals stay separate — that is what makes
//! this format the free-for-all and not Two-Headed Giant.

mod emperor;
mod giant_combat;
mod giant_life;
mod hidden;
mod star;
mod traitor;

#[test]
fn legacy_table_hashes() {
    for (teams, expected) in [
        (
            &[None; 2][..],
            (
                16_726_700_282_592_256_356,
                11_633_332_017_231_412_370,
                13_809_079_818_497_422_996,
            ),
        ),
        (
            &[None; 5],
            (
                12_552_587_205_118_243_032,
                7_515_444_288_551_864_222,
                15_575_102_481_236_524_600,
            ),
        ),
        (
            &[Some(0), Some(1), Some(0), Some(1)],
            (
                14_507_257_994_703_395_966,
                15_804_622_685_330_617_071,
                3_103_049_401_597_924_545,
            ),
        ),
    ] {
        let mut preset = table_preset(teams, &[], 42);
        preset.house_rules.rules_revision = 0;
        let mut engine = Engine::new(&preset, RegistryLookup).unwrap();
        crate::engine::testkit::keep_mulligans(&mut engine);
        assert_eq!(
            (
                engine.state().snapshot_hash(),
                engine.state().loop_signature(),
                engine.snapshot_hash()
            ),
            expected
        );
    }
}

use super::*;
use crate::engine::testkit::RegistryLookup;
use crate::state::Side;
use crate::win::{EndReason, Victor};
use baylee_core::ids::{CardIndex, PrintRef};
use baylee_core::preset::{
    AIProfile, DeckEntry, Finish, FormatId, GamePreset, HouseRules, PrintInfo, SeatController,
    SeatSpec,
};

fn forest() -> CardIndex {
    crate::engine::testkit::card_index("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6")
}

/// Halimar Excavator: a plain ground creature, which is all a test about
/// who may be attacked needs standing on the battlefield.
fn creature() -> CardIndex {
    crate::engine::testkit::card_index("fd3e37c9-93bf-4f3e-a279-22afbffd8d43")
}

/// A table whose seats carry the given teams, each on a plain deck.
fn table(teams: &[Option<u8>], battlefield: &[CardIndex], seed: u64) -> Engine<RegistryLookup> {
    let each: Vec<&[CardIndex]> = teams.iter().map(|_| battlefield).collect();
    table_with(teams, &each, seed)
}

/// The same table with a different opening board at each seat.
///
/// "Whose artifact is this" is the whole question in
/// [`karns_lock_spares_a_teammate`], and it cannot be asked of a table that
/// deals every seat the same permanents.
fn table_with(
    teams: &[Option<u8>],
    battlefields: &[&[CardIndex]],
    seed: u64,
) -> Engine<RegistryLookup> {
    let preset = table_preset(teams, battlefields, seed);
    let mut engine = Engine::new(&preset, RegistryLookup).expect("table starts");
    crate::engine::testkit::keep_mulligans(&mut engine);
    engine
}

fn table_preset(teams: &[Option<u8>], battlefields: &[&[CardIndex]], seed: u64) -> GamePreset {
    let deck: Vec<DeckEntry> = (0..60)
        .map(|_| DeckEntry {
            rule_print: None,
            choices: baylee_core::card_metadata::DeckChoices::default(),
            card: forest(),
            print: PrintRef::new(0),
        })
        .collect();
    GamePreset {
        rules: baylee_core::card_metadata::RulesMetadata::default(),
        format: FormatId::Freeform,
        seed,
        house_rules: HouseRules {
            starting_player: Some(0),
            ..crate::engine::testkit::house_rules()
        },
        modifiers: vec![],
        prints: vec![PrintInfo {
            scryfall_id: uuid::Uuid::nil(),
            lang: "EN".into(),
            finish: Finish::Normal,
        }],
        seats: teams
            .iter()
            .enumerate()
            .map(|(i, team)| SeatSpec {
                controller: SeatController::Ai(AIProfile::default()),
                capabilities: baylee_core::preset::SeatCapabilities::default(),
                deck: deck.clone(),
                sideboard: vec![],
                commanders: vec![],
                starting_life: None,
                starting_hand: None,
                starting_battlefield: battlefields
                    .get(i)
                    .unwrap_or(&&[][..])
                    .iter()
                    .map(|card| DeckEntry {
                        rule_print: None,
                        choices: baylee_core::card_metadata::DeckChoices::default(),
                        card: *card,
                        print: PrintRef::new(0),
                    })
                    .collect(),
                emblems: vec![],
                team: *team,
            })
            .collect(),
    }
}

/// Passes priority (declaring nothing in combat) until the game is over.
#[track_caller]
fn play_out(engine: &mut Engine<RegistryLookup>) -> crate::win::GameResult {
    for _ in 0..200 {
        match engine.pending().clone() {
            Pending::GameOver(result) => return result,
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected while passing: {other:?}"),
        }
    }
    panic!("the game never ended");
}

#[test]
fn a_seat_with_no_team_is_a_side_of_its_own() {
    let engine = table(&[None, None, None], &[], 7);
    let state = engine.state();
    assert_eq!(
        state.side_of(PlayerId::new(0)),
        Side::Solo(PlayerId::new(0))
    );
    // Two teamless seats must not compare equal — the reason `Side` is an
    // enum over the seat rather than an `Option<u8>`.
    assert_ne!(
        state.side_of(PlayerId::new(0)),
        state.side_of(PlayerId::new(1))
    );
    assert!(state.is_opponent(PlayerId::new(1), PlayerId::new(0)));
    assert!(!state.is_opponent(PlayerId::new(0), PlayerId::new(0)));
}

#[test]
fn a_teammate_is_not_an_opponent() {
    let engine = table(&[Some(1), Some(1), None], &[], 11);
    let state = engine.state();
    let (a, b, c) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));
    assert!(!state.is_opponent(b, a), "teammates are not opponents");
    assert!(state.is_opponent(c, a));
    assert!(state.is_opponent(a, c));

    // "Each opponent" is the set the rule names, so it is two seats at this
    // table and not three minus yourself.
    let opponents = crate::eval::players(baylee_cards_dsl::PlayerRel::EachOpponent, state, a)
        .expect("a state-only relation");
    assert_eq!(opponents, vec![c]);
    let everyone = crate::eval::players(baylee_cards_dsl::PlayerRel::EachPlayer, state, a)
        .expect("a state-only relation");
    assert_eq!(everyone, vec![a, b, c]);
}

#[test]
fn a_teammate_and_their_planeswalkers_cannot_be_attacked() {
    let mut engine = table(&[Some(1), Some(1), None], &[creature()], 13);
    // Walk to the first declaration of attackers; the active seat is 0.
    for _ in 0..40 {
        if let Pending::ChooseAttackers {
            player, defenders, ..
        } = engine.pending().clone()
        {
            assert_eq!(player, PlayerId::new(0));
            // Only the seat on the other side, never the teammate.
            assert!(
                defenders.contains(&baylee_core::ids::Defender::Player(PlayerId::new(2))),
                "the opponent is attackable: {defenders:?}"
            );
            assert!(
                !defenders.contains(&baylee_core::ids::Defender::Player(PlayerId::new(1))),
                "a teammate must not be attackable: {defenders:?}"
            );
            return;
        }
        let Pending::Priority { player, .. } = engine.pending().clone() else {
            panic!("unexpected pending: {:?}", engine.pending())
        };
        engine.apply(player, PlayerAction::PassPriority).unwrap();
    }
    panic!("never reached a declaration of attackers");
}

#[test]
fn the_game_ends_when_one_team_is_left_standing() {
    let mut engine = table(&[Some(1), Some(1), Some(2), Some(2)], &[], 17);
    // Both seats on team 2 are dealt out at once; a state-based-action pass
    // runs before the next priority grant and finds them.
    engine.state.players[2].life = 0;
    engine.state.players[3].life = 0;
    let result = play_out(&mut engine);
    assert_eq!(result.winner, Some(Victor::Team(1)));
    assert_eq!(result.reason, EndReason::LastTeamStanding);
}

#[test]
fn a_sole_survivor_wins_for_the_whole_team() {
    // CR 104.2c: the team wins, not the seat that happened to survive. Seat
    // 1 is on the winning team and dead, and the result still names the team.
    let mut engine = table(&[Some(1), Some(1), None], &[], 19);
    engine.state.players[1].life = 0;
    engine.state.players[2].life = 0;
    let result = play_out(&mut engine);
    assert_eq!(result.winner, Some(Victor::Team(1)));
    assert!(
        result
            .winner
            .expect("a winner")
            .includes(PlayerId::new(1), Some(1)),
        "a dead teammate is still on the winning team"
    );
}

#[test]
fn a_table_with_no_teams_ends_exactly_as_it_did_before() {
    let mut engine = table(&[None, None, None], &[], 23);
    engine.state.players[1].life = 0;
    engine.state.players[2].life = 0;
    let result = play_out(&mut engine);
    assert_eq!(result.winner, Some(Victor::Player(PlayerId::new(0))));
    assert_eq!(result.reason, EndReason::LastPlayerStanding);
}

/// "Target opponent" is the same enumeration wherever it is asked — the cast
/// wizard's player choice included, which used to build its own list and so
/// offered the caster their own face.
#[test]
fn target_opponent_offers_neither_you_nor_your_teammate() {
    use baylee_cards_dsl::TargetSpec;

    let engine = table(&[Some(1), Some(1), Some(2)], &[], 23);
    let state = engine.state();
    let (a, b, c) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));

    assert_eq!(
        crate::eval::target_player_options(state, &TargetSpec::AnyOpponent, a),
        vec![c],
        "target opponent offered a seat that is not one"
    );
    // "Any player" is every player, teammate and self included (CR 115.1).
    assert_eq!(
        crate::eval::target_player_options(state, &TargetSpec::AnyPlayer, a),
        vec![a, b, c]
    );
}

fn karn_the_great_creator() -> CardIndex {
    crate::engine::testkit::card_index("a20dd48d-d344-4db1-b0e9-a2b71c3cc9d1")
}

/// Liquimetal Coating: an artifact whose only ability is activated, which
/// is what Karn's lock is about.
fn liquimetal_coating() -> CardIndex {
    crate::engine::testkit::card_index("f4bdc551-c2eb-4a34-a3e3-b4a017c925af")
}

/// Passes until the named seat holds priority.
#[track_caller]
fn until_priority(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    for _ in 0..200 {
        match engine.pending().clone() {
            Pending::Priority { player, .. } if player == seat => return,
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected while waiting for priority: {other:?}"),
        }
    }
    panic!("{seat:?} never got priority");
}

/// The one permanent of `card` a seat controls.
#[track_caller]
fn theirs(engine: &Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> ObjectId {
    engine
        .state()
        .zones
        .list(crate::zone::ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.controller == seat && o.card.is_some_and(|c| c.index == card))
        })
        .expect("the permanent is on the battlefield")
}

/// Karn, the Great Creator: "activated abilities of artifacts **your
/// opponents** control can't be activated."
///
/// The rule read `fx.controller != obj.controller`, which is "everybody but
/// me" — right in a duel and wrong the moment a table has sides, because a
/// teammate is neither Karn's controller nor an opponent. Karn's own side
/// lost the use of its artifacts.
#[test]
fn karns_lock_spares_a_teammate() {
    let (mate, foe) = (PlayerId::new(1), PlayerId::new(2));
    let mut engine = table_with(
        &[Some(1), Some(1), Some(2)],
        &[
            &[karn_the_great_creator()],
            &[liquimetal_coating()],
            &[liquimetal_coating()],
        ],
        29,
    );

    until_priority(&mut engine, mate);
    let ours = theirs(&engine, mate, liquimetal_coating());
    engine
        .apply(
            mate,
            PlayerAction::ActivateAbility {
                source: ours,
                ability_index: 0,
            },
        )
        .expect("a teammate's artifact is not an opponent's");

    let mut engine = table_with(
        &[Some(1), Some(1), Some(2)],
        &[
            &[karn_the_great_creator()],
            &[liquimetal_coating()],
            &[liquimetal_coating()],
        ],
        29,
    );
    until_priority(&mut engine, foe);
    let theirs_ = theirs(&engine, foe, liquimetal_coating());
    assert!(
        engine
            .apply(
                foe,
                PlayerAction::ActivateAbility {
                    source: theirs_,
                    ability_index: 0,
                },
            )
            .is_err(),
        "the lock let an opponent activate an artifact"
    );
}

/// The shared harness seats a table and puts its players on sides.
///
/// Every other test in this file builds its own `GamePreset` by hand,
/// because `testkit::Duel` could only ever seat two — which is also why a
/// rule that counts *opponents* had no way to be played at all. `Duel::table`
/// and `Duel::team` are that gap closed, and this is what says they reach
/// `SeatSpec` rather than merely compiling.
#[test]
fn the_harness_can_seat_a_table_and_put_it_on_sides() {
    let engine = crate::engine::testkit::Duel::table(41, forest(), 3)
        .team(0, 1)
        .team(1, 1)
        .team(2, 2)
        .start();
    let state = engine.state();
    assert_eq!(state.players.len(), 3, "three seats were asked for");

    let me = PlayerId::new(0);
    let ally = PlayerId::new(1);
    let foe = PlayerId::new(2);
    assert!(
        !state.is_opponent(ally, me),
        "a teammate is not an opponent, which is the whole point of the field"
    );
    assert!(state.is_opponent(foe, me), "the other side is");
    assert_eq!(
        crate::eval::players(baylee_cards_dsl::PlayerRel::Opponent, state, me)
            .expect("a state-only relation")
            .len(),
        1,
        "two other players, one opponent"
    );
}

/// Passes priority until `seat` is asked to declare attackers.
fn until_attack(engine: &mut Engine<RegistryLookup>, seat: PlayerId) -> Vec<ObjectId> {
    for _ in 0..40 {
        match engine.pending().clone() {
            Pending::ChooseAttackers {
                player, attackers, ..
            } if player == seat => return attackers,
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("unexpected on the way to combat: {other:?}"),
        }
    }
    panic!("seat {seat:?} was never asked to attack");
}

/// Passes priority until somebody is asked to declare blockers.
fn until_blocks(engine: &mut Engine<RegistryLookup>) -> Pending {
    for _ in 0..40 {
        match engine.pending().clone() {
            question @ Pending::ChooseBlockers { .. } => return question,
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("unexpected before blocks: {other:?}"),
        }
    }
    panic!("nobody was asked to block");
}

/// A split attack at a table of four (CR 802.4, attack multiple players:
/// Team vs. Team's default, 808.3a, and one of Free-for-All's three
/// options, 806.2b): "each defending player in
/// APNAP order declares blockers", and "those creatures can block only
/// creatures attacking that player" (802.4a). Seat 1 was once asked for
/// every block and offered the creature attacking seat 2, and seat 2 was
/// never asked at all.
#[test]
fn each_defending_player_blocks_only_what_attacks_them_in_apnap_order() {
    let c = creature();
    let mut engine = table_with(&[None, None, None, None], &[&[c, c], &[c], &[c], &[c]], 13);
    let seat = PlayerId::new;
    let attackers = until_attack(&mut engine, seat(0));
    let [at_one, at_two] = attackers[..] else {
        panic!("both creatures may attack: {attackers:?}")
    };
    engine
        .apply(
            seat(0),
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (at_one, baylee_core::ids::Defender::Player(seat(1))),
                    (at_two, baylee_core::ids::Defender::Player(seat(2))),
                ],
            },
        )
        .expect("the split attack is legal");
    let blocker = |engine: &Engine<RegistryLookup>, s: u8| theirs(engine, seat(s), c);
    let (b1, b2) = (blocker(&engine, 1), blocker(&engine, 2));

    // Seat 1 first (the next in turn order after the active player), and
    // only for the creature attacking it.
    let first = until_blocks(&mut engine);
    let Pending::ChooseBlockers {
        player, blockers, ..
    } = &first
    else {
        unreachable!()
    };
    assert_eq!(*player, seat(1), "{first:?}");
    assert!(
        blockers.iter().all(|o| o.attackers == [at_one]),
        "seat 1 is offered only the creature attacking it: {blockers:?}"
    );
    let poach = PlayerAction::DeclareBlockers {
        blockers: vec![(b1, at_two)],
    };
    assert_eq!(
        first.answer_fault(&poach),
        Some(crate::choice::AnswerFault::NotOffered)
    );
    assert!(
        engine.apply(seat(1), poach).is_err(),
        "seat 1 may not block the creature attacking seat 2"
    );
    engine
        .apply(
            seat(1),
            PlayerAction::DeclareBlockers {
                blockers: vec![(b1, at_one)],
            },
        )
        .expect("seat 1 blocks what attacks it");

    // Then seat 2, before anybody holds priority, for its own attacker.
    let Pending::ChooseBlockers {
        player, blockers, ..
    } = engine.pending().clone()
    else {
        panic!("seat 2 is asked next: {:?}", engine.pending())
    };
    assert_eq!(player, seat(2));
    assert!(
        blockers.iter().all(|o| o.attackers == [at_two]),
        "seat 2 is offered only the creature attacking it: {blockers:?}"
    );
    engine
        .apply(
            seat(2),
            PlayerAction::DeclareBlockers {
                blockers: vec![(b2, at_two)],
            },
        )
        .expect("seat 2 blocks what attacks it");

    // Seat 3 is attacked by nothing and is not asked.
    assert!(
        !matches!(engine.pending(), Pending::ChooseBlockers { .. }),
        "{:?}",
        engine.pending()
    );
    let combat = &engine.state().combat;
    assert_eq!(combat.blockers_of(at_one), [b1]);
    assert_eq!(combat.blockers_of(at_two), [b2]);
}

/// A defending player who has declared and then leaves does not end the
/// declarations: "The first defending player declares all their blocks,
/// then the second defending player, and so on" (CR 802.4). The next one
/// is found by turn order from the one who left, so seat 2 is still asked
/// after seat 1 declares and concedes (CR 104.3a). Seat 1 once dropped out
/// of the order it was looked up in, and the step read that as "everyone
/// has declared".
#[test]
fn a_defender_who_declared_and_left_does_not_end_the_declarations() {
    let c = creature();
    let mut engine = table_with(&[None, None, None, None], &[&[c, c], &[c], &[c], &[c]], 13);
    let seat = PlayerId::new;
    let attackers = until_attack(&mut engine, seat(0));
    let [at_one, at_two] = attackers[..] else {
        panic!("both creatures may attack: {attackers:?}")
    };
    engine
        .apply(
            seat(0),
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (at_one, baylee_core::ids::Defender::Player(seat(1))),
                    (at_two, baylee_core::ids::Defender::Player(seat(2))),
                ],
            },
        )
        .expect("the split attack is legal");
    let b1 = theirs(&engine, seat(1), c);
    let first = until_blocks(&mut engine);
    assert!(
        matches!(first, Pending::ChooseBlockers { player, .. } if player == seat(1)),
        "{first:?}"
    );
    engine
        .apply(
            seat(1),
            PlayerAction::DeclareBlockers {
                blockers: vec![(b1, at_one)],
            },
        )
        .expect("seat 1 blocks what attacks it");
    engine
        .apply(seat(1), PlayerAction::Concede)
        .expect("a player may concede at any time");
    assert!(
        matches!(engine.pending(), Pending::ChooseBlockers { player, .. } if *player == seat(2)),
        "seat 2 is still asked for its blocks: {:?}",
        engine.pending()
    );
}
