//! What the player is told: that a press is on its way, why one was refused,
//! and what the house did while nobody looked.
use super::super::pack::Shade;
use super::acceptance::picking;
use super::*;
use crate::lobby::tests::front_keys::press_key;
use bevy::input::keyboard::Key;

fn count<C: Component>(app: &mut App) -> usize {
    let mut found = app.world_mut().query::<&C>();
    found.iter(app.world()).count()
}

/// A slow line took a press without a word, and every further one as well.
#[test]
fn a_pick_on_its_way_is_seen_and_no_second_one_goes_out() {
    let (mut app, pod) = picking();
    press(&mut app, Press::Draft(Action::Choose(slot(1, 1, 3))));
    let cards = lobby(&app).draft.picking().unwrap().pack.len();
    assert_eq!(count::<Shade>(&mut app), 0);
    // The pick went out and nothing has come back yet.
    lobby_mut(&mut app).draft.request = Some(InFlight {
        reply: Reply::default(),
        what: What::Pick,
        age: 0.,
    });
    app.update();
    assert!(said(&mut app).contains("Sending…"));
    assert_eq!(
        count::<Shade>(&mut app),
        cards - 1,
        "all but the chosen one"
    );
    assert!(!presses(&mut app).contains(&Press::Draft(Action::Confirm)));
    press(&mut app, Press::Draft(Action::Choose(slot(1, 1, 5))));
    assert_eq!(lobby(&app).draft.card, Some(3), "the card that was sent");
    assert!(acts(&pod).is_empty());
    lobby_mut(&mut app).draft.request = None;
    app.update();
    assert_eq!(count::<Shade>(&mut app), 0);
    press(&mut app, Press::Draft(Action::Choose(slot(1, 1, 5))));
    assert_eq!(lobby(&app).draft.card, Some(5));
}

/// The button that waits for a choice says so once, not again in a hint
/// over it.
#[test]
fn what_the_button_waits_for_is_said_once() {
    let (mut app, _) = picking();
    assert_eq!(said(&mut app).matches("Choose a card").count(), 1);
}

/// Why the gateway did not take a deck was said on the draft's page, which
/// the builder stands over.
#[test]
fn a_refused_deck_is_said_in_the_builder() {
    let (mut app, _) = building(300);
    let refused = "Your deck was not handed in: No such card in your pool.";
    let fault = || Err(Fault::said("No such card in your pool.".into()));
    answer(&mut app, What::Deck, fault());
    assert!(super::super::builds(lobby(&app)));
    assert!(said(&mut app).contains(refused), "{}", said(&mut app));
    // So is a line that broke, where the builder stands alone as well.
    lobby_mut(&mut app).draft.failures = 9;
    app.update();
    assert!(said(&mut app).contains("Connection lost."));
    lobby_mut(&mut app).draft.failures = 0;
    app.update();
    assert!(said(&mut app).contains(refused));
    // The next try takes the sentence back.
    press(&mut app, Press::Build(BuildPress::SaveDeck));
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    app.update();
    assert!(!said(&mut app).contains(refused));
}

/// The deck went out by itself in the last seconds, from another page of the
/// lobby, and the gateway would not have it.
#[test]
fn a_deck_refused_in_the_last_seconds_is_said_wherever_the_player_is() {
    let (mut app, _) = building(300);
    press(&mut app, Press::Build(BuildPress::CloseBuilder));
    lobby_mut(&mut app).read_book(crate::lobby::Chapter::Decks);
    app.update();
    assert!(!lobby(&app).draft.open);
    answer(&mut app, What::Deck, Err(Fault::said("Too late.".into())));
    assert_eq!(
        lobby(&app).lobby.status(),
        "Your deck was not handed in: Too late."
    );
    // A reading nobody asked for says nothing there.
    lobby_mut(&mut app).lobby.say("");
    answer(&mut app, What::Read, Err(Fault::said("Busy.".into())));
    assert_eq!(lobby(&app).lobby.status(), "");
}

/// One card a minute was taken while the player was in the library. The page
/// named a card only where two had come at once.
#[test]
fn every_card_the_house_took_meanwhile_is_named() {
    let (mut app, pod) = picking();
    lobby_mut(&mut app).read_book(crate::lobby::Chapter::Decks);
    app.update();
    for _ in 0..3 {
        pod.time_out();
        lobby_mut(&mut app).draft.interval = f32::MAX;
        app.update();
        app.update();
    }
    lobby_mut(&mut app).hub = Hub::Play;
    app.update();
    press(&mut app, Press::Draft(Action::Open));
    app.update();
    let taken = lobby(&app).draft.view().unwrap().pool.clone();
    assert_eq!(taken.len(), 3);
    assert_eq!(lobby(&app).draft.journey.away(), taken);
    assert!(said(&mut app).contains("While you were away the house picked"));
    // Before the player's eyes it is the last pick that says so.
    press(&mut app, Press::Draft(Action::Dismiss));
    pod.time_out();
    lobby_mut(&mut app).draft.interval = f32::MAX;
    app.update();
    app.update();
    assert!(lobby(&app).draft.journey.away().is_empty());
    assert!(lobby(&app).draft.journey.last().unwrap().house);
}

/// P opens the pool where it has no room beside the pack, but a P written in
/// the chat, or in any other field over the lobby, is a letter.
#[test]
fn a_letter_written_elsewhere_does_not_open_the_pool() {
    let (mut app, _) = picking();
    crate::lobby::tests::sized(&mut app, 420.);
    app.update();
    app.update();
    assert!(lobby(&app).draft.single);
    let p = |app: &mut App| press_key(app, KeyCode::KeyP, Key::Character("p".into()), &[]);
    app.init_resource::<crate::social::ChatUi>();
    let caret = |app: &mut App, typing: bool| {
        let mut chat = app.world_mut().resource_mut::<crate::social::ChatUi>();
        chat.typing = typing;
        app.update();
    };
    caret(&mut app, true);
    p(&mut app);
    assert!(!lobby(&app).draft.pool_open);
    caret(&mut app, false);
    p(&mut app);
    assert!(lobby(&app).draft.pool_open);
}
