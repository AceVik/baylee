//! Which surface a keystroke belongs to while a sheet stands over the table. Space means both "I am done here" and "pass priority", and a `ChooseCards { min: 0 }` arriving mid-rhythm was answered with nothing found, no trace and no undo — so in this dialog the key ticks the focused row and the same press takes it back, while with no dialog up it is a pass again. Enter is the mirror: `the_click` answers the card under the pointer first, and a card under the pointer is the ordinary state of a table with a sheet over it, so the dialog has to take the frame before the dispatch ever reaches the table. Every test drives `browser_answer_keys` or `the_click` with a `Fired` built from a real chord, and each counter-test is what stops "the key now does nothing" from passing; typing into the search box itself is `tray`.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// AE6, and the whole reason the dialog has a keyboard of its own.
///
/// The confirm key is Space and means two things — "I am done here" and
/// "pass priority". Three triggers go on the stack, the player passes
/// through them, and a `ChooseCards { min: 0 }` arrives mid-rhythm: the
/// next press answered it with "nothing found", with no trace and no
/// undo, and the land the search was for never entered play.
///
/// `docs/proposals/redesign-proposal.md` §6 says Space toggles in this dialog, and
/// that is also the fix: a stray press now does something visible that
/// the same key takes back.
#[test]
fn the_confirm_key_cannot_throw_a_search_away() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let mut duel = duel_searching(0);
    let keymap = Keymap::standard();
    let keys = press(bevy::prelude::KeyCode::Space);

    assert!(browser_answer_keys(Fired::of(&keys, &keymap), &mut duel));
    assert!(
        duel.outbox().is_empty(),
        "the search was answered with nothing"
    );
    let it = duel.interaction.as_ref().expect("the question stands");
    assert!(it.is_selected(obj(1)), "the focused row was ticked instead");
    // And the same key again takes it back, which is what makes the
    // stray press harmless rather than merely slower.
    assert!(browser_answer_keys(Fired::of(&keys, &keymap), &mut duel));
    let it = duel
        .interaction
        .as_ref()
        .expect("the question still stands");
    assert!(!it.is_selected(obj(1)));
    assert!(duel.outbox().is_empty());
}

/// The counter-test, because "Space does nothing now" would pass the one
/// above: with no dialog holding the question the key is a pass again.
#[test]
fn the_confirm_key_still_passes_priority_with_no_dialog_up() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let mut duel = window_with(vec![], vec![]);
    let keymap = Keymap::standard();
    let keys = press(bevy::prelude::KeyCode::Space);
    let fired = Fired::of(&keys, &keymap);

    assert!(
        !browser_answer_keys(fired, &mut duel),
        "no dialog, so the dialog's keyboard declines the frame"
    );
    let mut prefs = crate::prefs::Prefs::default();
    answer_the_question(fired, &mut duel, &mut prefs);
    assert_eq!(duel.outbox(), &[PlayerAction::PassPriority]);
}

/// And a search that *must* take a card is no different: the key was
/// never able to answer that one, and it still ticks rather than
/// reaching past the dialog to a confirm that would be refused.
#[test]
fn a_search_with_a_minimum_is_ticked_by_the_same_key() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let mut duel = duel_searching(1);
    let keymap = Keymap::standard();
    let keys = press(bevy::prelude::KeyCode::Space);

    assert!(browser_answer_keys(Fired::of(&keys, &keymap), &mut duel));
    let it = duel.interaction.as_ref().expect("the question stands");
    assert!(it.is_selected(obj(1)));
    assert!(duel.outbox().is_empty(), "ticking is not sending");
}

/// §6 gives the dialog Enter, and the table kept taking it.
///
/// `the_click` answers the card under the pointer before anything else,
/// and a card under the pointer is the ordinary state of a table with a
/// sheet standing over it — the permanent whose ability asked the
/// question is usually the very card the pointer is resting on. So the
/// one key the dialog needs was the one key it was least likely to get,
/// and the press went to the table instead, silently.
///
/// The second half of the test is what says the precedence matters: the
/// same press, on the same duel, is taken by `the_click` and spent on a
/// card that is not even part of the question.
#[test]
fn the_dialog_answers_enter_rather_than_the_card_under_the_pointer() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let keymap = Keymap::standard();
    let space = press(bevy::prelude::KeyCode::Space);
    let enter = press(bevy::prelude::KeyCode::Enter);

    let mut duel = duel_searching(1);
    // A row ticked, and the pointer left on something else entirely —
    // the fetchland that asked the question, lying in the graveyard.
    browser_answer_keys(Fired::of(&space, &keymap), &mut duel);
    duel.hovered = Some(obj(7));

    assert!(
        browser_answer_keys(Fired::of(&enter, &keymap), &mut duel),
        "the dialog takes the frame, so the dispatch never reaches the table"
    );
    assert_eq!(
        duel.outbox(),
        &[PlayerAction::ChooseObjects {
            objects: vec![obj(1)]
        }],
        "Enter sent the answer the player had built"
    );

    // And what that precedence is holding back.
    let mut table = duel_searching(1);
    table.hovered = Some(obj(7));
    let mut prefs = crate::prefs::Prefs::default();
    assert!(
        the_click(Fired::of(&enter, &keymap), &mut table, &mut prefs),
        "the hovered card would have eaten the key"
    );
    assert!(
        table.outbox().is_empty(),
        "…and answered nothing with it, which is how the press vanished"
    );
}

