//! The keys of the open zone dialog (`docs/keyboard-map/zones.md` §"The zone
//! dialog"), pressed at the table's real keyboard system: what takes a card,
//! what sends, what only looks, and that a key which passes at the table or
//! acts on the card under the pointer reaches nothing behind the dialog. The
//! counter-tests stand beside them: with no dialog up, `Space` passes again.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::hud::tray::{Stand, TrayOrder};
use baylee_client_core::browser::SortKey;
use baylee_client_core::browser::frame::Dock;
use baylee_client_core::browser::spot::Spot;
use bevy::input::ButtonInput;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::{App, Entity, KeyCode};

/// `duel` in an app with the table's whole keyboard system, its cards drawn in
/// the order the question names them.
pub(super) fn under_the_keyboard(duel: crate::Duel) -> (App, Entity) {
    use bevy::prelude::*;
    let cards = duel
        .interaction
        .as_ref()
        .map_or_default(|asked| asked.selectable().to_vec());
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
        .insert_resource(TrayOrder {
            listed: cards.clone(),
            cards,
            across: 1,
            right: None,
        })
        .add_message::<KeyboardInput>()
        .init_resource::<Keystrokes>()
        .insert_resource(duel)
        .add_systems(PreUpdate, deliver_keystrokes)
        .add_systems(Update, keyboard);
    let window = app.world_mut().spawn_empty().id();
    app.update();
    (app, window)
}

pub(super) fn a_key(
    app: &mut App,
    window: Entity,
    code: KeyCode,
    logical: Key,
    text: Option<&str>,
) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(code);
    app.world_mut()
        .resource_mut::<Keystrokes>()
        .0
        .push(KeyboardInput {
            key_code: code,
            logical_key: logical,
            state: bevy::input::ButtonState::Pressed,
            text: text.map(Into::into),
            repeat: false,
            window,
        });
    app.update();
    // Up again, or the same key pressed next would be one held down.
    let mut held = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    held.release(code);
    held.clear();
}

/// Presses keys one after another, each by what is printed on it. `Ctrl+` and
/// `Shift+` before it are held for it.
fn plays(app: &mut App, window: Entity, keys: &[&str]) {
    for name in keys {
        let mut held = Vec::new();
        let mut key = *name;
        for (word, code) in [
            ("Ctrl+", KeyCode::ControlLeft),
            ("Shift+", KeyCode::ShiftLeft),
        ] {
            if let Some(rest) = key.strip_prefix(word) {
                held.push(code);
                key = rest;
            }
        }
        for code in &held {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.press(*code);
        }
        let code = match key {
            "Enter" => KeyCode::Enter,
            "Space" => KeyCode::Space,
            "Esc" => KeyCode::Escape,
            "Tab" => KeyCode::Tab,
            "Up" => KeyCode::ArrowUp,
            "Down" => KeyCode::ArrowDown,
            "Right" => KeyCode::ArrowRight,
            "Left" => KeyCode::ArrowLeft,
            "d" => KeyCode::KeyD,
            "0" => KeyCode::Digit0,
            "j" => KeyCode::KeyJ,
            "n" => KeyCode::KeyN,
            "o" => KeyCode::KeyO,
            "r" => KeyCode::KeyR,
            "z" => KeyCode::KeyZ,
            other => panic!("no such key here: {other}"),
        };
        a_key(app, window, code, printed_on(code), None);
        for code in &held {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.release(*code);
        }
    }
}

fn duel(app: &App) -> &crate::Duel {
    app.world().resource::<crate::Duel>()
}

fn picked(app: &App) -> Vec<ObjectId> {
    let asked = duel(app).interaction.as_ref().expect("the question stands");
    asked.selected().collect()
}

fn chose(cards: &[u32]) -> [PlayerAction; 1] {
    [PlayerAction::ChooseObjects {
        objects: cards.iter().map(|card| obj(*card)).collect(),
    }]
}

/// A search whose box has the keyboard, as `browser_takes_the_keyboard` leaves
/// it.
fn searching(min: u8) -> (App, Entity) {
    let mut duel = duel_searching(min);
    duel.browser.start_typing();
    under_the_keyboard(duel)
}

