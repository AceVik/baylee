//! A click's automatic payment on real tables: which permanents it leaves
//! untapped for the rest of the hand (report 01a26509), and which way to
//! cast it pays for when the printed cost is out of reach (report 01a263cb).
use super::*;
use crate::activation_payment_tests::{object, settle_stack as resolve, table_holding};
use crate::modesheet_tests::{cast, sync};
use baylee_client_core::touch::Answer;
use baylee_engine::choice::{CastModeKind, Pending, PlayerAction};
use baylee_engine::engine::Engine;
use baylee_gamehost::RegistryLookup;

const ME: PlayerId = PlayerId::new(0);

/// The hand card named `name`.
fn in_hand(duel: &Duel, name: &str) -> ObjectId {
    duel.view
        .as_ref()
        .and_then(|view| view.hand.iter().find(|card| card.name == name))
        .unwrap_or_else(|| panic!("no {name} in hand"))
        .id
}

/// Whether the permanent `id` is tapped, as the seat's view shows it.
fn tapped(duel: &Duel, id: ObjectId) -> bool {
    duel.view
        .as_ref()
        .and_then(|view| view.object(id))
        .is_some_and(|o| o.status.is_tapped())
}

/// The hands of report 01a26509 that tie or tip the old ranking: one or two
/// white one-drops beside Ajani's Pridemate and Eaten Alive. With the Verge
/// lowest in object order (as in the report: Verge 66, Plains 98 and 99) the
/// client tapped it for the Pridemate's `{1}`; above the Plains it did not,
/// with one white card, which is why both orders are asked.
const HANDS: [&[&str]; 2] = [
    &["Ajani's Pridemate", "Eaten Alive", "Savannah Lions"],
    &[
        "Ajani's Pridemate",
        "Eaten Alive",
        "Savannah Lions",
        "Savannah Lions",
    ],
];

const BOARDS: [&[&str]; 2] = [
    &["Bleachbone Verge", "Plains", "Plains", "Helpful Hunter"],
    &["Plains", "Plains", "Bleachbone Verge", "Helpful Hunter"],
];

/// Report 01a26509: the generic `{1}` of Ajani's Pridemate is paid by a
/// Plains, and Bleachbone Verge, the only black source and a white one too,
/// stays for the Eaten Alive in hand, whatever the order of the board and
/// however much white the rest of the hand wants.
#[test]
fn the_only_black_source_is_kept_when_a_plains_pays_the_generic() {
    for hand in HANDS {
        for board in BOARDS {
            let engine = table_holding(board, &["Grizzly Bears"], hand);
            let mut duel = Duel {
                mana_payment: baylee_ai::mana::Payment::Heuristic,
                ..Duel::default()
            };
            sync(&mut duel, &engine);
            let verge = object(&duel, "Bleachbone Verge");
            let pridemate = in_hand(&duel, "Ajani's Pridemate");
            let plan = crate::mana_for(&duel, pridemate).expect("two Plains pay {1}{W}");
            assert_eq!(plan.taps(), 2, "{hand:?} over {board:?}");
            assert!(
                plan.steps.iter().all(|step| step.source != verge),
                "{hand:?} over {board:?}: the Verge was tapped: {plan:?}"
            );
        }
    }
}

/// The same ranking leaves a painland's coloured tap out: it costs a life.
/// Yavimaya Coast pays the `{1}` of Elvish Visionary with its `{C}`, and the
/// Island stays for the Opt in hand, whatever the order of the board, as it
/// did before the Verge's second colour was counted.
#[test]
fn a_painland_pays_the_generic_and_the_island_stays() {
    for board in [
        &["Forest", "Island", "Yavimaya Coast"][..],
        &["Yavimaya Coast", "Island", "Forest"][..],
    ] {
        let engine = table_holding(board, &[], &["Elvish Visionary", "Opt", "Wild Nacatl"]);
        let mut duel = Duel {
            mana_payment: baylee_ai::mana::Payment::Heuristic,
            ..Duel::default()
        };
        sync(&mut duel, &engine);
        let island = object(&duel, "Island");
        let visionary = in_hand(&duel, "Elvish Visionary");
        let plan = crate::mana_for(&duel, visionary).expect("{1}{G} is paid");
        assert_eq!(plan.taps(), 2, "{board:?}");
        assert!(
            plan.steps.iter().all(|step| step.source != island),
            "{board:?}: the Island was tapped: {plan:?}"
        );
    }
}

