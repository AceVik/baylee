//! A click's automatic payment on real tables: which permanents it leaves
//! untapped for the rest of the hand (report 01a26509).
use super::*;
use crate::activation_payment_tests::{object, settle_stack as resolve, table_holding};
use crate::modesheet_tests::{cast, sync};
use baylee_client_core::touch::Answer;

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

