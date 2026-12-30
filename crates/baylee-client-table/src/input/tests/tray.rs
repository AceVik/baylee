//! The zone panel's own controls, and the keyboard it borrows while it is open. A sheet with a search box in it is a box that has to hold fifteen of the twenty-six bound letters — `T` latches the text view and writes it to disk, `K`/`B` and `Y`/`N` would answer a mulligan or a question outright — so the box takes the keyboard a frame *after* the sheet opens, hands it back when the player says so, and answers what a text field answers: a caret by character and by word, Home and End, a shift-extended selection, Delete beside Backspace, and the command chord that selects rather than typing an "a". The view buttons sit here for the neighbouring reason: they are the one control on this panel that writes to the settings store, and they must write only the view. Answering a *game question* through the same sheet is `dialog_keys`, and the tap that opens a pile is `arming`.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// A view button is the one control on the dialog that writes to the
/// settings store rather than to the `Browser`.
///
/// Two halves, and the second is the one worth a test. The first is that
/// the click lands at all — three new buttons that change nothing is the
/// defect the sort key already shipped once. The second is that it writes
/// **only** the view: the sheet's remembered rectangle lives in the same
/// resource, and a handler that wrote the whole store back would park a
/// sheet nobody had moved.
#[test]
fn a_view_button_writes_the_view_and_nothing_else() {
    use crate::settings::ClientSettings;
    use baylee_client_core::browser::ViewMode;

    let (mut app, _, _) = menu_app(crate::Duel::default());
    let grid = app
        .world_mut()
        .spawn(crate::hud::TrayView {
            mode: ViewMode::Grid,
        })
        .id();
    let detailed = app
        .world_mut()
        .spawn(crate::hud::TrayView {
            mode: ViewMode::Detailed,
        })
        .id();

    assert_eq!(
        app.world().resource::<ClientSettings>().zone_view,
        ViewMode::Detailed,
        "the list is what a player who has chosen nothing gets"
    );

    click(&mut app, grid);
    assert_eq!(
        app.world().resource::<ClientSettings>().zone_view,
        ViewMode::Grid,
        "the grid button did not reach the setting the panel is drawn from"
    );
    assert!(
        app.world()
            .resource::<ClientSettings>()
            .zone_browser
            .is_none(),
        "changing the view wrote a place nobody chose"
    );

    click(&mut app, detailed);
    assert_eq!(
        app.world().resource::<ClientSettings>().zone_view,
        ViewMode::Detailed,
        "the view is a choice, not a ratchet"
    );
}

/// The graveyard is searchable, and the search term stays out of the game.
///
/// "Sortierbar, durchsuchbar, scrollbar" — the first and the last were
/// there and the middle one was not: `Browser::set_filter` was written
/// and no key or click ever reached it. What is pinned here is both
/// halves of the bargain: the box holds the keyboard from the moment the
/// sheet opens, and it lets go when the player says so, after which the
/// panel can stand open for a whole turn with the letters belonging to
/// the game again.
///
/// The first half is the owner's bug of 14.09., and it is pinned with the
/// word they actually typed. Fifteen of the twenty-six letters are bound,
/// so a German search term is a handful of game actions: `T` latched the
/// text view on and persisted it — every card in the duel drawn as its own
/// rules text — and `K`/`B`, `Y`/`N` would have answered a mulligan or a
/// yes/no question outright.
#[test]
fn a_search_term_reaches_the_box_and_never_the_game() {
    use bevy::prelude::*;

    let (mut app, window) = a_zone_dialog_that_has_just_opened();
    assert!(
        app.world().resource::<crate::Duel>().browser.is_typing(),
        "the sheet opened and left the keyboard with the table"
    );

    // The owner's own search term, typed into the panel they had just
    // opened. `S`, `T`, `E` and `F` are all bound; `T` is `ToggleTextView`
    // and the one that stayed, because it is written to disk.
    for (code, c) in [
        (KeyCode::KeyS, 's'),
        (KeyCode::KeyT, 't'),
        (KeyCode::KeyU, 'u'),
        (KeyCode::KeyR, 'r'),
        (KeyCode::KeyM, 'm'),
        (KeyCode::KeyT, 't'),
        (KeyCode::KeyI, 'i'),
        (KeyCode::KeyE, 'e'),
        (KeyCode::KeyF, 'f'),
    ] {
        type_letter(&mut app, window, code, c);
    }
    assert_eq!(
        filter_reads(&app),
        "sturmtief",
        "the search term missed the box"
    );
    assert!(panel_stands(&app), "a letter in the term closed the panel");
    assert!(
        !app.world()
            .resource::<crate::settings::ClientSettings>()
            .prefer_text_view,
        "the search term latched the text view on"
    );
    assert!(
        app.world().resource::<crate::Duel>().outbox().is_empty(),
        "the search term sent something to the engine"
    );
}

