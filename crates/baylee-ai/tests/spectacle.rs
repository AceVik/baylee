//! An alternative cost alone in reach at the house's chair, on a real table
//! (report 01a263cb, which the client refused): Skewer the Critics beside two
//! Mountains after an opponent lost life this turn. The engine names `{2}{R}`
//! and spectacle `{R}` (CR 702.137a); the house taps one Mountain for the
//! second and casts it (`policy::full_casts`, which plans each way the engine
//! names).

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use baylee_ai::HeuristicAgent;
use baylee_core::preset::AIProfile;
use baylee_engine::choice::{Pending, PlayerAction};
use common::{ME, THEM, first_main, table};

#[test]
fn the_house_casts_skewer_for_spectacle_with_one_mountain() {
    let mut session = table(
        (
            &["Skewer the Critics"],
            &["Thermo-Alchemist", "Mountain", "Mountain"],
        ),
        (&[], &["Grizzly Bears"]),
    );
    let (legal, view) = first_main(&mut session);
    let alchemist = view
        .battlefield_of(ME)
        .find(|o| o.name == "Thermo-Alchemist")
        .expect("the Alchemist")
        .id;
    let (_, index) = *legal
        .abilities
        .iter()
        .find(|(id, _)| *id == alchemist)
        .expect("its ping is offered");
    session
        .act(
            ME,
            PlayerAction::ActivateAbility {
                source: alchemist,
                ability_index: index,
            },
        )
        .expect("the ping");
    for _ in 0..8 {
        if session.observe_view(ME).stack.is_empty() {
            break;
        }
        let asked = session.pending().asked().expect("someone is asked");
        session
            .act(asked, PlayerAction::PassPriority)
            .expect("a pass");
    }
    assert_eq!(
        session.observe_view(ME).seat(THEM).map(|s| s.life),
        Some(19)
    );

    let agent = HeuristicAgent::new(AIProfile::STEADY);
    for _ in 0..64 {
        let seat = session.pending().asked().expect("someone is asked");
        let (pending, view) = session.view_for_with_context(seat).expect("a view");
        if view.turn > 1 {
            break;
        }
        let action = if seat == ME {
            agent.act(&view, &pending)
        } else {
            match pending {
                Pending::ChooseBlockers { .. } => PlayerAction::DeclareBlockers {
                    blockers: Vec::new(),
                },
                _ => PlayerAction::PassPriority,
            }
        };
        session.act(seat, action).expect("an offered answer");
        let after = session.observe_view(ME);
        if after
            .graveyards
            .get(usize::from(ME.get()))
            .is_some_and(|yard| yard.iter().any(|o| o.name == "Skewer the Critics"))
        {
            assert_eq!(
                after
                    .battlefield_of(ME)
                    .filter(|o| o.name == "Mountain" && o.status.is_tapped())
                    .count(),
                1,
                "one Mountain paid spectacle"
            );
            return;
        }
    }
    panic!("the house never cast Skewer the Critics");
}
