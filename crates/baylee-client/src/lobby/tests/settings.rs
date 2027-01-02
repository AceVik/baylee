//! The settings screen, which sits over the lobby rather than beside it. Every action is rebindable from it and every automation switch, rail row and preset is reachable, because a row that cannot be reached is a preference a player does not have; an armed row takes the next key, `Esc` backs out of it instead of binding itself, and `Backspace` unbinds, since a pointer still reaches everything. A preset writes the whole rail at once, and closing the screen has to put the lobby back exactly as it was, halfway through a deck included. What a bound key then does in a duel is decided elsewhere.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// The whole rebinding flow, without a window: open the screen, arm a
/// row, press a key, and find it bound. Every step of it is a place the
/// keymap could quietly not be written.
#[test]
fn a_key_can_be_rebound_from_the_settings_screen() {
    use baylee_client_core::prefs::{Action, Chord};

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();

    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(
            baylee_client_core::settings_map::Section::Controls,
        )),
    );
    assert!(app.world().resource::<LobbyState>().settings.is_open());

    press(
        &mut app,
        Press::Settings(SettingsPress::Rebind(Action::Confirm)),
    );
    assert_eq!(
        app.world().resource::<LobbyState>().settings.capturing(),
        Some(Action::Confirm),
        "the row is not waiting for a key"
    );

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyP);
    app.update();
    assert_eq!(
        app.world()
            .resource::<crate::prefs::Prefs>()
            .keymap()
            .chords(Action::Confirm),
        &[Chord::key("KeyP")],
        "the key was not bound"
    );
    assert_eq!(
        app.world().resource::<LobbyState>().settings.capturing(),
        None,
        "the row is still armed after taking a key"
    );

    // And it can be put back, one row at a time.
    press(
        &mut app,
        Press::Settings(SettingsPress::ResetBinding(Action::Confirm)),
    );
    assert_eq!(
        app.world()
            .resource::<crate::prefs::Prefs>()
            .keymap()
            .chords(Action::Confirm),
        &[Chord::key("Space")]
    );
}

/// Escape is a key a player may legitimately want to bind, so while a row
/// is armed it means "never mind" rather than "cancel". Backspace is the
/// other way out: unbinding is a real answer, since a pointer still
/// reaches everything.
#[test]
fn arming_a_row_can_be_backed_out_of_or_used_to_unbind() {
    use baylee_client_core::prefs::Action;

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(
            baylee_client_core::settings_map::Section::Controls,
        )),
    );

    press(
        &mut app,
        Press::Settings(SettingsPress::Rebind(Action::Cancel)),
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().settings.capturing(),
        None
    );
    assert!(
        !app.world()
            .resource::<crate::prefs::Prefs>()
            .keymap()
            .chords(Action::Cancel)
            .is_empty(),
        "escape rebound the row instead of backing out of it"
    );

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear();
    press(
        &mut app,
        Press::Settings(SettingsPress::Rebind(Action::Cancel)),
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Backspace);
    app.update();
    assert!(
        app.world()
            .resource::<crate::prefs::Prefs>()
            .keymap()
            .chords(Action::Cancel)
            .is_empty(),
        "backspace did not unbind the row"
    );
}

#[test]
fn the_settings_screen_offers_every_switch_and_both_rails() {
    use baylee_client_core::automation::{RAIL_ROWS, RailPreset, RailRow, RailSide};
    use baylee_client_core::prefs::{Action, AutoRule};

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(
            baylee_client_core::settings_map::Section::Controls,
        )),
    );

    let found = presses(&mut app);
    for action in Action::ALL {
        assert!(
            found.contains(&Press::Settings(SettingsPress::Rebind(action))),
            "{action:?} cannot be rebound from the screen"
        );
    }
    // Automation, where to stop and the presets are Gameplay's (WP5).
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(
            baylee_client_core::settings_map::Section::Gameplay,
        )),
    );
    let found = presses(&mut app);
    for rule in AutoRule::ALL {
        assert!(
            found.contains(&Press::Settings(SettingsPress::ToggleAuto(rule))),
            "{rule:?} is missing"
        );
    }
    for side in RailSide::BOTH {
        for row in RAIL_ROWS {
            assert!(
                found.contains(&Press::Settings(SettingsPress::ToggleRail(side, row))),
                "{side:?}/{row:?} is missing from the rail"
            );
        }
    }
    for preset in RailPreset::ALL {
        assert!(
            found.contains(&Press::Settings(SettingsPress::SetRail(preset))),
            "{preset:?} cannot be reached from the screen"
        );
    }
    assert!(
        found.contains(&Press::Settings(SettingsPress::CloseSettings)),
        "no way back"
    );

    // A preset writes the whole rail, and the rail it writes is one nothing
    // else on the screen could have produced by accident.
    press(
        &mut app,
        Press::Settings(SettingsPress::SetRail(RailPreset::Competitive)),
    );
    let orders = app
        .world()
        .resource::<crate::prefs::Prefs>()
        .orders()
        .clone();
    assert!(
        orders.is(RailPreset::Competitive),
        "the preset did not take"
    );
    assert!(
        orders.is_skipped(RailSide::Mine, RailRow::Upkeep),
        "a quiet window should be red"
    );
    assert!(
        !orders.is_skipped(RailSide::Theirs, RailRow::Blockers),
        "the row where this seat declares blocks must stay green"
    );

    // A switch actually flips, both ways. Asked against where it stood and
    // not against a constant: this test once passed only on a machine whose
    // own preferences file had the switch off, and failed wherever the
    // default was read instead.
    let skips = |app: &App| {
        app.world()
            .resource::<crate::prefs::Prefs>()
            .auto()
            .skip_empty_blocks
    };
    let before = skips(&app);
    press(
        &mut app,
        Press::Settings(SettingsPress::ToggleAuto(AutoRule::SkipEmptyBlocks)),
    );
    assert_eq!(skips(&app), !before, "the switch did not take");
    press(
        &mut app,
        Press::Settings(SettingsPress::ToggleAuto(AutoRule::SkipEmptyBlocks)),
    );
    assert_eq!(skips(&app), before, "the switch did not come back");
}

/// Settings sit *over* the lobby: coming back has to land exactly where
/// the player left, including halfway through a deck.
#[test]
fn closing_the_settings_puts_the_lobby_back_as_it_was() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    assert!(matches!(
        app.world().resource::<LobbyState>().lobby.screen(),
        Screen::Build
    ));

    // The builder has no settings button of its own — the screen is
    // reached from the tables or from sign-in — so it is opened here the
    // way a press would.
    app.world_mut().resource_mut::<LobbyState>().settings = SettingsPane::Open;
    app.update();
    press(&mut app, Press::Settings(SettingsPress::CloseSettings));
    assert!(
        matches!(
            app.world().resource::<LobbyState>().lobby.screen(),
            Screen::Build
        ),
        "the builder was lost"
    );
    assert!(
        presses(&mut app).contains(&Press::Build(BuildPress::CloseBuilder)),
        "not redrawn"
    );
}

/// DESIGN-v7's three device controls: the table angle and the visit camera
/// under Graphics, the priority sound under Audio — drawn there, and each
/// press written to this device's settings.
#[test]
fn the_table_angle_the_visit_camera_and_the_priority_sound_are_settings() {
    use baylee_client_core::settings_map::Section;
    use baylee_client_core::tableview::{RingLean, VisitCamera};
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    app.world_mut().resource_mut::<LobbyState>().settings = SettingsPane::Open;
    app.update();
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(Section::Graphics)),
    );
    let shown = labels(&mut app);
    for label in [
        "Table angle",
        "Steep",
        "Flat",
        "Looking at a seat",
        "Across",
    ] {
        assert!(
            shown.iter().any(|l| l == label),
            "{label} is not on Graphics"
        );
    }
    press(
        &mut app,
        Press::Settings(SettingsPress::TableLean(RingLean::Gentle)),
    );
    press(
        &mut app,
        Press::Settings(SettingsPress::VisitCamera(VisitCamera::Across)),
    );
    let table = app
        .world()
        .resource::<crate::settings::ClientSettings>()
        .table;
    assert_eq!(table.lean, RingLean::Gentle);
    assert_eq!(table.visit, VisitCamera::Across);
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(Section::Audio)),
    );
    assert!(labels(&mut app).iter().any(|l| l == "Priority sound"));
    assert!(
        app.world()
            .resource::<crate::settings::ClientSettings>()
            .audio
            .priority_cue
    );
    press(&mut app, Press::Settings(SettingsPress::PriorityCue));
    assert!(
        !app.world()
            .resource::<crate::settings::ClientSettings>()
            .audio
            .priority_cue
    );
}

