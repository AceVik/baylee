//! A plan the model writes once, run by the seat against each question
//! after it, without a call (`docs/protocol/llm-protocol.md` §"Plans"):
//! the fetchland turn of the recorded games in one call, and every reason
//! a plan stops, each proving that nothing of the plan was sent and that
//! the next message says why.

use super::*;
use crate::narrator::tests::{ME, card, golden, in_hand};
use baylee_core::ids::PlayerId;
use baylee_core::mana::ManaColor;
use baylee_engine::choice::{ChoicePrompt, LegalActions, YesNoPrompt};
use baylee_view::{PlayerView, StackItem, TargetingContext};
use std::fmt::Write as _;

/// A priority offering `lands`, the spells `castable` from the pool and
/// `abilities`, over the board's sources and whatever `mana` adds.
fn offer(lands: &[u32], castable: &[u32], abilities: &[(u32, u32)], mana: &[u32]) -> Pending {
    Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            unpaid_abilities: vec![],
            // The boards' spells the pool does not pay for yet, which the
            // engine would cast once paid.
            payable: [50, 51, 53]
                .iter()
                .filter(|s| !castable.contains(s))
                .map(|&s| id(s))
                .collect(),
            cast_ways: vec![],
            spell_increases: vec![],
            spell_reductions: vec![],
            buyback_less: 0,
            activation_increases: vec![],
            can_pass: true,
            lands: lands.iter().map(|&s| id(s)).collect(),
            castable: castable.iter().map(|&s| id(s)).collect(),
            mana_abilities: [21, 22, 23, 30]
                .iter()
                .chain(mana)
                .map(|&s| id(s))
                .collect(),
            abilities: abilities.iter().map(|&(s, i)| (id(s), i)).collect(),
            suspendable: Vec::new(),
            foretellable: Vec::new(),
            unpaid_foretell: vec![],
            unpaid_suspend: vec![],
            restricted_taps: vec![],
            restricted_floating: vec![],
            spell_spending: vec![],
            granted_actions: vec![],
        }),
    }
}

/// The board with Birds of Paradise for the Mountain, so that the Bolt's
/// tap asks a colour, and Lightning Bolt and Verdant Catacombs in hand.
fn fetch_board() -> PlayerView {
    let (mut view, _) = board();
    view.battlefield.retain(|o| o.id != id(23));
    view.battlefield.push(card(23, "Birds of Paradise"));
    view.hand = vec![
        in_hand(50, "Lightning Bolt"),
        in_hand(209, "Verdant Catacombs"),
    ];
    view
}

fn ask(view: &PlayerView, pending: Pending, question: u64) -> Request {
    let mut request = request(view.clone(), pending, empty_log());
    request.question = question;
    request
}

/// The model's answer: a call of `decide` with `input`.
pub(super) fn decides(input: Value) -> Scripted {
    Scripted::ok(claude(&[("toolu_1", "decide", input)]))
}

