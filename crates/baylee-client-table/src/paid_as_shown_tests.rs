//! What a click lights is what is paid (owner, 17.12.2026): a card reached by
//! tapping is cast first and paid in the window its cast opens, and that
//! window paid a plan of its own, so other lands were tapped than the ones
//! lit. Every scene here is a real engine table driven through the click,
//! the Pay and the frame loop's own steps.
use super::*;
use crate::activation_payment_tests::table_holding;
use crate::modesheet_tests::{cast, sync};
use baylee_ai::mana::Engine as ManaEngine;
use baylee_ai::mana::model::{Model, contrary};
use baylee_client_core::manaplan::Plan;
use baylee_engine::choice::{Pending, PlayerAction, YesNoPrompt};
use baylee_engine::engine::Engine;
use baylee_gamehost::RegistryLookup;

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

/// The hand card named `name`.
fn in_hand(duel: &Duel, name: &str) -> ObjectId {
    duel.view
        .as_ref()
        .and_then(|view| view.hand.iter().find(|card| card.name == name))
        .unwrap_or_else(|| panic!("no {name} in hand"))
        .id
}

/// The permanents of seat 0 that are tapped, as its view shows them.
fn tapped(duel: &Duel) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = duel.view.as_ref().map_or_else(Vec::new, |view| {
        view.battlefield_of(ME)
            .filter(|o| o.status.is_tapped())
            .map(|o| o.id)
            .collect()
    });
    ids.sort_unstable();
    ids
}

/// The permanents a plan taps, sorted.
fn sources(plan: &Plan) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = plan.steps.iter().map(|step| step.source).collect();
    ids.sort_unstable();
    ids
}

/// The plan the armed deed lights.
fn armed_plan(duel: &Duel) -> Plan {
    match &duel.armed {
        Some(Armed {
            deed: Deed::Run { plan, .. },
            ..
        }) => plan.clone(),
        other => panic!("a payment is armed, got {other:?}"),
    }
}

/// Runs the Pay as the frame loop does, answering the cast's own questions
/// (an X, a kicker, a target: the player's) with `answer`, until nothing
/// more is sent: the spell on the stack, or a window waiting for its Pay.
fn pay(
    duel: &mut Duel,
    engine: &mut Engine<RegistryLookup>,
    answer: &dyn Fn(&Pending) -> Option<PlayerAction>,
) {
    for _ in 0..40 {
        take_the_chosen_cast_mode(duel);
        if duel.outbox.is_empty() && duel.mana_run.is_some() {
            advance_mana_run(duel);
        }
        let sent = std::mem::take(&mut duel.outbox);
        if sent.is_empty() {
            let Some(action) = answer(engine.pending()) else {
                return;
            };
            engine.apply(ME, action).expect("the cast's own answer");
        }
        for action in sent {
            engine
                .apply(ME, action)
                .expect("an action the engine offered");
        }
        sync(duel, engine);
    }
    panic!("the payment did not settle");
}

/// The answers of a cast with an X of `x`, a kicker said yes to, and the
/// opponent as its target.
fn answers(x: u32) -> impl Fn(&Pending) -> Option<PlayerAction> {
    move |pending| match pending {
        Pending::ChooseNumber { .. } => Some(PlayerAction::ChooseNumber(x)),
        Pending::YesNo {
            prompt: YesNoPrompt::Kicker,
            ..
        } => Some(PlayerAction::YesNo(true)),
        Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: vec![THEM],
        }),
        _ => None,
    }
}

/// Puts the built-in Mana-AI back when dropped.
struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        mana_ai::install(ManaEngine::embedded());
    }
}

/// The Mana-AI's plan is the one lit (a model that contradicts the planner,
/// so the two differ), and the window the cast opens pays exactly those
/// sources. In 0.4.1 the window planned anew with the planner and paid its
/// Forest where the click had lit the Snow-Covered one.
#[test]
fn the_window_pays_the_mana_ais_plan_the_click_lit() {
    let _serial = crate::mana_ai_tests::engine_serial();
    let _restore = Restore;
    mana_ai::install(ManaEngine::with(Model::unverified(&contrary(16))));
    let mut engine = table_holding(&["Forest", "Snow-Covered Forest"], &[], &["Wild Nacatl"]);
    let mut duel = Duel {
        mana_format: Some(baylee_core::preset::FormatId::Commander as u8),
        ..Duel::default()
    };
    sync(&mut duel, &engine);
    let nacatl = in_hand(&duel, "Wild Nacatl");
    let planner = crate::mana_for(&duel, nacatl).expect("the planner pays {G}");
    input::activate_card(&mut duel, nacatl);
    let lit = armed_plan(&duel);
    assert_ne!(
        sources(&lit),
        sources(&planner),
        "the model must contradict the planner, or this proves nothing"
    );
    input::fire_armed(&mut duel);
    cast(&mut duel, &mut engine);
    assert_eq!(duel.last_error, None);
    assert!(
        duel.view
            .as_ref()
            .is_some_and(|view| view.stack.iter().any(|o| o.name == "Wild Nacatl")),
        "the Nacatl is cast"
    );
    assert_eq!(tapped(&duel), sources(&lit), "the lit Forest paid");
}

