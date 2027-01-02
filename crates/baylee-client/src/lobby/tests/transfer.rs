//! Importing and exporting a deck, through the controls a player has: the
//! deck list's Import button opens the builder with the import dialog in
//! front of it, what is pasted is read into rows the player may still change
//! (counts, lists, a name the pool does not know, a card from the search),
//! Import deck takes them after asking about what it would leave out, and
//! the export dialog offers every format with its copy and its keys.
//! What the formats say is `baylee-deckio`'s; what the builder makes of it,
//! client-core's `transfer_tests`.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use baylee_client_core::deckbuilder::BuildField;
use baylee_client_core::deckbuilder::transfer::{FormatId, ImportZone, Shown, Transfer};

fn transfer(app: &App) -> Option<Transfer> {
    app.world()
        .resource::<LobbyState>()
        .lobby
        .builder()
        .transfer()
        .cloned()
}

/// Presses one key for one frame, and lets it go: in `ButtonInput`, and as
/// the event the shell keymap reads (a letter as its character).
fn key(app: &mut App, held: Option<KeyCode>, code: KeyCode) {
    {
        let mut codes = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        if let Some(held) = held {
            codes.press(held);
        }
        codes.press(code);
    }
    let name = format!("{code:?}");
    let letter = name
        .strip_prefix("Key")
        .filter(|l| l.len() == 1)
        .map(str::to_lowercase);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(KeyboardInput {
            key_code: code,
            logical_key: letter.clone().map_or(
                Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
                |l| Key::Character(l.into()),
            ),
            state: bevy::input::ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    app.update();
    let mut codes = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    codes.release_all();
    codes.clear();
}

#[test]
fn a_pasted_list_is_imported_from_the_deck_list_and_reported() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    to_decks(&mut app);
    press(&mut app, Press::Decks(DecksPress::Import));
    assert!(
        matches!(transfer(&app), Some(Transfer::Import(_))),
        "the deck list's Import opens the builder on the import dialog"
    );
    let found = presses(&mut app);
    for wanted in [
        Press::Build(BuildPress::ImportPaste),
        Press::Build(BuildPress::ImportChoose),
        Press::Build(BuildPress::TransferClose),
    ] {
        assert!(found.contains(&wanted), "{wanted:?} missing from {found:?}");
    }
    assert!(
        !found.contains(&Press::Build(BuildPress::ImportTake)),
        "nothing pasted, nothing to take: {found:?}"
    );

    // What the clipboard would hand over; the clipboard itself is the
    // platform's, and this app has none.
    paste(&mut app, "4 Llanowar Elves\n20 Forest\n1 Nowhere Card\n");
    let drawn = labels(&mut app);
    for name in ["Llanowar Elves", "Forest", "Nowhere Card"] {
        assert!(
            drawn.iter().any(|l| l == name),
            "every row read is listed by its name, {name} too: {drawn:?}"
        );
    }
    let found = presses(&mut app);
    for wanted in [
        BuildPress::ImportRowLess(0),
        BuildPress::ImportRowMore(0),
        BuildPress::ImportRowTo(0, ImportZone::Side),
        BuildPress::ImportRowRemove(0),
        // The name the pool does not know is answered through the search.
        BuildPress::ImportRowReplace(2),
        BuildPress::ImportRowRemove(2),
        BuildPress::ImportShow(Shown::Unknown),
        BuildPress::ImportRaw,
        BuildPress::FocusBuild(BuildField::ImportName),
        BuildPress::FocusBuild(BuildField::ImportSearch),
        BuildPress::ImportTake,
    ] {
        assert!(
            found.contains(&Press::Build(wanted)),
            "{wanted:?} missing from {found:?}"
        );
    }
    assert!(
        !found.contains(&Press::Build(BuildPress::ImportReset)),
        "nothing was changed yet, so there is nothing to take back: {found:?}"
    );

    // A count is changed in the list, before anything is taken.
    press(&mut app, Press::Build(BuildPress::ImportRowMore(0)));
    assert_eq!(review_counts(&app), [5, 20, 1]);
    assert!(
        presses(&mut app).contains(&Press::Build(BuildPress::ImportReset)),
        "a changed list can be put back as it was read"
    );
    press(&mut app, Press::Build(BuildPress::ImportReset));
    assert_eq!(review_counts(&app), [4, 20, 1], "as it was read");

    // The import would leave a name out: it asks first, and takes nothing.
    press(&mut app, Press::Build(BuildPress::ImportTake));
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .counts()
            .main,
        0,
        "asked, not taken"
    );
    let found = presses(&mut app);
    for wanted in [BuildPress::ImportAskDismiss, BuildPress::ImportGo] {
        assert!(
            found.contains(&Press::Build(wanted)),
            "{wanted:?} missing from {found:?}"
        );
    }
    press(&mut app, Press::Build(BuildPress::ImportGo));
    let state = app.world().resource::<LobbyState>();
    let deck = state.lobby.builder();
    assert_eq!(deck.counts().main, 24, "both known cards were taken");
    assert!(
        deck.missing().is_empty(),
        "what the player knowingly left out is not in the deck: {:?}",
        deck.missing()
    );
    let drawn = labels(&mut app);
    assert!(
        drawn.iter().any(|l| l.contains("Nowhere Card")),
        "the card left out is named, not dropped: {drawn:?}"
    );
    assert!(
        presses(&mut app).contains(&Press::Build(BuildPress::ImportAnother)),
        "a finished import offers the next one"
    );
    // Enter presses the finished import's Close.
    key(&mut app, None, KeyCode::Enter);
    assert!(transfer(&app).is_none(), "Enter closed the finished import");
}