/// The text of the decision the `n`th call carried.
pub(super) fn told(provider: &Provider0, n: usize) -> String {
    let seen = provider.seen();
    last_user(&seen[n])
        .iter()
        .filter_map(|block| block["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The fetchland turn of 01a10d40 (`docs/protocol/llm-protocol.md`
/// §"Plans"): play the land, crack it, fetch a Swamp from two, cast
/// Lightning Bolt with the tap that asks a colour, name its target ahead,
/// pass. Four calls before plans; one now. The next call is told what
/// ran.
#[tokio::test]
#[allow(clippy::too_many_lines)] // nine questions, in the order the table asks them
async fn a_fetchland_turn_is_one_call() {
    let (base, provider) = stand_in().await;
    provider.script(decides(json!({
        "ask": "q12", "pick": ["a1"],
        "plan": ["activate #209", "choose Swamp", "cast #50 -> P2", "pass"]
    })));
    provider.script(decides(json!({"ask": "q21", "pick": ["p"]})));
    let mind = mind(&base, Provider::Anthropic, |_| {});
    let mut view = fetch_board();
    let decide = |request: Request| {
        let mind = &mind;
        async move { mind.decide(request).await.expect("an answer").action }
    };

    // q12: the model plays the land and writes the plan.
    let first = decide(ask(&view, offer(&[209], &[], &[(31, 0)], &[]), 12)).await;
    assert_eq!(first, PlayerAction::PlayLand { card: id(209) });

    // q13: the land is in play; the plan cracks it.
    view.hand.retain(|c| c.id != id(209));
    view.battlefield.push(card(209, "Verdant Catacombs"));
    let crack = decide(ask(&view, offer(&[], &[], &[(209, 0), (31, 0)], &[]), 13)).await;
    assert_eq!(
        crack,
        PlayerAction::ActivateAbility {
            source: id(209),
            ability_index: 0
        }
    );

    // q14: the land's own ability is on the stack, and the next step
    // answers what it asks: the seat passes for it.
    view.battlefield.retain(|o| o.id != id(209));
    view.seats[0].life = 16;
    let mut ability = card(210, "Verdant Catacombs");
    ability.stack_item = Some(StackItem::Ability {
        source: id(209),
        ability: None,
        text: None,
        rules: None,
        token: None,
    });
    view.stack = vec![ability];
    let waited = decide(ask(&view, offer(&[], &[], &[(31, 0)], &[]), 14)).await;
    assert_eq!(waited, PlayerAction::PassPriority);

    // q15: the search shows two Swamps, one card, and a Forest.
    view.looking_at = vec![card(312, "Swamp"), card(313, "Swamp"), card(314, "Forest")];
    let search = Pending::ChooseCards {
        player: ME,
        options: vec![id(312), id(313), id(314)],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::SearchLibrary,
        total: None,
    };
    let chose = decide(ask(&view, search, 15)).await;
    assert_eq!(
        chose,
        PlayerAction::ChooseObjects {
            objects: vec![id(312)]
        }
    );

    // q16: the Swamp is in; the Bolt is cast by tapping the Birds for red.
    view.looking_at.clear();
    view.stack.clear();
    view.battlefield.push(card(312, "Swamp"));
    let tap = decide(ask(&view, offer(&[], &[], &[(23, 0), (31, 0)], &[312]), 16)).await;
    assert!(
        matches!(
            tap,
            PlayerAction::ActivateManaAbility { source }
                | PlayerAction::ActivateAbility { source, .. } if source == id(23)
        ),
        "{tap:?}"
    );

    // q17: the Birds ask which colour: the tap's.
    let colour = Pending::ChooseColor {
        player: ME,
        options: vec![
            ManaColor::White,
            ManaColor::Blue,
            ManaColor::Black,
            ManaColor::Red,
            ManaColor::Green,
        ],
    };
    let red = decide(ask(&view, colour, 17)).await;
    assert_eq!(red, PlayerAction::ChooseColor(ManaColor::Red));

    // q18: the red is floating; the cast goes out.
    view.seats[0].mana_pool.red = 1;
    let cast = decide(ask(
        &view,
        offer(&[], &[50], &[(23, 0), (31, 0)], &[312]),
        18,
    ))
    .await;
    assert_eq!(cast, PlayerAction::CastSpell { card: id(50) });

    // q19: the target named ahead.
    view.seats[0].mana_pool.red = 0;
    view.hand.clear();
    let mut bolt = card(50, "Lightning Bolt");
    bolt.stack_item = Some(StackItem::Spell);
    view.stack = vec![bolt.clone()];
    view.targeting = Some(TargetingContext {
        source: bolt,
        text: None,
        whole_spell: true,
        second: false,
        batch_count: 1,
        side: None,
    });
    let targets = Pending::ChooseTargets {
        player: ME,
        options: vec![id(30), id(31), id(45), id(46)],
        player_options: vec![ME, THEM],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    };
    let aimed = decide(ask(&view, targets, 19)).await;
    assert_eq!(
        aimed,
        PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: vec![THEM]
        }
    );

    // q20: the Bolt on the stack; the last step passes.
    view.targeting = None;
    let passed = decide(ask(&view, offer(&[], &[], &[(23, 0), (31, 0)], &[312]), 20)).await;
    assert_eq!(passed, PlayerAction::PassPriority);
    assert_eq!(provider.seen().len(), 1, "eight questions, one call");

    // q21: the Bolt resolved; the model is asked, and told what ran.
    view.stack.clear();
    let next = decide(ask(&view, offer(&[], &[], &[(23, 0), (31, 0)], &[312]), 21)).await;
    assert_eq!(next, PlayerAction::PassPriority);
    assert_eq!(provider.seen().len(), 2);
    let text = told(&provider, 1);
    assert!(
        text.contains(
            "Plan q12 ran: activate #209 · passed 1 window · choose Swamp · cast #50 -> P2 · pass."
        ),
        "{text}"
    );
}

/// One way a plan stops: what the seat is asked after the model wrote
/// `["activate #209", "choose Swamp"]` at q12.
struct Fault {
    name: &'static str,
    view: PlayerView,
    pending: Pending,
    /// What the model answers the question then.
    answer: &'static str,
}

/// Every reason a plan stops (§"Plans"): the model is called at once, the
/// plan sends nothing, and the message names the step and the reason in
/// the report's words (`golden/plan_report.txt`). A stale id is refused,
/// never mapped to whatever holds its slot now.
#[tokio::test]
async fn a_plan_stops_and_asks_at_anything_it_does_not_answer_exactly() {
    let mut view = fetch_board();
    view.hand.retain(|c| c.id != id(209));
    view.battlefield.push(card(209, "Verdant Catacombs"));
    let cracking = offer(&[], &[], &[(209, 0), (31, 0)], &[]);
    let with = |change: &dyn Fn(&mut PlayerView)| {
        let mut view = view.clone();
        change(&mut view);
        view
    };
    let faults = [
        Fault {
            name: "another kind of question",
            view: view.clone(),
            pending: Pending::YesNo {
                player: ME,
                prompt: YesNoPrompt::PayLifeOrEnterTapped { amount: 2 },
                source: None,
            },
            answer: "no",
        },
        Fault {
            name: "a stale id",
            view: with(&|v| v.battlefield.retain(|o| o.id != id(209))),
            pending: offer(&[], &[], &[(31, 0)], &[]),
            answer: "p",
        },
        Fault {
            name: "an opponent's spell",
            view: with(&|v| {
                let mut counter = card(61, "Counterspell");
                counter.controller = THEM;
                counter.stack_item = Some(StackItem::Spell);
                v.stack = vec![counter];
            }),
            pending: cracking.clone(),
            answer: "p",
        },
        Fault {
            name: "a payment owed",
            view: with(&|v| {
                v.owed = Some(baylee_core::mana::ManaPayment::Fixed(
                    "{1}".parse().expect("a cost"),
                ));
                v.awaiting = Some(ME);
            }),
            pending: cracking.clone(),
            answer: "p",
        },
        Fault {
            name: "the turn's end",
            view: with(&|v| v.turn = 8),
            pending: cracking.clone(),
            answer: "p",
        },
    ];
    let mut report = String::new();
    for fault in faults {
        let (base, provider) = stand_in().await;
        provider.script(decides(json!({
            "ask": "q12", "pick": ["a1"], "plan": ["activate #209", "choose Swamp"]
        })));
        let mind = mind(&base, Provider::Anthropic, |_| {});
        let first = mind
            .decide(ask(&fetch_board(), offer(&[209], &[], &[(31, 0)], &[]), 12))
            .await
            .expect("the first answer");
        assert_eq!(first.action, PlayerAction::PlayLand { card: id(209) });
        provider.script(decides(json!({"ask": "q13", "pick": [fault.answer]})));
        let request = ask(&fault.view, fault.pending, 13);
        let answer = mind.decide(request).await.expect("the model's answer");
        assert_eq!(
            provider.seen().len(),
            2,
            "{}: the model is asked",
            fault.name
        );
        assert!(
            !answer
                .note
                .as_deref()
                .unwrap_or_default()
                .contains("\"plan\""),
            "{}: the plan sent nothing",
            fault.name
        );
        let text = told(&provider, 1);
        let line = text
            .lines()
            .find(|l| l.starts_with("Plan q12"))
            .unwrap_or_else(|| panic!("{}: no report in\n{text}", fault.name));
        assert!(line.contains("at step 1 (activate #209)"), "{line}");
        let _ = writeln!(report, "{}: {line}", fault.name);
    }
    golden("plan_report.txt", &report);
}

/// A step the table refuses ends the plan: the next message says which
/// and why, and the model answers the question again.
#[tokio::test]
async fn a_refused_step_ends_the_plan_and_says_so() {
    let (base, provider) = stand_in().await;
    provider.script(decides(json!({
        "ask": "q12", "pick": ["a1"], "plan": ["activate #209", "choose Swamp"]
    })));
    provider.script(decides(json!({"ask": "q13", "pick": ["p"]})));
    let mind = mind(&base, Provider::Anthropic, |_| {});
    let mut view = fetch_board();
    mind.decide(ask(&view, offer(&[209], &[], &[(31, 0)], &[]), 12))
        .await
        .expect("the first answer");
    view.hand.retain(|c| c.id != id(209));
    view.battlefield.push(card(209, "Verdant Catacombs"));
    let cracking = offer(&[], &[], &[(209, 0), (31, 0)], &[]);
    let crack = mind
        .decide(ask(&view, cracking.clone(), 13))
        .await
        .expect("the plan's step");
    assert_eq!(provider.seen().len(), 1);
    let mut again = ask(&view, cracking, 13);
    again.retry = Some(Refusal {
        answer: crack.action,
        reason: "TEST-refused".into(),
        by: RefusedBy::Table,
    });
    let answer = mind.decide(again).await.expect("the model's answer");
    assert_eq!(answer.action, PlayerAction::PassPriority);
    let text = told(&provider, 1);
    assert!(
        text.contains("Plan q12 stopped at step 1 (activate #209): the table refused it")
            && text.contains("TEST-refused"),
        "{text}"
    );
}

/// A sorcery the plan casts after its attack waits for the second main
/// phase: the seat passes the combat windows toward it without a call,
/// and casts it there (Argon v Astra: an attack and Towering Indrik
/// after it woke the model in the attackers, blockers and damage steps).
#[tokio::test]
async fn a_sorcery_after_combat_waits_for_the_second_main_phase() {
    let (base, provider) = stand_in().await;
    provider.script(decides(json!({
        "ask": "q12", "pick": ["p"], "plan": ["cast #53"]
    })));
    let mind = mind(&base, Provider::Anthropic, |_| {});
    let (mut view, _) = board();
    let first = mind
        .decide(ask(&view, offer(&[52], &[], &[(31, 0)], &[]), 12))
        .await
        .expect("the first answer");
    assert_eq!(first.action, PlayerAction::PassPriority);

    for (question, step) in [
        (13, baylee_view::Step::DeclareAttackers),
        (14, baylee_view::Step::DeclareBlockers),
        (15, baylee_view::Step::CombatDamage),
    ] {
        view.phase = baylee_view::Phase::Combat;
        view.step = step;
        let answer = mind
            .decide(ask(&view, offer(&[], &[50], &[(31, 0)], &[]), question))
            .await
            .expect("a pass");
        assert_eq!(answer.action, PlayerAction::PassPriority, "{step:?}");
        assert_eq!(provider.seen().len(), 1, "{step:?}: the model is not asked");
    }

    view.phase = baylee_view::Phase::SecondMain;
    view.step = baylee_view::Step::Main;
    let cast = mind
        .decide(ask(&view, offer(&[], &[], &[(31, 0)], &[]), 16))
        .await
        .unwrap_or_else(|e| {
            panic!(
                "the cast: {e:?}\n{}",
                told(&provider, provider.seen().len() - 1)
            )
        });
    // The plan taps for it, then casts it.
    assert!(
        matches!(
            cast.action,
            PlayerAction::ActivateManaAbility { .. } | PlayerAction::CastSpell { .. }
        ),
        "{:?}",
        cast.action
    );
    assert_eq!(provider.seen().len(), 1, "the plan casts it");
}

/// An attack with nothing to declare is declared by the standing orders
/// while a plan runs, and never reaches the mind (`wake::WakeFilter::judge`;
/// Carbon b7, segment 3, attempt 8, q207). The plan's `attack none` is then
/// counted as done at the next priority, in the declare attackers step, and
/// its `pass` answers that priority without a call.
#[tokio::test]
async fn an_attack_none_the_orders_declared_is_done_and_the_plan_goes_on() {
    let (base, provider) = stand_in().await;
    provider.script(decides(json!({
        "ask": "q12", "pick": ["p"], "plan": ["attack none", "pass"]
    })));
    let mind = mind(&base, Provider::Anthropic, |_| {});
    let (mut view, _) = board();
    let first = mind
        .decide(ask(&view, offer(&[52], &[], &[(31, 0)], &[]), 12))
        .await
        .expect("the first answer");
    assert_eq!(first.action, PlayerAction::PassPriority);

    view.phase = baylee_view::Phase::Combat;
    view.step = baylee_view::Step::CombatBegin;
    let toward = mind
        .decide(ask(&view, offer(&[], &[], &[(31, 0)], &[]), 13))
        .await
        .expect("a pass toward the attack");
    assert_eq!(toward.action, PlayerAction::PassPriority);

    // q14, the empty attack, is the standing orders' and not the mind's.
    view.step = baylee_view::Step::DeclareAttackers;
    let after = mind
        .decide(ask(&view, offer(&[], &[], &[(31, 0)], &[]), 15))
        .await
        .expect("the plan's pass");
    assert_eq!(after.action, PlayerAction::PassPriority);
    assert_eq!(after.planned, 0, "both steps ran");
    assert_eq!(provider.seen().len(), 1, "the model is asked once");
}

#[tokio::test]
async fn the_forced_action_interrupts_a_planned_pass_and_the_prompt_names_what_lapses() {
    use baylee_cards_dsl::{SpecialActionCost, SpecialActionTiming};
    use baylee_core::ids::{DamageSourceRef, GrantedActionId};
    use baylee_engine::choice::{GrantedActionKind, GrantedActionOffer};
    let (base, provider) = stand_in().await;
    provider.script(decides(
        json!({"ask": "q12", "pick": ["p"], "plan": ["pass"]}),
    ));
    provider.script(decides(json!({"ask": "q13", "pick": ["p"]})));
    let mind = mind(&base, Provider::Anthropic, |_| {});
    let (view, _) = board();
    let mut pending = offer(&[], &[], &[(31, 0)], &[]);
    let first = mind.decide(ask(&view, pending.clone(), 12)).await.unwrap();
    assert_eq!(first.planned, 1);
    let Pending::Priority { legal, .. } = &mut pending else {
        unreachable!()
    };
    let choice = DamageSourceRef {
        object: id(31),
        version: 0,
    };
    legal.granted_actions.push(GrantedActionOffer {
        id: GrantedActionId::new(1 << 63),
        source: choice,
        ability: None,
        timing: SpecialActionTiming::Priority,
        cost: SpecialActionCost::Mana(baylee_core::mana::ManaCost::ZERO),
        effect: GrantedActionKind::ForcedTraitor {
            choice,
            counter: false,
        },
    });
    let second = mind.decide(ask(&view, pending, 13)).await.unwrap();
    assert_eq!(second.planned, 0);
    assert_eq!(provider.seen().len(), 2);
    let prompt = told(&provider, 1);
    assert!(prompt.contains("Passing priority forfeits it"), "{prompt}");
}

/// A land the plan plays waits for the main phase: written in the upkeep
/// (or at the mulligan), it passes the draw step without a call and plays
/// in the first main phase (Argon v Astra: "play #44" woke the model in
/// turn 1's upkeep).
#[tokio::test]
async fn a_land_written_before_the_main_phase_waits_for_it() {
    let (base, provider) = stand_in().await;
    provider.script(decides(json!({
        "ask": "q12", "pick": ["p"], "plan": ["play #52"]
    })));
    let mind = mind(&base, Provider::Anthropic, |_| {});
    let (mut view, _) = board();
    view.phase = baylee_view::Phase::Beginning;
    view.step = baylee_view::Step::Upkeep;
    let first = mind
        .decide(ask(&view, offer(&[], &[], &[(31, 0)], &[]), 12))
        .await
        .expect("the first answer");
    assert_eq!(first.action, PlayerAction::PassPriority);

    view.step = baylee_view::Step::Draw;
    let draw = mind
        .decide(ask(&view, offer(&[], &[], &[(31, 0)], &[]), 13))
        .await
        .expect("a pass");
    assert_eq!(draw.action, PlayerAction::PassPriority);
    assert_eq!(
        provider.seen().len(),
        1,
        "the draw step is passed without a call"
    );

    view.phase = baylee_view::Phase::FirstMain;
    view.step = baylee_view::Step::Main;
    let land = mind
        .decide(ask(&view, offer(&[52], &[], &[(31, 0)], &[]), 14))
        .await
        .expect("the land");
    assert_eq!(land.action, PlayerAction::PlayLand { card: id(52) });
    assert_eq!(provider.seen().len(), 1, "the plan played it");
}

/// A cast the plan names after another waits for the first to resolve:
/// with only the seat's own spell on the stack the seat passes for it, and
/// casts the second once the stack is empty, without a call. Before 28 Nov
/// 2026 the second cast went out in response to the first ("cast #13 ·
/// cast #42 -> #83": Slickshot Show-Off was still a spell when Burst
/// Lightning was cast, and missed its trigger in ten ranked games).
#[tokio::test]
async fn a_cast_after_a_cast_waits_for_the_first_to_resolve() {
    let (base, provider) = stand_in().await;
    provider.script(decides(json!({
        "ask": "q12", "pick": ["a1"], "plan": ["cast #53", "cast #50 -> P2"]
    })));
    let mind = mind(&base, Provider::Anthropic, |_| {});
    let (mut view, _) = board();
    let first = mind
        .decide(ask(&view, offer(&[52], &[], &[(31, 0)], &[]), 12))
        .await
        .expect("the first answer");
    assert_eq!(first.action, PlayerAction::PlayLand { card: id(52) });

    // q13: the land is in; the plan casts Rampant Growth.
    view.hand.retain(|c| c.id != id(52));
    view.battlefield.push(card(52, "Mountain"));
    let growth = mind
        .decide(ask(&view, offer(&[], &[53, 50], &[(31, 0)], &[]), 13))
        .await
        .expect("the first cast");
    assert_eq!(growth.action, PlayerAction::CastSpell { card: id(53) });

    // q14: Rampant Growth is on the stack, and Lightning Bolt could be
    // cast in response; the seat passes so that the Growth resolves first.
    view.hand.retain(|c| c.id != id(53));
    let mut spell = card(53, "Rampant Growth");
    spell.stack_item = Some(StackItem::Spell);
    view.stack = vec![spell];
    let waited = mind
        .decide(ask(&view, offer(&[], &[50], &[(31, 0)], &[]), 14))
        .await
        .expect("a pass");
    assert_eq!(
        waited.action,
        PlayerAction::PassPriority,
        "the Bolt waits for the Growth"
    );
    assert_eq!(provider.seen().len(), 1, "the model is not asked");

    // q15: the Growth resolved; the Bolt goes out.
    view.stack.clear();
    let bolt = mind
        .decide(ask(&view, offer(&[], &[50], &[(31, 0)], &[]), 15))
        .await
        .expect("the second cast");
    assert_eq!(bolt.action, PlayerAction::CastSpell { card: id(50) });
    assert_eq!(provider.seen().len(), 1, "the plan cast it");
}

/// C54: Walking Ballista's ability numbering stays stable across floating mana
/// changes so `activate #<ballista>:1` always maps to ability 0 (`{4}: +1/+1`)
/// and never flips onto ability 1 (remove counter -> 1 damage).
#[tokio::test]
#[allow(clippy::too_many_lines)]
async fn walking_ballista_ability_numbers_stay_stable_across_floating_mana_change() {
    let (base, provider) = stand_in().await;
    // q12: play land #52 and queue activating Walking Ballista's {4} ability (#138:1).
    provider.script(decides(json!({
        "ask": "q12", "pick": ["a1"], "plan": ["activate #138:1"]
    })));
    let mind = mind(&base, Provider::Anthropic, |_| {});
    let (mut view, _) = board();
    view.battlefield.push(card(138, "Walking Ballista"));
    // Need 4 untapped lands so `{4}` is reachable at q12.
    view.battlefield.push(card(24, "Forest"));
    view.battlefield.push(card(25, "Forest"));
    let unpaid_ballista = vec![(id(138), 0, baylee_core::mana!("{4}"))];
    // q12: ability 1 (remove counter) is in legal.abilities, ability 0 ({4}) is in unpaid_abilities.
    let q12_legal = Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            can_pass: true,
            lands: vec![id(52)],
            mana_abilities: vec![id(21), id(22), id(23), id(24), id(25)],
            abilities: vec![(id(138), 1)],
            unpaid_abilities: unpaid_ballista,
            ..Default::default()
        }),
    };
    let first = mind
        .decide(ask(&view, q12_legal, 12))
        .await
        .expect("q12 decision");
    assert_eq!(first.action, PlayerAction::PlayLand { card: id(52) });
    let q12_prompt = told(&provider, 0);
    // Ability 0 ({4}: +1/+1) must be (number 1), ability 1 (damage) must be (number 2).
    let add_counter_line = q12_prompt
        .lines()
        .find(|l| l.contains("Walking Ballista #138") && l.contains("Put a +1/+1"))
        .unwrap_or_else(|| {
            panic!(
                "missing +1/+1 ability line:
{q12_prompt}"
            )
        });
    let damage_line = q12_prompt
        .lines()
        .find(|l| l.contains("Walking Ballista #138") && l.contains("1 damage"))
        .unwrap_or_else(|| {
            panic!(
                "missing damage ability line:
{q12_prompt}"
            )
        });
    assert!(
        add_counter_line.contains("(number 1)"),
        "expected +1/+1 to be number 1: {add_counter_line}"
    );
    assert!(
        damage_line.contains("(number 2)"),
        "expected damage to be number 2: {damage_line}"
    );

    // q13: {4} now floats so BOTH ability 0 and ability 1 are in legal.abilities.
    view.seats[0].mana_pool.colorless = 4;
    let q13_legal = Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            can_pass: true,
            abilities: vec![(id(138), 0), (id(138), 1)],
            ..Default::default()
        }),
    };
    let second = mind
        .decide(ask(&view, q13_legal, 13))
        .await
        .expect("q13 planned activation");
    assert_eq!(
        second.action,
        PlayerAction::ActivateAbility {
            source: id(138),
            ability_index: 0,
        },
        "activate #138:1 must still invoke ability_index 0, not 1"
    );
    assert_eq!(provider.seen().len(), 1, "ran from plan without re-asking");

    // Also verify that if only ability 1 is offered (no mana to pay {4}),
    // `activate #138:1` stops instead of misfiring ability 1!
    provider.script(decides(json!({
        "ask": "q14", "pick": ["a1"], "plan": ["activate #138:1"]
    })));
    provider.script(decides(json!({
        "ask": "q15", "pick": ["p"]
    })));
    view.seats[0].mana_pool.colorless = 0;
    let q14_legal = Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            can_pass: true,
            lands: vec![id(52)],
            abilities: vec![(id(138), 1)],
            ..Default::default()
        }),
    };
    let _ = mind.decide(ask(&view, q14_legal, 14)).await.unwrap();
    let q15_legal = Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            can_pass: true,
            abilities: vec![(id(138), 1)],
            ..Default::default()
        }),
    };
    let stopped = mind.decide(ask(&view, q15_legal, 15)).await.unwrap();
    assert_eq!(
        stopped.action,
        PlayerAction::PassPriority,
        "must stop and ask model instead of invoking ability 1 when ability 0 is unoffered"
    );
    assert_eq!(provider.seen().len(), 3, "model was asked when :1 vanished");
}