/// The Mana-AI asks no mana for a Phyrexian symbol, so its own pick for
/// Dismember (`{1}{B/P}{B/P}`) was one land, with 4 life for the rest, beside
/// lands that pay all of it. Whatever the model prefers, the click lights the
/// mana for every symbol the lands have it for.
#[test]
fn the_mana_ai_leaves_no_symbol_to_life_that_a_land_pays() {
    let _serial = crate::mana_ai_tests::engine_serial();
    let _restore = Restore;
    for model in [None, Some(contrary(16))] {
        mana_ai::install(model.map_or_else(ManaEngine::embedded, |model| {
            ManaEngine::with(Model::unverified(&model))
        }));
        for (lands, taps) in [
            (&["Swamp", "Swamp", "Mountain"][..], 3),
            (&["Swamp", "Mountain"][..], 2),
            (&["Mountain", "Mountain"][..], 1),
        ] {
            let engine = table_holding(lands, &["Grizzly Bears"], &["Dismember"]);
            let mut duel = Duel {
                mana_format: Some(baylee_core::preset::FormatId::Commander as u8),
                ..Duel::default()
            };
            sync(&mut duel, &engine);
            let dismember = in_hand(&duel, "Dismember");
            input::activate_card(&mut duel, dismember);
            assert_eq!(armed_plan(&duel).taps(), taps, "{lands:?}");
        }
    }
}