#[test]
fn comparing_from_the_keyboard_does_not_take_a_card_until_the_pair_stands() {
    use baylee_client_core::test_support::{ViewBuilder, printed};
    let mut game = duel_searching(1);
    game.view = Some(
        ViewBuilder::new(2)
            .with_graveyard(
                0,
                vec![printed(1, 0, "Forest", 1), printed(2, 0, "Island", 2)],
            )
            .build(),
    );
    game.browser.stand_on(Spot::Row(obj(1)));
    let (mut app, window) = under_the_keyboard(game);
    plays(&mut app, window, &["Ctrl+d"]);
    assert!(duel(&app).browser.gathers());
    assert_eq!(duel(&app).browser.compared(), [obj(1)]);
    plays(&mut app, window, &["Right", "Space", "Enter"]);
    assert!(duel(&app).hovered.is_none());
    assert!(duel(&app).browser.compares());
    assert_eq!(picked(&app), []);
    assert!(duel(&app).outbox().is_empty());
    plays(&mut app, window, &["Left", "Space"]);
    assert_eq!(duel(&app).hovered, Some(obj(1)));
    plays(&mut app, window, &["Space", "Enter"]);
    assert_eq!(picked(&app), [obj(1)]);
    a_key(
        &mut app,
        window,
        KeyCode::Equal,
        Key::Character("+".into()),
        Some("+"),
    );
    assert!(duel(&app).browser.gathers());
    assert_eq!(duel(&app).browser.compared(), [obj(1), obj(2)]);
    plays(&mut app, window, &["Ctrl+d", "Left", "Enter"]);
    assert!(duel(&app).browser.compares());
    assert_eq!(duel(&app).browser.compared(), [obj(2), obj(1)]);
    assert_eq!(picked(&app), [obj(1)]);
    plays(&mut app, window, &["Esc"]);
    assert!(!duel(&app).browser.compares());
    assert!(duel(&app).browser.is_open());
    assert_eq!(picked(&app), [obj(1)]);
    plays(&mut app, window, &["Ctrl+d", "Esc"]);
    assert!(!duel(&app).browser.gathers());
    assert_eq!(picked(&app), [obj(1)]);
    assert!(duel(&app).outbox().is_empty());
}

#[test]
fn the_horizontal_keys_cross_between_lists_and_stop_at_a_shorter_list() {
    let (mut app, window) = searching(1);
    app.world_mut().insert_resource(TrayOrder {
        right: Some(3),
        cards: (1..=5).map(obj).collect(),
        across: 1,
        ..TrayOrder::default()
    });
    plays(&mut app, window, &["Down", "Down", "Down", "Right"]);
    assert_eq!(duel(&app).browser.spot(), Some(Spot::Row(obj(5))));
    plays(&mut app, window, &["Left"]);
    assert_eq!(duel(&app).browser.spot(), Some(Spot::Row(obj(2))));
    assert_eq!(picked(&app), []);
}

/// A tutor without a mouse: `Enter` leaves the box for the first card, takes
/// it, and sends it.
#[test]
fn enter_goes_to_the_list_takes_the_card_and_sends_it() {
    let (mut app, window) = searching(1);
    plays(&mut app, window, &["Enter"]);
    assert_eq!(duel(&app).browser.spot(), Some(Spot::Row(obj(1))));
    assert_eq!(picked(&app), [], "going there takes nothing");
    plays(&mut app, window, &["Enter"]);
    assert_eq!(picked(&app), [obj(1)]);
    assert!(duel(&app).outbox().is_empty(), "taking is not sending");
    // Another card is another choice and no second press on the first.
    plays(&mut app, window, &["Down", "Enter"]);
    assert_eq!(picked(&app), [obj(2)]);
    assert!(duel(&app).outbox().is_empty());
    plays(&mut app, window, &["Enter"]);
    assert_eq!(duel(&app).outbox(), chose(&[2]));
}

/// `Ctrl+Enter` sends from anywhere, and only an answer that is one.
#[test]
fn the_sending_key_sends_what_is_complete() {
    let (mut app, window) = searching(1);
    plays(&mut app, window, &["Ctrl+Enter"]);
    assert!(duel(&app).outbox().is_empty(), "nothing was taken yet");
    plays(
        &mut app,
        window,
        &["Down", "Enter", "Up", "Tab", "Tab", "Ctrl+Enter"],
    );
    assert_eq!(duel(&app).outbox(), chose(&[1]));
}

