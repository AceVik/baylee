//! The Mana-AI's client path on real tables: the row it reads, the
//! payments it lists, the pick, the questions it leaves to the heuristic,
//! the switch between the two and the ledger of what they said
//! (`MANA-CLIENT-TESTPLAN.md` F1–F4, G1–G6, H3, J1–J4, L1).

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use std::collections::BTreeSet;

use baylee_ai::mana::model::{self, LoadError, Model, checksum, contrary, sum_text};
use baylee_ai::mana::{
    Counts, Engine, INPUT_BYTES, Ledger, Outside, Payment, SAMPLE_MAGIC, SAMPLE_MOST, SAMPLES_KEPT,
    Sample,
};
use baylee_client_core::manaplan::Plan;
use baylee_core::ids::ObjectId;
use baylee_engine::choice::CastModeKind;
use baylee_mana_net::fast::kernel::Kernel;
use baylee_mana_net::fast::{Row, Scratch};
use baylee_mana_net::net2::Net;
use baylee_mana_net::shape2::{CANDIDATE_BYTES, CANDIDATES, OFFSETS, ROW_BYTES, at};
use common::{COMMANDER, Scene, SpellOnly, s0, s1, s2, s3};

/// S1–S3 with the spell each asks about.
fn paid_scenes() -> Vec<(Scene, &'static str)> {
    vec![
        (s1(), "Elvish Visionary"),
        (s2(), "Wild Nacatl"),
        (s3(), "Eternal Witness"),
    ]
}

/// The planner's plan of `spell` and the engine's assessment of it.
fn assessed(scene: &Scene, spell: &str, engine: &mut Engine) -> (ObjectId, Plan) {
    let card = scene.card(spell);
    let plan = scene
        .plan(card)
        .unwrap_or_else(|| panic!("{}: the planner pays {spell}", scene.name));
    let cost = scene.price(card);
    assert_eq!(
        engine.assess(&scene.question(card, &cost), &plan),
        Ok(()),
        "{}: the net answers",
        scene.name
    );
    (card, plan)
}

/// F1: exactly one candidate is the planner's, it is the assessment's
/// `planner`, and its taps per class are the plan's.
#[test]
fn the_heuristics_payment_is_always_a_candidate() {
    for (scene, spell) in paid_scenes() {
        let mut engine = Engine::embedded();
        let (_, plan) = assessed(&scene, spell, &mut engine);
        let read = engine.assessment();
        let flagged: Vec<usize> = (0..read.candidates.len())
            .filter(|&at| read.candidates[at].planner)
            .collect();
        assert_eq!(flagged, vec![read.planner], "{}", scene.name);
        let walk = common::walk(&scene);
        let mut taps = vec![0_u8; walk.len()];
        for step in &plan.steps {
            let class = walk
                .iter()
                .position(|class| class.members.contains(&step.source))
                .unwrap_or_else(|| panic!("{}: a class taps {:?}", scene.name, step.source));
            taps[class] += 1;
        }
        assert_eq!(
            &read.candidates[read.planner].used[..walk.len()],
            &taps[..],
            "{}: the planner's taps per class",
            scene.name
        );
        assert!(
            read.candidates[read.planner].used[walk.len()..]
                .iter()
                .all(|&used| used == 0),
            "{}",
            scene.name
        );
    }
}

/// F2: every candidate pays the spell, and none but the planner's still
/// pays with one tap fewer.
#[test]
fn candidates_cover_and_are_minimal() {
    for (scene, spell) in paid_scenes() {
        let mut engine = Engine::embedded();
        let (card, _) = assessed(&scene, spell, &mut engine);
        let read = engine.assessment();
        let reference = SpellOnly::new(&scene, card);
        for (at, candidate) in read.candidates.iter().enumerate() {
            let used = &candidate.used[..reference.walk];
            assert!(
                reference.covers(used),
                "{}: candidate {at} {used:?} does not pay",
                scene.name
            );
            if at == read.planner {
                continue;
            }
            for class in 0..reference.walk {
                if used[class] == 0 {
                    continue;
                }
                let mut fewer = used.to_vec();
                fewer[class] -= 1;
                assert!(
                    !reference.covers(&fewer),
                    "{}: candidate {at} {used:?} still pays without a tap of class {class}",
                    scene.name
                );
            }
        }
    }
}