/// The counts of the review's rows, in the order they were read.
fn review_counts(app: &App) -> Vec<u32> {
    app.world()
        .resource::<LobbyState>()
        .lobby
        .builder()
        .import_review()
        .map_or_default(|review| review.rows().iter().map(|row| row.card.count).collect())
}

/// Hands the open import dialog a text, as the clipboard would.
pub(super) fn paste(app: &mut App, text: &str) {
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .import_paste(text);
    app.update();
}

/// Types into the box the caret is in, one character a frame.
fn type_in(app: &mut App, text: &str) {
    for ch in text.chars() {
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .write(typed(ch));
        app.update();
    }
}

#[test]
fn touch_reads_import_rows_and_hits_without_taking_a_card() {
    let mut app = headless();
    stocked(&mut app);
    let mut phone = Window::default();
    phone.resolution.set(844., 390.);
    app.world_mut().spawn(phone);
    app.insert_resource(crate::shellkit::InputClass::Touch)
        .insert_resource(UiScale(390. / 720.));
    app.update();
    to_decks(&mut app);
    press(&mut app, Press::Decks(DecksPress::Import));
    paste(&mut app, "4 Llanowar Elves\n1 Nowhere Card\n");

    let row = presses(&mut app)
        .into_iter()
        .find(|p| matches!(p, Press::Build(BuildPress::ImportRead(_, Some(0)))))
        .expect("a resolved row can be read");
    // Scrolling over the row should not open a preview under the finger.
    let target = press_target(&mut app, row);
    let bounds = app.world().get::<Node>(target).unwrap();
    assert!(matches!(bounds.height, Val::Px(h) if h * 390. / 720. >= 32.));
    let hit = bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
    let mut over = aimed(target, crate::test_pointer::Over { hit });
    over.pointer.id = bevy::picking::pointer::PointerId::Touch(7);
    app.world_mut().write_message(over);
    app.update();
    assert!(
        app.world()
            .resource::<crate::lobby::preview::Hovered>()
            .card()
            .is_none()
    );
    press(&mut app, row);
    assert!(!presses(&mut app).contains(&Press::Build(BuildPress::ImportTake)));
    key(&mut app, None, KeyCode::Enter);
    assert_eq!(review_counts(&app), [4, 1]);
    press(&mut app, Press::Build(BuildPress::ImportReadClose));

    press(
        &mut app,
        Press::Build(BuildPress::FocusBuild(BuildField::ImportSearch)),
    );
    type_in(&mut app, "forest");
    let slot = presses(&mut app)
        .into_iter()
        .find_map(|p| match p {
            Press::Build(BuildPress::ImportRead(slot, None)) => Some(slot),
            _ => None,
        })
        .expect("a touch search hit opens the inspector");
    press(&mut app, Press::Build(BuildPress::ImportRead(slot, None)));
    key(&mut app, None, KeyCode::Escape);
    assert_eq!(review_counts(&app), [4, 1]);
    press(&mut app, Press::Build(BuildPress::ImportPick(slot, true)));
    assert_eq!(review_counts(&app), [4, 1, 1]);
}

