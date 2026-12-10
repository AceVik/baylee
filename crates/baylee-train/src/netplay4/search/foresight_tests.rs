//! The fair search (v5) on real tables with the stand-in for the net: fair
//! worlds, turn horizons and macro candidates. No model is loaded.
use baylee_cards::decks::{LoadedDeck, by_name, house_deck, preset_for, probe_deck};
use baylee_core::preset::{AIProfile, GamePreset, SeatController};
use baylee_engine::choice::timeout_answer;

use super::tests::{ME, Mock, SEED, config, creatures, passes, steady};
use super::*;

const THEM: PlayerId = PlayerId::new(1);
/// How far each deal is played.
const LAST_TURN: u32 = 7;

/// Creatures to cast and burn to point: taps, casts and targets.
fn goblins_and_bolts() -> LoadedDeck {
    house_deck("[deck:Goblins]\n22 Mountain\n22 Goblin Piker\n16 Lightning Bolt\n")
        .expect("the pool has all three")
}

fn opponent(card: &str) -> LoadedDeck {
    let index = by_name(card).unwrap_or_else(|| panic!("the pool has {card}"));
    probe_deck(index, 20, 60).expect("basics to pad with")
}

/// I start with my deck against `theirs`; they hold no cards at the start
/// and only ever pass, so nothing of their list shows.
fn deal(seed: u64, theirs: &LoadedDeck) -> GamePreset {
    let mut preset = preset_for(seed, &goblins_and_bolts(), theirs);
    preset.house_rules.starting_player = Some(0);
    preset.seats[0].controller = SeatController::Ai(AIProfile::STEADY);
    preset.seats[1].controller = SeatController::Open;
    preset.seats[1].starting_hand = Some(Vec::new());
    preset
}

/// The fair search with macro candidates and a horizon of two turns, the
/// stand-in answering every chair of a world.
fn foresight(k: usize, p: usize) -> SearchConfig4 {
    config(k, p, 64)
        .with_fair(true)
        .with_macros(true)
        .with_neural_opponent(true)
        .with_turns(2)
        .unwrap()
        .with_selection(Selection4::Mean)
        .unwrap()
}

/// What one searched game showed: every answer of mine with how it came
/// about, and the reports of the searched ones.
#[derive(Debug, Default, PartialEq)]
struct Played {
    answers: Vec<(PlayerAction, String)>,
    reports: Vec<SearchReport4>,
    scripts_done: u64,
}

/// Plays `preset` to [`LAST_TURN`]: I answer through the fair search (a
/// chosen planned cast followed at the table), they pass.
fn play(preset: &GamePreset, mut player: Mock, config: SearchConfig4) -> Played {
    let mut session = Session::new_recorded(preset, "test").unwrap();
    session.describe("foresight".into(), vec!["0".into(), "1".into()]);
    assert!(session.take_over(ME));
    let mut played = Played::default();
    let mut script: Option<Script4> = None;
    for _ in 0..20_000 {
        if matches!(session.pending(), Pending::GameOver(_))
            || session.state().turn.number > LAST_TURN
        {
            break;
        }
        if session.needs_pump() {
            session.pump_at_most(1);
            continue;
        }
        let Some((pending, view)) = session.view_for_with_context(ME) else {
            let (pending, _) = session.view_for(THEM).expect("somebody is asked");
            let nothing = timeout_answer(&pending).unwrap_or(PlayerAction::PassPriority);
            session.act_slice(THEM, nothing, 0).expect("they may pass");
            continue;
        };
        player.observe(&view).unwrap();
        let hash = session.snapshot_hash();
        let scripted = script.take().and_then(|mut standing| {
            match follow_script(&mut player, &view, &pending, &[], &mut standing) {
                ScriptFollow4::Answered { answer, ends } => {
                    if ends {
                        played.scripts_done += 1;
                    } else {
                        script = Some(standing);
                    }
                    Some(answer)
                }
                ScriptFollow4::Over => None,
                ScriptFollow4::Other => {
                    script = Some(standing);
                    None
                }
            }
        });
        let (answer, how) = if let Some(answer) = scripted {
            (answer, String::from("scripted"))
        } else {
            let result = search_decision(
                &mut player,
                &PriorDecks::new(&session, &view),
                &view,
                &pending,
                &[],
                config,
                SEED,
            )
            .unwrap();
            script = result.script;
            let how = match result.outcome {
                SearchOutcome4::Searched(report) => {
                    let how = format!("searched {}", report.chosen);
                    played.reports.push(*report);
                    how
                }
                SearchOutcome4::Skipped(reason) => reason.key().to_owned(),
                SearchOutcome4::Refused(refusal) => format!("refused {refusal:?}"),
                SearchOutcome4::Unrepresented(rule) => format!("refused {rule:?}"),
            };
            (result.answer, how)
        };
        assert_eq!(
            session.snapshot_hash(),
            hash,
            "a search never moves the table"
        );
        played.answers.push((answer.action.clone(), how));
        session
            .act_slice(ME, answer.action, 0)
            .expect("every answer is legal at the table");
    }
    played
}