/// F3: the pick is the lexicographic best of the scores, and the scores are
/// the definition's on the situation the engine read: the v3 definition for
/// the shipped (v3) net, the v2 one for the fallback.
#[test]
fn the_pick_is_the_lexicographic_best() {
    let model = Model::embedded().expect("the built-in model");
    let fallback = Model::fallback_v2().expect("the v2 fallback");
    for (scene, spell) in paid_scenes() {
        let mut engine = Engine::embedded();
        let _ = assessed(&scene, spell, &mut engine);
        let read = engine.assessment();
        assert_eq!(Net::pick(&read.scores), Some(read.pick), "{}", scene.name);
        assert_eq!(
            read.scores,
            model
                .reference3()
                .expect("the shipped net is a v3 one")
                .scores(&read.situation3()),
            "{}",
            scene.name
        );
        assert_eq!(read.v3.candidates.len(), read.candidates.len());

        let mut engine = Engine::with(Model::fallback_v2());
        let _ = assessed(&scene, spell, &mut engine);
        let read = engine.assessment();
        assert_eq!(Net::pick(&read.scores), Some(read.pick), "{}", scene.name);
        assert_eq!(
            read.scores,
            fallback
                .reference()
                .expect("a v2 net")
                .scores(&read.situation()),
            "{}",
            scene.name
        );
        assert!(read.v3.candidates.is_empty());
    }
}

/// The 33 mana lands of S5: one class each.
const LANDS: [&str; 33] = [
    "Plains",
    "Island",
    "Swamp",
    "Mountain",
    "Forest",
    "Wastes",
    "Snow-Covered Plains",
    "Snow-Covered Island",
    "Snow-Covered Swamp",
    "Snow-Covered Mountain",
    "Snow-Covered Forest",
    "Tundra",
    "Underground Sea",
    "Badlands",
    "Taiga",
    "Savannah",
    "Scrubland",
    "Volcanic Island",
    "Bayou",
    "Plateau",
    "Tropical Island",
    "Adarkar Wastes",
    "Underground River",
    "Sulfurous Springs",
    "Karplusan Forest",
    "Brushland",
    "Yavimaya Coast",
    "Caves of Koilos",
    "Llanowar Wastes",
    "Battlefield Forge",
    "Shivan Reef",
    "City of Brass",
    "Ancient Tomb",
];

/// `engine.assess` about `spell` with the planner's plan, at `cost`.
fn assess_at(
    engine: &mut Engine,
    scene: &Scene,
    card: ObjectId,
    cost: &baylee_core::mana::ManaCost,
    plan: &Plan,
) -> Result<(), Outside> {
    engine.assess(&scene.question(card, cost), plan)
}

/// F4: every question the net is not asked about is named; each reason of
/// `Outside::ALL` has a case here or a note where another test has it.
#[test]
#[allow(clippy::too_many_lines, reason = "One case per reason, top to bottom")]
fn questions_outside_the_net_are_named() {
    let mut seen = BTreeSet::new();
    let mut check = |got: Result<(), Outside>, want: Outside, case: &str| {
        assert_eq!(got, Err(want), "{case}");
        seen.insert(want as u8);
    };
    let s1 = s1();
    let card = s1.card("Elvish Visionary");
    let plan = s1.plan(card).expect("a plan");
    let cost = s1.price(card);

    // No model.
    let mut none = Engine::with(Err(LoadError::NoneEmbedded));
    check(
        assess_at(&mut none, &s1, card, &cost, &plan),
        Outside::NoModel,
        "S1 without a model",
    );
    let mut engine = Engine::embedded();
    // No format.
    let mut question = s1.question(card, &cost);
    question.format = None;
    check(
        engine.assess(&question, &plan),
        Outside::FormatUnknown,
        "S1 without a format",
    );
    // Another way to cast it.
    let mut question = s1.question(card, &cost);
    question.way = CastModeKind::Kicked;
    check(
        engine.assess(&question, &plan),
        Outside::NotNormalCast,
        "S1 kicked",
    );
    // A card that is not in the hand: a Forest on the battlefield.
    let forest = common::walk(&s1)[0].members[0];
    check(
        assess_at(&mut engine, &s1, forest, &cost, &plan),
        Outside::NotFromHand,
        "S1 paying for a Forest",
    );
    // A price that is not the spell's.
    let dearer = cost.with_more_generic(1);
    check(
        assess_at(&mut engine, &s1, card, &dearer, &plan),
        Outside::CostDiffers,
        "S1 at a price of one more",
    );
    // An empty plan.
    let empty = Plan {
        steps: Vec::new(),
        cost,
    };
    check(
        assess_at(&mut engine, &s1, card, &cost, &empty),
        Outside::NoHeuristicPlan,
        "S1 with an empty plan",
    );
    // A plan that taps a permanent no class holds.
    let mut stray = plan.clone();
    stray.steps[0].source = ObjectId::new(9_999, 0);
    check(
        assess_at(&mut engine, &s1, card, &cost, &stray),
        Outside::TapOutsideClasses,
        "S1 with a tap of no class",
    );

    // S4: four lands and a spell with {X}.
    let s4 = Scene::new(
        "S4",
        &["Mind Spring"],
        &["Island", "Island", "Island", "Island"],
    );
    let spring = s4.card("Mind Spring");
    let spring_plan = s4.plan(spring).expect("a plan for X = 1");
    let spring_cost = s4.price(spring);
    check(
        assess_at(&mut engine, &s4, spring, &spring_cost, &spring_plan),
        Outside::VariableCost,
        "S4",
    );

    // S5: 33 classes of mana lands and a spell of {1}.
    let s5 = Scene::new("S5", &["Sol Ring"], &LANDS);
    assert_eq!(common::walk(&s5).len(), 33, "S5 has 33 classes");
    let ring = s5.card("Sol Ring");
    let ring_plan = s5.plan(ring).expect("a plan");
    let ring_cost = s5.price(ring);
    check(
        assess_at(&mut engine, &s5, ring, &ring_cost, &ring_plan),
        Outside::Classes,
        "S5",
    );

    // Twenty classes of one land each and a spell of six: every set of
    // three lands is visited before a payment is found, past the cap.
    let twenty = Scene::new("twenty lands", &["Wurmcoil Engine"], &LANDS[..20]);
    let wurm = twenty.card("Wurmcoil Engine");
    let wurm_plan = twenty.plan(wurm).expect("a plan");
    let wurm_cost = twenty.price(wurm);
    check(
        assess_at(&mut engine, &twenty, wurm, &wurm_cost, &wurm_plan),
        Outside::SearchCut,
        "twenty lands and a six-drop",
    );

    // Twelve Wastes and a spell of eleven: the search goes seven taps deep,
    // so it finds no payment the planner has.
    let wastes = Scene::new("twelve Wastes", &["Darksteel Colossus"], &["Wastes"; 12]);
    let colossus = wastes.card("Darksteel Colossus");
    let colossus_plan = wastes.plan(colossus).expect("a plan");
    let colossus_cost = wastes.price(colossus);
    check(
        assess_at(
            &mut engine,
            &wastes,
            colossus,
            &colossus_cost,
            &colossus_plan,
        ),
        Outside::NoPayment,
        "twelve Wastes and an eleven-drop",
    );

    // `Unrealised` is counted by `decide`, never by `assess`: the pick is
    // made into taps after the assessment (G3,
    // `an_unrealised_pick_falls_back`, holds it).
    seen.insert(Outside::Unrealised as u8);
    for why in Outside::ALL {
        assert!(seen.contains(&(why as u8)), "no case for {}", why.name());
    }
}