#[test]
fn the_header_gear_opens_settings_directly() {
    use crate::shellkit::header::HeaderTrigger;

    for width in [900.0, 1400.0] {
        let mut app = headless();
        app.insert_resource(crate::settings::ClientSettings::default());
        stocked(&mut app);
        sized(&mut app, width);
        settle(&mut app);

        let action = app
            .world_mut()
            .query::<(&HeaderTrigger, &Press)>()
            .iter(app.world())
            .find_map(|(trigger, action)| (*trigger == HeaderTrigger::Gear).then_some(*action))
            .expect("settings gear");
        press(&mut app, action);
        assert!(app.world().resource::<LobbyState>().settings_open());
        press(
            &mut app,
            Press::Settings(SettingsPress::Section(
                baylee_client_core::settings_map::Section::Audio,
            )),
        );
        assert!(labels(&mut app).iter().any(|label| label == "50 %"));
    }
}

#[test]
fn settings_scroll_by_wheel_and_swipe_and_keep_the_offset_after_an_edit() {
    for width in [390.0, 1400.0] {
        let mut app = headless();
        stocked(&mut app);
        sized(&mut app, width);
        app.update();
        press(&mut app, Press::Settings(SettingsPress::OpenSettings));
        press(
            &mut app,
            Press::Settings(SettingsPress::Section(
                baylee_client_core::settings_map::Section::Controls,
            )),
        );
        let list = app
            .world_mut()
            .query::<(Entity, &Scrollable)>()
            .iter(app.world())
            .find(|(_, s)| s.0 == List::Settings)
            .unwrap()
            .0;
        assert_eq!(
            app.world().get::<Node>(list).unwrap().overflow.y,
            OverflowAxis::Scroll
        );
        app.world_mut().entity_mut(list).insert(ComputedNode {
            size: Vec2::new(width, 300.0),
            content_size: Vec2::new(width, 1900.0),
            ..default()
        });
        let row = press_target(&mut app, Press::Settings(SettingsPress::ResetAllBindings));
        app.world_mut()
            .resource_mut::<Messages<PointerScroll>>()
            .write(aimed(
                row,
                crate::test_pointer::Scroll {
                    unit: MouseScrollUnit::Pixel,
                    x: 0.0,
                    y: -80.0,
                    hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                    phase: bevy::input::touch::TouchPhase::Moved,
                },
            ));
        app.update();
        assert!((app.world().get::<ScrollPosition>(list).unwrap().y - 80.0).abs() < 0.01);
        app.world_mut()
            .resource_mut::<Messages<PointerDrag>>()
            .write(aimed(
                row,
                crate::test_pointer::Drag {
                    button: PointerButton::Primary,
                    distance: Vec2::new(0.0, -40.0),
                    delta: Vec2::new(0.0, -40.0),
                },
            ));
        app.update();
        assert!((app.world().get::<ScrollPosition>(list).unwrap().y - 120.0).abs() < 0.01);
        press(
            &mut app,
            Press::Settings(SettingsPress::Rebind(
                baylee_client_core::prefs::Action::Confirm,
            )),
        );
        let position = app
            .world_mut()
            .query::<(&Scrollable, &ScrollPosition)>()
            .iter(app.world())
            .find(|(s, _)| s.0 == List::Settings)
            .unwrap()
            .1
            .y;
        assert!(
            (position - 120.0).abs() < 0.01,
            "settings edit reset scroll: {position}"
        );
    }
}