#[test]
fn a_name_the_pool_does_not_know_is_answered_in_the_review() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    to_decks(&mut app);
    press(&mut app, Press::Decks(DecksPress::Import));
    // One letter off, and a name nothing is near.
    paste(&mut app, "3 Llanowar Elfes\n1 Nowhere Card\n");
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Build(BuildPress::ImportRowGuess(0))),
        "the near spelling is offered on the row: {found:?}"
    );
    assert!(
        !found.contains(&Press::Build(BuildPress::ImportRowGuess(1))),
        "nothing is near the other name: {found:?}"
    );
    assert!(
        labels(&mut app)
            .iter()
            .any(|l| l.contains("Llanowar Elves")),
        "the offer names the card it means"
    );
    press(&mut app, Press::Build(BuildPress::ImportRowGuess(0)));
    let review = |app: &App| {
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .import_review()
            .cloned()
            .expect("the review is open")
    };
    assert_eq!(review(&app).rows()[0].card.name, "Llanowar Elves");
    assert_eq!(review(&app).rows()[0].card.count, 3, "the count stays");

    // The other name: the row's magnifier opens the search for it, the
    // caret in the box; typing finds the card and Enter takes the first.
    press(&mut app, Press::Build(BuildPress::ImportRowReplace(1)));
    assert_eq!(review(&app).replacing(), Some(1));
    type_in(&mut app, "forest");
    let found = presses(&mut app);
    assert!(
        found
            .iter()
            .any(|p| matches!(p, Press::Build(BuildPress::ImportPick(_, false)))),
        "the search's cards can be taken: {found:?}"
    );
    key(&mut app, None, KeyCode::Enter);
    let after = review(&app);
    assert_eq!(after.rows()[1].card.name, "Forest");
    assert!(!after.searching(), "answered, the list is back");
    assert!(
        matches!(transfer(&app), Some(Transfer::Import(_))),
        "Enter in the search took a card, not the import"
    );

    // Nothing is left out now: Import takes it without a question.
    press(&mut app, Press::Build(BuildPress::ImportTake));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.builder().counts().main, 4);
}

#[test]
fn the_review_s_search_adds_a_card_and_its_filter_shows_what_is_unknown() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    to_decks(&mut app);
    press(&mut app, Press::Decks(DecksPress::Import));
    paste(&mut app, "4 Llanowar Elves\n1 Nowhere Card\n");

    // The filter: only the name nobody knows is drawn.
    press(
        &mut app,
        Press::Build(BuildPress::ImportShow(Shown::Unknown)),
    );
    // By the rows' own controls: the pool behind the dialog draws names too.
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Build(BuildPress::ImportRowRemove(1))),
        "the unknown name's row is drawn: {found:?}"
    );
    assert!(
        !found.contains(&Press::Build(BuildPress::ImportRowRemove(0))),
        "a known card is not among the unknown: {found:?}"
    );
    press(&mut app, Press::Build(BuildPress::ImportShow(Shown::All)));

    // The search adds a card the list did not have, to the sideboard here.
    press(
        &mut app,
        Press::Build(BuildPress::FocusBuild(BuildField::ImportSearch)),
    );
    type_in(&mut app, "forest");
    let pick = presses(&mut app)
        .into_iter()
        .find(|p| matches!(p, Press::Build(BuildPress::ImportPick(_, true))))
        .expect("the found card's sideboard button");
    press(&mut app, pick);
    let state = app.world().resource::<LobbyState>();
    let review = state
        .lobby
        .builder()
        .import_review()
        .expect("the review is open");
    let added = review
        .rows()
        .iter()
        .find(|row| row.card.name == "Forest")
        .expect("the card was added");
    assert_eq!((added.card.zone, added.card.count), (ImportZone::Side, 1));

    // Esc leaves the search, and only then the dialog.
    key(&mut app, None, KeyCode::Escape);
    assert!(
        matches!(transfer(&app), Some(Transfer::Import(_))),
        "the first Esc closed the search, not the import"
    );
}