/// The contrary model's decision on S0 must be one where it disagrees.
fn tied(engine: &Engine) {
    assert!(
        engine.assessment().disagrees(),
        "S0 has no second payment tied with the planner's at the top of M: \
         the contrary model cannot disagree there"
    );
}

/// G1: with the switch on "Heuristik" the planner's plan comes back
/// untouched, the planner is never asked again, and the disagreement is
/// counted and sampled.
#[test]
fn heuristic_mode_returns_the_plan_untouched() {
    let scene = s0();
    let card = scene.card("Wild Nacatl");
    let plan = scene.plan(card).expect("a plan");
    let mut engine = common::contrary();
    let mut calls = 0;
    let played = scene.decide(
        &mut engine,
        Payment::Heuristic,
        card,
        Some(plan.clone()),
        &mut calls,
    );
    tied(&engine);
    assert_eq!(played, Some(plan));
    assert_eq!(calls, 0, "the planner was asked again");
    let counts = *engine.ledger().counts();
    assert_eq!(
        (
            counts.decisions,
            counts.compared,
            counts.disagreements,
            counts.played_net,
            counts.fallbacks
        ),
        (1, 1, 1, 0, 0),
        "{counts:?}"
    );
    assert_eq!(engine.ledger().waiting(), 1);
}

/// G2: with "Mana-AI" the pick is played: the planner's plan over exactly
/// the pick's permanents.
#[test]
fn net_mode_plays_the_pick() {
    let scene = s0();
    let card = scene.card("Wild Nacatl");
    let plan = scene.plan(card).expect("a plan");
    let mut engine = common::contrary();
    let mut calls = 0;
    let played = scene
        .decide(
            &mut engine,
            Payment::Net,
            card,
            Some(plan.clone()),
            &mut calls,
        )
        .expect("a payment");
    tied(&engine);
    let read = engine.assessment();
    let picked = common::permanents(&common::walk(&scene), &read.candidates[read.pick]);
    assert_eq!(common::tapped(&played), picked);
    assert_eq!(
        Some(&played),
        scene.replan(card, &|id| picked.contains(&id)).as_ref()
    );
    assert_ne!(played, plan, "the pick is another payment than the plan");
    assert_eq!(calls, 1);
    let counts = *engine.ledger().counts();
    assert_eq!((counts.played_net, counts.fallbacks), (1, 0), "{counts:?}");
}