/// Report 01a26509, the click: the Heuristic payment of a click on the
/// Pridemate taps the two Plains, the Pridemate resolves, and the Eaten Alive
/// beside it is still in reach, its black from the Verge and its creature
/// to sacrifice on the table.
#[test]
fn after_the_pridemate_the_eaten_alive_is_still_in_reach() {
    let mut engine = table_holding(BOARDS[0], &["Grizzly Bears"], HANDS[0]);
    let mut duel = Duel {
        mana_payment: baylee_ai::mana::Payment::Heuristic,
        ..Duel::default()
    };
    sync(&mut duel, &engine);
    let verge = object(&duel, "Bleachbone Verge");
    let pridemate = in_hand(&duel, "Ajani's Pridemate");
    let eaten = in_hand(&duel, "Eaten Alive");
    assert!(duel.reachable.contains(&pridemate));
    assert_eq!(input::activate_card(&mut duel, pridemate), Answer::Took);
    input::fire_armed(&mut duel);
    cast(&mut duel, &mut engine);
    assert_eq!(duel.last_error, None);
    assert!(!tapped(&duel, verge), "the Verge paid the Pridemate");
    resolve(&mut engine);
    sync(&mut duel, &engine);
    assert!(
        duel.view
            .as_ref()
            .is_some_and(|view| view.battlefield_of(ME).any(|o| o.id == pridemate)),
        "the Pridemate is on the battlefield"
    );
    assert!(
        duel.reachable.contains(&eaten),
        "Eaten Alive is out of reach after the Pridemate"
    );
}

/// Seat 0 at its main phase with `board` and `hand`, after Thermo-Alchemist
/// pinged the opponent: an opponent lost life this turn, so spectacle is
/// open (CR 702.137a).
fn after_a_ping(board: &[&str], hand: &[&str]) -> (Engine<RegistryLookup>, Duel) {
    let mut engine = table_holding(board, &["Grizzly Bears"], hand);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let alchemist = object(&duel, "Thermo-Alchemist");
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("seat 0 holds priority");
    };
    let (_, index) = *legal
        .abilities
        .iter()
        .find(|(id, _)| *id == alchemist)
        .expect("the Alchemist's ping is offered");
    engine
        .apply(
            ME,
            PlayerAction::ActivateAbility {
                source: alchemist,
                ability_index: index,
            },
        )
        .expect("the ping");
    resolve(&mut engine);
    assert_eq!(engine.state().players[1].life, 19, "the opponent lost life");
    sync(&mut duel, &engine);
    (engine, duel)
}

/// Report 01a263cb: Skewer the Critics beside two Mountains after an
/// opponent lost life. The engine names `{2}{R}` and spectacle `{R}`; only
/// the second is in reach. The card was lit and the click refused it
/// ("costs unavailable"); it now arms spectacle, taps one Mountain and casts
/// it, and the other Mountain stays untapped.
#[test]
fn a_spectacle_alone_in_reach_is_armed_tapped_for_and_cast() {
    let (mut engine, mut duel) = after_a_ping(
        &["Thermo-Alchemist", "Mountain", "Mountain"],
        &["Skewer the Critics"],
    );
    let skewer = in_hand(&duel, "Skewer the Critics");
    let ways: Vec<CastModeKind> = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
        .expect("priority")
        .cast_ways
        .iter()
        .filter(|(card, _)| *card == skewer)
        .map(|(_, way)| way.kind)
        .collect();
    assert_eq!(ways, [CastModeKind::Normal, CastModeKind::Alternative(0)]);
    assert!(duel.reachable.contains(&skewer), "the card is lit");
    assert_eq!(
        crate::mana_for(&duel, skewer).map(|plan| plan.taps()),
        Some(1),
        "the hover's plan is spectacle's"
    );

    assert_eq!(input::activate_card(&mut duel, skewer), Answer::Took);
    assert_eq!(duel.last_error, None);
    assert_eq!(
        duel.cast_answer,
        Some((skewer, CastModeKind::Alternative(0)))
    );
    let Some(Armed {
        deed: Deed::Run {
            plan,
            then: RunEnd::Cast,
        },
        ..
    }) = &duel.armed
    else {
        panic!("a payment is armed, got {:?}", duel.armed);
    };
    assert_eq!(plan.taps(), 1);

    input::fire_armed(&mut duel);
    // The run, the cast and the way remembered; the target is the player's
    // to click, and the payment follows it.
    for _ in 0..4 {
        cast(&mut duel, &mut engine);
        let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
            break;
        };
        let bears = options
            .iter()
            .copied()
            .find(|id| {
                duel.view
                    .as_ref()
                    .and_then(|view| view.object(*id))
                    .is_some_and(|o| o.controller == PlayerId::new(1))
            })
            .expect("their Bears are a target");
        engine
            .apply(
                ME,
                PlayerAction::ChooseObjects {
                    objects: vec![bears],
                },
            )
            .expect("the target");
        sync(&mut duel, &engine);
    }
    assert_eq!(duel.last_error, None);
    let view = duel.view.as_ref().expect("a view");
    assert!(
        view.stack.iter().any(|o| o.name == "Skewer the Critics"),
        "Skewer is cast: {:?}",
        engine.pending()
    );
    let mountains: Vec<bool> = view
        .battlefield_of(ME)
        .filter(|o| o.name == "Mountain")
        .map(|o| o.status.is_tapped())
        .collect();
    assert_eq!(
        mountains.iter().filter(|t| **t).count(),
        1,
        "one Mountain paid spectacle: {mountains:?}"
    );
}