/// The other half of the same bargain: the box lets go on request, and
/// then the sheet can stand open for a whole turn with the letters
/// belonging to the game again.
#[test]
fn a_released_filter_box_hands_the_letters_back() {
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::prelude::*;

    let (mut app, window) = a_zone_dialog_that_has_just_opened();
    type_letter(&mut app, window, KeyCode::KeyM, 'm');
    type_letter(&mut app, window, KeyCode::KeyO, 'o');
    assert_eq!(filter_reads(&app), "mo");

    app.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::Backspace,
        logical_key: Key::Backspace,
        state: bevy::input::ButtonState::Pressed,
        text: None,
        repeat: false,
        window,
    });
    app.update();
    assert_eq!(filter_reads(&app), "m", "backspace did not reach the box");

    // `G` is `ToggleBrowser`, so the claim is not merely that the filter
    // stopped growing — a key that went nowhere at all would satisfy
    // that. The action has to have *fired*.
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .browser
        .stop_typing();
    let was = panel_stands(&app);
    type_letter(&mut app, window, KeyCode::KeyG, 'g');
    assert_eq!(filter_reads(&app), "m", "the box typed after letting go");
    assert_ne!(panel_stands(&app), was, "a released box ate a bound key");
}

/// The browser had a pointer route and no keyboard one, which is exactly
/// the promise `docs/keyboard-map.md` makes and the reason the action was
/// added rather than the chip being the only way in.
///
/// It is also the one test that walks the whole `G` path with both systems
/// registered, which is what makes it the place the `typed.clear()` guard
/// is held: the frame `G` opens the sheet on writes a `KeyboardInput` that
/// nothing reads, and messages live two frames, so without the guard that
/// `g` is waiting in the queue when the box takes the keyboard a frame
/// later. The panel would open with `g` already typed into it.
///
/// The second half of the old test — `G` again shuts it — was true and is
/// no longer, which is the *point* of the change rather than a regression:
/// a box with the keyboard is a box a bound letter cannot reach past. The
/// way out is `Esc`, and then the latch is a latch again.
#[test]
fn the_browser_key_opens_the_tray_and_the_box_then_holds_the_letters() {
    use bevy::input::ButtonInput;
    use bevy::input::keyboard::KeyboardInput;
    use bevy::prelude::*;

    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_message::<KeyboardInput>()
        .init_resource::<crate::Duel>()
        .init_resource::<Keystrokes>()
        .add_systems(PreUpdate, deliver_keystrokes)
        .add_systems(
            Update,
            (browser_takes_the_keyboard.before(keyboard), keyboard),
        );
    let window = app.world_mut().spawn_empty().id();

    // `reset_all` and not `clear`: a key that is still held is not pressed
    // again, and the second press would fire nothing at all.
    let press = |app: &mut App, key: KeyCode| {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
    };

    assert!(!panel_stands(&app));
    // A real press of `G`, character and all — because the character is
    // the thing that must not be typed.
    type_letter(&mut app, window, KeyCode::KeyG, 'g');
    assert!(panel_stands(&app), "the browser key did not open the tray");
    assert!(
        !app.world().resource::<crate::Duel>().browser.is_typing(),
        "the box takes the keyboard a frame later, not on the frame the \
         sheet opens: that frame's keystroke belongs to the game"
    );

    // The frame after, which in the client is simply the next one.
    app.update();
    assert!(
        app.world().resource::<crate::Duel>().browser.is_typing(),
        "the sheet opened and nothing gave the filter box the keyboard"
    );
    assert_eq!(
        filter_reads(&app),
        "",
        "the keystroke that opened the panel was typed into it"
    );

    // Now the same key is a letter. The latch is out of reach.
    type_letter(&mut app, window, KeyCode::KeyG, 'g');
    assert_eq!(filter_reads(&app), "g");
    assert!(
        panel_stands(&app),
        "a letter typed into the box shut the panel"
    );

    // `Esc` hands the keyboard back, and the list stays as it was narrowed.
    press(&mut app, KeyCode::Escape);
    assert_eq!(filter_reads(&app), "g");
    assert!(!app.world().resource::<crate::Duel>().browser.is_typing());
    assert!(panel_stands(&app), "letting go of the box shut the panel");

    // And with the letters back at the table it is a latch again.
    press(&mut app, KeyCode::KeyG);
    assert!(
        !panel_stands(&app),
        "it is a latch, so the same key shuts it"
    );
}