/// G3: a pick the planner does not make into exactly its permanents falls
/// back to the plan, counted.
#[test]
fn an_unrealised_pick_falls_back() {
    let scene = s0();
    let card = scene.card("Wild Nacatl");
    let plan = scene.plan(card).expect("a plan");
    let cost = scene.price(card);
    let question = scene.question(card, &cost);
    let all: BTreeSet<ObjectId> = common::walk(&scene)
        .iter()
        .flat_map(|class| class.members.clone())
        .collect();
    // No plan at all.
    let mut engine = common::contrary();
    let played = engine.decide(Payment::Net, &question, Some(plan.clone()), &mut |_| None);
    tied(&engine);
    assert_eq!(played.as_ref(), Some(&plan));
    // A plan with one permanent too many.
    let mut over = common::contrary();
    let played = over.decide(Payment::Net, &question, Some(plan.clone()), &mut |admit| {
        let mut plan = scene.replan(card, admit)?;
        let extra = all
            .iter()
            .find(|id| !admit(**id))
            .expect("a permanent outside the pick");
        let mut step = plan.steps[0];
        step.source = *extra;
        plan.steps.push(step);
        Some(plan)
    });
    assert_eq!(played.as_ref(), Some(&plan));
    for engine in [&mut engine, &mut over] {
        let counts = *engine.ledger().counts();
        assert_eq!(counts.fallbacks, 1, "{counts:?}");
        assert_eq!(counts.outside_of(Outside::Unrealised), 1, "{counts:?}");
        assert_eq!(counts.played_net, 0, "{counts:?}");
    }
}

/// G4: where there is one payment, the built-in model agrees: the plan is
/// played as it is and, with "Mana-AI", counts as the net's.
#[test]
fn agreement_plays_the_plan_and_counts_as_net() {
    let scene = s3();
    let card = scene.card("Eternal Witness");
    let plan = scene.plan(card).expect("a plan");
    for (mode, played_net) in [(Payment::Net, 1), (Payment::Heuristic, 0)] {
        let mut engine = Engine::embedded();
        let mut calls = 0;
        let played = scene.decide(&mut engine, mode, card, Some(plan.clone()), &mut calls);
        assert_eq!(
            engine.assessment().candidates.len(),
            1,
            "S3 has one payment"
        );
        assert_eq!(played.as_ref(), Some(&plan), "{mode:?}");
        assert_eq!(calls, 0, "{mode:?}");
        let counts = *engine.ledger().counts();
        assert_eq!(counts.disagreements, 0, "{mode:?} {counts:?}");
        assert_eq!(counts.played_net, played_net, "{mode:?} {counts:?}");
        assert_eq!(counts.fallbacks, 0, "{mode:?} {counts:?}");
    }
}

/// G5: no plan stays no plan, counted.
#[test]
fn no_plan_stays_no_plan() {
    let scene = s1();
    let card = scene.card("Elvish Visionary");
    for (mode, fallbacks) in [(Payment::Net, 1), (Payment::Heuristic, 0)] {
        let mut engine = Engine::embedded();
        let mut calls = 0;
        assert_eq!(
            scene.decide(&mut engine, mode, card, None, &mut calls),
            None
        );
        assert_eq!(calls, 0);
        let counts = *engine.ledger().counts();
        assert_eq!(counts.outside_of(Outside::NoHeuristicPlan), 1, "{counts:?}");
        assert_eq!(counts.fallbacks, fallbacks, "{mode:?} {counts:?}");
    }
}

/// G6: the switch's names.
#[test]
fn payment_names() {
    assert_eq!(Payment::default(), Payment::Net);
    assert_eq!(Payment::named("net"), Some(Payment::Net));
    assert_eq!(Payment::named("heuristic"), Some(Payment::Heuristic));
    for payment in [Payment::Net, Payment::Heuristic] {
        assert_eq!(Payment::named(payment.name()), Some(payment));
    }
    assert_eq!(Payment::named("x"), None);
}

/// H3: without a model the heuristic pays, every time, counted.
#[test]
fn without_a_model_the_heuristic_pays() {
    let scene = s1();
    let card = scene.card("Elvish Visionary");
    let plan = scene.plan(card).expect("a plan");
    let mut engine = Engine::with(Err(LoadError::NoneEmbedded));
    assert_eq!(engine.model().err(), Some(LoadError::NoneEmbedded));
    let mut calls = 0;
    let played = scene.decide(
        &mut engine,
        Payment::Net,
        card,
        Some(plan.clone()),
        &mut calls,
    );
    assert_eq!(played.as_ref(), Some(&plan));
    assert_eq!(calls, 0);
    let counts = *engine.ledger().counts();
    assert_eq!(
        (
            counts.decisions,
            counts.fallbacks,
            counts.outside_of(Outside::NoModel)
        ),
        (1, 1, 1),
        "{counts:?}"
    );
    for _ in 1..100 {
        let played = scene.decide(
            &mut engine,
            Payment::Net,
            card,
            Some(plan.clone()),
            &mut calls,
        );
        assert_eq!(played.as_ref(), Some(&plan));
    }
    assert_eq!(engine.ledger().counts().fallbacks, 100);
    assert_eq!(calls, 0);
}