/// `Space` passes at the table, in a rhythm a search arrives in the middle of.
/// Here it shows the card large and sends nothing, however often it is
/// pressed; and with no dialog up it passes again.
#[test]
fn space_shows_the_card_and_answers_nothing() {
    let (mut app, window) = searching(0);
    plays(&mut app, window, &["Down", "Space"]);
    assert_eq!(duel(&app).hovered, Some(obj(1)));
    plays(&mut app, window, &["Down"]);
    assert_eq!(duel(&app).hovered, Some(obj(2)), "it goes along");
    plays(&mut app, window, &["Space", "Space", "Space", "Space"]);
    assert_eq!(duel(&app).hovered, Some(obj(2)));
    plays(&mut app, window, &["Space"]);
    assert_eq!(duel(&app).hovered, None);
    assert_eq!(picked(&app), []);
    assert!(duel(&app).outbox().is_empty());

    let (mut app, window) = under_the_keyboard(window_with(vec![], vec![]));
    plays(&mut app, window, &["Space"]);
    assert_eq!(duel(&app).outbox(), [PlayerAction::PassPriority]);
}

/// A card under the pointer is the ordinary state of a table with a dialog
/// over it, and `Enter` at the table acts on that card. In front of the
/// dialog it does not.
#[test]
fn a_card_under_the_pointer_takes_no_key_from_the_dialog() {
    let (mut app, window) = searching(1);
    plays(&mut app, window, &["Enter", "Enter"]);
    app.world_mut().resource_mut::<crate::Duel>().hovered = Some(obj(7));
    plays(&mut app, window, &["Enter"]);
    assert_eq!(duel(&app).outbox(), chose(&[1]));

    let fired = crate::keys::Fired::of(
        &press(KeyCode::Enter),
        &baylee_client_core::prefs::Keymap::standard(),
    );
    let mut table = duel_searching(1);
    table.hovered = Some(obj(7));
    let mut prefs = crate::prefs::Prefs::default();
    assert!(
        the_click(fired, &mut table, &mut prefs),
        "the card under the pointer would have had it"
    );
    assert!(table.outbox().is_empty());
}

/// No letter is a deed in the dialog: `N` says no at the table, and here it is
/// the beginning of a name, from the box and from the list alike.
#[test]
fn a_letter_is_the_search_boxs_wherever_the_keyboard_stands() {
    let (mut app, window) = searching(0);
    plays(&mut app, window, &["n", "Down", "o"]);
    assert_eq!(duel(&app).browser.filter(), "no");
    assert!(duel(&app).browser.is_typing());
    a_key(&mut app, window, KeyCode::Space, Key::Space, Some(" "));
    assert_eq!(duel(&app).browser.filter(), "no ", "a blank is one too");
    assert!(duel(&app).outbox().is_empty());
}

/// Taking nothing is a button of its own that the keyboard goes to. It asks
/// back once, and the keyboard stands on the way back then: a second `Enter`
/// gives nothing away.
#[test]
fn nothing_is_taken_by_going_to_its_button() {
    let (mut app, window) = searching(0);
    plays(&mut app, window, &["Tab"]);
    assert_eq!(duel(&app).browser.spot(), Some(Spot::Row(obj(1))));
    plays(&mut app, window, &["Tab"]);
    assert_eq!(duel(&app).browser.spot(), Some(Spot::Decline));
    plays(&mut app, window, &["Space"]);
    assert!(!duel(&app).none_is_asked(), "only Enter presses it");
    plays(&mut app, window, &["Enter"]);
    assert!(duel(&app).outbox().is_empty(), "there was a card to take");
    assert!(duel(&app).none_is_asked());
    plays(&mut app, window, &["Enter"]);
    assert!(duel(&app).outbox().is_empty() && !duel(&app).none_is_asked());
    plays(&mut app, window, &["Enter", "Tab"]);
    assert!(duel(&app).none_is_asked());
    assert_eq!(duel(&app).browser.spot(), Some(Spot::Send));
    plays(&mut app, window, &["Enter"]);
    assert_eq!(duel(&app).outbox(), chose(&[]));
}

/// A key held down walks and writes, and never takes and then sends.
#[test]
fn a_held_key_does_not_answer() {
    let (mut app, window) = searching(1);
    plays(&mut app, window, &["Down"]);
    for _ in 0..4 {
        app.world_mut()
            .resource_mut::<Keystrokes>()
            .0
            .push(KeyboardInput {
                key_code: KeyCode::Enter,
                logical_key: Key::Enter,
                state: bevy::input::ButtonState::Pressed,
                text: None,
                repeat: true,
                window,
            });
        app.update();
    }
    assert_eq!(picked(&app), []);
    assert!(duel(&app).outbox().is_empty());
}

