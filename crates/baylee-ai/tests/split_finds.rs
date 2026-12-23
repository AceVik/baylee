//! "Target opponent chooses" of the cards another player searched for, at the
//! house's chair on a real table: Intuition gives one of them to the hand,
//! Gifts Ungiven buries two, and the house never hands over the best card.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::preset::RULES_REVISION;
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_gamehost::Session;
use common::{ME, THEM, first_main, preset};

const LANDS: [&str; 6] = ["Island"; 6];

/// `ME` casts `spell` at `THEM`, finds the cards of these names in this order,
/// and everything goes on until the house at `THEM` has chosen among them: what
/// it left to the graveyard, by name.
fn buried(spell: &str, finds: &[&str]) -> Vec<String> {
    let mut preset = preset((&[spell], &LANDS), (&[], &[]), 915);
    preset.house_rules.rules_revision = RULES_REVISION;
    let mut session = Session::new(&preset).expect("a table");
    session.take_over(ME);
    session.take_over(THEM);
    first_main(&mut session);
    let mut wanted: Vec<&str> = finds.to_vec();
    for _ in 0..64 {
        let asked = session.pending().asked().expect("someone is asked");
        let (pending, view) = session.view_for_with_context(asked).expect("a view");
        let named = |id: ObjectId| {
            view.looking_at
                .iter()
                .find(|card| card.id == id)
                .map(|card| card.name.to_string())
                .expect("a found card is looked at")
        };
        let action = match &pending {
            Pending::ChooseCards { options, .. } if asked == THEM => {
                assert_eq!(options.len(), finds.len(), "the cards found");
                let found: Vec<(ObjectId, String)> =
                    options.iter().map(|id| (*id, named(*id))).collect();
                // The chair itself answers, which is told what is asked of it.
                assert!(session.release(THEM));
                session.pump_at_most(1);
                let mut names: Vec<String> = found
                    .into_iter()
                    .filter(|(id, _)| {
                        let card = session.state().object(*id).expect("a card");
                        card.zone == baylee_engine::zone::Zone::Graveyard
                    })
                    .map(|(_, name)| name)
                    .collect();
                names.sort();
                return names;
            }
            // The search takes the cards at once or one after the other.
            Pending::ChooseCards { options, max, .. } => {
                let take = usize::from(*max).min(wanted.len());
                let objects = wanted
                    .drain(..take)
                    .map(|name| {
                        *options
                            .iter()
                            .find(|id| named(**id) == name)
                            .unwrap_or_else(|| panic!("{name} is in the library"))
                    })
                    .collect();
                PlayerAction::ChooseObjects { objects }
            }
            Pending::Priority { .. } if asked == THEM => PlayerAction::PassPriority,
            _ => house(&session, asked),
        };
        session.act(asked, action).expect("an offered answer");
    }
    panic!("the opponent was never asked");
}

fn house(session: &Session, seat: PlayerId) -> PlayerAction {
    session.house_action(seat).expect("the house has an answer")
}

/// "Target opponent chooses one. Put that card into your hand": with six lands
/// in play a seventh is worth least to the player who searched.
#[test]
fn intuition_gets_the_least_card() {
    let finds = [
        "Elesh Norn, Mother of Machines",
        "Plains",
        "Jace, the Mind Sculptor",
    ];
    assert_eq!(
        buried("Intuition", &finds),
        ["Elesh Norn, Mother of Machines", "Jace, the Mind Sculptor"]
    );
}

/// "Target opponent chooses two of those cards. Put the chosen cards into your
/// graveyard and the rest into your hand": the two best are buried.
#[test]
fn gifts_ungiven_loses_the_two_best_cards() {
    let finds = [
        "Plains",
        "Elesh Norn, Mother of Machines",
        "Arcane Sanctum",
        "Jace, the Mind Sculptor",
    ];
    assert_eq!(
        buried("Gifts Ungiven", &finds),
        ["Elesh Norn, Mother of Machines", "Jace, the Mind Sculptor"]
    );
}