/// While an arrangement holds a card the cursor keys move it and reach
/// nothing else; with nothing held they are the table's again, and the
/// counter-case is what stops "the arrows are swallowed now" from passing.
#[test]
fn the_cursor_keys_move_a_held_card_and_nothing_else() {
    use crate::keys::Fired;
    use baylee_client_core::prefs::Keymap;

    let mut duel = duel_arranging();
    let keymap = Keymap::standard();
    let right = press(bevy::prelude::KeyCode::KeyD);

    assert!(
        !arrange_keys(Fired::of(&right, &keymap), &mut duel),
        "nothing held, so the cursor keys are the table's"
    );
    let space = press(bevy::prelude::KeyCode::Space);
    assert!(browser_answer_keys(Fired::of(&space, &keymap), &mut duel));
    let it = duel.interaction.as_ref().expect("the question stands");
    assert!(it.is_selected(obj(1)), "the tick took the focused card up");

    assert!(arrange_keys(Fired::of(&right, &keymap), &mut duel));
    let it = duel.interaction.as_ref().expect("the question stands");
    assert_eq!(
        it.confirm(),
        Some(PlayerAction::Arrange {
            piles: vec![vec![obj(2), obj(1), obj(3)]]
        }),
        "one place further from the top"
    );
    assert!(it.is_selected(obj(1)), "and still held for the next move");
    assert!(duel.outbox().is_empty(), "moving is not sending");
}

/// A search sheet a question opened, its filter box holding the keyboard
/// (as `browser_takes_the_keyboard` leaves it).
fn a_search_sheet_typing() -> (bevy::prelude::App, bevy::prelude::Entity) {
    let mut duel = duel_searching(1);
    duel.browser.start_typing();
    under_the_keyboard(duel)
}

/// `duel` in an app with the table's whole keyboard system.
pub(super) fn under_the_keyboard(duel: crate::Duel) -> (bevy::prelude::App, bevy::prelude::Entity) {
    use bevy::input::ButtonInput;
    use bevy::input::keyboard::KeyboardInput;
    use bevy::prelude::*;
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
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
    app: &mut bevy::prelude::App,
    window: bevy::prelude::Entity,
    code: bevy::prelude::KeyCode,
    logical: bevy::input::keyboard::Key,
    text: Option<&str>,
) {
    use bevy::input::ButtonInput;
    use bevy::input::keyboard::KeyboardInput;
    use bevy::prelude::*;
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

/// The library search a tutor opened (beta.6 QA): its filter box held the
/// keyboard, so Space typed a blank into an empty filter and Enter only let
/// go of the box — the two keys the dialog answers with did nothing. Into
/// an empty box Space ticks the row and Enter sends; a letter still types.
#[test]
fn space_and_enter_answer_a_search_whose_filter_box_is_empty() {
    use bevy::input::keyboard::Key;
    use bevy::prelude::KeyCode;
    let (mut app, window) = a_search_sheet_typing();
    a_key(&mut app, window, KeyCode::Space, Key::Space, Some(" "));
    {
        let duel = app.world().resource::<crate::Duel>();
        assert_eq!(duel.browser.filter(), "", "a blank typed into the box");
        let it = duel.interaction.as_ref().expect("the question stands");
        assert!(it.is_selected(obj(1)), "Space ticked the focused row");
    }
    a_key(&mut app, window, KeyCode::Enter, Key::Enter, None);
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        &[PlayerAction::ChooseObjects {
            objects: vec![obj(1)]
        }],
        "Enter sent the tick"
    );
}

/// The counter-test: with words in the box the keys are the box's.
#[test]
fn a_letter_and_a_blank_still_type_into_a_search_with_words() {
    use bevy::input::keyboard::Key;
    use bevy::prelude::KeyCode;
    let (mut app, window) = a_search_sheet_typing();
    a_key(
        &mut app,
        window,
        KeyCode::KeyA,
        Key::Character("a".into()),
        Some("a"),
    );
    a_key(&mut app, window, KeyCode::Space, Key::Space, Some(" "));
    a_key(
        &mut app,
        window,
        KeyCode::KeyB,
        Key::Character("b".into()),
        Some("b"),
    );
    let duel = app.world().resource::<crate::Duel>();
    assert_eq!(duel.browser.filter(), "a b");
    assert!(duel.outbox().is_empty());
}

/// "Name a card" with its filter builder open: what a row of the builder is
/// told, a blank or that it is done, names no card.
#[test]
fn a_key_of_the_filter_builder_names_no_card() {
    use baylee_client_core::filterdialog::Act;
    use baylee_core::types::{SupertypeSet, TypeSet};
    use bevy::input::keyboard::Key;
    use bevy::prelude::KeyCode;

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
    use bevy::input::keyboard::Key;
    use bevy::prelude::KeyCode;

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