#[test]
fn an_empty_plain_export_explains_the_empty_box() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    let lang = {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let builder = state.lobby.builder_mut();
        builder.open_export();
        builder.export_choose(FormatId::Moxfield);
        assert!(builder.export(FormatId::Moxfield).text.is_empty());
        state.lobby.lang()
    };
    app.update();
    assert!(
        labels(&mut app)
            .iter()
            .any(|label| label == Phrase::DeckIsEmpty.text(lang))
    );
}

#[test]
fn the_export_dialog_offers_every_format_and_answers_its_keys() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let builder = state.lobby.builder_mut();
        builder.set_name("Elves");
        assert!(builder.add(0, Zone::Main), "the pool has that card");
    }
    app.update();
    // The builder's own chord opens it, on every platform: the shell
    // keymap's Export (Cmd on macOS, Ctrl elsewhere).
    let command = if crate::shellkit::keys::mac() {
        KeyCode::SuperLeft
    } else {
        KeyCode::ControlLeft
    };
    key(&mut app, Some(command), KeyCode::KeyE);
    assert!(
        matches!(transfer(&app), Some(Transfer::Export(_))),
        "Ctrl+E opened the export dialog"
    );
    let found = presses(&mut app);
    for format in FormatId::ALL {
        assert!(
            found.contains(&Press::Build(BuildPress::ExportFormat(format))),
            "{format:?} missing from {found:?}"
        );
    }
    assert!(
        found.contains(&Press::Build(BuildPress::ExportCopy)),
        "{found:?}"
    );

    press(
        &mut app,
        Press::Build(BuildPress::ExportFormat(FormatId::Json)),
    );
    let drawn = labels(&mut app);
    assert!(
        drawn.iter().any(|l| l.contains("\"version\": 1")),
        "the chosen format is previewed: {drawn:?}"
    );
    key(&mut app, None, KeyCode::ArrowRight);
    let Some(Transfer::Export(open)) = transfer(&app) else {
        panic!("the dialog stays open");
    };
    assert_ne!(open.format, FormatId::Json, "→ steps to the next format");
    key(&mut app, None, KeyCode::Escape);
    assert!(transfer(&app).is_none(), "Esc closes the dialog");
}