/// Fair by construction: two deals told apart only by what I may not see
/// (their decklist, and so their library and every card they draw) are
/// searched alike, answer for answer and report for report. That holds the
/// whole chain: the candidates are read off my view and the offer, the
/// worlds are dealt from the public prior and never from their list, and
/// the stand-in in their chair of a world sees that world alone.
#[test]
fn a_fair_search_answers_the_same_whatever_is_hidden() {
    for seed in [11, 12] {
        let bears = play(
            &deal(seed, &opponent("Grizzly Bears")),
            Mock::new(steady, creatures),
            foresight(6, 2),
        );
        let walls = play(
            &deal(seed, &opponent("Wall of Wood")),
            Mock::new(steady, creatures),
            foresight(6, 2),
        );
        assert!(bears.reports.len() > 5, "searches ran: {:?}", bears.answers);
        assert!(
            bears.reports.iter().any(|r| r.rollout_steps > 0),
            "the worlds were played in"
        );
        assert_eq!(bears, walls, "seed {seed}");
    }
}

/// The same deals under known decks are told apart: the test above is a
/// test, and the lists do differ in what a world deals.
#[test]
fn known_decks_tell_the_twin_deals_apart() {
    let deals = [opponent("Grizzly Bears"), opponent("Wall of Wood")].map(|theirs| {
        let preset = deal(11, &theirs);
        let mut session = Session::new_recorded(&preset, "test").unwrap();
        assert!(session.take_over(ME));
        // To my first priority of the game: opening hands are kept there.
        let view = loop {
            if session.needs_pump() {
                session.pump_at_most(1);
                continue;
            }
            let Some((pending, view)) = session.view_for_with_context(ME) else {
                let (pending, _) = session.view_for(THEM).expect("somebody is asked");
                let nothing = timeout_answer(&pending).unwrap_or(PlayerAction::PassPriority);
                session.act_slice(THEM, nothing, 0).expect("they may pass");
                continue;
            };
            if matches!(pending, Pending::Priority { .. }) {
                break view;
            }
            let action = session.house_action(ME).unwrap();
            session.act_slice(ME, action, 0).unwrap();
        };
        let known = KnownDecks(&session).fork(ME, 7).unwrap().snapshot_hash();
        let fair = PriorDecks::new(&session, &view)
            .fork(ME, 7)
            .unwrap()
            .snapshot_hash();
        (known, fair)
    });
    assert_ne!(deals[0].0, deals[1].0, "the real lists deal other worlds");
    assert_eq!(deals[0].1, deals[1].1, "the prior deals the same world");
}

/// A policy that only passes, a critic that likes my permanents: the search
/// plays my lands and finds the creature in my hand through the planner (its taps and the cast
/// are one candidate, named by the cast), plays the first tap, and the rest
/// of the plan is followed at the table until the spell is cast.
#[test]
fn a_planned_cast_is_one_candidate_and_is_followed_at_the_table() {
    let played = play(
        &deal(11, &opponent("Grizzly Bears")),
        Mock::new(passes, permanents),
        foresight(6, 2),
    );
    let planned: Vec<&SearchReport4> = played
        .reports
        .iter()
        .filter(|report| report.scripts.iter().any(Option::is_some))
        .collect();
    assert!(!planned.is_empty(), "{:?}", played.answers);
    for report in &planned {
        assert_eq!(report.actions[0], PlayerAction::PassPriority);
        assert_eq!(report.scripts[0], None, "the policy's answer is its own");
        for (action, script) in report.actions.iter().zip(&report.scripts) {
            if let Some(then) = script {
                assert!(is_mana_action_kind(action), "a plan starts at a tap");
                assert!(matches!(then, PlayerAction::CastSpell { .. }));
            }
        }
    }
    assert!(
        planned
            .iter()
            .any(|report| report.scripts[report.chosen].is_some()),
        "a planned cast was chosen: {:?}",
        played.answers
    );
    assert!(played.scripts_done > 0, "{:?}", played.answers);
    assert!(
        played.answers.iter().any(
            |(action, how)| matches!(action, PlayerAction::CastSpell { .. }) && how == "scripted"
        ),
        "the cast came from the plan: {:?}",
        played.answers
    );
}