/// The decisions of G1–G5 in `mode`, on `engine` for the ties and on the
/// built-in model for the agreement: how many were made.
fn the_cases(mode: Payment, tie: &mut Engine, agree: &mut Engine) -> u32 {
    let (zero, three) = (s0(), s3());
    let nacatl = zero.card("Wild Nacatl");
    let witness = three.card("Eternal Witness");
    let plan = zero.plan(nacatl).expect("a plan");
    let mut calls = 0;
    // A disagreement, realised where the switch says the net.
    let _ = zero.decide(tie, mode, nacatl, Some(plan.clone()), &mut calls);
    // A disagreement the planner cannot realise.
    let cost = zero.price(nacatl);
    let _ = tie.decide(mode, &zero.question(nacatl, &cost), Some(plan), &mut |_| {
        None
    });
    // No plan.
    let _ = zero.decide(tie, mode, nacatl, None, &mut calls);
    // An agreement.
    let witness_plan = three.plan(witness);
    let _ = three.decide(agree, mode, witness, witness_plan, &mut calls);
    // A question outside: no format.
    let mut question = zero.question(nacatl, &cost);
    question.format = None;
    let _ = tie.decide(mode, &question, zero.plan(nacatl), &mut |_| None);
    5
}

/// J1: the counts add up, whichever the switch says; taking them hands
/// them out and starts at zero; putting them back restores them and
/// saturates.
#[test]
fn the_ledger_adds_up() {
    for mode in [Payment::Net, Payment::Heuristic] {
        let (mut tie, mut agree) = (common::contrary(), Engine::embedded());
        let n = the_cases(mode, &mut tie, &mut agree);
        let mut counts = *tie.ledger().counts();
        let other = *agree.ledger().counts();
        let mut sum = Ledger::default();
        sum.put_back(&counts);
        sum.put_back(&other);
        counts = *sum.counts();
        let outside: u32 = Outside::ALL
            .iter()
            .filter(|why| **why != Outside::Unrealised)
            .map(|why| counts.outside_of(*why))
            .sum();
        assert_eq!(counts.decisions, n, "{mode:?} {counts:?}");
        assert_eq!(counts.compared + outside, n, "{mode:?} {counts:?}");
        assert!(
            counts.disagreements <= counts.compared,
            "{mode:?} {counts:?}"
        );
        assert!(counts.disagreements >= 2, "{mode:?} {counts:?}");
        match mode {
            Payment::Net => assert_eq!(counts.played_net + counts.fallbacks, n, "{counts:?}"),
            Payment::Heuristic => {
                assert_eq!((counts.played_net, counts.fallbacks), (0, 0), "{counts:?}");
            }
        }
        let taken = sum.take_counts();
        assert_eq!(taken, counts);
        assert!(sum.counts().is_empty());
        sum.put_back(&taken);
        assert_eq!(*sum.counts(), counts);
    }
    let mut ledger = Ledger::default();
    let mut most = Counts {
        decisions: u32::MAX,
        compared: u32::MAX,
        disagreements: u32::MAX,
        played_net: u32::MAX,
        fallbacks: u32::MAX,
        samples_dropped: u32::MAX,
        samples_skipped: u32::MAX,
        ..Counts::default()
    };
    most.outside = [u32::MAX; Outside::ALL.len()];
    ledger.put_back(&most);
    let mut one = Counts {
        decisions: 1,
        compared: 1,
        disagreements: 1,
        played_net: 1,
        fallbacks: 1,
        samples_dropped: 1,
        samples_skipped: 1,
        ..Counts::default()
    };
    one.outside = [1; Outside::ALL.len()];
    ledger.put_back(&one);
    assert_eq!(*ledger.counts(), most, "u32::MAX + 1 stays u32::MAX");
}

/// The format byte of a sample (after the magic, the model's sum and the
/// card).
const FORMAT_AT: usize = 16;