/// Both Export and Import preview boxes keep long text inside a clipping,
/// non-shrinking border with a scrolling viewport so lines never spill over
/// the summary or shortcut rows below: the box is bounded by a most of its
/// own (export) or by the sheet it fills (import), never by its text.
#[test]
fn transfer_preview_boxes_scroll_inside_a_clipping_frame() {
    let assert_bounded = |app: &mut App, needle: &str| {
        let text_entity = {
            let world = app.world_mut();
            world
                .query::<(Entity, &Text)>()
                .iter(world)
                .find(|(_, t)| t.0.contains(needle))
                .map_or_else(|| panic!("preview text containing {needle:?}"), |(e, _)| e)
        };
        let mut cur = app.world().get::<ChildOf>(text_entity).map(ChildOf::parent);
        let mut saw_scroller = false;
        let mut saw_frame = false;
        while let Some(e) = cur {
            if app
                .world()
                .get::<crate::shellkit::surfaces::SheetScroller>(e)
                .is_some()
                && let Some(node) = app.world().get::<Node>(e)
                && node.overflow.y == bevy::ui::OverflowAxis::Scroll
            {
                saw_scroller = true;
            }
            if saw_scroller
                && let Some(node) = app.world().get::<Node>(e)
                && node.flex_shrink == 0.0
                && node.overflow == Overflow::clip()
                // The export's box has a most; the import's frame takes its
                // height from the sheet and none from what it holds.
                && (matches!(node.max_height, Val::Px(h) if h > 0.0)
                    || (node.flex_grow > 0.0 && node.flex_basis == Val::Px(0.0)))
            {
                saw_frame = true;
                break;
            }
            cur = app.world().get::<ChildOf>(e).map(ChildOf::parent);
        }
        assert!(
            saw_scroller,
            "preview text lives inside a vertical scroller"
        );
        assert!(
            saw_frame,
            "preview scroller sits inside a non-shrinking, bounded, clipping frame"
        );
    };

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1280.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let builder = state.lobby.builder_mut();
        builder.set_name("Elves");
        assert!(builder.add(0, Zone::Main));
        builder.open_export();
    }
    app.update();
    press(
        &mut app,
        Press::Build(BuildPress::ExportFormat(FormatId::Json)),
    );
    assert_bounded(&mut app, "\"version\": 1");

    press(&mut app, Press::Build(BuildPress::TransferClose));
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let builder = state.lobby.builder_mut();
        builder.open_import();
        let long_list = (0..50)
            .map(|i| format!("1 Card {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        builder.import_paste(&long_list);
    }
    app.update();
    // The review lists the rows; the text as it was pasted is one press
    // away, in the same frame.
    press(&mut app, Press::Build(BuildPress::ImportRaw));
    assert_bounded(&mut app, "1 Card 0");
}

/// A file chosen in the system's dialog is read as a dropped one is; one too
/// large says so, and a closed dialog changes nothing.
#[test]
fn a_chosen_file_is_read_as_a_dropped_one() {
    use crate::filepick::{Answer, Kind};
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    to_decks(&mut app);
    press(&mut app, Press::Decks(DecksPress::Import));
    press(&mut app, Press::Build(BuildPress::ImportChoose));
    let answer = |app: &mut App, answer: Answer| {
        app.world_mut()
            .resource_mut::<LobbyState>()
            .files
            .answer_for_test(Kind::Deck, answer);
        app.update();
        app.update();
        labels(app)
    };
    let before = labels(&mut app);
    assert_eq!(answer(&mut app, Answer::Nothing), before);
    let large = Phrase::ImportTooLarge.text(Lang::En);
    let said = answer(&mut app, Answer::TooLarge);
    assert!(said.iter().any(|s| s.contains(large)), "{said:?}");
    let said = answer(&mut app, Answer::Chosen(b"4 Llanowar Elves\n".to_vec()));
    assert!(said.iter().any(|s| s == "Llanowar Elves"), "{said:?}");
}

/// A document from far away is read for as long as it takes. By then the
/// import may be another one, which did not ask for it.
#[test]
fn a_file_that_comes_after_its_import_was_closed_is_not_read() {
    use crate::filepick::{Answer, Kind};
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    to_decks(&mut app);
    let elves = |app: &mut App| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let list = Answer::Chosen(b"4 Llanowar Elves\n".to_vec());
        let awaited = state.files.late_for_test(Kind::Deck, list);
        app.update();
        app.update();
        // The builder behind the import lists the card in its pool.
        let read = matches!(
            transfer(app),
            Some(Transfer::Import(import)) if import.pasted().contains("Elves")
        );
        assert_eq!(read, awaited);
        read
    };
    press(&mut app, Press::Decks(DecksPress::Import));
    press(&mut app, Press::Build(BuildPress::ImportChoose));
    press(&mut app, Press::Build(BuildPress::TransferClose));
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.builder_mut().open_import();
    app.update();
    assert!(!elves(&mut app), "this one asked for nothing");
    press(&mut app, Press::Build(BuildPress::ImportChoose));
    assert!(elves(&mut app));
}