/// A critic that likes what I have on the battlefield, lands and creatures
/// alike: playing a land and casting a creature both score.
fn permanents(view: &PlayerView) -> f32 {
    let mine = view
        .battlefield
        .iter()
        .filter(|object| object.controller == view.seat)
        .count();
    (0.1 + 0.05 * f32::from(u16::try_from(mine).unwrap_or(u16::MAX))).min(1.0)
}

fn is_mana_action_kind(action: &PlayerAction) -> bool {
    matches!(
        action,
        PlayerAction::ActivateManaAbility { .. } | PlayerAction::ActivateAbility { .. }
    )
}

/// With a turn horizon no rollout stops at my settled pass or at the end of
/// my next turn: each is played to the turn boundary or the game's end, the
/// other chair's whole turn included.
#[test]
fn a_turn_horizon_plays_through_the_other_players_turn() {
    let played = play(
        &deal(12, &opponent("Grizzly Bears")),
        Mock::new(steady, creatures),
        foresight(4, 2),
    );
    let mut leaves = LeafCounts4::default();
    let mut rollouts = 0;
    for report in &played.reports {
        leaves.add(&report.leaves);
        rollouts += report.rollouts;
    }
    assert!(leaves.boundary > 0, "{leaves:?}");
    assert_eq!(leaves.settled + leaves.turn_end + leaves.immediate, 0);
    assert_eq!(
        leaves.boundary + leaves.terminal + leaves.horizon + leaves.stopped,
        rollouts
    );
    assert!(
        leaves.boundary * 10 >= rollouts * 9,
        "nearly every world reaches its boundary: {leaves:?} of {rollouts}"
    );
}

/// The roots of a search with macro candidates: never in the middle of a
/// chain, and a skipped priority says why.
#[test]
fn macro_roots_start_a_chain() {
    let played = play(
        &deal(12, &opponent("Grizzly Bears")),
        Mock::new(steady, creatures),
        foresight(4, 1),
    );
    let hows: Vec<&str> = played.answers.iter().map(|(_, how)| how.as_str()).collect();
    assert!(hows.contains(&"mid_chain"), "{hows:?}");
    assert!(
        hows.iter().any(|how| how.starts_with("searched")),
        "{hows:?}"
    );
    for report in &played.reports {
        assert!(report.candidates >= 2);
        assert!(report.candidates <= 4);
    }
}

#[test]
fn a_fair_search_names_its_contract() {
    let plain = config(4, 2, 6);
    assert_eq!(plain.contract(), SEARCH_CONTRACT);
    for config in [
        plain.with_fair(true),
        plain.with_macros(true),
        plain.with_turns(2).unwrap(),
    ] {
        assert_eq!(config.contract(), SEARCH_CONTRACT_FORESIGHT);
    }
    let metadata = foresight(6, 2).metadata();
    assert_eq!(metadata["turns"], 2);
    assert!(
        metadata["decks"]
            .as_str()
            .unwrap()
            .starts_with("public_prior")
    );
    assert!(plain.with_turns(SearchConfig4::MAX_TURNS + 1).is_err());
}

#[test]
fn game_end_measurement_never_scores_a_settled_priority_or_turn_boundary() {
    let search = config(2, 1, 10_000).with_fair(true).with_game_end(true);
    assert_eq!(search.metadata()["until_game_over"], true);
    let game = play(
        &deal(12, &opponent("Grizzly Bears")),
        Mock::new(steady, creatures),
        search,
    );
    assert!(game.reports.iter().any(|report| report.leaves.terminal > 0));
    for report in game.reports {
        let leaves = report.leaves;
        assert_eq!(leaves.terminal + leaves.stopped, report.rollouts);
    }
}