/// The search box answers the keys a text field answers.
///
/// The owner named the lobby's boxes as the thing this one should be, and
/// this is the half a player presses: a caret that moves by character and
/// by word, Home and End, shift extending a selection, Delete beside
/// Backspace, and ⌘A. The box was a `String` with characters pushed onto
/// the end of it, so every one of these did nothing — and ⌘A typed an
/// "a", which is the one that also *corrupts* the search.
#[test]
fn the_search_box_answers_the_keys_a_text_field_answers() {
    use bevy::input::ButtonInput;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::prelude::*;

    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_message::<KeyboardInput>()
        .init_resource::<crate::Duel>()
        .init_resource::<Keystrokes>()
        .add_systems(PreUpdate, deliver_keystrokes)
        .add_systems(Update, keyboard);
    let window = app.world_mut().spawn_empty().id();
    app.world_mut().resource_mut::<crate::Duel>().browser.open();
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .browser
        .start_typing();
    app.update();

    // One key, with whatever modifiers are named held down for it.
    let chord = |app: &mut App, code: KeyCode, key: Key, mods: &[KeyCode]| {
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            for m in mods {
                keys.press(*m);
            }
            keys.press(code);
        }
        app.world_mut()
            .resource_mut::<Keystrokes>()
            .0
            .push(KeyboardInput {
                key_code: code,
                logical_key: key,
                state: bevy::input::ButtonState::Pressed,
                text: None,
                repeat: false,
                window,
            });
        app.update();
    };
    let caret = |app: &App| {
        app.world()
            .resource::<crate::Duel>()
            .browser
            .filter_field()
            .cursor()
    };

    for c in "Wald".chars() {
        type_letter(&mut app, window, KeyCode::KeyW, c);
    }
    assert_eq!(filter_reads(&app), "Wald");
    assert_eq!(caret(&app), 4);

    // Home, then one character right, then a letter typed *inside* the
    // word — the whole thing a caret is for.
    chord(&mut app, KeyCode::Home, Key::Home, &[]);
    assert_eq!(caret(&app), 0);
    chord(&mut app, KeyCode::ArrowRight, Key::ArrowRight, &[]);
    type_letter(&mut app, window, KeyCode::KeyU, 'u');
    assert_eq!(
        filter_reads(&app),
        "Wuald",
        "the caret was not where it said"
    );

    // ⇧End selects to the end, and typing replaces what is selected.
    chord(&mut app, KeyCode::End, Key::End, &[KeyCode::ShiftLeft]);
    assert_eq!(
        app.world()
            .resource::<crate::Duel>()
            .browser
            .filter_field()
            .selection(),
        Some(2..5),
        "shift did not extend a selection"
    );
    type_letter(&mut app, window, KeyCode::KeyO, 'o');
    assert_eq!(filter_reads(&app), "Wuo");

    // Delete forwards from the start, which Backspace cannot do.
    chord(&mut app, KeyCode::Home, Key::Home, &[]);
    chord(&mut app, KeyCode::Delete, Key::Delete, &[]);
    assert_eq!(filter_reads(&app), "uo");

    // And ⌘A selects the box instead of typing an "a" into it.
    chord(
        &mut app,
        KeyCode::KeyA,
        Key::Character("a".into()),
        &[KeyCode::SuperLeft],
    );
    assert_eq!(
        filter_reads(&app),
        "uo",
        "the command chord typed its own letter into the search"
    );
    chord(&mut app, KeyCode::Backspace, Key::Backspace, &[]);
    assert_eq!(
        filter_reads(&app),
        "",
        "select-all and one press empties it"
    );
}