/// `Esc` leaves what is innermost: the box, the card shown large, what stands
/// beside the list, the dialog.
/// Nothing chosen and nothing written is lost on the way.
#[test]
fn esc_goes_outwards_one_step_at_a_time() {
    let (mut app, window) = searching(1);
    plays(&mut app, window, &["Down", "Enter", "Space", "n"]);
    let mut own = app.world_mut().resource_mut::<crate::Duel>();
    own.browser.toggle_figures();
    let stands = |app: &App| {
        let duel = duel(app);
        (
            duel.browser.is_typing(),
            duel.hovered.is_some(),
            duel.browser.has_aside(),
            duel.question_is_aside(),
        )
    };
    assert_eq!(stands(&app), (true, true, true, false));
    plays(&mut app, window, &["Esc"]);
    assert_eq!(stands(&app), (false, true, true, false));
    plays(&mut app, window, &["Esc"]);
    assert_eq!(stands(&app), (false, false, true, false));
    plays(&mut app, window, &["Esc"]);
    assert_eq!(stands(&app), (false, false, false, false));
    plays(&mut app, window, &["Esc"]);
    assert_eq!(stands(&app), (false, false, false, true));
    plays(&mut app, window, &["Esc"]);
    assert_eq!(stands(&app), (false, false, false, false));
    assert_eq!(picked(&app), [obj(1)]);
    assert_eq!(duel(&app).browser.filter(), "n");
    assert!(duel(&app).outbox().is_empty());
}

/// `Ctrl+J` opens the assistant with the caret in it. What is written there is
/// written nowhere else, `Enter` sends it and not the answer, and `Esc` takes
/// the caret out, then shuts it, then puts the dialog aside.
#[test]
fn the_assistants_field_keeps_its_letters_and_its_enter() {
    use crate::zonehelp::{Offered, ZoneHelp};
    let (mut app, window) = searching(1);
    app.insert_resource(ZoneHelp::offering(Offered {
        off: None,
        cards: true,
        ..Offered::default()
    }));
    plays(&mut app, window, &["Down", "Enter", "Ctrl+j", "n", "o"]);
    let browser = &duel(&app).browser;
    assert_eq!(browser.helper_field().text(), "no");
    assert_eq!(browser.filter(), "", "the search box heard nothing");
    plays(&mut app, window, &["Enter"]);
    assert!(duel(&app).browser.sends_to_helper());
    assert!(duel(&app).outbox().is_empty(), "the question stands");
    assert_eq!(picked(&app), [obj(1)]);

    let stands = |app: &App| {
        let duel = duel(app);
        (
            duel.browser.is_typing(),
            duel.browser.helper().is_some(),
            duel.question_is_aside(),
        )
    };
    plays(&mut app, window, &["Esc"]);
    assert_eq!(stands(&app), (false, true, false));
    plays(&mut app, window, &["Esc"]);
    assert_eq!(stands(&app), (false, false, false));
    plays(&mut app, window, &["Esc"]);
    assert_eq!(stands(&app), (false, false, true));
}

/// A card of an order that is taken up goes with the arrows; before that they
/// walk the list.
#[test]
fn the_arrows_move_a_card_that_is_taken_up() {
    let (mut app, window) = under_the_keyboard(duel_arranging());
    plays(&mut app, window, &["Down"]);
    assert_eq!(picked(&app), []);
    let held = |app: &App| {
        let asked = duel(app).interaction.as_ref().expect("it stands");
        asked
            .arrangement()
            .and_then(baylee_client_core::arrange::Arrangement::held)
    };
    plays(&mut app, window, &["Enter"]);
    assert_eq!(held(&app), Some(obj(1)), "taken up");
    plays(&mut app, window, &["Right"]);
    let asked = duel(&app).interaction.as_ref().expect("it stands");
    assert_eq!(
        asked.confirm(),
        Some(PlayerAction::Arrange {
            piles: vec![vec![obj(2), obj(1), obj(3)]]
        })
    );
    assert_eq!(held(&app), Some(obj(1)), "and still held for the next move");
    plays(&mut app, window, &["Esc"]);
    assert_eq!(held(&app), None, "put down");
    assert!(!duel(&app).question_is_aside());
    assert!(duel(&app).outbox().is_empty(), "moving is not sending");
}