#[test]
fn payable_pair_measures_two_distinct_casts_with_their_payments_and_keeps_the_real_move() {
    let mut preset = deal(31, &opponent("Grizzly Bears"));
    let seat = &mut preset.seats[0];
    let entry = |name: &str| {
        *seat
            .deck
            .iter()
            .find(|e| Some(e.card) == by_name(name))
            .expect("test deck has card")
    };
    seat.starting_hand = Some(
        [
            "Mountain",
            "Mountain",
            "Mountain",
            "Goblin Piker",
            "Lightning Bolt",
            "Goblin Piker",
            "Lightning Bolt",
        ]
        .map(entry)
        .to_vec(),
    );
    let conserve = |_: &PlayerView, pending: &Pending| match pending {
        Pending::Priority { legal, .. } => Some(
            legal
                .lands
                .first()
                .map_or(PlayerAction::PassPriority, |card| PlayerAction::PlayLand {
                    card: *card,
                }),
        ),
        _ => None,
    };
    let config = config(3, 2, 10_000)
        .with_fair(true)
        .with_game_end(true)
        .with_payable_pair(true)
        .with_house_free(true)
        .with_selection(Selection4::Measure)
        .unwrap();
    let metadata = config.metadata();
    assert_eq!(
        metadata["candidate_order"],
        "policy_answer_then_the_first_two_distinct_spells_the_planner_pays_for_\
         both_or_no_root_where_the_first_world_refuses_one",
        "the pair alone is compared, not the macro candidates"
    );
    assert_ne!(
        config.with_payable_pair(false).metadata()["candidate_order"],
        metadata["candidate_order"]
    );
    let played = play(&preset, Mock::new(conserve, creatures), config);
    assert!(
        !played.reports.is_empty(),
        "there must be two affordable, different spells"
    );
    let mut saw_natural = false;
    for report in played.reports {
        assert_eq!(report.chosen, 0);
        assert!(!report.changed);
        assert_eq!(report.house_answers, 0);
        assert_eq!(report.candidates, 3);
        assert_ne!(report.scripts[1], report.scripts[2]);
        let plans = report.planned_actions.expect("complete planned payment");
        assert!(plans[0].is_none());
        for i in [1, 2] {
            let plan = plans[i].as_ref().expect("cast script");
            assert_eq!(plan.first(), Some(&report.actions[i]));
            assert_eq!(plan.last(), report.scripts[i].as_ref());
            assert!(matches!(plan.last(), Some(PlayerAction::CastSpell { .. })));
        }
        assert_eq!(report.worlds.len(), 2);
        assert_eq!(report.ends.len(), 2);
        assert!(report.worlds.iter().all(|world| world.len() == 3));
        saw_natural |= report
            .ends
            .iter()
            .any(|world| world[1] == LeafEnd4::Terminal && world[2] == LeafEnd4::Terminal);
    }
    assert!(
        saw_natural,
        "both paid casts must reach genuine game end in at least one paired world"
    );
}

/// A player whose later rollout answers are the house's, as a net's
/// fallbacks are: by default they are played and counted, and a house-free
/// search stops each rollout before the first of them, so no house answer is
/// in any world it scores.
#[test]
fn a_house_free_search_plays_no_house_answer_in_a_world() {
    let falling_back = || {
        let mut player = Mock::new(steady, creatures);
        player.fallback_after = Some(6);
        player
    };
    let preset = deal(12, &opponent("Grizzly Bears"));
    let counted = play(&preset, falling_back(), foresight(4, 2));
    let played: u64 = counted.reports.iter().map(|r| r.house_answers).sum();
    assert!(played > 0, "house answers in rollouts are counted");
    assert!(counted.reports.iter().all(|r| r.leaves.house_stop == 0));

    let free = play(
        &preset,
        falling_back(),
        foresight(4, 2).with_house_free(true),
    );
    assert!(!free.reports.is_empty());
    assert!(free.reports.iter().all(|r| r.house_answers == 0));
    let stops: u64 = free.reports.iter().map(|r| r.leaves.house_stop).sum();
    assert!(stops > 0, "rollouts stopped before a house answer");
    for report in &free.reports {
        assert!(report.leaves.house_stop <= report.leaves.stopped);
    }
}

