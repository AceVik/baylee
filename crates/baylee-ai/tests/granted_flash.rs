//! Flash an effect grants (Sigarda's Aid: "You may cast Aura and Equipment
//! spells as though they had flash", CR 601.3b) at the house's chair, on a
//! real table.
//!
//! The engine offers the Equipment in an opponent's turn (`payable`, its
//! timing asked with the grant); the view has no field for a grant by a
//! filter, and the house read flash off the printed card alone, so it never
//! tapped for one there. From `AIProfile::GRANTED_FLASH` it reads the
//! engine's offer and times the card as it times a flash creature: not in
//! the opponent's upkeep, draw step or main phase, but once they attack or
//! in their end step.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use baylee_ai::HeuristicAgent;
use baylee_core::preset::AIProfile;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use baylee_view::{Phase, Step};
use common::{ME, THEM, table};

/// What the house did in the opponent's turn: the step of its first answer
/// that was not a pass, and whether the Bonesplitter stands on its side when
/// that turn is over.
#[derive(Debug, PartialEq, Eq)]
struct TheirTurn {
    first_act: Option<(Phase, Step)>,
    equipment_out: bool,
}

/// The answer that moves a table on without playing: keep, pass, attack
/// with nothing.
fn idle(pending: &Pending) -> PlayerAction {
    match pending {
        Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
        Pending::Priority { .. } => PlayerAction::PassPriority,
        Pending::ChooseAttackers { .. } => PlayerAction::DeclareAttackers {
            attackers: Vec::new(),
        },
        other => panic!("unexpected setup decision {other:?}"),
    }
}

/// `ME` holds a Bonesplitter beside Sigarda's Aid, two Plains and a Grizzly
/// Bears; the opponent has nothing. `ME`'s own turn is passed by the test, so
/// the Bonesplitter is still in hand when the opponent's turn begins; there
/// `agent` answers every question `ME` is asked.
fn their_turn(agent: &HeuristicAgent) -> TheirTurn {
    let mut session: Session = table(
        (
            &["Bonesplitter"],
            &["Sigarda's Aid", "Plains", "Plains", "Grizzly Bears"],
        ),
        (&[], &[]),
    );
    let mut first_act = None;
    for _ in 0..512 {
        let seat = session.pending().asked().expect("someone is asked");
        let (pending, view) = session.view_for_with_context(seat).expect("a view");
        if view.active == ME && view.turn > 1 {
            let equipment_out = view
                .battlefield_of(ME)
                .any(|o| o.name.as_str() == "Bonesplitter");
            return TheirTurn {
                first_act,
                equipment_out,
            };
        }
        let action = if seat == ME && view.active == THEM {
            let action = agent.act(&view, &pending);
            if first_act.is_none() && action != PlayerAction::PassPriority {
                first_act = Some((view.phase, view.step));
            }
            action
        } else {
            idle(&pending)
        };
        session.act(seat, action).expect("an offered answer");
    }
    panic!("the opponent's turn did not end");
}

/// From `GRANTED_FLASH`, every level that times its instants holds the
/// Equipment through the opponent's upkeep, draw step and main phase and
/// casts it before their turn is out; the generation before it never casts
/// it there.
#[test]
fn the_house_casts_an_equipment_sigardas_aid_gives_flash_in_the_opponents_turn() {
    for (name, profile) in [
        ("STEADY", AIProfile::STEADY),
        ("SHARP", AIProfile::SHARP),
        ("CASUAL", AIProfile::CASUAL),
    ] {
        let turn = their_turn(&HeuristicAgent::new(profile));
        let (phase, step) = turn
            .first_act
            .unwrap_or_else(|| panic!("{name}: the house never acted in their turn"));
        assert!(
            !matches!(step, Step::Upkeep | Step::Draw)
                && !matches!(phase, Phase::FirstMain | Phase::SecondMain),
            "{name}: a lasting card is cast once they attack or in their end \
             step, not in {phase:?}/{step:?}"
        );
        assert!(
            turn.equipment_out,
            "{name}: the Bonesplitter is on the battlefield before their turn ends"
        );

        let before = their_turn(&HeuristicAgent::new(
            profile.at_generation(AIProfile::UNTAP_HOLDS),
        ));
        assert_eq!(
            before,
            TheirTurn {
                first_act: None,
                equipment_out: false,
            },
            "{name}: the generation before it never cast it there"
        );
    }
}