/// J2: at most `SAMPLES_KEPT` wait, the youngest; the rest are counted as
/// dropped; a take is bounded by count and by bytes.
#[test]
fn samples_are_bounded() {
    let scene = s0();
    let card = scene.card("Wild Nacatl");
    let plan = scene.plan(card).expect("a plan");
    let cost = scene.price(card);
    let mut engine = common::contrary();
    // A hundred disagreements, each in a format of its own so that its
    // sample can be told apart.
    for format in 0..100_u8 {
        let mut question = scene.question(card, &cost);
        question.format = Some(format);
        let _ = engine.decide(
            Payment::Heuristic,
            &question,
            Some(plan.clone()),
            &mut |_| None,
        );
    }
    assert_eq!(engine.ledger().counts().disagreements, 100);
    assert_eq!(SAMPLES_KEPT, 32);
    assert_eq!(engine.ledger().waiting(), SAMPLES_KEPT);
    assert_eq!(engine.ledger().counts().samples_dropped, 68);
    assert!(engine.ledger().take_samples(0, usize::MAX).is_empty());
    assert!(engine.ledger().take_samples(8, 0).is_empty());
    assert_eq!(engine.ledger().waiting(), SAMPLES_KEPT);
    let taken = engine.ledger().take_samples(8, 24 * 1024);
    assert!(!taken.is_empty() && taken.len() <= 8);
    assert!(taken.iter().map(|s| s.bytes().len()).sum::<usize>() <= 24_576);
    assert_eq!(engine.ledger().waiting(), SAMPLES_KEPT - taken.len());
    let mut rest = engine.ledger().take_samples(usize::MAX, usize::MAX);
    let mut kept = taken;
    kept.append(&mut rest);
    let formats: Vec<u8> = kept.iter().map(|s| s.bytes()[FORMAT_AT]).collect();
    assert_eq!(
        formats,
        (68..100).collect::<Vec<u8>>(),
        "the youngest are kept, oldest first"
    );
}

/// G2's sample: the disagreement the net played.
fn a_sample() -> (Sample, Engine, Scene) {
    let scene = s0();
    let card = scene.card("Wild Nacatl");
    let plan = scene.plan(card).expect("a plan");
    let mut engine = common::contrary();
    let mut calls = 0;
    let _ = scene.decide(&mut engine, Payment::Net, card, Some(plan), &mut calls);
    tied(&engine);
    let mut samples = engine.ledger().take_samples(usize::MAX, usize::MAX);
    assert_eq!(samples.len(), 1);
    (samples.remove(0), engine, scene)
}

/// J3: a sample reads back as itself, carries what the net read and said,
/// makes the row it was scored from, and no mangled copy panics.
#[test]
fn a_sample_reads_back_and_rescores() {
    let (sample, engine, _) = a_sample();
    let read = engine.assessment();
    assert_eq!(Sample::read(sample.bytes()), Some(sample.clone()));
    assert_eq!(&sample.bytes()[..4], SAMPLE_MAGIC);
    assert_eq!(&sample.bytes()[..4], b"MCS1");
    let contrary_bytes = contrary(16);
    assert_eq!(sample.model(), checksum(&contrary_bytes));
    assert_eq!(
        sample.picks(),
        (read.pick as u8, read.planner as u8),
        "(the net's, the heuristic's)"
    );
    assert_eq!(sample.scores(), read.scores);
    assert!(sample.bytes().len() <= SAMPLE_MOST);
    let row = sample.row().expect("a row");
    assert_eq!(row.len(), ROW_BYTES);
    assert_eq!(row.len(), 3_000);
    for slot in 0..CANDIDATES {
        let labels = &row[OFFSETS[3] + slot * CANDIDATE_BYTES..][at::LABEL_FLAGS..CANDIDATE_BYTES];
        assert!(labels.iter().all(|&b| b == 0), "slot {slot}: label bytes");
    }
    let model = Model::unverified(&contrary_bytes).expect("the contrary net");
    let parsed = Row::read(&row).expect("the row reads");
    let mut scratch = Scratch::new(model.width());
    for kernel in Kernel::available() {
        assert_eq!(
            model
                .packed()
                .expect("a v2 net")
                .scores(kernel, &parsed.situation(), &mut scratch),
            &sample.scores()[..],
            "{}: the sample rescores",
            kernel.kind().name()
        );
    }
    // Mangled: every shorter length, and every byte flipped in turn.
    let bytes = sample.bytes();
    for len in 0..bytes.len() {
        assert_eq!(Sample::read(&bytes[..len]), None, "cut at {len}");
    }
    for at in 0..bytes.len() {
        let mut flipped = bytes.to_vec();
        flipped[at] ^= 0xff;
        if let Some(sample) = Sample::read(&flipped) {
            let _ = (sample.model(), sample.picks(), sample.scores());
            if let Some(row) = sample.row() {
                assert!(
                    Row::read(&row).is_some(),
                    "byte {at}: a row of the right size"
                );
            }
        }
    }
}