/// The keys that change the list and the dialog, not the answer.
#[test]
fn the_list_and_the_dialog_have_keys_of_their_own() {
    let (mut app, window) = searching(0);
    plays(&mut app, window, &["Down", "Enter", "Ctrl+z"]);
    assert_eq!(picked(&app), [], "the last change is taken back");
    plays(&mut app, window, &["Ctrl+0"]);
    let order = |app: &App| (duel(app).browser.sort(), duel(app).browser.descending());
    assert_eq!(order(&app), (SortKey::Place, false));
    plays(&mut app, window, &["Ctrl+r"]);
    assert_eq!(order(&app), (SortKey::Place, true));

    let stand = |app: &App| duel(app).tray_stand;
    assert_eq!(stand(&app), Stand::Centre);
    plays(&mut app, window, &["Ctrl+Shift+Right"]);
    assert_eq!(stand(&app), Stand::Docked(Dock::Right));
    plays(&mut app, window, &["Ctrl+Shift+Down"]);
    assert_eq!(stand(&app), Stand::Docked(Dock::Bottom));
    plays(&mut app, window, &["Ctrl+Shift+Down"]);
    assert!(matches!(stand(&app), Stand::At(_)), "off the edge again");
    plays(&mut app, window, &["Ctrl+Up"]);
    let band = crate::hud::tray::band_in(bevy::math::Vec2::new(1280.0, 720.0));
    let large = |app: &App| stand(app).place(band).0.is_maximised(band);
    assert!(large(&app));
    plays(&mut app, window, &["Ctrl+Up"]);
    assert!(!large(&app));
    assert!(duel(&app).outbox().is_empty());
}

/// "Name a card" with its filter builder open: what a row of the builder is
/// told, a blank or that it is done, names no card.
#[test]
fn a_key_of_the_filter_builder_names_no_card() {
    use baylee_client_core::filterdialog::Act;
    use baylee_core::types::{SupertypeSet, TypeSet};

    let me = baylee_core::ids::PlayerId::new(0);
    let duel = crate::Duel {
        interaction: Some(baylee_client_core::Interaction::new(
            baylee_engine::choice::Pending::ChooseCardName {
                types: TypeSet::EMPTY,
                excluded_types: TypeSet::EMPTY,
                excluded_supertypes: SupertypeSet::EMPTY,
                player: me,
            },
            me,
        )),
        view: Some(baylee_client_core::test_support::ViewBuilder::new(2).build()),
        ..crate::Duel::default()
    };
    let (mut app, window) = under_the_keyboard(duel);
    for letter in ["f", "o", "r"] {
        let typed = Key::Character(letter.into());
        a_key(&mut app, window, KeyCode::KeyF, typed, Some(letter));
    }
    let mut duel = app.world_mut().resource_mut::<crate::Duel>();
    duel.naming.search.toggle_panel();
    duel.naming.search.act(Act::Edit(0));
    assert!(duel.naming.search.typing_in_panel(), "a row has the caret");
    let sent = |app: &bevy::prelude::App| app.world().resource::<crate::Duel>().outbox().len();
    a_key(&mut app, window, KeyCode::Space, Key::Space, Some(" "));
    assert_eq!(sent(&app), 0, "a blank in a row");
    a_key(&mut app, window, KeyCode::Enter, Key::Enter, None);
    assert_eq!(sent(&app), 0, "the row is done, not the question");
    let duel = app.world().resource::<crate::Duel>();
    assert!(!duel.naming.search.typing_in_panel());
    a_key(&mut app, window, KeyCode::Enter, Key::Enter, None);
    assert_eq!(sent(&app), 1, "now the row that is picked is named");
}