/// The same rule for a mode with a price of its own: a Cyclonic Rift with no
/// nonland permanent to bounce is cast only overloaded (CR 702.96a), and
/// seven Islands pay it. The click arms the overload, remembered as the way,
/// and the cast taps all seven.
#[test]
fn an_overload_alone_in_reach_is_armed_at_its_own_price() {
    let mut engine = table_holding(&["Island"; 7], &[], &["Cyclonic Rift"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let rift = in_hand(&duel, "Cyclonic Rift");
    assert!(duel.reachable.contains(&rift), "overload is in reach");
    assert_eq!(input::activate_card(&mut duel, rift), Answer::Took);
    assert!(
        matches!(duel.cast_answer, Some((card, CastModeKind::Mode(_))) if card == rift),
        "the overload is the way: {:?}",
        duel.cast_answer
    );
    let Some(Armed {
        deed: Deed::Run { plan, .. },
        ..
    }) = &duel.armed
    else {
        panic!("a payment is armed, got {:?}", duel.armed);
    };
    assert_eq!(plan.taps(), 7);
    input::fire_armed(&mut duel);
    cast(&mut duel, &mut engine);
    assert_eq!(duel.last_error, None);
    let view = duel.view.as_ref().expect("a view");
    assert!(
        view.stack.iter().any(|o| o.name == "Cyclonic Rift"),
        "the Rift is cast: {:?}",
        engine.pending()
    );
    assert!(
        view.battlefield_of(ME)
            .filter(|o| o.name == "Island")
            .all(|o| o.status.is_tapped()),
        "seven Islands paid the overload"
    );
}

/// An alternative cost alone in reach that does more than lower the price
/// is named before anything is tapped: Mulldrifter beside three Islands is
/// cast only for its evoke `{2}{U}`, which sacrifices it as it enters, so
/// the click opens a chooser of one row, as a dash alone does. The row arms
/// the evoke, remembered as the way. Before, the card was lit and the click
/// refused it, as Skewer's was.
#[test]
fn an_evoke_alone_in_reach_is_named_by_a_chooser_of_one_row() {
    let engine = table_holding(&["Island"; 3], &[], &["Mulldrifter"]);
    let mut duel = Duel::default();
    sync(&mut duel, &engine);
    let drifter = in_hand(&duel, "Mulldrifter");
    assert!(duel.reachable.contains(&drifter), "the evoke is in reach");
    assert_eq!(input::activate_card(&mut duel, drifter), Answer::Took);
    assert!(duel.armed.is_none(), "nothing is armed unnamed");
    let kinds: Vec<CastModeKind> = duel
        .cast_menu
        .as_ref()
        .expect("a chooser")
        .modes
        .iter()
        .map(|mode| mode.kind)
        .collect();
    assert_eq!(kinds, [CastModeKind::Alternative(0)]);
    input::take_cast_row(&mut duel, 0);
    assert_eq!(
        duel.cast_answer,
        Some((drifter, CastModeKind::Alternative(0)))
    );
    let Some(Armed {
        deed: Deed::Run { plan, .. },
        ..
    }) = &duel.armed
    else {
        panic!("the row arms the evoke, got {:?}", duel.armed);
    };
    assert_eq!(plan.taps(), 3);
}