/// C66: Pre-named targets for a multi-clause spell (Bite Down: target creature
/// you control, then target creature or planeswalker you don't control) are
/// consumed in order across both sequential `Pending::ChooseTargets` prompts
/// via both `then.targets` and a plan (`cast #80 -> #90, #48`).
#[tokio::test]
#[allow(clippy::too_many_lines)]
async fn bite_down_pre_named_targets_split_across_sequential_target_prompts() {
    for via_plan in [false, true] {
        let (base, provider) = stand_in().await;
        if via_plan {
            provider.script(decides(json!({
                "ask": "q12", "pick": ["a1"], "plan": ["cast #80 -> #90, #48"]
            })));
        } else {
            provider.script(decides(json!({
                "ask": "q12", "pick": ["a2"], "then": {"targets": ["#90", "#48"]}
            })));
        }
        let mind = mind(&base, Provider::Anthropic, |_| {});
        let (mut view, _) = board();
        view.hand.push(baylee_view::HandObject {
            id: id(80),
            card: crate::narrator::tests::identity("Bite Down"),
            name: "Bite Down".into(),
            mana_value: 2,
            colors: baylee_core::color::ColorSet::of(baylee_core::color::Color::Green),
            types: baylee_core::types::TypeSet::INSTANT,
            commander: false,
        });
        view.battlefield.push(card(90, "Grizzly Bears"));
        view.battlefield.push(card(96, "Llanowar Elves"));
        let mut opp_creature = card(48, "Serra Angel");
        opp_creature.controller = THEM;
        opp_creature.owner = THEM;
        view.battlefield.push(opp_creature);

        let q12_legal = Pending::Priority {
            player: ME,
            legal: Box::new(LegalActions {
                can_pass: true,
                lands: vec![id(52)],
                castable: vec![id(80)],
                ..Default::default()
            }),
        };
        let first = mind.decide(ask(&view, q12_legal, 12)).await.unwrap();
        if via_plan {
            assert_eq!(first.action, PlayerAction::PlayLand { card: id(52) });
            // q13: plan casts Bite Down with hint [#90, #48].
            let q13_legal = Pending::Priority {
                player: ME,
                legal: Box::new(LegalActions {
                    can_pass: true,
                    castable: vec![id(80)],
                    ..Default::default()
                }),
            };
            let cast = mind.decide(ask(&view, q13_legal, 13)).await.unwrap();
            assert_eq!(cast.action, PlayerAction::CastSpell { card: id(80) });
        } else {
            assert_eq!(first.action, PlayerAction::CastSpell { card: id(80) });
        }

        // First target prompt (`targeting.second = false`): creature you control (#96, #90).
        let mut t1_view = view.clone();
        t1_view.targeting = Some(baylee_view::TargetingContext {
            source: card(80, "Bite Down"),
            text: None,
            whole_spell: true,
            second: false,
            batch_count: 1,
            side: None,
        });
        let t1 = mind
            .decide(ask(
                &t1_view,
                Pending::ChooseTargets {
                    player: ME,
                    options: vec![id(96), id(90)],
                    player_options: Vec::new(),
                    min: 1,
                    max: 1,
                    reason: baylee_engine::choice::TargetPrompt::Targets,
                },
                14,
            ))
            .await
            .unwrap();
        assert_eq!(
            t1.action,
            PlayerAction::ChooseTargets {
                objects: vec![id(90)],
                players: Vec::new(),
            },
            "first target prompt should consume #90 (via_plan={via_plan})"
        );

        // Second target prompt (`targeting.second = true`): opponent's creature (#48).
        let mut t2_view = view.clone();
        t2_view.targeting = Some(baylee_view::TargetingContext {
            source: card(80, "Bite Down"),
            text: None,
            whole_spell: true,
            second: true,
            batch_count: 1,
            side: None,
        });
        let t2 = mind
            .decide(ask(
                &t2_view,
                Pending::ChooseTargets {
                    player: ME,
                    options: vec![id(48)],
                    player_options: Vec::new(),
                    min: 1,
                    max: 1,
                    reason: baylee_engine::choice::TargetPrompt::Targets,
                },
                15,
            ))
            .await
            .unwrap();
        assert_eq!(
            t2.action,
            PlayerAction::ChooseTargets {
                objects: vec![id(48)],
                players: Vec::new(),
            },
            "second target prompt should consume #48 (via_plan={via_plan})"
        );
        assert_eq!(
            provider.seen().len(),
            1,
            "both target prompts should be answered from the hint without asking the model"
        );
    }
}