/// An X announced after the click: the click lit one Mountain for Blaze at
/// X 0; the window then owes `{2}{R}`. Its plan, the lit Mountain and two
/// more, is lit and waits for the player's Pay, and that Pay taps exactly
/// it. Before, the window planned and paid in one breath.
#[test]
fn an_x_chosen_after_the_click_is_lit_before_it_is_paid() {
    let mut engine = table_holding(&["Mountain"; 4], &[], &["Blaze"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let blaze = in_hand(&duel, "Blaze");
    input::activate_card(&mut duel, blaze);
    let lit = armed_plan(&duel);
    assert_eq!(lit.taps(), 1, "X is 0 at the click");
    input::fire_armed(&mut duel);
    pay(&mut duel, &mut engine, &answers(2));
    the_window_waits_with_its_plan_lit(&mut duel, &mut engine, &lit, 3, "Blaze");
}

/// A kicker said yes to after the click: Burst Lightning was lit for its
/// `{R}`, the window owes `{4}{R}`; its plan is lit and waits for the Pay.
#[test]
fn a_kicker_paid_after_the_click_is_lit_before_it_is_paid() {
    let mut engine = table_holding(&["Mountain"; 5], &[], &["Burst Lightning"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let burst = in_hand(&duel, "Burst Lightning");
    input::activate_card(&mut duel, burst);
    let lit = armed_plan(&duel);
    assert_eq!(lit.taps(), 1, "the click pays the unkicked {{R}}");
    input::fire_armed(&mut duel);
    pay(&mut duel, &mut engine, &answers(0));
    the_window_waits_with_its_plan_lit(&mut duel, &mut engine, &lit, 5, "Burst Lightning");
}

/// The window owes more than `lit` paid: nothing is tapped, its plan of
/// `taps` taps holds every tap `lit` showed and is what the table lights,
/// and the player's Pay taps exactly it and casts `name`.
fn the_window_waits_with_its_plan_lit(
    duel: &mut Duel,
    engine: &mut Engine<RegistryLookup>,
    lit: &Plan,
    taps: usize,
    name: &str,
) {
    assert!(duel.paying(), "the window is open: {:?}", engine.pending());
    assert!(tapped(duel).is_empty(), "nothing is tapped unseen");
    let plan = duel.owed_plan.clone().expect("the window has a plan");
    assert_eq!(plan.taps(), taps, "{plan:?}");
    for step in &lit.steps {
        assert!(
            plan.steps.iter().any(|s| s.source == step.source),
            "the lit tap stays in the window's plan"
        );
    }
    let Proposing::Paying {
        plan: Some(drawn), ..
    } = duel.proposing()
    else {
        panic!("the window's plan is lit");
    };
    assert_eq!(drawn, &plan, "what is lit is the window's plan");
    duel.confirm_payment();
    for action in std::mem::take(&mut duel.outbox) {
        engine.apply(ME, action).expect("the Pay");
    }
    sync(duel, engine);
    assert_eq!(duel.last_error, None);
    assert!(
        duel.view
            .as_ref()
            .is_some_and(|view| view.stack.iter().any(|o| o.name == name)),
        "{name} is cast: {:?}",
        engine.pending()
    );
    assert_eq!(tapped(duel), sources(&plan), "the Pay tapped what was lit");
}

/// A price the client read differently from the engine, mended where it is
/// read: Eaten Alive with no creature of its caster's to sacrifice owes its
/// other branch, `{3}{B}` more (CR 118.8). The client priced the bare `{B}`,
/// lit the card over four Swamps and armed one; the window then owed
/// `{3}{B}{B}`. Now four Swamps do not light it, five do, the click lights
/// all five, and the window pays exactly them.
#[test]
fn eaten_alive_without_a_creature_to_sacrifice_is_priced_with_its_mana_branch() {
    let short = table_holding(&["Swamp"; 4], &["Grizzly Bears"], &["Eaten Alive"]);
    let mut duel = Duel::default();
    sync(&mut duel, &short);
    let eaten = in_hand(&duel, "Eaten Alive");
    assert!(
        !duel.reachable.contains(&eaten),
        "four Swamps do not pay {{3}}{{B}}{{B}}"
    );

    let mut engine = table_holding(&["Swamp"; 5], &["Grizzly Bears"], &["Eaten Alive"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let eaten = in_hand(&duel, "Eaten Alive");
    assert!(duel.reachable.contains(&eaten), "five Swamps pay it");
    input::activate_card(&mut duel, eaten);
    let lit = armed_plan(&duel);
    assert_eq!(lit.taps(), 5, "{lit:?}");
    input::fire_armed(&mut duel);
    pay(&mut duel, &mut engine, &|pending| match pending {
        Pending::ChooseTargets { options, .. } => Some(PlayerAction::ChooseTargets {
            objects: options.first().copied().into_iter().collect(),
            players: Vec::new(),
        }),
        _ => None,
    });
    assert_eq!(duel.last_error, None);
    assert!(
        duel.view
            .as_ref()
            .is_some_and(|view| view.stack.iter().any(|o| o.name == "Eaten Alive")),
        "Eaten Alive is cast: {:?}",
        engine.pending()
    );
    assert_eq!(tapped(&duel), sources(&lit), "the five lit Swamps paid");
}

/// A window owing less than the plan the cast was armed with takes that
/// plan's first taps that cover it, and pays them without waiting: every
/// tap was lit. The scene is Blaze's window at X 2 (`{2}{R}`), with the
/// plan it carries read as all four Mountains.
#[test]
fn a_window_owing_less_than_the_lit_plan_pays_its_first_taps() {
    let mut engine = table_holding(&["Mountain"; 4], &[], &["Blaze"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let blaze = in_hand(&duel, "Blaze");
    input::activate_card(&mut duel, blaze);
    input::fire_armed(&mut duel);
    pay(&mut duel, &mut engine, &answers(2));
    assert!(duel.paying(), "the window is open: {:?}", engine.pending());
    let mountains: Vec<ObjectId> = duel.view.as_ref().map_or_else(Vec::new, |view| {
        view.battlefield_of(ME)
            .filter(|o| o.name == "Mountain")
            .map(|o| o.id)
            .collect()
    });
    let four = Plan {
        steps: mountains
            .iter()
            .map(|&source| baylee_client_core::manaplan::Step {
                source,
                tap: baylee_client_core::manaplan::Tap::Intrinsic,
                color: None,
                second: None,
            })
            .collect(),
        cost: baylee_core::mana::ManaCost::parse("{3}{R}"),
    };
    duel.carried_plan = Some(four.clone());
    duel.refresh_owed_plan();
    let plan = duel.owed_plan.clone().expect("the window has a plan");
    assert_eq!(plan.steps, four.steps[..3], "the first three of the four");
    assert!(duel.pays_what_was_shown(), "every tap of it was lit");
}