/// "Choose a creature type", under the default keys, under the ones this
/// client shipped with once (Space and Enter the other way round) and with
/// the box empty or not: Space is a blank in the box, and Enter, the key the
/// OK button wears there (`hud::ledge::keys_beside_a_box`), takes the row.
#[test]
fn a_chooser_with_a_box_is_answered_by_the_key_its_button_wears() {
    use baylee_client_core::prefs::{Action, Chord};
    use baylee_core::generated::subtypes;

    // "e " still finds a type, so a blank that answered would take it.
    let offered: Vec<_> = ["Ally", "Elf", "Time Lord"]
        .map(|name| subtypes::by_name(name).expect("a type"))
        .to_vec();
    for swapped in [false, true] {
        let mut duel = crate::Duel {
            interaction: Some(baylee_client_core::Interaction::new(
                baylee_engine::choice::Pending::ChooseSubtype {
                    player: baylee_core::ids::PlayerId::new(0),
                    options: offered.clone(),
                },
                baylee_core::ids::PlayerId::new(0),
            )),
            ..crate::Duel::default()
        };
        duel.view = Some(baylee_client_core::test_support::ViewBuilder::new(2).build());
        let (mut app, window) = under_the_keyboard(duel);
        if swapped {
            let mut prefs = app.world_mut().resource_mut::<crate::prefs::Prefs>();
            for (action, key) in [(Action::Primary, "Space"), (Action::Confirm, "Enter")] {
                prefs.edit().keymap.bind(action, vec![Chord::key(key)]);
            }
        }
        let letter = |app: &mut _, code, letter: &str| {
            a_key(
                app,
                window,
                code,
                Key::Character(letter.into()),
                Some(letter),
            );
        };
        letter(&mut app, KeyCode::KeyE, "e");
        a_key(&mut app, window, KeyCode::Space, Key::Space, Some(" "));
        let duel = app.world().resource::<crate::Duel>();
        assert_eq!(duel.subtype_filter, "e ", "swapped {swapped}");
        assert!(duel.outbox().is_empty(), "a blank answered the question");
        let back = Key::Backspace;
        a_key(&mut app, window, KeyCode::Backspace, back, None);
        letter(&mut app, KeyCode::KeyL, "l");
        a_key(&mut app, window, KeyCode::Enter, Key::Enter, None);
        assert_eq!(
            app.world().resource::<crate::Duel>().outbox(),
            &[PlayerAction::ChooseSubtype(offered[1])],
            "swapped {swapped}"
        );
    }
}

/// What the confirm key does in a payment window, from the real key path:
/// the `Duel` is fed through `receive_view`/`receive_choice` by the shared
/// owed-tests harness, two Forests offered and `cost` owed.
fn confirm_key_in_a_payment_window(
    cost: &str,
    floating_green: u32,
) -> (crate::Duel, Option<PlayerAction>) {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let mut duel = crate::owed_tests::seat_with_two_forests(None);
    let mut view = duel.view.clone().expect("the view");
    view.owed = Some(baylee_core::mana::ManaPayment::Fixed(
        baylee_core::mana::ManaCost::parse(cost),
    ));
    view.seats[0].mana_pool.green = floating_green;
    duel.receive_view(view);
    assert!(duel.paying(), "{cost} owed is a payment window");
    let before = crate::input::committed_answer(&duel);
    let fired = Fired::of(&press(bevy::prelude::KeyCode::Space), &Keymap::standard());
    let mut prefs = crate::prefs::Prefs::default();
    answer_the_question(fired, &mut duel, &mut prefs);
    (duel, before)
}

/// Report 01: in a payment window the confirm key is no longer "the bare
/// priority pass", which declines the payment. With the pool short and no
/// plan that pays (three green owed, two Forests), the key sends nothing and
/// says the mana is short; `committed_answer` offers no answer at all. Before
/// the fix it was `Some(PassPriority)` and the key passed the window unpaid.
#[test]
fn the_confirm_key_does_not_pass_a_payment_window_short() {
    let (duel, committed) = confirm_key_in_a_payment_window("{G}{G}{G}", 0);
    assert_eq!(committed, None, "a payment window has no committed answer");
    assert!(duel.outbox().is_empty(), "sent {:?}", duel.outbox());
    assert_eq!(
        duel.last_error,
        Some(baylee_client_core::i18n::Refusal::Said(
            baylee_client_core::i18n::Phrase::PaymentShort
        ))
    );
}

