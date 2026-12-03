//! The assistant's controls are live only where Central offers it, and
//! drawn off with the reason everywhere else (owner, 3.12.2026).

use super::Assist;
use baylee_client_core::assistant::{Offer, Task, Tier, TierOffer};
use baylee_client_core::i18n::Phrase;

fn offer(tasks: Vec<Task>) -> Offer {
    Offer {
        tasks,
        tiers: vec![TierOffer {
            tier: Tier::Low,
            within_secs: 20,
        }],
        provider: "DeepSeek".into(),
        left: 30,
        daily: 30,
    }
}

#[test]
fn without_a_central_account_every_control_asks_for_a_sign_in() {
    let assist = Assist::default();
    for task in [Task::Search, Task::Table, Task::Deck] {
        assert_eq!(assist.off(task), Some(Phrase::AssistNeedsCentral));
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_central_that_offers_nothing_says_so() {
    let mut assist = Assist {
        io: super::io::Io::for_session(1),
        ..Assist::default()
    };
    // Not asked yet, or a Central without the assistant.
    assert_eq!(assist.off(Task::Search), Some(Phrase::AssistNotOffered));
    // Configured, but with no tier: nothing can be asked.
    assist.core.offer = Some(Offer {
        tiers: Vec::new(),
        ..offer(vec![Task::Search])
    });
    assert_eq!(assist.off(Task::Search), Some(Phrase::AssistNotOffered));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn what_central_offers_is_live_and_the_rest_stays_off() {
    let mut assist = Assist {
        io: super::io::Io::for_session(1),
        ..Assist::default()
    };
    assist.core.offer = Some(offer(vec![Task::Search, Task::Deck]));
    assert_eq!(assist.off(Task::Search), None);
    assert_eq!(assist.off(Task::Deck), None);
    assert_eq!(assist.off(Task::Table), Some(Phrase::AssistNotOffered));
}