/// "For each opponent, … up to one target creature that player controls"
/// asks once for each opponent. The targets named with the cast are taken as
/// each question comes, whatever their order, an opponent none was named for
/// is declined, and the question tells the model whom it is about.
#[tokio::test]
async fn targets_named_for_each_opponent_answer_each_question() {
    let third = PlayerId::new(2);
    let last = PlayerId::new(3);
    let (base, provider) = stand_in().await;
    provider.script(decides(json!({
        "ask": "q12", "pick": ["a2"], "then": {"targets": ["#49", "#48"]}
    })));
    let mind = mind(&base, Provider::Anthropic, |_| {});
    let (mut view, _) = board();
    view.hand
        .push(crate::narrator::tests::in_hand(80, "Mass Mutiny"));
    for (slot, player) in [(48, THEM), (49, last), (50, third)] {
        let mut creature = card(slot, "Grizzly Bears");
        creature.controller = player;
        creature.owner = player;
        view.battlefield.push(creature);
    }
    let legal = Pending::Priority {
        player: ME,
        legal: Box::new(LegalActions {
            can_pass: true,
            lands: vec![id(52)],
            castable: vec![id(80)],
            ..Default::default()
        }),
    };
    let cast = mind.decide(ask(&view, legal, 12)).await.unwrap();
    assert_eq!(cast.action, PlayerAction::CastSpell { card: id(80) });
    view.targeting = Some(baylee_view::TargetingContext {
        source: card(80, "Mass Mutiny"),
        text: None,
        whole_spell: true,
        second: false,
        batch_count: 1,
        side: None,
    });
    for (n, (option, takes)) in [(48, true), (50, false), (49, true)]
        .into_iter()
        .enumerate()
    {
        let pending = Pending::ChooseTargets {
            player: ME,
            options: vec![id(option)],
            player_options: Vec::new(),
            min: 0,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let number = 13 + u32::try_from(n).unwrap();
        let request = ask(&view, pending, number.into());
        let menu = crate::narrator::Narrator::new(&request.context).wake(&request, &[], None);
        assert!(
            menu.text.contains("This is the question about P"),
            "{}",
            menu.text
        );
        let answer = mind.decide(request).await.unwrap();
        assert_eq!(
            answer.action,
            PlayerAction::ChooseTargets {
                objects: takes.then(|| id(option)).into_iter().collect(),
                players: Vec::new(),
            },
            "#{option}"
        );
    }
    assert_eq!(provider.seen().len(), 1, "the model was asked once");
}