/// J4: a sample holds the model's sum, the card's index, the format, the
/// seat count, the row's inputs, the picks and the scores, and nothing else.
#[test]
fn a_sample_holds_nothing_personal() {
    let (sample, engine, scene) = a_sample();
    let read = engine.assessment();
    let bytes = sample.bytes();
    let (c, d, k) = (
        usize::from(bytes[18]),
        usize::from(bytes[19]),
        usize::from(bytes[20]),
    );
    assert_eq!(
        (c, d, k),
        (
            read.classes.len(),
            read.demands.len(),
            read.candidates.len()
        )
    );
    assert_eq!(INPUT_BYTES, 45);
    let head = 4 + 8 + 4 + 8 + 24;
    assert_eq!(bytes.len(), head + c * 25 + d * 25 + k * 45 + k * 8);
    let card = scene
        .view
        .hand
        .iter()
        .find(|hand| hand.name == "Wild Nacatl")
        .expect("the card");
    assert_eq!(
        u32::from_le_bytes(bytes[12..16].try_into().expect("four bytes")),
        card.card.index.get()
    );
    assert_eq!(bytes[FORMAT_AT], COMMANDER);
    assert_eq!(usize::from(bytes[17]), scene.view.seats.len());
    assert_eq!(&bytes[24..head], &read.context[..]);
}

/// L1: a model of another width, taken with its own sidecar, runs the
/// switch as the built-in one does.
#[test]
fn a_swapped_model_runs_the_switch() {
    const SEED: u64 = 0x1111_5EED_0000_0032;
    let bytes = common::random_net(SEED, 32);
    let model = Model::verified(&bytes, &sum_text(&bytes)).expect("the swapped model verifies");
    assert_eq!(model.id().width, 32, "seed {SEED:#x}");
    for mode in [Payment::Heuristic, Payment::Net] {
        let mut engine = Engine::with(Model::verified(&bytes, &sum_text(&bytes)));
        assert_eq!(engine.model().map(|id| id.width), Ok(32));
        let mut n = 0;
        for (scene, spell) in paid_scenes()
            .into_iter()
            .chain(std::iter::once((s0(), "Wild Nacatl")))
        {
            let card = scene.card(spell);
            let plan = scene.plan(card).expect("a plan");
            let mut calls = 0;
            let played = scene
                .decide(&mut engine, mode, card, Some(plan.clone()), &mut calls)
                .expect("a payment");
            n += 1;
            let read = engine.assessment();
            match mode {
                Payment::Heuristic => {
                    assert_eq!(played, plan, "seed {SEED:#x} {}", scene.name);
                    assert_eq!(calls, 0);
                }
                Payment::Net if read.disagrees() && played != plan => {
                    let picked =
                        common::permanents(&common::walk(&scene), &read.candidates[read.pick]);
                    assert_eq!(
                        common::tapped(&played),
                        picked,
                        "seed {SEED:#x} {}",
                        scene.name
                    );
                }
                Payment::Net => {}
            }
            let _ = scene.decide(&mut engine, mode, card, None, &mut calls);
            n += 1;
        }
        let counts = *engine.ledger().counts();
        assert_eq!(counts.decisions, n, "seed {SEED:#x} {counts:?}");
        let outside: u32 = Outside::ALL
            .iter()
            .filter(|why| **why != Outside::Unrealised)
            .map(|why| counts.outside_of(*why))
            .sum();
        assert_eq!(counts.compared + outside, n, "seed {SEED:#x} {counts:?}");
        if mode == Payment::Net {
            assert_eq!(counts.played_net + counts.fallbacks, n, "{counts:?}");
        }
    }
}