/// The gear opens the builder, and a button in it writes the box.
///
/// Pressed rather than called: `FilterPanel` has a method for every one of
/// these and calling them would prove the model works, which its own tests
/// already do. What this asks is whether the **button** reaches it — the
/// question a test that calls the method cannot ask, and the one this crate
/// has answered wrongly before.
#[test]
fn the_gear_and_the_builders_buttons_reach_the_browser() {
    use baylee_client_core::cardquery::Key;
    use baylee_client_core::filterdialog::{Act, OFFERED};

    let mut duel = crate::Duel::default();
    duel.browser.set_filter("color:red");
    let (mut app, _, _) = menu_app(duel);

    let gear = app.world_mut().spawn(crate::hud::TrayGear).id();
    click(&mut app, gear);
    assert_eq!(
        app.world().resource::<crate::Duel>().browser.filter(),
        "color:red",
        "opening the builder rewrote the box"
    );
    assert!(
        app.world()
            .resource::<crate::Duel>()
            .browser
            .builder()
            .is_some(),
        "the gear did not open the builder"
    );

    let at = OFFERED
        .iter()
        .position(|key| *key == Key::Type)
        .expect("the menu offers a type");
    let add = app
        .world_mut()
        .spawn(crate::filterui::FilterAct(Act::Add(at)))
        .id();
    click(&mut app, add);
    // The first change writes the *whole* line back in the language's own
    // spelling, so the colour the player typed as `color:red` comes back as
    // `c:r`. That is one rewrite and not two: the box is written from the
    // form, and a form writes every row it holds.
    assert_eq!(
        app.world().resource::<crate::Duel>().browser.filter(),
        "c:r t:\"\"",
        "a button in the builder did not reach the box"
    );

    click(&mut app, gear);
    assert!(
        app.world()
            .resource::<crate::Duel>()
            .browser
            .builder()
            .is_none(),
        "the gear is the way out as well as the way in"
    );
}

/// A tap in the box shuts the builder and takes the caret back.
///
/// The two are editors of one string; two carets is the state this whole
/// feature exists to make unreachable.
#[test]
fn a_tap_in_the_box_shuts_the_builder() {
    let (mut app, _, _) = menu_app(crate::Duel::default());
    let gear = app.world_mut().spawn(crate::hud::TrayGear).id();
    let field = app.world_mut().spawn(crate::hud::TrayFilter).id();

    click(&mut app, gear);
    assert!(!app.world().resource::<crate::Duel>().browser.is_typing());
    click(&mut app, field);
    let duel = app.world().resource::<crate::Duel>();
    assert!(duel.browser.builder().is_none(), "the builder is shut");
    assert!(duel.browser.is_typing(), "and the box has the caret");
}

/// The tray's button is a door in both directions, and the sheet comes back
/// as it was left.
///
/// The whole of what "minimised rather than closed" means, as a click and a
/// click back: `Browser::close` has always kept the filter and the ticks, and
/// what was missing was anything that let a player reach the state again.
/// Asserting on the filter and not merely on `is_open` is the point — a
/// toggle that reopened an empty sheet would pass a test that only counted
/// the sheet.
#[test]
fn the_trays_button_puts_the_sheet_down_and_brings_it_back_as_it_was() {
    let mut duel = crate::Duel::default();
    duel.browser.open();
    duel.browser.set_filter("t:land");
    let (mut app, _, _) = menu_app(duel);

    let button = app.world_mut().spawn(crate::hud::TrayZones).id();
    click(&mut app, button);
    assert!(
        !app.world().resource::<crate::Duel>().browser.is_open(),
        "the tray's button did not put the sheet down"
    );

    click(&mut app, button);
    let duel = app.world().resource::<crate::Duel>();
    assert!(duel.browser.is_open(), "and did not bring it back");
    assert_eq!(
        duel.browser.filter(),
        "t:land",
        "the sheet came back with the search the player had typed thrown away"
    );
}

/// The sheet's own button says the same thing from the other end.
///
/// It used to say `close`, which was the same call — so this is not a change
/// of behaviour but the assertion that the two doors are one door. The
/// renamed component is what makes it worth writing down: a rename that
/// silently landed on a second handler would leave this green and the button
/// dead.
#[test]
fn the_sheets_own_button_is_the_same_door() {
    let mut duel = crate::Duel::default();
    duel.browser.open();
    let (mut app, _, _) = menu_app(duel);

    let button = app.world_mut().spawn(crate::hud::TrayMinimise).id();
    click(&mut app, button);
    assert!(
        !app.world().resource::<crate::Duel>().browser.is_open(),
        "the sheet's minimise button did not put it down"
    );
}