/// The language-model seat's panel, driven the way a player drives it:
/// a press adds a profile, keys type into its boxes, `Tab` moves on and
/// `Enter` saves. A key pasted into the model's box is refused beside it,
/// Save is gone from the screen, and `Enter` writes nothing; mended, the
/// file is written. In a scratch directory: a test never opens the
/// player's own file.
#[test]
fn the_seat_panel_is_typed_into_and_saved_from_the_settings_screen() {
    use baylee_client_core::i18n::Phrase;
    use baylee_client_core::llmseat::panel::{Act, Slot, Spot};

    fn keys(app: &mut App, events: Vec<KeyboardInput>) {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for event in events {
            messages.write(event);
        }
        app.update();
    }
    fn text(s: &str) -> Vec<KeyboardInput> {
        s.chars().map(typed).collect()
    }
    fn select_all(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::SuperLeft);
        keys(app, vec![typed('a')]);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::SuperLeft);
    }
    fn focus(app: &App) -> Option<Spot> {
        app.world()
            .resource::<LobbyState>()
            .seat
            .panel()
            .and_then(baylee_client_core::llmseat::panel::SeatPanel::focus)
    }

    let dir = std::env::temp_dir().join(format!("baylee-seatpanel-ui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(baylee_client_core::llmseat::FILE);

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(
            baylee_client_core::settings_map::Section::LanguageModels,
        )),
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .seat
        .open_at(path.clone());
    app.update();
    let empty = Phrase::SeatEmpty.text(Lang::En);
    assert!(
        labels(&mut app).iter().any(|l| l == empty),
        "no file, and it says so"
    );

    press(&mut app, Press::Settings(SettingsPress::Seat(Act::Add)));
    // The new profile's name is selected: typing replaces it.
    keys(&mut app, text("mine"));
    keys(&mut app, vec![pressed(KeyCode::Tab, Key::Tab)]);
    assert_eq!(focus(&app), Some(Spot::Profile(0, Slot::Model)));
    select_all(&mut app);
    keys(&mut app, text("sk-ant-api03-AAAABBBBCCCCDDDDEEEE"));
    let refused = Phrase::SeatFaultKeyShaped.text(Lang::En);
    assert!(
        labels(&mut app).iter().any(|l| l == refused),
        "the key is refused beside its box"
    );
    assert!(
        !presses(&mut app).contains(&Press::Settings(SettingsPress::Seat(Act::Save))),
        "Save stands dead while a fault does"
    );
    keys(&mut app, vec![pressed(KeyCode::Enter, Key::Enter)]);
    assert!(!path.exists(), "a key is never written");

    select_all(&mut app);
    keys(&mut app, text("claude-opus-5-5"));
    assert!(presses(&mut app).contains(&Press::Settings(SettingsPress::Seat(Act::Save))));
    keys(&mut app, vec![pressed(KeyCode::Enter, Key::Enter)]);
    let written = std::fs::read_to_string(&path).expect("saved");
    assert!(
        written.contains("\"mine\"") && written.contains("claude-opus-5-5"),
        "{written}"
    );
    assert!(!written.contains("AAAABBBB"), "{written}");
    let saved = Phrase::SeatSavedNote.text(Lang::En);
    assert!(labels(&mut app).iter().any(|l| l == saved));

    // Anything else pressed takes the caret out of the panel.
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(
            baylee_client_core::settings_map::Section::Privacy,
        )),
    );
    assert_eq!(focus(&app), None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A model's key box, as a player meets it: a preset fills an adapter,
/// and its address has a sealed box. What is typed into it is drawn only
/// as dots, never in the clear and with no eye to show it; `Keep` takes
/// it out of the box and hands it to the store. In a test the store is
/// never the player's: the job is answered "unavailable" without a
/// process run, and the box says so.
#[test]
fn a_key_typed_into_its_box_is_only_ever_drawn_as_dots() {
    use crate::seatpanel::KeyPress;
    use baylee_client_core::i18n::Phrase;
    use baylee_client_core::llmseat::keys::KeyState;
    use baylee_client_core::llmseat::panel::Act;
    use baylee_client_core::llmseat::seating::Preset;

    fn keys(app: &mut App, events: Vec<KeyboardInput>) {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for event in events {
            messages.write(event);
        }
        app.update();
    }
    const SECRET: &str = "sk-test-SECRETSECRETSECRET";

    let dir = std::env::temp_dir().join(format!("baylee-seatkey-ui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(baylee_client_core::llmseat::FILE);

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(
            baylee_client_core::settings_map::Section::LanguageModels,
        )),
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .seat
        .open_at(path.clone());
    app.update();
    press(
        &mut app,
        Press::Settings(SettingsPress::Seat(Act::AddPreset(Preset::DeepSeek))),
    );
    // The frame after the box is drawn asks the store about it.
    app.update();

    // Untold, the box asks the store; a test's store is none.
    let unavailable = Phrase::SeatKeyStoreUnavailable.fill(Lang::En, &["not in a test"]);
    assert!(
        labels(&mut app).contains(&unavailable),
        "a test reached for a store: {:?}",
        labels(&mut app)
    );
    assert!(
        !presses(&mut app).contains(&Press::Settings(SettingsPress::SeatKey(KeyPress::Focus(0)))),
        "no box where no store can keep a key"
    );

    // Told that none is kept, the box stands, sealed.
    let entry = app
        .world()
        .resource::<LobbyState>()
        .seat
        .panel()
        .and_then(|panel| panel.key_entry(0, &|_| None))
        .expect("the preset names a key and an address");
    assert_eq!(entry.host(), "api.deepseek.com");
    app.world_mut()
        .resource_mut::<LobbyState>()
        .seat
        .keys_mut()
        .answered(&entry, Ok(KeyState::Absent));
    app.update();
    let none = Phrase::SeatKeyNoneKept.fill(Lang::En, &["api.deepseek.com"]);
    assert!(labels(&mut app).contains(&none));
    assert!(
        !presses(&mut app)
            .iter()
            .any(|p| matches!(p, Press::Shared(SharedPress::Reveal(_)))),
        "a key box has no eye"
    );

    press(
        &mut app,
        Press::Settings(SettingsPress::SeatKey(KeyPress::Focus(0))),
    );
    keys(&mut app, SECRET.chars().map(typed).collect());
    let drawn = labels(&mut app);
    assert!(
        drawn.iter().all(|l| !l.contains("SECRET")),
        "the key is drawn in the clear: {drawn:?}"
    );
    let dots = "\u{2022}".repeat(SECRET.chars().count());
    assert!(
        drawn.iter().any(|l| l.contains(&dots)),
        "the key is not drawn as dots: {drawn:?}"
    );
    assert!(presses(&mut app).contains(&Press::Settings(SettingsPress::SeatKey(KeyPress::Submit))));

    keys(&mut app, vec![pressed(KeyCode::Enter, Key::Enter)]);
    app.update();
    assert!(
        !app.world().resource::<LobbyState>().seat.typing(),
        "the key stayed in its box"
    );
    assert!(labels(&mut app).contains(&unavailable));
    assert!(labels(&mut app).iter().all(|l| !l.contains("SECRET")));
    assert!(!path.exists(), "a key box writes no file");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A failed credential-store check shows its error without leaving
/// "Asking this machine's credential store…" standing beside it.
#[test]
fn credential_store_error_hides_the_asking_status_line() {
    use baylee_client_core::i18n::Phrase;
    use baylee_client_core::llmseat::panel::Act;
    use baylee_client_core::llmseat::seating::Preset;
    use baylee_client_core::settings_map::Section;

    let dir = std::env::temp_dir().join(format!("baylee-seatkey-err-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(baylee_client_core::llmseat::FILE);

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(Section::LanguageModels)),
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .seat
        .open_at(path);
    app.update();
    press(
        &mut app,
        Press::Settings(SettingsPress::Seat(Act::AddPreset(Preset::DeepSeek))),
    );
    app.update();

    let entry = app
        .world()
        .resource::<LobbyState>()
        .seat
        .panel()
        .and_then(|panel| panel.key_entry(0, &|_| None))
        .expect("the preset names a key and an address");
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let keys = state.seat.keys_mut();
        keys.forget();
        keys.answered(&entry, Err("could not start baylee-seat: NotFound".into()));
    }
    app.update();

    let drawn = labels(&mut app);
    assert!(
        drawn
            .iter()
            .any(|l| l == "could not start baylee-seat: NotFound"),
        "the store error must be shown: {drawn:?}"
    );
    assert!(
        !drawn
            .iter()
            .any(|l| l == Phrase::SeatKeyAsking.text(Lang::En)),
        "the asking line must clear once the check fails: {drawn:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Language models (§12): the profiles stand in a list, and a profile's
/// fields on its sheet — the first ones shown, Advanced's behind its
/// disclosure; Close and Esc put the sheet away, and the list's row opens
/// it again.
#[test]
fn a_profile_is_edited_on_its_sheet_with_advanced_behind_a_disclosure() {
    use baylee_client_core::llmseat::panel::{Act, Slot};

    let dir = std::env::temp_dir().join(format!("baylee-seatsheet-ui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(
            baylee_client_core::settings_map::Section::LanguageModels,
        )),
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .seat
        .open_at(dir.join(baylee_client_core::llmseat::FILE));
    app.update();
    let name = Phrase::SeatName.text(Lang::En).to_string();
    let tokens = Slot::MaxTokens.label().text(Lang::En).to_string();
    assert!(
        !labels(&mut app).contains(&name),
        "no sheet before a profile"
    );

    press(&mut app, Press::Settings(SettingsPress::Seat(Act::Add)));
    let shown = labels(&mut app);
    assert!(shown.contains(&name), "a new profile opens its sheet");
    assert!(!shown.contains(&tokens), "Advanced starts closed");
    press(&mut app, Press::Settings(SettingsPress::ProfileAdvanced));
    assert!(labels(&mut app).contains(&tokens), "Advanced opened");

    press(&mut app, Press::Settings(SettingsPress::CloseProfile));
    assert!(!labels(&mut app).contains(&name), "Close puts it away");
    assert!(
        presses(&mut app).contains(&Press::Settings(SettingsPress::OpenProfile(0))),
        "the profile is a row of the list"
    );
    press(&mut app, Press::Settings(SettingsPress::OpenProfile(0)));
    assert!(labels(&mut app).contains(&name), "the row opens it again");
    super::front_keys::press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert!(!labels(&mut app).contains(&name), "Esc puts it away");
    assert!(
        app.world().resource::<LobbyState>().settings.is_open(),
        "and only the sheet"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn discarding_a_new_profile_clears_the_profile_sheet_modal_flag() {
    use baylee_client_core::llmseat::panel::Act;
    use baylee_client_core::settings_map::Section;
    use baylee_client_core::shellkeys::Context;

    let dir = std::env::temp_dir().join(format!("baylee-seat-revert-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let mut app = headless();
    sized(&mut app, 1400.0);
    app.update();
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    press(
        &mut app,
        Press::Settings(SettingsPress::Section(Section::LanguageModels)),
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .seat
        .open_at(dir.join(baylee_client_core::llmseat::FILE));
    app.update();

    press(&mut app, Press::Settings(SettingsPress::Seat(Act::Add)));
    {
        let state = app.world().resource::<LobbyState>();
        assert!(state.settings_view.profile_sheet);
        assert!(super::super::over::modal_by(state, Context::Settings).contains(&"profile_sheet"));
    }

    press(&mut app, Press::Settings(SettingsPress::Seat(Act::Revert)));
    {
        let state = app.world().resource::<LobbyState>();
        assert!(
            state
                .seat
                .panel()
                .and_then(baylee_client_core::llmseat::panel::SeatPanel::selected)
                .is_none()
        );
        assert!(
            !state.settings_view.profile_sheet,
            "discarding the unsaved profile clears the sheet's modal flag"
        );
        assert!(!super::super::over::modal_by(state, Context::Settings).contains(&"profile_sheet"));
    }

    // One Escape immediately closes Front Door Settings instead of being swallowed.
    super::front_keys::press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert!(!app.world().resource::<LobbyState>().settings.is_open());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Opens the settings screen at `section`, signed in, with a settings file.
pub(super) fn settings_at(section: baylee_client_core::settings_map::Section) -> App {
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    press(&mut app, Press::Settings(SettingsPress::Section(section)));
    app
}

/// While the browser still fetches a recording, the music's row says so, and
/// it says what the row is for once the music is there.
#[test]
fn the_music_row_says_that_a_recording_is_still_to_come() {
    use crate::music::Coming;
    use baylee_client_core::settings_map::Section;
    let lang = Lang::En;
    let says = |app: &mut App, phrase: Phrase| {
        let mut texts = app.world_mut().query::<&Text>();
        texts.iter(app.world()).any(|t| t.0 == phrase.text(lang))
    };
    crate::music::say(Coming::Fetched);
    let mut app = settings_at(Section::Audio);
    app.add_systems(PreUpdate, crate::settingsui::keys::follow_music);
    app.update();
    assert!(says(&mut app, Phrase::MusicLoading));
    assert!(!says(&mut app, Phrase::HelpMusic));
    crate::music::say(Coming::GivenUp);
    app.update();
    app.update();
    assert!(says(&mut app, Phrase::MusicGivenUp));
    assert!(!says(&mut app, Phrase::MusicLoading));
    crate::music::say(Coming::There);
    app.update();
    app.update();
    assert!(says(&mut app, Phrase::HelpMusic));
    assert!(!says(&mut app, Phrase::MusicGivenUp));
}
/// §17 WP5: a graphics preset writes the device's rows only — never an
/// account field (atmosphere, hold the table still, sky, sound).
#[test]
fn a_preset_never_writes_an_account_field() {
    use baylee_client_core::graphics::Preset;
    let mut app = settings_at(baylee_client_core::settings_map::Section::Graphics);
    let account = |app: &App| {
        serde_json::to_string(app.world().resource::<crate::prefs::Prefs>().all()).unwrap()
    };
    let before = account(&app);
    for preset in [Preset::Low, Preset::Ultra, Preset::Medium, Preset::High] {
        press(
            &mut app,
            Press::Settings(SettingsPress::GraphicsPreset(preset)),
        );
        let device = app
            .world()
            .resource::<crate::settings::ClientSettings>()
            .graphics
            .map(|g| g.preset);
        assert_eq!(device, Some(preset), "the device took {preset:?}");
        assert_eq!(account(&app), before, "{preset:?} wrote the account");
    }
}

/// §17 WP5 (`docs/client/shell.md`): a shortcut's new key that another action
/// holds is refused with the holder named, nothing written; asked again,
/// it is taken.
#[test]
fn a_rebind_conflict_is_refused_with_its_reason_and_then_taken() {
    use baylee_client_core::shellkeys::{Refused, ShellAction, ShellChord};
    let mut app = settings_at(baylee_client_core::settings_map::Section::Controls);
    let keys = |app: &App| {
        app.world()
            .resource::<crate::prefs::Prefs>()
            .all()
            .shell_keys
            .clone()
    };
    let before = keys(&app);
    press(
        &mut app,
        Press::Settings(SettingsPress::RebindShell(ShellAction::CreateTable)),
    );
    super::front_keys::press_key(&mut app, KeyCode::Slash, Key::Character("/".into()), &[]);
    let why = crate::settingsui::bindings::refusal(Refused::Held(ShellAction::Search), Lang::En);
    assert!(
        labels(&mut app).iter().any(|l| l.contains(&why)),
        "the refusal names its holder: {why}"
    );
    assert_eq!(keys(&app), before, "a refusal writes nothing");
    press(&mut app, Press::Settings(SettingsPress::TakeShell));
    assert_eq!(
        keys(&app).chords(ShellAction::CreateTable),
        std::slice::from_ref(&ShellChord::ch("/")),
        "asked again, it is taken"
    );
}

/// `docs/client/shell.md` (W10 step 1): on the nav, letters are type-ahead —
/// `c` `o` shows Controls, and focus stands on its item.
#[test]
fn letters_on_the_nav_jump_to_the_section_they_begin() {
    use super::front_keys::{focused, press_key};
    use baylee_client_core::settings_map::Section;
    let mut app = settings_at(Section::Graphics);
    for _ in 0..8 {
        if focused(&app).is_some_and(|s| s.id == "nav") {
            break;
        }
        press_key(&mut app, KeyCode::Tab, Key::Tab, &[]);
    }
    assert_eq!(focused(&app).map(|s| s.id), Some("nav"));
    let section = |app: &App| app.world().resource::<LobbyState>().settings_section();
    press_key(&mut app, KeyCode::KeyC, Key::Character("c".into()), &[]);
    assert_eq!(section(&app), Section::Calls, "the first with this letter");
    // The page is drawn anew before the next letter comes.
    app.update();
    press_key(&mut app, KeyCode::KeyO, Key::Character("o".into()), &[]);
    app.update();
    assert_eq!(section(&app), Section::Controls);
    let at = focused(&app).expect("focus");
    assert_eq!((at.id, at.item), ("nav", 5), "focus on Controls");
}

/// The arrangement row says which arrangement is the default: its button
/// stands apart from the seven others. It carried the composite's `Current`
/// for the keyboard and nothing for the eye (beta.6 QA).
#[test]
fn the_default_arrangement_is_drawn_as_chosen() {
    use baylee_client_core::settings_map::Section;
    use baylee_client_core::tableview::Arrangement;
    let mut app = settings_at(Section::Graphics);
    press(
        &mut app,
        Press::Settings(SettingsPress::Arrangement(Arrangement::Spotlight)),
    );
    let grounds: Vec<(Arrangement, Color)> = {
        let world = app.world_mut();
        let mut buttons = world.query::<(&Press, &Children)>();
        let mut faces = world.query::<&BackgroundColor>();
        buttons
            .iter(world)
            .filter_map(|(press, children)| match press {
                Press::Settings(SettingsPress::Arrangement(a)) => children
                    .iter()
                    .find_map(|c| faces.get(world, c).ok())
                    .map(|g| (*a, g.0)),
                _ => None,
            })
            .collect()
    };
    assert_eq!(grounds.len(), Arrangement::ALL.len(), "{grounds:?}");
    let chosen = grounds
        .iter()
        .find(|(a, _)| *a == Arrangement::Spotlight)
        .map(|(_, g)| *g)
        .expect("drawn");
    let others: Vec<Color> = grounds
        .iter()
        .filter(|(a, _)| *a != Arrangement::Spotlight)
        .map(|(_, g)| *g)
        .collect();
    assert!(others.iter().all(|g| *g == others[0]), "{grounds:?}");
    assert_ne!(chosen, others[0], "the default looks like every other");
    // And they are the kit's segments, in a segment's face, as every other
    // one-of-n row (4K pass, 09.10.2026: buttons in a larger, bolder face).
    let world = app.world_mut();
    let mut buttons = world.query::<(&Press, &Children)>();
    let mut roles = world.query::<&crate::shellkit::Role>();
    let segments = buttons
        .iter(world)
        .filter(|(press, _)| matches!(press, Press::Settings(SettingsPress::Arrangement(_))))
        .filter(|(_, children)| {
            children.iter().any(|c| {
                roles
                    .get(world, c)
                    .is_ok_and(|r| *r == crate::shellkit::Role::Segment)
            })
        })
        .count();
    assert_eq!(segments, Arrangement::ALL.len(), "not the kit's segments");
}

/// The stops' chips stand in the turn's phases and the run wraps between
/// them: Cleanup never stands alone on a line (4K pass, 09.10.2026, where
/// "Aufräumen" wrapped under the other eleven).
#[test]
fn the_stop_chips_wrap_between_phases() {
    use baylee_client_core::automation::{RAIL_PHASES, RailRow, RailSide};
    use baylee_client_core::settings_map::Section;
    let mut app = settings_at(Section::Gameplay);
    let world = app.world_mut();
    let mut query = world.query::<(Entity, &Press)>();
    let presses: Vec<(Entity, Press)> = query.iter(world).map(|(e, p)| (e, *p)).collect();
    let chip_of = |row: RailRow| {
        presses
            .iter()
            .find(|(_, p)| *p == Press::Settings(SettingsPress::ToggleRail(RailSide::Mine, row)))
            .map(|(e, _)| *e)
            .expect("the chip is drawn")
    };
    for phase in RAIL_PHASES {
        let parents: Vec<Entity> = phase
            .rows()
            .iter()
            .map(|row| {
                let chip = chip_of(*row);
                world.get::<ChildOf>(chip).expect("a parent").parent()
            })
            .collect();
        assert!(
            parents.iter().all(|p| *p == parents[0]),
            "{phase:?}'s chips are not one group"
        );
        let held = world
            .get::<Children>(parents[0])
            .map_or(0, |c| c.iter().count());
        assert_eq!(held, phase.rows().len(), "{phase:?}'s group holds others");
    }
}

/// One row per kind of notice, in one place: a press sets how loud it is,
/// for the account, and the section's reset takes all of it back.
#[test]
fn a_kind_of_notice_is_set_in_its_row() {
    use baylee_client_core::notices::{Kind, Level, Levels};
    use baylee_client_core::settings_map::Section;
    let mut app = settings_at(Section::Notifications);
    let level = |app: &App| {
        app.world()
            .resource::<crate::prefs::Prefs>()
            .all()
            .chat
            .notices
            .of(Kind::Personal)
    };
    assert_eq!(level(&app), Level::Sound);
    for wanted in [Level::Off, Level::Silent, Level::Sound, Level::Off] {
        press(
            &mut app,
            Press::Settings(SettingsPress::Notice(Kind::Personal, wanted)),
        );
        assert_eq!(level(&app), wanted);
    }
    let drawn = presses(&mut app);
    for kind in Kind::ALL {
        for level in [Level::Off, Level::Silent, Level::Sound] {
            assert_eq!(
                drawn.contains(&Press::Settings(SettingsPress::Notice(kind, level))),
                kind.levels().contains(&level),
                "{kind:?} {level:?}"
            );
        }
    }
    let mut prefs = app.world_mut().resource_mut::<crate::prefs::Prefs>();
    crate::settingsui::reset_section(Section::Notifications, &mut prefs, None);
    assert_eq!(prefs.all().chat.notices, Levels::default());
}

/// Updates draws each of its switches once. Its first row was a settings
/// row with an empty control — the label and help of "check automatically"
/// over nothing — standing above the updater's own switch saying the same
/// (beta.6 QA, "Automatisch prüfen" twice in German).
#[test]
fn updates_says_check_automatically_once() {
    use baylee_client_core::i18n::{Lang, Phrase};
    use baylee_client_core::settings_map::Section;
    let mut app = settings_at(Section::Updates);
    let shown = labels(&mut app);
    let count = |p: Phrase| shown.iter().filter(|l| *l == p.text(Lang::En)).count();
    assert_eq!(count(Phrase::UpdateAutoCheck), 1, "{shown:?}");
    assert_eq!(count(Phrase::RowCheckUpdates), 0, "{shown:?}");
}

/// `docs/client/settings.md`: `/` and Ctrl/Cmd+F focus the settings search, and
/// the key that opened it is not typed into it (§1.7). Both fired the
/// shell's Search and nothing answered it on this screen (beta.6 QA).
#[test]
fn slash_and_command_f_focus_the_settings_search() {
    use super::front_keys::{focused, press_key};
    use baylee_client_core::settings_map::Section;
    let command = if crate::shellkit::keys::mac() {
        KeyCode::SuperLeft
    } else {
        KeyCode::ControlLeft
    };
    for (code, ch, held) in [
        (KeyCode::Slash, "/", vec![]),
        (KeyCode::KeyF, "f", vec![command]),
    ] {
        let mut app = settings_at(Section::Graphics);
        assert_ne!(focused(&app).map(|s| s.id), Some("search"));
        press_key(&mut app, code, Key::Character(ch.into()), &held);
        assert_eq!(focused(&app).map(|s| s.id), Some("search"), "{ch}");
        assert_eq!(
            app.world().resource::<LobbyState>().settings_query(),
            "",
            "{ch} is not typed into the search"
        );
    }
}

/// The settings search behaves as the username does (owner, 09.10.2026):
/// a press puts the caret in it, typing goes in at the caret, the arrows move
/// it and Shift selects, a selection is typed over, ⌘/Ctrl+A takes all,
/// Backspace deletes what is selected; its `×` empties it and keeps the
/// caret there; Esc empties it before it closes anything.
#[test]
fn the_settings_search_is_a_field_like_the_username() {
    use super::front_keys::press_key;
    use baylee_client_core::lobby::Field;
    let query = |app: &App| {
        app.world()
            .resource::<LobbyState>()
            .settings_query()
            .to_string()
    };
    let mut app = settings_at(baylee_client_core::settings_map::Section::Graphics);
    press(
        &mut app,
        Press::Shared(SharedPress::Focus(Field::SettingsSearch)),
    );
    for ch in ["v", "o", "l"] {
        press_key(&mut app, KeyCode::KeyV, Key::Character(ch.into()), &[]);
    }
    assert_eq!(query(&app), "vol", "typed at the caret");
    assert!(
        app.world().resource::<LobbyState>().lobby.typing_here(),
        "the caret is in the search"
    );
    // Shift+← twice selects "ol"; a letter types over it.
    for _ in 0..2 {
        press_key(
            &mut app,
            KeyCode::ArrowLeft,
            Key::ArrowLeft,
            &[KeyCode::ShiftLeft],
        );
    }
    press_key(&mut app, KeyCode::KeyI, Key::Character("i".into()), &[]);
    assert_eq!(query(&app), "vi", "a selection is typed over");
    // ← then Backspace deletes before the caret.
    press_key(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft, &[]);
    press_key(&mut app, KeyCode::Backspace, Key::Backspace, &[]);
    assert_eq!(query(&app), "i");
    let command = if crate::shellkit::keys::mac() {
        KeyCode::SuperLeft
    } else {
        KeyCode::ControlLeft
    };
    press_key(&mut app, KeyCode::End, Key::End, &[]);
    press_key(&mut app, KeyCode::KeyS, Key::Character("s".into()), &[]);
    press_key(
        &mut app,
        KeyCode::KeyA,
        Key::Character("a".into()),
        &[command],
    );
    press_key(&mut app, KeyCode::Backspace, Key::Backspace, &[]);
    assert_eq!(query(&app), "", "select all, then Backspace");
    press_key(&mut app, KeyCode::KeyM, Key::Character("m".into()), &[]);
    // The `×` stands while something is typed; it empties the box and the
    // caret stays.
    press(&mut app, Press::Settings(SettingsPress::ClearSearch));
    assert_eq!(query(&app), "");
    assert!(app.world().resource::<LobbyState>().lobby.typing_here());
    press_key(&mut app, KeyCode::KeyA, Key::Character("a".into()), &[]);
    assert_eq!(query(&app), "a");
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert_eq!(query(&app), "", "Esc empties it");
    assert!(
        app.world().resource::<LobbyState>().settings.is_open(),
        "and closes nothing"
    );
}

/// A settings row never shrinks in its scrolling column. Shrunk, the row
/// kept the height its controls asked for while a five-line help text ran
/// on into the next row (German Grafik, *Sitz ansehen* over
/// *Tischanordnung*; beta.6 QA, measured live: row 72 px, its words 128).
/// Headless tests lay nothing out, so this holds the rule that fixed it.
#[test]
fn a_settings_row_keeps_its_height_in_the_scrolling_column() {
    use baylee_client_core::settings_map::Section;
    let mut app = settings_at(Section::Graphics);
    let rows: Vec<f32> = app
        .world_mut()
        .query::<(&crate::shellkit::role::Role, &Node)>()
        .iter(app.world())
        .filter(|(role, _)| **role == crate::shellkit::role::Role::Row)
        .map(|(_, node)| node.flex_shrink)
        .collect();
    assert!(rows.len() > 10, "{} rows", rows.len());
    assert!(rows.iter().all(|s| *s == 0.0), "{rows:?}");
}

/// A segmented choice wider than its row wraps its segments instead of
/// leaving the window: the camera row's four German choices ran 20 px past
/// a 640 × 360 window (beta.6 QA, `baylee-tools shell settings`, D12's
/// remaining window fault). Headless tests lay nothing out, so this holds
/// the rule.
#[test]
fn a_segmented_choice_wraps_inside_its_row() {
    use baylee_client_core::settings_map::Section;
    let mut app = settings_at(Section::Graphics);
    let groups: Vec<Entity> = app
        .world_mut()
        .query::<(&crate::shellkit::role::Role, &ChildOf)>()
        .iter(app.world())
        .filter(|(role, _)| **role == crate::shellkit::role::Role::Segment)
        .map(|(_, of)| of.parent())
        .collect();
    assert!(groups.len() > 10, "{} segments", groups.len());
    for hit in groups {
        // A segment stands in its 44-px hit wrapper, in the group.
        let group = app.world().get::<ChildOf>(hit).unwrap().parent();
        let node = app.world().get::<Node>(group).unwrap();
        assert_eq!(node.flex_wrap, FlexWrap::Wrap, "{node:?}");
        assert_eq!(node.max_width, Val::Percent(100.0), "{node:?}");
    }
}

/// On a phone an Audio volume stands beside its row's words, not on a line
/// of its own: with the rows at their real height (D6), a slider under
/// every label left two whole rows in view at 844 × 390, where M4-6 wants
/// three (beta.6 QA, `baylee-tools shell settings`). On a wide window every one
/// stands there too, as wide as the next (`the_sound_page_fits_a_full_hd_window`).
#[test]
fn on_a_phone_a_volume_stands_beside_its_words() {
    use baylee_client_core::settings_map::Section;
    let mut app = settings_at(Section::Audio);
    let sliders = |app: &mut App| -> Vec<Node> {
        let parents: Vec<Entity> = app
            .world_mut()
            .query::<(&crate::shellkit::role::Role, &ChildOf)>()
            .iter(app.world())
            .filter(|(role, _)| **role == crate::shellkit::role::Role::Slider)
            .map(|(_, of)| of.parent())
            .collect();
        parents
            .into_iter()
            .map(|e| app.world().get::<Node>(e).unwrap().clone())
            .collect()
    };
    let wide = sliders(&mut app);
    assert_eq!(wide.len(), 6, "overall, music and four groups");
    assert!(matches!(wide[0].width, Val::Px(_)), "{:?}", wide[0].width);
    assert!(wide.iter().all(|n| n.width == wide[0].width));
    {
        let mut windows = app.world_mut().query::<&mut Window>();
        let mut window = windows.iter_mut(app.world_mut()).next().unwrap();
        window.resolution.set(844.0, 390.0);
    }
    app.update();
    app.update();
    let phone = sliders(&mut app);
    assert_eq!(phone.len(), 6);
    for node in &phone {
        assert_ne!(node.width, Val::Percent(100.0), "a line of its own");
        assert!(
            node.flex_grow > 0.0 && node.flex_basis != Val::Auto,
            "{node:?}"
        );
    }
}

/// The whole sound page stands in a 1920 × 1080 window without scrolling, under
/// the lobby's header too: a slider under its words took a line of its own
/// for each of six volumes.
#[test]
fn the_sound_page_fits_a_full_hd_window() {
    use crate::settingsui::rows::{RowMark, Volume};
    use crate::shellkit::header::testing::{bounds, layout_app};
    use crate::shellkit::{ShellMetrics, TextSize, Viewport, controls::Kit};
    use baylee_client_core::settings_map::{Builds, Section};
    for lang in [Lang::En, Lang::De, Lang::Fr] {
        let (mut app, fonts) = layout_app();
        let mut state = LobbyState::default();
        state.lobby.set_lang(lang);
        crate::settingsui::show(&mut state, Section::Audio);
        let settings = crate::settings::ClientSettings::default();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1920.0, 1080.0), TextSize::M),
            language: lang,
        };
        let mut commands = app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: Val::Px(1920.0),
                height: Val::Px(1080.0 - kit.m.header),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        let view = crate::settingsui::View {
            state: &state,
            prefs: &baylee_client_core::prefs::Preferences::default(),
            settings: Some(&settings),
            graphics: crate::settingsui::keys::shown_graphics(Some(&settings), None),
            two_samples: true,
            trial: None,
            builds: Builds::DESKTOP,
            metrics: Metrics::of(1920.0),
            stands_still: None,
            scroll: 0.0,
            sheet_scroll: 0.0,
            nav_scroll: 0.0,
        };
        crate::settingsui::screen(&mut commands, root, &view, kit);
        app.world_mut().flush();
        for _ in 0..5 {
            app.update();
        }
        let world = app.world_mut();
        let page = world
            .query::<(&Scrollable, &ComputedNode)>()
            .iter(world)
            .find_map(|(list, node)| (list.0 == List::Settings).then_some(*node))
            .expect("the page scrolls");
        assert!(
            page.content_size.y <= page.size.y + 0.5,
            "{lang:?}: {} in {}",
            page.content_size.y,
            page.size.y
        );
        let sliders: Vec<Entity> = world
            .query_filtered::<Entity, With<Volume>>()
            .iter(world)
            .collect();
        assert_eq!(sliders.len(), 6);
        for slider in sliders {
            let mut up = slider;
            while world.get::<RowMark>(up).is_none() {
                up = world.get::<ChildOf>(up).expect("stands in a row").parent();
            }
            let (track, row) = (bounds(world, slider), bounds(world, up));
            assert!(track.min.x > row.center().x, "{lang:?}: {track:?} {row:?}");
        }
    }
}

/// Where a setting is kept is said once, in the panel's head; a row says it
/// only where it is kept elsewhere.
#[test]
fn a_row_is_tagged_only_where_it_differs_from_its_section() {
    use crate::settingsui::rows::RowMark;
    use crate::shellkit::role::Role;
    use baylee_client_core::settings_map::{self, Section};
    let mut tagged = 0;
    for section in [
        Section::Display,
        Section::Graphics,
        Section::Audio,
        Section::Controls,
        Section::Gameplay,
    ] {
        let mut app = settings_at(section);
        let world = app.world_mut();
        let rows: Vec<_> = world
            .query::<(Entity, &RowMark)>()
            .iter(world)
            .map(|(entity, mark)| (entity, mark.0))
            .collect();
        assert!(!rows.is_empty(), "{section:?}");
        let tags: Vec<Entity> = world
            .query::<(Entity, &Role)>()
            .iter(world)
            .filter_map(|(entity, role)| (*role == Role::Tag).then_some(entity))
            .collect();
        for (row, which) in rows {
            let has = tags.iter().any(|tag| {
                let mut up = Some(*tag);
                while let Some(at) = up.filter(|at| *at != row) {
                    up = world.get::<ChildOf>(at).map(ChildOf::parent);
                }
                up.is_some()
            });
            let differs = settings_map::of(which).scope != section.scope();
            assert_eq!(has, differs, "{section:?} {which:?}");
            tagged += usize::from(has);
        }
    }
    assert!(tagged > 0, "the account's sounds on the device's page");
}

#[test]
fn mixer_sliders_are_independent_device_controls_and_reset_together() {
    use crate::settings::ClientSettings;
    use crate::settingsui::rows::Volume;
    use crate::shellkit::controls::Slider;
    use baylee_client_core::{audiomix::Channel, settings_map::Section};
    let mut app = settings_at(Section::Audio);
    let mut sliders = app.world_mut().query::<(&Volume, &mut Slider)>();
    let mut changed = 0;
    for (volume, mut slider) in sliders.iter_mut(app.world_mut()) {
        slider.value = match volume {
            Volume::Master => 85,
            Volume::Music => 25,
            Volume::Channel(Channel::Interface) => 11,
            Volume::Channel(Channel::Chat) => 32,
            Volume::Channel(Channel::Battlefield) => 53,
            Volume::Channel(Channel::Atmosphere) => 74,
            Volume::Ring => 75,
        };
        changed += 1;
    }
    assert_eq!(changed, 6);
    app.update();
    press(&mut app, Press::Settings(SettingsPress::LowerMusic));
    let mix = app.world().resource::<ClientSettings>().audio;
    assert!(!mix.lower_music);
    assert!((mix.channel(Channel::Interface) - 0.11).abs() < 1e-6);
    assert!((mix.channel(Channel::Chat) - 0.32).abs() < 1e-6);
    assert!((mix.channel(Channel::Battlefield) - 0.53).abs() < 1e-6);
    assert!((mix.channel(Channel::Atmosphere) - 0.74).abs() < 1e-6);
    assert!((mix.master() - 0.85).abs() < 1e-6);
    assert!((app.world().resource::<ClientSettings>().music.volume() - 0.25).abs() < 1e-6);
    press(
        &mut app,
        Press::Settings(SettingsPress::ResetSection(Section::Audio)),
    );
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    // Both the confirmation frame and the remounted controls must agree.
    for _ in 0..2 {
        let settings = app.world().resource::<ClientSettings>();
        assert_eq!(
            settings.audio,
            baylee_client_core::audiomix::AudioMix::default()
        );
        assert!((settings.music.volume() - 0.5).abs() < 1e-6);
        app.update();
    }
    let mut sliders = app.world_mut().query::<(&Volume, &Slider)>();
    let values = sliders.iter(app.world()).collect::<Vec<_>>();
    assert_eq!(values.len(), 6);
    for (volume, slider) in values {
        assert_eq!(
            slider.value,
            if *volume == Volume::Music { 50 } else { 100 }
        );
    }
}

/// A native button must not cut off the settings handler's Message path,
/// nor turn one click into two edits of the account preference. As in the
/// front-door test, opt the kit hit area into the native widget explicitly.
#[test]
fn native_button_settings_dispatch_toggles_the_actual_preference_once() {
    use crate::ui_button::{UiButton, testing};
    use baylee_client_core::prefs::AutoRule;
    use bevy::picking::pointer::{PointerAction, PointerId};
    let mut app = settings_at(baylee_client_core::settings_map::Section::Gameplay);
    app.init_resource::<crate::settings::ClientSettings>();
    testing::install(&mut app);
    // Its window is there from now on, and the page is drawn for it once.
    app.update();
    let press = Press::Settings(SettingsPress::ToggleAuto(AutoRule::SkipEmptyBlocks));
    let skips = |app: &App| {
        app.world()
            .resource::<crate::prefs::Prefs>()
            .auto()
            .skip_empty_blocks
    };
    let before = skips(&app);
    for expected in [!before, before] {
        let target = press_target(&mut app, press);
        app.world_mut().entity_mut(target).insert(UiButton);
        // Native release hit-testing uses the preceding frame's hover map.
        testing::frame(&mut app, PointerId::Mouse, Some(target), &[]);
        testing::frame(
            &mut app,
            PointerId::Mouse,
            Some(target),
            &[
                PointerAction::Press(PointerButton::Primary),
                PointerAction::Release(PointerButton::Primary),
            ],
        );
        assert_eq!(
            skips(&app),
            expected,
            "the non-idempotent settings action ran once"
        );
        app.update();
        assert_eq!(skips(&app), expected, "no deferred duplicate");
    }
    assert_eq!(app.world().resource::<testing::Activations>().0.len(), 2);
}

/// Settings › Gameplay holds what the client remembers about sorting
/// triggers: off by default, and the player can empty it.
#[test]
fn the_memory_of_sorted_triggers_can_be_turned_on_and_emptied() {
    use baylee_client_core::triggerorder::TriggerKey;
    use baylee_core::ids::{AbilityRef, CardIndex};
    let key = |card| Some(TriggerKey::Card(AbilityRef::new(CardIndex::new(card), 0)));
    let accept = Press::Settings(SettingsPress::ToggleTriggerAccept);
    let forget = Press::Settings(SettingsPress::ForgetTriggerOrders);
    let mut app = settings_at(baylee_client_core::settings_map::Section::Gameplay);
    let memory = |app: &App| {
        app.world()
            .resource::<crate::prefs::Prefs>()
            .all()
            .trigger_order
            .clone()
    };
    assert!(!memory(&app).accept_known, "off unless turned on");
    assert!(
        !presses(&mut app).contains(&forget),
        "nothing to forget yet"
    );
    press(&mut app, accept);
    assert!(memory(&app).accept_known);
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .trigger_order
        .learn(&[key(1), key(2)], &[key(2), key(1)]);
    app.update();
    app.update();
    press(&mut app, forget);
    assert!(memory(&app).is_empty());
    assert!(memory(&app).accept_known, "what the player allowed stays");
}

#[test]
fn reduced_motion_can_be_changed_before_gateway_admission() {
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    sized(&mut app, 1400.0);
    central::restored_for_test(
        &mut app.world_mut().resource_mut::<LobbyState>(),
        Vec::new(),
    );
    app.world_mut().resource_mut::<LobbyState>().settings = SettingsPane::Open;
    settle(&mut app);
    let before = app
        .world()
        .resource::<crate::prefs::Prefs>()
        .all()
        .reduce_motion;
    press(&mut app, Press::Settings(SettingsPress::ToggleMotion));
    settle(&mut app);
    assert_eq!(
        app.world()
            .resource::<crate::prefs::Prefs>()
            .all()
            .reduce_motion,
        !before
    );
    assert!(!app.world().resource::<LobbyState>().gateway_selected);
}

/// Resetting a section asks for confirmation first, resets Gameplay's
/// `trigger_order` when confirmed, and stays disabled on sections whose rows
/// are all locked before sign-in (such as Controls).
#[test]
fn reset_section_confirms_resets_trigger_order_and_disables_locked_sections() {
    use baylee_client_core::settings_map::Section;
    use baylee_client_core::triggerorder::TriggerKey;
    use baylee_core::ids::{AbilityRef, CardIndex};

    let key = |card| Some(TriggerKey::Card(AbilityRef::new(CardIndex::new(card), 0)));
    let mut app = settings_at(Section::Gameplay);
    press(
        &mut app,
        Press::Settings(SettingsPress::ToggleTriggerAccept),
    );
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .trigger_order
        .learn(&[key(1), key(2)], &[key(2), key(1)]);
    app.update();
    app.update();

    let reset_gameplay = Press::Settings(SettingsPress::ResetSection(Section::Gameplay));
    press(&mut app, reset_gameplay);
    assert!(matches!(
        app.world().resource::<LobbyState>().confirmation,
        Some(super::super::confirm::Destructive::ResetSettingsSection(
            Section::Gameplay
        ))
    ));
    assert!(
        app.world()
            .resource::<crate::prefs::Prefs>()
            .all()
            .trigger_order
            .accept_known,
        "pressing Reset this section must wait for confirmation before resetting"
    );

    // Cancelling leaves the settings intact.
    press(&mut app, Press::Shared(SharedPress::CancelDestructive));
    assert!(app.world().resource::<LobbyState>().confirmation.is_none());
    assert!(
        app.world()
            .resource::<crate::prefs::Prefs>()
            .all()
            .trigger_order
            .accept_known
    );
    assert!(
        !app.world()
            .resource::<crate::prefs::Prefs>()
            .all()
            .trigger_order
            .is_empty()
    );

    // Confirming resets Gameplay including `trigger_order`.
    press(&mut app, reset_gameplay);
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    assert!(app.world().resource::<LobbyState>().confirmation.is_none());
    let memory = &app
        .world()
        .resource::<crate::prefs::Prefs>()
        .all()
        .trigger_order;
    assert!(!memory.accept_known);
    assert!(memory.is_empty());

    // Before sign-in, Notifications has no editable rows so Reset this section is disabled.
    let mut offline = headless();
    offline.insert_resource(crate::settings::ClientSettings::default());
    sized(&mut offline, 1400.0);
    {
        let mut state = offline.world_mut().resource_mut::<LobbyState>();
        state.settings = SettingsPane::Open;
        state.set_settings_section(Section::Notifications);
    }
    offline.update();
    offline.update();
    let locked = Press::Settings(SettingsPress::ResetSection(Section::Notifications));
    let disabled = offline
        .world_mut()
        .query::<(&Press, Has<crate::shellkit::controls::Disabled>)>()
        .iter(offline.world())
        .find_map(|(p, dis)| (*p == locked).then_some(dis))
        .expect("Reset this section button drawn on Notifications");
    assert!(
        disabled,
        "Reset this section must be disabled when every row in the section is locked"
    );
    press(&mut offline, locked);
    assert!(
        offline
            .world()
            .resource::<LobbyState>()
            .confirmation
            .is_none(),
        "disabled Reset this section opens no confirmation"
    );
}

/// Picking a Settings search result opens its section and scrolls the
/// jumped-to row into view once layout has measured the list and the row.
#[test]
fn settings_search_jump_scrolls_target_row_into_view() {
    use baylee_client_core::settings_map::{Row, Section};

    let mut app = settings_at(Section::Audio);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .set_settings_query("follow".into());
    app.update();
    assert!(
        presses(&mut app).contains(&Press::Settings(SettingsPress::Jump(Row::FollowControl))),
        "search must offer the matching Graphics row"
    );

    press(
        &mut app,
        Press::Settings(SettingsPress::Jump(Row::FollowControl)),
    );
    app.update();
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.settings_section(), Section::Graphics);
        assert!(state.settings_query().is_empty());
        assert_eq!(state.settings_view.jump, Some(Row::FollowControl));
    }

    let list = app
        .world_mut()
        .query::<(Entity, &Scrollable)>()
        .iter(app.world())
        .find_map(|(entity, which)| (which.0 == List::Settings).then_some(entity))
        .expect("the Settings list is drawn");
    let target = app
        .world_mut()
        .query::<(Entity, &crate::settingsui::rows::RowMark)>()
        .iter(app.world())
        .find_map(|(entity, mark)| (mark.0 == Row::FollowControl).then_some(entity))
        .expect("the target row carries its RowMark");
    app.world_mut().entity_mut(list).insert((
        ComputedNode {
            size: Vec2::new(800.0, 400.0),
            content_size: Vec2::new(800.0, 1400.0),
            inverse_scale_factor: 1.0,
            ..default()
        },
        UiGlobalTransform::from_translation(Vec2::new(400.0, 200.0)),
    ));
    app.world_mut().entity_mut(target).insert((
        ComputedNode {
            size: Vec2::new(800.0, 60.0),
            inverse_scale_factor: 1.0,
            ..default()
        },
        UiGlobalTransform::from_translation(Vec2::new(400.0, 830.0)),
    ));
    app.update();

    let scroll_y = app.world().get::<ScrollPosition>(list).unwrap().y;
    assert!(
        (scroll_y - 800.0).abs() < 1.0,
        "expected the list to scroll to the jumped row, got {scroll_y}"
    );
    assert!(
        (app.world().resource::<Scrolled>().get(List::Settings) - 800.0).abs() < 1.0,
        "remembered scroll offset must match the jumped position"
    );
    assert_eq!(
        app.world().resource::<LobbyState>().settings_view.jump,
        None,
        "the pending jump clears once scrolled"
    );

    // Later manual scrolling is not pulled back to the jumped row.
    app.world_mut().get_mut::<ScrollPosition>(list).unwrap().y = 120.0;
    app.update();
    let after = app.world().get::<ScrollPosition>(list).unwrap().y;
    assert!(
        (after - 120.0).abs() < 1.0,
        "jump must not fight later scrolling, got {after}"
    );
}

/// I5 (`MANA-CLIENT-TESTPLAN.md`): a press on "Heuristik" sets the device's
/// mana payment and the form it saves says so; a press on "Mana-AI" sets it
/// back; resetting Gameplay puts the net back. (A test process writes no
/// file: the store's door is shut under test, `settings::store::path`.)
#[test]
fn the_mana_payment_is_pressed_saved_and_reset() {
    use baylee_client_core::settings_map::Section;
    use baylee_client_core::tableview::ManaPayment;
    let mut app = settings_at(Section::Gameplay);
    let payment = |app: &App| {
        app.world()
            .resource::<crate::settings::ClientSettings>()
            .mana_payment
    };
    let saved = |app: &App| {
        serde_json::to_value(app.world().resource::<crate::settings::ClientSettings>())
            .expect("the settings encode")
            .get("mana_payment")
            .cloned()
    };
    assert_eq!(payment(&app), ManaPayment::Net);
    assert!(labels(&mut app).iter().any(|l| l == "Mana payment"));
    press(
        &mut app,
        Press::Settings(SettingsPress::ManaPayment(ManaPayment::Heuristic)),
    );
    assert_eq!(payment(&app), ManaPayment::Heuristic);
    assert_eq!(saved(&app), Some("heuristic".into()));
    let back: crate::settings::ClientSettings = serde_json::from_value(
        serde_json::to_value(app.world().resource::<crate::settings::ClientSettings>())
            .expect("the settings encode"),
    )
    .expect("the saved form reads back");
    assert_eq!(back.mana_payment, ManaPayment::Heuristic);
    press(
        &mut app,
        Press::Settings(SettingsPress::ManaPayment(ManaPayment::Net)),
    );
    assert_eq!(payment(&app), ManaPayment::Net);
    assert_eq!(saved(&app), None, "the default is left out of the file");

    press(
        &mut app,
        Press::Settings(SettingsPress::ManaPayment(ManaPayment::Heuristic)),
    );
    press(
        &mut app,
        Press::Settings(SettingsPress::ResetSection(Section::Gameplay)),
    );
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    assert_eq!(
        payment(&app),
        ManaPayment::Net,
        "the reset puts the net back"
    );
}

/// How the device is operated is pressed, saved with this device, read back
/// and reset. An untouched page writes nothing, so a build before it finds the
/// file it knows.
#[test]
fn how_the_device_is_operated_is_pressed_saved_and_reset() {
    use crate::settings::ClientSettings;
    use baylee_client_core::controls::{Confirms, Controls, Layout, Pictures};
    use baylee_client_core::settings_map::Section;
    let mut app = settings_at(Section::Controls);
    let now = |app: &App| app.world().resource::<ClientSettings>().controls;
    let saved = |app: &App| {
        let all = serde_json::to_value(app.world().resource::<ClientSettings>());
        all.expect("the settings encode").get("controls").cloned()
    };
    let said = labels(&mut app);
    for row in ["Interface", "Controller buttons", "Confirm with"] {
        assert!(said.iter().any(|l| l == row), "{row}: {said:?}");
    }
    assert_eq!((now(&app), saved(&app)), (Controls::default(), None));
    for choice in [
        SettingsPress::InputLayout(Layout::Touch),
        SettingsPress::PadPictures(Pictures::Shapes),
        SettingsPress::PadConfirms(Confirms::Right),
    ] {
        press(&mut app, Press::Settings(choice));
    }
    let chosen = Controls {
        layout: Layout::Touch,
        pictures: Pictures::Shapes,
        confirms: Confirms::Right,
    };
    assert_eq!(now(&app), chosen);
    let file = serde_json::json!({"layout": "touch", "pictures": "shapes", "confirms": "right"});
    assert_eq!(saved(&app), Some(file.clone()));
    let back: ClientSettings =
        serde_json::from_value(serde_json::json!({ "controls": file })).expect("reads back");
    assert_eq!(back.controls, chosen);
    // A finger's page has no reset, but the way back to the others.
    press(
        &mut app,
        Press::Settings(SettingsPress::InputLayout(Layout::Mouse)),
    );
    app.update();
    app.update();
    press(
        &mut app,
        Press::Settings(SettingsPress::ResetSection(Section::Controls)),
    );
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    assert_eq!((now(&app), saved(&app)), (Controls::default(), None));
}

/// Under a finger the page keeps the way back to a mouse and leaves out the
/// keys, and nothing there resets what it does not show.
#[test]
fn a_finger_has_the_page_of_the_controls_without_the_keys() {
    use baylee_client_core::settings_map::Section;
    let mut app = settings_at(Section::Controls);
    // The choice of interface, a key, the reset.
    let presses = |app: &mut App| {
        let mut all = app.world_mut().query::<&Press>();
        let mut found = [false; 3];
        for press in all.iter(app.world()) {
            match press {
                Press::Settings(SettingsPress::InputLayout(_)) => found[0] = true,
                Press::Settings(SettingsPress::RebindShell(_) | SettingsPress::Rebind(_)) => {
                    found[1] = true;
                }
                Press::Settings(SettingsPress::ResetSection(_)) => found[2] = true,
                _ => {}
            }
        }
        found
    };
    assert_eq!(presses(&mut app), [true, true, true]);
    app.insert_resource(crate::shellkit::InputClass::Touch);
    app.update();
    app.update();
    assert_eq!(presses(&mut app), [true, false, false]);
}

/// A device that cannot play the moving backgrounds, or was asked not to,
/// says so under the row that offers them, and only while it applies.
#[test]
fn a_scene_that_stands_still_says_why_beside_its_row() {
    use crate::vista::{Loops, Still};
    use baylee_client_core::i18n::{Lang, Phrase};
    use baylee_client_core::settings_map::Section;

    let sentences = [
        (Still::NoDecoder, Phrase::BackdropStandsStill),
        (Still::SavingData, Phrase::BackdropSavesData),
        (Still::LessMotion, Phrase::BackdropLessMotion),
    ];
    let said = |app: &mut App| -> Vec<Phrase> {
        let drawn = labels(app);
        sentences
            .iter()
            .map(|(_, phrase)| *phrase)
            .filter(|phrase| drawn.iter().any(|l| l == phrase.text(Lang::En)))
            .collect()
    };
    let open = |still: Option<Still>| {
        let mut app = headless();
        stocked(&mut app);
        sized(&mut app, 1400.0);
        app.insert_resource(crate::settings::ClientSettings::default());
        app.insert_resource(still.map_or_else(Loops::default, Loops::standing));
        app.update();
        press(&mut app, Press::Settings(SettingsPress::OpenSettings));
        press(
            &mut app,
            Press::Settings(SettingsPress::Section(Section::Graphics)),
        );
        app
    };
    assert_eq!(said(&mut open(None)), []);
    for (still, phrase) in sentences {
        let mut app = open(Some(still));
        assert_eq!(said(&mut app), [phrase]);
        press(
            &mut app,
            Press::Settings(SettingsPress::Backdrop(
                baylee_client_core::graphics::Backdrop::Plain,
            )),
        );
        assert_eq!(said(&mut app), [], "a plain backdrop has nothing to move");
    }
}