/// An echo or a tax out of reach, from the keyboard: `N` is the pay row's
/// "Don't pay". A whole game played without a mouse stopped here, because
/// the confirm key rightly pays nothing short and no other key declined.
/// Not paying a Pact loses the game, so the first press only says what the
/// second one does.
/// While the window pays for a cast, `N` sends nothing: `Esc` takes it back.
#[test]
fn the_no_key_declines_what_cannot_be_paid() {
    use crate::keys::Fired;
    use baylee_client_core::i18n::{Phrase, Refusal};
    use baylee_client_core::prefs::Keymap;

    let no = press(bevy::prelude::KeyCode::KeyN);
    for (casting, sent) in [(false, vec![PlayerAction::PassPriority]), (true, vec![])] {
        let (mut duel, _) = confirm_key_in_a_payment_window("{G}{G}{G}", 0);
        if casting {
            let view = duel.view.as_mut().expect("the view");
            view.casting = Some(obj(77));
        }
        let mut prefs = crate::prefs::Prefs::default();
        let mut no = |duel: &mut crate::Duel| {
            answer_the_question(Fired::of(&no, &Keymap::standard()), duel, &mut prefs);
            duel.take_outbox()
        };
        assert_eq!(no(&mut duel), [], "one press, casting: {casting}");
        assert_eq!(
            duel.last_error == Some(Refusal::Said(Phrase::DeclineOwedAgain)),
            !casting
        );
        // Anything the player tries in between takes the question back.
        duel.last_error = None;
        assert_eq!(no(&mut duel), [], "asked again, casting: {casting}");
        assert_eq!(no(&mut duel), sent, "casting: {casting}");
    }
}

/// Report 01, the other two outcomes of the same key: with a Forest to tap
/// it stages it and pays with it ("Pay now", one `PayWindow`, QA
/// 06.12.2026 #6), and with the pool already covering what is owed it pays
/// the window as one `PayWindow` of no steps.
#[test]
fn the_confirm_key_pays_a_payment_window_by_staging_or_settling_a_covered_one() {
    let (mut duel, committed) = confirm_key_in_a_payment_window("{1}", 0);
    assert_eq!(committed, None);
    assert_eq!(duel.pay_staged.steps().len(), 1, "it stages one Forest");
    let forest = duel.pay_staged.steps()[0].source;
    assert_eq!(
        duel.take_outbox(),
        [PlayerAction::PayWindow {
            steps: vec![baylee_engine::choice::PaymentStep::ActivateManaAbility { source: forest }],
        }],
        "and pays with it in the same press"
    );

    let (duel, committed) = confirm_key_in_a_payment_window("{1}", 1);
    assert_eq!(committed, None);
    assert_eq!(duel.outbox(), &[PlayerAction::PayWindow { steps: vec![] }]);
}

/// What a phone's keyboard writes into at a table (`SoftKeyboard::serve`): the
/// name a question asks for, and a row of either filter builder.
#[test]
fn the_boxes_of_a_question_and_of_a_pile_say_that_they_have_the_caret() {
    use crate::softkeys::{Place, SoftKeyboard};
    use baylee_client_core::filterdialog::Act;
    use baylee_core::types::{SupertypeSet, TypeSet};
    use bevy::prelude::*;

    let me = baylee_core::ids::PlayerId::new(0);
    let mut app = App::new();
    app.init_resource::<SoftKeyboard>()
        .insert_resource(crate::Duel::default())
        .add_systems(First, |mut keys: ResMut<SoftKeyboard>| {
            *keys = SoftKeyboard::default();
        })
        .add_systems(Update, crate::input::browser_softkeys);
    let mut served = |change: &dyn Fn(&mut crate::Duel)| {
        change(&mut app.world_mut().resource_mut::<crate::Duel>());
        app.update();
        let served = app.world().resource::<SoftKeyboard>().served();
        served.map(|it| (it.place, it.text.clone(), it.anchor))
    };
    assert_eq!(served(&|_| {}), None);

    let row = served(&|duel| {
        duel.browser.set_filter("t:elf");
        duel.browser.toggle_builder();
        duel.browser.in_builder(|panel| panel.edit(0));
    });
    assert_eq!(row, Some((Place::PileRow, "elf".into(), Some(0))));
    assert_eq!(served(&|duel| duel.browser.close_builder()), None);

    let asked = served(&|duel| {
        duel.interaction = Some(baylee_client_core::Interaction::new(
            baylee_engine::choice::Pending::ChooseCardName {
                types: TypeSet::EMPTY,
                excluded_types: TypeSet::EMPTY,
                excluded_supertypes: SupertypeSet::EMPTY,
                player: me,
            },
            me,
        ));
        duel.naming.search.field.set("t:elf", 2, None);
    });
    assert_eq!(asked, Some((Place::Chooser, "t:elf".into(), None)));
    let row = served(&|duel| {
        duel.naming.search.toggle_panel();
        duel.naming.search.act(Act::Edit(0));
    });
    assert_eq!(row, Some((Place::PileRow, "elf".into(), Some(0))));
}