/// The maximise button fills the band, and a second press puts the sheet
/// back where the player had it.
///
/// It is a *move* rather than a new control — the gesture was the resize
/// corner's hidden second job, a press and release that travelled less than
/// four pixels — so what this test is really pinning is that the move kept
/// the behaviour: the same toggle, the same restore, and the same refusal to
/// restore to a rectangle nobody chose.
///
/// Through `click`, which is the picking backend's own message, because a
/// handler called directly proves the handler and not the button. This
/// client has shipped a decision function no button reached.
#[test]
fn the_maximise_button_fills_the_band_and_gives_it_back() {
    use crate::settings::ClientSettings;
    use baylee_client_core::browser::Placement;

    let mut duel = crate::Duel::default();
    duel.browser.open();
    let (mut app, _, _) = menu_app(duel);
    let grow = app.world_mut().spawn(crate::hud::TrayMaximise).id();

    assert!(
        app.world()
            .resource::<ClientSettings>()
            .zone_browser
            .is_none(),
        "a player who has never moved the sheet has no stored rectangle"
    );

    click(&mut app, grow);
    let full = app
        .world()
        .resource::<ClientSettings>()
        .zone_browser
        .expect("maximising writes where the sheet is");
    // The band the harness measures against is whatever `click` spawned a
    // window for, so the claim is the *relation* and not a number: this is
    // the band filled, and it is bigger than the sheet that was there.
    assert!(
        full.width > Placement::DEFAULT_W,
        "the sheet was maximised to {}, which is no wider than it opens",
        full.width
    );

    click(&mut app, grow);
    let back = app
        .world()
        .resource::<ClientSettings>()
        .zone_browser
        .expect("restoring writes where the sheet went back to");
    assert!(
        (back.width - Placement::DEFAULT_W).abs() < 1.0,
        "a sheet nobody had arranged came back at {} instead of the size it \
         opens at",
        back.width
    );

    // And the movement itself: the sheet does not simply appear at the new
    // rectangle, which is the whole of what the owner asked for. The glide
    // is left running by the click and cleared by `glide_the_sheet` at the
    // end of it; nothing else in this app clears it.
    assert!(
        app.world()
            .resource::<crate::input::TrayGlide>()
            .is_flying(),
        "the sheet jumped: the click wrote the store and started no movement"
    );
}

/// The end of a pile is a place to tap: the held card goes last in that
/// pile, which no tap on a card can say — a tap on a card puts the held one
/// in front of it.
#[test]
fn a_tap_on_a_piles_end_puts_the_held_card_last_in_it() {
    use baylee_client_core::arrange::Row;
    use baylee_engine::choice::{ArrangePile, ArrangePlace, ArrangePrompt};

    let mut app = hand_app();
    let mut scry = Interaction::new(
        Pending::Arrange {
            player: PlayerId::new(0),
            cards: vec![obj(1), obj(2)],
            piles: vec![
                ArrangePile::up_to(ArrangePlace::LibraryTop, 2),
                ArrangePile::up_to(ArrangePlace::LibraryBottom, 2),
            ],
            prompt: ArrangePrompt::Scry,
        },
        PlayerId::new(0),
    );
    scry.toggle(obj(1));
    app.world_mut().resource_mut::<crate::Duel>().interaction = Some(scry);

    let end = app
        .world_mut()
        .spawn(crate::hud::ArrangeSlot(Row::Pile(1)))
        .id();
    click(&mut app, end);

    let duel = app.world().resource::<crate::Duel>();
    let arrangement = duel
        .interaction
        .as_ref()
        .and_then(Interaction::arrangement)
        .expect("still arranging: nothing was sent");
    assert_eq!(
        arrangement.cards(Row::Pile(1)),
        &[obj(1)],
        "the held card went under the library"
    );
    assert_eq!(arrangement.cards(Row::Pile(0)), &[obj(2)]);
    assert_eq!(arrangement.held(), None, "and was let go of");
}