/// The steady house's own answer at the start of a chain is a bare tap: in
/// each world its rollout says what the tap paid for, the seat's next answer
/// at priority that is not a tap (here a cast). Any other answer of its own
/// says nothing.
#[test]
fn a_bare_tap_is_followed_to_what_it_pays_for() {
    let played = play(
        &deal(12, &opponent("Grizzly Bears")),
        Mock::new(steady, creatures),
        foresight(4, 2),
    );
    let mut taps = 0;
    for report in &played.reports {
        assert_eq!(report.own_intents.len(), report.rounds);
        if matches!(report.actions[0], PlayerAction::ActivateManaAbility { .. }) {
            taps += 1;
            assert!(
                report
                    .own_intents
                    .iter()
                    .any(|intent| matches!(intent, Some(PlayerAction::CastSpell { .. }))),
                "{report:?}"
            );
        } else {
            assert!(report.own_intents.iter().all(Option::is_none), "{report:?}");
        }
    }
    assert!(taps > 0, "the steady house starts a cast with a tap");
}

/// What `deny` leaves of a game's roots: the alternatives of every report
/// (never the policy's own answer at 0), and the skip reasons.
fn denied_game(
    preset: &GamePreset,
    player: Mock,
    config: SearchConfig4,
) -> (Vec<(PlayerAction, Vec<PlayerAction>)>, Played) {
    let played = play(preset, player, config);
    let roots = played
        .reports
        .iter()
        .map(|r| (r.actions[0].clone(), r.actions[1..].to_vec()))
        .collect();
    (roots, played)
}

fn is_pass(action: &PlayerAction) -> bool {
    matches!(action, PlayerAction::PassPriority)
}

/// `--search-deny` on macro candidates: `pass` leaves no pass beside an
/// answer that is not one (and keeps the others, the freed slot going to the
/// next candidate), `non-pass` leaves only passes, `act` leaves nothing
/// beside the policy's pass; the config records it.
#[test]
fn a_denied_class_is_no_macro_candidate() {
    let preset = deal(12, &opponent("Grizzly Bears"));
    let mock = || Mock::new(steady, creatures);
    let (open, _) = denied_game(&preset, mock(), foresight(4, 2));
    assert!(
        open.iter()
            .any(|(own, alts)| !is_pass(own) && alts.iter().any(is_pass)),
        "without a deny some root sets a pass against an act: {open:?}"
    );

    let no_pass: Deny4 = "pass".parse().unwrap();
    let (roots, played) = denied_game(&preset, mock(), foresight(4, 2).with_deny(no_pass));
    assert!(roots.len() > 3, "{:?}", played.answers);
    for (own, alts) in &roots {
        assert!(
            is_pass(own) || !alts.iter().any(is_pass),
            "{own:?} {alts:?}"
        );
        assert!(!alts.is_empty());
    }

    let only_pass: Deny4 = "non-pass".parse().unwrap();
    let (roots, played) = denied_game(&preset, mock(), foresight(4, 2).with_deny(only_pass));
    assert!(!roots.is_empty(), "{:?}", played.answers);
    for (own, alts) in &roots {
        assert!(!is_pass(own), "a pass has no alternative left: {own:?}");
        assert_eq!(alts.len(), 1);
        assert!(alts.iter().all(is_pass), "{alts:?}");
    }

    // A policy that only passes: `act` denies every alternative of it.
    let act: Deny4 = "act".parse().unwrap();
    let (roots, played) = denied_game(
        &preset,
        Mock::new(passes, permanents),
        foresight(6, 2).with_deny(act),
    );
    assert!(roots.is_empty(), "{roots:?}");
    assert!(played.answers.iter().any(|(_, how)| how == "denied"));

    let config = foresight(4, 2).with_deny("pass,act".parse().unwrap());
    assert_eq!(
        config.metadata()["deny"],
        serde_json::json!(["pass", "act"])
    );
    assert!(foresight(4, 2).metadata().get("deny").is_none());
}

/// The same on the policy's ranking (no macro candidates): a denied
/// alternative is not a candidate at all.
#[test]
fn a_denied_class_is_no_ranked_candidate() {
    let preset = deal(12, &opponent("Grizzly Bears"));
    let plain = |deny: &str| {
        foresight(4, 2)
            .with_macros(false)
            .with_deny(deny.parse().unwrap())
    };
    let (open, _) = denied_game(&preset, Mock::new(steady, creatures), plain(""));
    assert!(!open.is_empty());
    for (deny, keep) in [("pass", true), ("non-pass", false)] {
        let (roots, _) = denied_game(&preset, Mock::new(steady, creatures), plain(deny));
        for (own, alts) in &roots {
            if keep {
                assert!(
                    is_pass(own) || !alts.iter().any(is_pass),
                    "{own:?} {alts:?}"
                );
            } else {
                assert!(alts.iter().all(is_pass), "{own:?} {alts:?}");
            }
        }
    }
}