/// S4: a commander is asked about by a v3 net, from the command zone, at the
/// price the client charges; every candidate pays that price and the net's
/// pick is made into taps. A v2 net never saw such a spell and leaves it to
/// the heuristic.
#[test]
fn a_commander_is_assessed_by_a_v3_net_and_left_by_a_v2_one() {
    use baylee_mana_net::shape3::from;
    let scene = common::commander_scene();
    let commander = scene.view.seat(common::ME).expect("seat").commanders[0].clone();
    let read = baylee_ai::mana::spell_read(&scene.view, &scene.legal, commander.object)
        .expect("the commander is priced");
    assert_eq!(
        (read.source, read.price.cmc(), read.variable),
        (from::COMMAND, 2, false)
    );
    let plan = baylee_ai::plan_for_spell(
        &read.price,
        &scene.pool(),
        &scene.view,
        &scene.legal,
        commander.object,
        CastModeKind::Normal,
    )
    .expect("the planner pays the commander");
    let question = scene.question(commander.object, &read.price);

    let mut v3 = Engine::embedded();
    assert_eq!(v3.assess(&question, &plan), Ok(()));
    let seen = v3.assessment();
    assert_eq!(seen.source, from::COMMAND);
    assert!(seen.candidates.len() > 1, "several payments of {{1}}{{G}}");
    for candidate in &seen.candidates {
        assert_eq!(
            candidate.taps, 2,
            "every candidate of a {{1}}{{G}} commander taps two lands"
        );
    }
    assert_eq!(seen.v3.candidates.len(), seen.candidates.len());
    assert_eq!(seen.v3.context[baylee_mana_net::shape2::CONTEXT], 1);
    let mut calls = 0;
    let played = {
        let mut replan = |admit: &dyn Fn(ObjectId) -> bool| {
            calls += 1;
            baylee_ai::plan_for_spell_among(
                &read.price,
                &scene.pool(),
                &scene.view,
                &scene.legal,
                commander.object,
                CastModeKind::Normal,
                admit,
            )
        };
        v3.decide(Payment::Net, &question, Some(plan.clone()), &mut replan)
    }
    .expect("a payment");
    assert_eq!(played.steps.len(), 2);
    assert_eq!(
        v3.ledger().counts().played_net,
        1,
        "the net's pick was played"
    );
    assert_eq!(v3.ledger().counts().outside_of(Outside::Unrealised), 0);

    // The price the caller plans for must be the one read.
    let dearer = read.price.with_more_generic(1);
    let wrong = scene.question(commander.object, &dearer);
    assert_eq!(v3.assess(&wrong, &plan), Err(Outside::CostDiffers));

    let mut v2 = Engine::with(Model::fallback_v2());
    assert_eq!(v2.assess(&question, &plan), Err(Outside::NotFromHand));
}

/// A v3 net's disagreement is counted but keeps no sample (a sample holds the
/// v2 inputs and could not be rescored from a v3 net's scores); a v2 net's
/// disagreement still keeps one.
#[test]
fn a_v3_net_keeps_no_sample_and_a_v2_net_still_does() {
    let scene = s0();
    let card = scene.card("Wild Nacatl");
    for (name, bytes, kept) in [
        ("v2", model::contrary(16), 1),
        ("v3", model::contrary3(16), 0),
    ] {
        let plan = scene.plan(card).expect("a plan");
        let mut engine = Engine::with(Model::unverified(&bytes));
        let mut calls = 0;
        let _ = scene.decide(&mut engine, Payment::Net, card, Some(plan), &mut calls);
        tied(&engine);
        let counts = *engine.ledger().counts();
        assert_eq!(counts.disagreements, 1, "{name} {counts:?}");
        assert_eq!(engine.ledger().waiting(), kept, "{name}");
        assert_eq!(
            counts.samples_skipped,
            u32::from(kept == 0),
            "{name} {counts:?}"
        );
    }
}

/// A commander keeps its object id across zones, so only one that stands in
/// the command zone is read as a command-zone cast (tax and COMMAND); in the
/// graveyard or in exile it is cast from there, at the price the table lists,
/// with no tax (`mana_run::spell_cost` orders the zones the same way).
#[test]
fn a_commander_outside_the_command_zone_is_read_from_its_pile() {
    use baylee_engine::choice::CastModeDesc;
    use baylee_mana_net::shape3::from;
    let scene = common::commander_scene();
    let commander = scene.view.seat(common::ME).expect("seat").commanders[0].object;

    // In the command zone, one earlier cast: the printed price and {2} more.
    let mut taxed = scene.view.clone();
    for seat in &mut taxed.seats {
        for held in &mut seat.commanders {
            held.casts = 1;
        }
    }
    let home = baylee_ai::mana::spell_read(&taxed, &scene.legal, commander).expect("priced");
    assert_eq!((home.source, home.price.cmc()), (from::COMMAND, 4));

    // The same commander in a pile, the table offering a cast at {1}{G}: the
    // pile is the source and the tax is not charged.
    let printed = baylee_ai::mana::spell_read(&scene.view, &scene.legal, commander)
        .expect("priced")
        .price;
    assert_eq!(printed.cmc(), 2);
    let way = CastModeDesc {
        index: 0,
        kind: CastModeKind::Normal,
        cost: printed,
    };
    let mut legal = scene.legal.clone();
    legal.cast_ways.push((commander, way.clone()));
    for (pile, source) in [(true, from::GRAVEYARD), (false, from::EXILE)] {
        let mut view = taxed.clone();
        let mut object = baylee_client_core::test_support::token(0, common::ME.get(), "C", 1, 1);
        object.id = commander;
        let zone = if pile {
            &mut view.graveyards
        } else {
            &mut view.exile
        };
        zone.resize(view.seats.len().max(1), Vec::new());
        zone[0].push(object);
        let read = baylee_ai::mana::spell_read(&view, &legal, commander).expect("priced");
        assert_eq!(read.source, source, "pile {pile}");
        assert_eq!(read.price.cmc(), way.cost.cmc(), "no tax from a pile");
    }
}
