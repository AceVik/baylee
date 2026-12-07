//! The guard against a loop that changes nothing (`llm::position`).

use super::*;

fn told_back(seen: &Seen) -> bool {
    last_user(seen)
        .iter()
        .filter_map(|b| b["text"].as_str())
        .any(|t| t.contains("back exactly where it was"))
}

/// Question `question` at the board's priority, with seat 1's life at
/// `their_life`.
fn at(question: u64, their_life: i32) -> Request {
    let mut request = a_priority();
    request.question = question;
    request.view.seats[1].life = their_life;
    request
}

/// The model plays the Mountain each time: an action, not a pass, which a
/// position is counted after (the view stays as it was, as a loop's does).
fn script_land_plays(provider: &Provider0, questions: std::ops::RangeInclusive<u64>) {
    for q in questions {
        provider.script(Scripted::ok(claude(&[(
            &format!("toolu_{q}"),
            "decide",
            json!({"ask": format!("q{q}"), "pick": ["a1"]}),
        )])));
    }
}

/// GPT-6.1 Sol cast Arcane Signet and Sol Ring off each other under
/// Tidespout Tyrant for a whole main phase (game 01a24cd0, 06.12.2026):
/// every round left the table as it was. The first time the position comes
/// back in its step the model is told; the time after, the seat passes
/// without a call.
#[tokio::test]
async fn a_position_that_comes_back_is_told_and_then_passed() {
    let (base, provider) = stand_in().await;
    script_land_plays(&provider, 12..=15);
    let mind = mind(&base, Provider::Anthropic, |_| {});
    for q in 12..=14 {
        mind.decide(at(q, 20)).await.expect("an answer");
    }
    let fourth = mind.decide(at(15, 20)).await.expect("the fourth");
    assert_eq!(fourth.action, PlayerAction::PassPriority);
    let seen = provider.seen();
    assert_eq!(seen.len(), 3, "the fourth is passed without a call");
    assert!(!told_back(&seen[0]) && !told_back(&seen[1]));
    assert!(told_back(&seen[2]), "{:?}", last_user(&seen[2]));
}

/// A loop that gains something changes the position, and is the player's
/// to run (CR 732.2): never told, never passed.
#[tokio::test]
async fn a_position_that_changes_is_never_stopped() {
    let (base, provider) = stand_in().await;
    script_land_plays(&provider, 12..=14);
    let mind = mind(&base, Provider::Anthropic, |_| {});
    for (q, life) in [(12, 20), (13, 19), (14, 18)] {
        mind.decide(at(q, life)).await.expect("an answer");
    }
    let seen = provider.seen();
    assert_eq!(seen.len(), 3, "every question is the model's");
    assert!(seen.iter().all(|s| !told_back(s)));
}

/// The same question asked again (a refused answer) is the same position
/// once, and a new step counts afresh.
#[test]
fn a_question_asked_again_and_a_new_step_are_not_a_position_back() {
    use crate::llm::position::Positions;
    let mut positions = Positions::default();
    let first = at(12, 20);
    assert_eq!(positions.count(&first.view), 1);
    assert_eq!(positions.count(&first.view), 2);
    let mut later = at(13, 20);
    later.view.step = baylee_view::Step::End;
    assert_eq!(positions.count(&later.view), 1, "a new step counts afresh");
}

/// The position is read without object ids: a card that left and came back
/// is a new object with a new id (CR 400.7), the same card on the table.
#[test]
fn a_position_does_not_read_object_ids() {
    let first = at(12, 20);
    let mut renamed = at(12, 20);
    for object in &mut renamed.view.battlefield {
        object.id = baylee_core::ids::ObjectId::new(object.id.slot() + 1000, 0);
    }
    assert_eq!(
        crate::llm::position::fingerprint(&first.view),
        crate::llm::position::fingerprint(&renamed.view)
    );
    let mut tapped = at(12, 20);
    tapped.view.battlefield[0].status = baylee_view::ObjectStatus::TAPPED;
    assert_ne!(
        crate::llm::position::fingerprint(&first.view),
        crate::llm::position::fingerprint(&tapped.view)
    );
}

/// A position reached after the seat passed is someone else's doing or the
/// game going on: never counted, so a run of passes is never stopped.
#[tokio::test]
async fn a_position_after_a_pass_is_not_counted() {
    let (base, provider) = stand_in().await;
    for q in 12..=15 {
        provider.script(Scripted::ok(claude(&[(
            &format!("toolu_{q}"),
            "decide",
            json!({"ask": format!("q{q}"), "pick": ["p"]}),
        )])));
    }
    let mind = mind(&base, Provider::Anthropic, |_| {});
    for q in 12..=15 {
        mind.decide(at(q, 20)).await.expect("a pass");
    }
    let seen = provider.seen();
    assert_eq!(seen.len(), 4, "every question is the model's");
    assert!(seen.iter().all(|s| !told_back(s)));
}