fn compact_target_duel() -> crate::Duel {
    let view = baylee_client_core::test_support::ViewBuilder::new(2)
        .with_stack(vec![baylee_client_core::test_support::printed(
            1, 0, "Spell", 1,
        )])
        .build();
    let mut duel = crate::Duel {
        view: Some(view),
        ..crate::Duel::default()
    };
    duel.receive_choice(Pending::ChooseTargets {
        player: PlayerId::new(0),
        options: vec![obj(1)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    });
    duel
}

#[test]
fn compact_target_keyboard_starts_on_the_offer_and_esc_puts_it_aside_as_it_is() {
    use bevy::input::keyboard::Key;
    use bevy::prelude::*;
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Keystrokes>()
        .add_systems(PreUpdate, deliver_keystrokes)
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_message::<bevy::input::keyboard::KeyboardInput>()
        .insert_resource(compact_target_duel())
        .add_systems(Update, (browser_takes_the_keyboard, keyboard).chain());
    app.update();
    assert!(!app.world().resource::<crate::Duel>().browser.is_typing());
    assert_eq!(
        app.world().resource::<crate::Duel>().browser.spot(),
        Some(baylee_client_core::browser::spot::Spot::Row(obj(1)))
    );
    let window = app.world_mut().spawn_empty().id();
    let press = |app: &mut App, code| {
        let key = match code {
            KeyCode::Enter => Key::Enter,
            KeyCode::Space => Key::Space,
            _ => Key::Escape,
        };
        super::dialog_keys::a_key(app, window, code, key, None);
    };
    press(&mut app, KeyCode::Space);
    assert!(app.world().resource::<crate::Duel>().hovered.is_some());
    press(&mut app, KeyCode::Space);
    press(&mut app, KeyCode::Enter);
    assert_eq!(
        app.world()
            .resource::<crate::Duel>()
            .interaction
            .as_ref()
            .unwrap()
            .selected()
            .count(),
        1
    );
    assert!(app.world().resource::<crate::Duel>().outbox.is_empty());
    press(&mut app, KeyCode::Escape);
    assert!(!app.world().resource::<crate::Duel>().browser.is_open());
    press(&mut app, KeyCode::Enter);
    assert!(app.world().resource::<crate::Duel>().outbox.is_empty());
    press(&mut app, KeyCode::Escape);
    assert_eq!(
        app.world()
            .resource::<crate::Duel>()
            .interaction
            .as_ref()
            .unwrap()
            .selected()
            .count(),
        1
    );
    assert!(app.world().resource::<crate::Duel>().browser.is_open());
    press(&mut app, KeyCode::Enter);
    assert!(
        matches!(app.world().resource::<crate::Duel>().outbox.as_slice(), [PlayerAction::ChooseObjects { objects }] if objects == &[obj(1)])
    );
}

#[test]
fn compact_target_touch_row_selects_without_submitting() {
    let mut app = hand_app();
    app.insert_resource(compact_target_duel());
    let row = app
        .world_mut()
        .spawn(crate::hud::TrayCard { object: obj(1) })
        .id();
    finger_down(&mut app, row);
    app.update();
    finger_up(&mut app, row);
    finger_click(&mut app, row);
    app.update();
    let duel = app.world().resource::<crate::Duel>();
    assert!(duel.interaction.as_ref().unwrap().is_selected(obj(1)));
    assert!(duel.outbox.is_empty());
}

/// A commander drawn and asked home (CR 903.9b) is shown in the sheet, and
/// the question about it names nothing there: the sheet stands, its filter
/// box does not take the keyboard, and `Y` answers the question. Live QA
/// 09.12.2026: the box took the keyboard, `Y` became its filter and the
/// question stood until the pointer pressed "Ja".
#[test]
fn a_question_about_a_shown_card_keeps_its_yes_and_no_keys() {
    use baylee_client_core::test_support::{ViewBuilder, printed};
    use baylee_engine::choice::YesNoPrompt;
    use bevy::prelude::*;

    let mut view = ViewBuilder::new(2).build();
    view.looking_at = vec![printed(20, 0, "Llanowar Elves", 1)];
    let mut duel = crate::Duel {
        view: Some(view),
        ..crate::Duel::default()
    };
    duel.receive_choice(Pending::YesNo {
        player: PlayerId::new(0),
        prompt: YesNoPrompt::CommanderReplace {
            card: obj(20),
            to_library: false,
        },
        source: None,
    });
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<crate::table::CameraRig>()
        .init_resource::<crate::settings::ClientSettings>()
        .add_message::<bevy::input::keyboard::KeyboardInput>()
        .insert_resource(duel)
        .add_systems(Update, (browser_takes_the_keyboard, keyboard).chain());
    app.update();
    app.update();
    let duel = app.world().resource::<crate::Duel>();
    assert!(
        duel.browser.is_open(),
        "the drawn commander is shown to its owner"
    );
    assert!(
        !duel.browser.is_typing(),
        "the filter box took the keyboard from a question it cannot answer"
    );

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyY);
    app.update();
    let duel = app.world().resource::<crate::Duel>();
    assert_eq!(duel.browser.filter(), "", "Y was typed into the filter");
    assert_eq!(duel.outbox(), [PlayerAction::YesNo(true)]);
}
