//! The keyboard: the sign-in and table screens' text fields, the
//! builder's chords, and the arrow keys over the saved gateways.

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;

/// Types into the sign-in form from a keyboard the client itself reads.
///
/// Skipped entirely where [`SoftKeyboard`] owns the typing: the browser's
/// input has focus, so the canvas sees nothing anyway, and anything it did see
/// would be entered twice.
// Three screens' worth of chords in one function, each a flat `match` read top
// to bottom. Splitting it by screen would mean three copies of the modifier
// arithmetic above them, which is the thing that must not drift.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
pub(super) fn keyboard(
    mut keys: MessageReader<KeyboardInput>,
    codes: Res<ButtonInput<KeyCode>>,
    logical: Option<Res<ButtonInput<Key>>>,
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut scrolled: ResMut<Scrolled>,
    mailbox: Res<Mailbox>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    mut paste: Local<Option<super::editing::Paste>>,
    mut form_paste: Local<Option<super::editing::FormPaste>>,
    entrance: Res<super::entrance::Entrance>,
    journey: Option<Res<crate::arrival::Journey>>,
    desk: Option<Res<crate::report::ReportDesk>>,
    // The `?` overlay and the dev gallery stand over the lobby and type
    // into fields of their own.
    (holds, hand): (
        Option<Res<crate::shellkit::KitHolds>>,
        Option<Res<super::carry::Hand>>,
    ),
    // Which stop has the ring: the history sheet's arrows are its stop's.
    (focus, stops, mut stayed): (
        Res<bevy::input_focus::InputFocus>,
        Query<(Entity, &crate::shellkit::focus::Stop)>,
        MessageWriter<crate::shellkit::focus::spatial::Stayed>,
    ),
) {
    if state.quick().is_some_and(|view| view.proof_open) {
        return;
    }
    if hand.is_some_and(|h| h.cancelled)
        || journey.as_ref().is_some_and(|j| j.active())
        || entrance.active()
        || desk.is_some_and(|desk| desk.holds_keyboard())
        || holds.is_some_and(|h| h.0)
    {
        keys.clear();
        return;
    }
    // The sign-in from baylee.app holds the keyboard: `Esc` cancels it, and
    // no key says yes (`Enter` included), so a stray key never signs in.
    #[cfg(not(target_arch = "wasm32"))]
    if state.pairing_up() {
        keys.clear();
        if codes.just_pressed(KeyCode::Escape) {
            super::central::pairing::cancel(&mut state);
        }
        return;
    }
    // The terms sheet answers its own keys (`front::terms::terms_keys`);
    // nothing under it takes one, except the account deletion's
    // confirmation that its Decline stood over it (below).
    if state.terms.up() && state.lobby.deleting_account().is_none() {
        keys.clear();
        return;
    }
    if state.memorial.open {
        keys.clear();
        if !codes.just_pressed(KeyCode::Escape)
            && codes.any_pressed([
                KeyCode::ControlLeft,
                KeyCode::ControlRight,
                KeyCode::SuperLeft,
                KeyCode::SuperRight,
            ])
        {
            return;
        }
        if codes.just_pressed(KeyCode::Escape) {
            state.memorial.dismiss();
        } else if state.memorial.viewing
            && codes.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd])
        {
            state.bypass_change_detection().memorial.magnify(true);
        } else if state.memorial.viewing
            && codes.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract])
        {
            state.bypass_change_detection().memorial.magnify(false);
        } else if state.memorial.viewing && codes.just_pressed(KeyCode::Digit0) {
            state.bypass_change_detection().memorial.zoom = 0;
        } else if codes.just_pressed(KeyCode::ArrowRight) {
            if !state.memorial.viewing
                && (codes.pressed(KeyCode::AltLeft) || codes.pressed(KeyCode::AltRight))
            {
                let before = state.memorial.chapter;
                state.bypass_change_detection().memorial.read(true);
                if state.memorial.chapter != before {
                    scrolled.set(List::Memorial, 0.0);
                }
            } else if !focus
                .get()
                .and_then(|e| stops.get(e).ok())
                .is_some_and(|(_, s)| s.table == memorial::ALBUM_ORDER.name && s.id == "chapters")
            {
                state.bypass_change_detection().memorial.turn(true);
            }
        } else if codes.just_pressed(KeyCode::ArrowLeft) {
            if !state.memorial.viewing
                && (codes.pressed(KeyCode::AltLeft) || codes.pressed(KeyCode::AltRight))
            {
                let before = state.memorial.chapter;
                state.bypass_change_detection().memorial.read(false);
                if state.memorial.chapter != before {
                    scrolled.set(List::Memorial, 0.0);
                }
            } else if !focus
                .get()
                .and_then(|e| stops.get(e).ok())
                .is_some_and(|(_, s)| s.table == memorial::ALBUM_ORDER.name && s.id == "chapters")
            {
                state.bypass_change_detection().memorial.turn(false);
            }
        }
        return;
    }
    // The About sheet: Esc closes it, and nothing under it takes a key.
    if state.about_open {
        keys.clear();
        if codes.just_pressed(KeyCode::Escape) {
            state.about_open = false;
        }
        return;
    }
    if state.community_dialog.is_some() {
        keys.clear();
        if codes.just_pressed(KeyCode::Escape) {
            state.community_dialog = None;
        }
        return;
    }
    if state.giving.open {
        keys.clear();
        if codes.just_pressed(KeyCode::Escape) {
            state.giving.open = false;
        }
        return;
    }
    // The page of ban lists: Esc clears its search, then closes it.
    if state.lobby.bans_open() {
        if codes.just_pressed(KeyCode::Escape) {
            if state.lobby.field(Field::BanSearch).is_empty() {
                super::bans::close(&mut state);
            } else {
                state.lobby.set_field(Field::BanSearch, "");
            }
        } else if !keys.is_empty() && !SoftKeyboard::owns_typing() {
            text_field_keys(
                &mut keys,
                &codes,
                &mut state,
                &mut prefs,
                &mailbox,
                Form::Settings,
                clipboard.as_deref_mut(),
                &mut form_paste,
            );
        }
        keys.clear();
        return;
    }
    if state.confirmation.is_some() {
        keys.clear();
        if codes.just_pressed(KeyCode::Escape) {
            state.confirmation = None;
        }
        return;
    }
    if state.hub == Hub::Challenges
        && state.echoes.opened
        && !state.lobby.scoped_builder()
        && codes.just_pressed(KeyCode::Escape)
    {
        keys.clear();
        if state.echoes.confirmation.is_some() {
            state.echoes.confirmation = None;
        } else if state.echoes.starter_preview.is_some() {
            state.echoes.starter_preview = None;
        } else if state.echoes.preview.is_some() {
            state.echoes.preview = None;
        } else if state.echoes.spare_cards_open {
            state.echoes.spare_cards_open = false;
        } else {
            state.echoes.close();
            state.hub = Hub::Play;
            scrolled.set(List::Table, 0.0);
            scrolled.set(List::EchoesInspector, 0.0);
        }
        return;
    }
    if state.hub == Hub::Challenges
        && (state.challenges.model.confirmation.is_some()
            || state.challenges.model.tower.abandoning
            || state.challenges.model.tower.upgrade.is_some())
        && codes.just_pressed(KeyCode::Escape)
    {
        keys.clear();
        state.challenges.model.confirmation = None;
        state.challenges.model.tower.abandoning = false;
        state.challenges.model.tower.upgrade = None;
        return;
    }
    // A header popover is a menu: Esc closes it, and nothing under it
    // takes the key (`docs/client/shell.md`).
    if (state.header_menu.is_some() || state.front_menu) && codes.just_pressed(KeyCode::Escape) {
        keys.clear();
        state.header_menu = None;
        state.front_menu = false;
        return;
    }
    // The assistant: `Esc` calls its running job off first, then closes the
    // search's popover (`assistant::escape`).
    if codes.just_pressed(KeyCode::Escape) && super::assistant::escape(&mut state) {
        keys.clear();
        return;
    }
    // A rebinding in progress takes every key, including the ones that mean
    // something everywhere else — a player who wants `Esc` on some other
    // action has to be able to press it. Escape and backspace are the two
    // exceptions, and they are what makes the row escapable at all.
    if let Some(action) = state.settings.capturing() {
        keys.clear();
        if codes.just_pressed(KeyCode::Escape) {
            state.settings = SettingsPane::Open;
        } else if codes.any_just_pressed([KeyCode::Backspace, KeyCode::Delete]) {
            // Unbinding is a real answer: a pointer still reaches everything.
            prefs.edit().keymap.bind(action, vec![]);
            state.settings = SettingsPane::Open;
        } else if let Some(chord) = crate::keys::captured_for(action, &codes, logical.as_deref()) {
            prefs.edit().keymap.bind(action, vec![chord]);
            state.settings = SettingsPane::Open;
        }
        return;
    }
    // The account's deletion stands over the settings screen, and its
    // password box is the one thing there that is typed into: Enter sends,
    // Escape cancels.
    // A shortcut listening (Settings › Controls, `docs/client/shell.md`): the
    // next key is its chord — refused with the holder's name when another
    // live action has it, taken by the same key pressed again; Esc cancels.
    if let Some(action) = state.settings.capturing_shell() {
        for key in keys.read() {
            if !key.state.is_pressed() || key.repeat {
                continue;
            }
            if key.logical_key == Key::Escape {
                state.settings = SettingsPane::Open;
                state.settings_view.refused = None;
                break;
            }
            let press = crate::shellkit::keys::press_of(key, Some(&codes));
            let mac = crate::shellkit::keys::mac();
            let Some(chord) = baylee_client_core::shellkeys::ShellChord::captured(&press, mac)
            else {
                continue;
            };
            let again = state
                .settings_view
                .refused
                .as_ref()
                .is_some_and(|(a, c, _)| *a == action && *c == chord);
            let result = if again {
                prefs.edit().shell_keys.take(action, chord.clone())
            } else {
                // Asked of a copy, so a refusal writes nothing back.
                let mut map = prefs.all().shell_keys.clone();
                match map.bind(action, chord.clone()) {
                    Ok(()) => {
                        prefs.edit().shell_keys = map;
                        Ok(())
                    }
                    Err(why) => Err(why),
                }
            };
            match result {
                Ok(()) => {
                    state.settings_view.refused = None;
                    state.settings = SettingsPane::Open;
                }
                Err(why) => state.settings_view.refused = Some((action, chord, why)),
            }
            break;
        }
        keys.clear();
        return;
    }
    if state.lobby.deleting_account().is_some() {
        if !keys.is_empty() {
            text_field_keys(
                &mut keys,
                &codes,
                &mut state,
                &mut prefs,
                &mailbox,
                Form::Door,
                clipboard.as_deref_mut(),
                &mut form_paste,
            );
        }
        return;
    }
    if state.settings.is_open() {
        // A profile's sheet: Esc puts it away (in a box, Esc leaves the box
        // first).
        if codes.just_pressed(KeyCode::Escape)
            && state.settings_view.profile_sheet
            && !state.seat.typing()
        {
            keys.clear();
            state.settings_view.profile_sheet = false;
            return;
        }
        // A search with words in it: Esc clears it before closing anything,
        // whether the caret is still in the box or was parked by Tab.
        if codes.just_pressed(KeyCode::Escape) && !state.settings_query().is_empty() {
            keys.clear();
            state.set_settings_query(String::new());
            return;
        }
        // The search and the account page's name, lobby fields like the
        // username (owner, 09.10.2026).
        if state.lobby.typing_here() && !codes.just_pressed(KeyCode::Escape) {
            if !keys.is_empty() && !SoftKeyboard::owns_typing() {
                text_field_keys(
                    &mut keys,
                    &codes,
                    &mut state,
                    &mut prefs,
                    &mailbox,
                    Form::Settings,
                    clipboard.as_deref_mut(),
                    &mut form_paste,
                );
            }
            keys.clear();
            return;
        }
        // Opened from the front door, no header stands over it: Esc is its
        // way back (signed in, the nav is).
        if codes.just_pressed(KeyCode::Escape)
            && state.lobby.token().is_none()
            && !state.lobby.offline()
            && !state.seat.typing()
        {
            keys.clear();
            state.settings = SettingsPane::Closed;
            return;
        }
        // The seat panel's boxes are the only ones on the settings screen.
        crate::seatpanel::keys(&mut keys, &codes, &mut state, clipboard.as_deref_mut());
        return;
    }
    // A public ladder can be reached directly from sign-in. Its hidden
    // account form must never consume text, pasted credentials or Enter.
    if state.hub == Hub::Ranked
        && matches!(state.lobby.screen(), Screen::Table | Screen::SignIn { .. })
        && (codes.just_pressed(KeyCode::Escape)
            || !state.has_central_account()
            || !state.central_ready()
            || !state.ranked.show_decks
            || state.lobby.focus() != Field::DeckSearch)
    {
        keys.clear();
        if codes.just_pressed(KeyCode::Escape) {
            super::ranked::escape(&mut state);
        }
        return;
    }
    // A deck's history, over Decks or the builder (`DESIGN` §C.3): its
    // arrows and its Esc ladder; nothing behind it hears a key.
    if state.library_open() && state.menu.is_none() && state.confirmation.is_none() {
        keys.clear();
        // Export… stands over the sheet: its keys first, Esc closing it.
        if state.lobby.builder().export_version().is_some() {
            super::editing::transfer_keys(&codes, &mut state, &mut scrolled);
            return;
        }
        // Only a key the sheet answers borrows the state mutably: a borrow
        // is a write, and one every frame redrew the whole sheet every frame,
        // so no click or Tab could land on it (the live walk, windows-b6 C).
        if codes.any_just_pressed([
            KeyCode::Escape,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
        ]) {
            let on = focus
                .get()
                .and_then(|f| stops.get(f).ok())
                .filter(|(_, s)| s.table == super::orders::HISTORY.name)
                .map(|(_, s)| s.id);
            let request = super::history::keys(&codes, &mut state, on);
            if request.is_some() {
                dispatch(&mut state, &mailbox, request);
            }
        }
        return;
    }
    // The Decks and Play screens' menus and sheets (WP2, WP3): Esc closes
    // the innermost one and nothing behind it hears the key (`docs/client/shell.md`).
    // Esc never leaves a room.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if state.api.is_some() && state.lobby.refusal().is_none() {
        super::room::api::keys(&mut keys, &codes, &mut state, clipboard.as_deref_mut());
        return;
    }
    // The chair sheet's key box (a language model's adapter, in a room)
    // types as the settings panel's does: masked, `Enter` hands the key
    // over, `Esc` and `Tab` take the caret out, before `Esc` is the sheet's.
    if matches!(state.lobby.screen(), Screen::Table)
        && state.chair_sheet.is_some()
        && state.menu.is_none()
        && state.seat.typing()
    {
        crate::seatpanel::keys(&mut keys, &codes, &mut state, clipboard.as_deref_mut());
        keys.clear();
        return;
    }
    if matches!(state.lobby.screen(), Screen::Table)
        && state.lobby.builder().picker().is_none()
        && shell_layer_keys(&codes, &mut state)
    {
        keys.clear();
        return;
    }
    // Before the platform's typing: the import and export dialogs take no
    // text, only chords, and answer them the same everywhere.
    if matches!(state.lobby.screen(), Screen::Build)
        && super::editing::transfer_keys(&codes, &mut state, &mut scrolled)
    {
        keys.clear();
        return;
    }
    if matches!(state.lobby.screen(), Screen::Build) || state.lobby.builder().picker().is_some() {
        // While a row of the filter builder holds the caret, every key goes
        // there and none of them into the deck builder's own boxes. The two
        // are editors of one string and only one may be typed into, which is
        // the rule `filterdialog`'s header states — and the rows have a real
        // caret where the search box, being a plain `String`, has none, so
        // they answer the whole chord set rather than this screen's three.
        if state
            .lobby
            .builder()
            .panel()
            .is_some_and(|it| it.typing().is_some())
        {
            let chords = crate::filterui::Chords::read(&codes);
            for key in keys.read() {
                if !key.state.is_pressed() {
                    continue;
                }
                if let Some(gesture) = crate::filterui::gesture(key, chords) {
                    state
                        .lobby
                        .builder_mut()
                        .in_panel(|panel| gesture.on_panel(panel));
                }
                // A different filter is a different list; the row that was
                // halfway down it is not in this one.
                scrolled.set(List::Pool, 0.0);
            }
            return;
        }
    }
    if SoftKeyboard::owns_typing() {
        // The system types, and its keys are not for here. An Escape is: it is
        // what Android's Back becomes, once the keyboard is away.
        if codes.just_pressed(KeyCode::Escape) {
            go_back(&mut state, &mut scrolled);
        }
        keys.clear();
        return;
    }
    if matches!(state.lobby.screen(), Screen::Build) || state.lobby.builder().picker().is_some() {
        let row = state.build.nav;
        let cursor = state.build.board.cursor();
        super::editing::builder_keys(
            &mut keys,
            &codes,
            &mut state,
            &mut scrolled,
            clipboard.as_deref_mut(),
            &mut paste,
            &mailbox,
        );
        // A controller goes on to what lies past the end of a list.
        if row == state.build.nav
            && cursor == state.build.board.cursor()
            && matches!(
                row,
                crate::buildui::Nav::Pool(_) | crate::buildui::Nav::Deck(_)
            )
            && codes.any_just_pressed([
                KeyCode::ArrowUp,
                KeyCode::ArrowDown,
                KeyCode::ArrowLeft,
                KeyCode::ArrowRight,
            ])
        {
            stayed.write(crate::shellkit::focus::spatial::Stayed);
        }
        return;
    }
    // The table screen has two fields of its own — the search box and the
    // room password — and before this it had no way to type into either.
    let table = matches!(state.lobby.screen(), Screen::Table) || state.central_ready();
    if !matches!(state.lobby.screen(), Screen::SignIn { .. }) && !table {
        keys.clear();
        return;
    }
    // A paste the clipboard answered after the frame that asked for it.
    if form_paste.is_some() {
        super::editing::land_form_paste(&mut state, &mut form_paste);
    }
    // Nothing was pressed, so nothing is touched. `ResMut` is what the lobby's
    // retained tree watches — change detection stands in for a revision
    // struct — and merely taking `&mut` out of one marks it changed, so a
    // handler that reached for the state on every quiet frame would rebuild
    // the whole screen sixty times a second.
    if keys.is_empty() {
        return;
    }
    let form = if table && !state.showing_gateway_hub() {
        Form::Table
    } else {
        Form::Door
    };
    text_field_keys(
        &mut keys,
        &codes,
        &mut state,
        &mut prefs,
        &mailbox,
        form,
        clipboard.as_deref_mut(),
        &mut form_paste,
    );
}

/// The table screen's menus and sheets (WP2, WP3): `Esc` closes the
/// innermost open thing, one per press (`docs/client/shell.md`). Answers
/// whether the keys are the layer's (nothing under it hears them); the
/// Create-table sheet keeps its two fields typing.
fn shell_layer_keys(codes: &ButtonInput<KeyCode>, state: &mut ResMut<LobbyState>) -> bool {
    if super::lan::keys(codes, state) {
        return true;
    }
    let escape = codes.just_pressed(KeyCode::Escape);
    if state.menu.is_some() {
        if escape {
            state.menu = None;
        }
        return true;
    }
    if state.lobby.refusal().is_some() {
        if escape {
            state.lobby.close_refusal();
        }
        return true;
    }
    if state.lobby.room_list().is_some() {
        if escape {
            state.lobby.close_room_list();
        }
        return true;
    }
    if state.draft.visible(state) && super::drafting::escape(codes, state) {
        return true;
    }
    if state.lists_sheet {
        if escape {
            super::room::table_rules::close(state);
        }
        return true;
    }
    if state.mcp_sheet_open() {
        if escape {
            super::room::panes::close(state);
        }
        return true;
    }
    if state.room_deck_seat.is_some() && !state.room_away {
        if escape {
            super::room::aidecks::close(state);
            return true;
        }
        return state.lobby.focus() != Field::DeckSearch;
    }
    if state.chair_sheet.is_some() {
        if escape {
            state.close_chair();
        }
        return true;
    }
    if state.decks.preview.is_some() {
        if escape {
            state.decks.preview = None;
        }
        return true;
    }
    if state.lobby.history_open() {
        if escape && !state.lobby.library().loading {
            state.lobby.close_library();
        }
        return true;
    }
    if state.play.picker {
        if escape {
            super::deck_picker::finish(state);
            state.play.picker = false;
            return true;
        }
        return state.lobby.focus() != Field::DeckSearch;
    }
    if (state.play.sheet.is_some() || state.play.password_for.is_some()) && escape {
        state.play.sheet = None;
        state.play.close_password();
        state.lobby.park_caret();
        return true;
    }
    if escape && !state.room_away {
        if state.starts.open() {
            super::room::presets::close(state);
            return true;
        }
        if state.place_picker.is_some()
            || state.room_detail.is_some()
            || state.room_target.is_some()
            || state.room_setup_seat.is_some()
        {
            super::room::panes::close(state);
            return true;
        }
    }
    escape && super::home::come_back(state)
}

/// Whether the focused field is one the table screen draws now: the
/// Create-table sheet's name and password only while it is up, a room's
/// starting-board search only in its open drawer, a locked row's password
/// only on the list. A field that is not drawn takes no keys.
pub(super) fn field_drawn(state: &LobbyState) -> bool {
    if state.hub == Hub::Ranked && !state.settings.is_open() {
        return state.ranked.show_decks && state.lobby.focus() == Field::DeckSearch;
    }
    // The open book lies over the page and all its fields.
    let of_the_book = matches!(
        state.lobby.focus(),
        Field::DeckSearch | Field::DeckFolder | Field::DeckTags | Field::ReplaySearch
    );
    if super::home::reads_the_book(state) && !of_the_book {
        return false;
    }
    let sheet = state.play.sheet.is_some() || state.play.password_for.is_some();
    let room = state.lobby.awaiting().is_some() && !state.room_away;
    match state.lobby.focus() {
        Field::RoomName | Field::TableLife => state.play.sheet.is_some(),
        Field::TableTime => state.can_play_online() && matches!(state.play.sheet, Some((_, false))),
        Field::TableAssist => matches!(state.play.sheet, Some((_, false))),
        Field::RoomAssist => super::room::presets::here(state),
        Field::TeamName => room && super::room::teams::editing(state),
        Field::RoomPassword => sheet || (!room && state.draft.takes_a_password(state)),
        Field::RoomBoard(seat) => room && state.room_setup_seat == Some(seat),
        Field::RoomCounter => room && state.room_setup_seat.is_some(),
        Field::DeckSearch => {
            let shelf = state.reads(Chapter::Decks) || state.play.picker;
            (!room && !sheet && shelf) || state.room_deck_seat.is_some()
        }
        Field::DeckFolder | Field::DeckTags => {
            !room && !sheet && state.reads(Chapter::Decks) && state.decks.filing.editing.is_some()
        }
        // The folded sheet on Play's step has no field.
        Field::Search => !room && !sheet && (state.play.unfolded || !super::home::in_step(state)),
        Field::ReplaySearch => !room && !sheet && state.reads(Chapter::Games),
        Field::DraftSearch => !room && !sheet && state.draft.searches(state),
        Field::Gateway | Field::GatewaySearch => state.showing_gateway_hub(),
        _ => true,
    }
}

/// Chooses a saved gateway, which turns the front door to the account form.
///
/// One door for the pointer and the keyboard, so that choosing by Enter on a
/// row does everything a tap on it does.
pub(super) fn choose_gateway(
    state: &mut LobbyState,
    prefs: &mut ResMut<crate::prefs::Prefs>,
    mailbox: &Mailbox,
    index: usize,
) {
    if state.select_gateway(index) {
        // Bookkeeping, not a visible preference: `poll` follows the token
        // the same way (and a detach without an account is a no-op).
        prefs.bypass_change_detection().detach();
        http::probe_registration(state, mailbox);
        // Asked again: the answer in the list may be from before the gateway
        // was upgraded, and choosing it is the moment that answer is about to
        // matter.
        let url = state.gateway.clone();
        state.probes.entry(url.clone()).or_insert(Probe::Asking);
        http::probe_gateway(url, mailbox);
        if state.central_ready() {
            super::central::admit(state, mailbox);
        }
    }
}

/// What Enter and a touch keyboard's action key do in the choice of the
/// gateway, which has no form to submit: in the search they go into the first
/// card found, in the field for an address they are the button beside it.
pub(super) fn submit_gateway(
    state: &mut LobbyState,
    prefs: &mut ResMut<crate::prefs::Prefs>,
    mailbox: &Mailbox,
) {
    if state.lobby.focus() == Field::GatewaySearch {
        if let Some(index) = state.gateway_cards().first().copied() {
            choose_gateway(state, prefs, mailbox, index);
        }
    } else if let Some(url) = state.check_gateway() {
        http::probe_gateway(url, mailbox);
    }
}

/// The sign-in and table screens' own text fields.
///
/// Its own function because it is the whole of what a browser's `<input>`
/// would answer for free, written out for a canvas that has none: a caret
/// that moves by character, word and line, a selection that shift extends,
/// Delete as well as Backspace, and select-all.
/// ⌘V in a sign-in field. A clipboard that answers later lands its text in
/// the same field through `land_form_paste`, if the caret is still there.
fn paste_into_form(
    state: &mut LobbyState,
    clipboard: &mut bevy::clipboard::Clipboard,
    paste: &mut Option<super::editing::FormPaste>,
) {
    let mut read = clipboard.fetch_text();
    match read.poll_result() {
        // `insert` drops the line breaks a copied line brings along.
        Some(Ok(text)) => state.lobby.insert(&text),
        Some(Err(_)) => {}
        None => {
            *paste = Some(super::editing::FormPaste {
                field: state.lobby.focus(),
                epoch: state.lobby.focus_epoch(),
                read,
            });
        }
    }
}

/// The room's optional editors are shell state. Tab only visits fields the
/// room currently draws; the other forms keep the core's normal field ring.
fn cycle_form_focus(state: &mut LobbyState, direction: Tab) {
    if state.play.password_for.is_some() {
        state.lobby.focus_on(Field::RoomPassword);
        state.lobby.select_all();
        return;
    }
    // The Create-table sheet: its name and its password, the only two
    // fields it draws (offline, the name alone).
    if state.play.sheet.is_some() {
        let next = if state.lobby.focus() == Field::RoomName && !state.lobby.offline() {
            Field::RoomPassword
        } else {
            Field::RoomName
        };
        state.lobby.focus_on(next);
        state.lobby.select_all();
        return;
    }
    let lobby = &mut state.lobby;
    if lobby.screen() != &Screen::Table
        || lobby.awaiting().is_none()
        || lobby.deleting_account().is_some()
    {
        lobby.cycle_focus(direction);
        return;
    }
    let Some(room) = lobby
        .games()
        .iter()
        .find(|g| lobby.awaiting().is_some_and(|h| h.game_id == g.id))
        .filter(|g| g.yours)
    else {
        return;
    };
    // The room draws no name or password box (Edit rules opens the sheet
    // for them, WP2): only an open drawer's board search and counter.
    let mut fields = Vec::new();
    if state
        .room_target
        .as_ref()
        .is_some_and(|editor| editor.existing)
    {
        fields.push(Field::TeamName);
    }
    if state.starts.open() {
        fields.push(Field::RoomAssist);
    }
    if let Some(seat) = state
        .room_setup_seat
        .filter(|s| usize::from(*s) < room.seats.len())
    {
        fields.push(Field::RoomBoard(seat));
        if state.room_card_edit.is_some_and(|(s, _)| s == seat) {
            fields.push(Field::RoomCounter);
        }
    }
    if fields.is_empty() {
        return;
    }
    let at = fields
        .iter()
        .position(|f| *f == lobby.focus())
        .unwrap_or(fields.len() - 1);
    let next = match direction {
        Tab::Next => (at + 1) % fields.len(),
        Tab::Back => (at + fields.len() - 1) % fields.len(),
    };
    lobby.focus_on(fields[next]);
    lobby.select_all();
}

/// An Escape where the system does the typing: Android's Back. It takes the steps
/// a keyboard's takes, but a search keeps its words and does not hold the page.
pub(super) fn go_back(state: &mut ResMut<LobbyState>, scrolled: &mut Scrolled) {
    if matches!(state.lobby.screen(), Screen::Build) || state.lobby.builder().picker().is_some() {
        super::editing::escape_key(state, scrolled);
        return;
    }
    let table = matches!(state.lobby.screen(), Screen::Table) || state.central_ready();
    if table && !state.showing_gateway_hub() {
        state.lobby.park_caret();
        super::home::come_back(state);
    } else if table || matches!(state.lobby.screen(), Screen::SignIn { .. }) {
        back_at_the_door(state);
    }
}

/// The front door's Escape: what is open over it, then a face back, then out of
/// the gateway.
fn back_at_the_door(state: &mut ResMut<LobbyState>) {
    if state.front_menu {
        state.front_menu = false;
    } else if state.menu.is_some() {
        state.menu = None;
    } else if !state.back_a_face() {
        if state.lobby.gateway_chosen() {
            state.leave_gateway();
        } else if !state.lobby.field(Field::GatewaySearch).is_empty() {
            state.lobby.set_field(Field::GatewaySearch, "");
        } else if state.picker.adding {
            state.add_a_gateway(false);
        }
    }
}

/// Which form a field's keys are read for: Esc, Enter and the arrows mean
/// something different on each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    /// The front door (and the account deletion's box).
    Door,
    /// The table screen: Play, Decks, the room.
    Table,
    /// The settings screen: its search, which filters as it is typed, and the
    /// account page's name. And the search of the ban lists' page.
    Settings,
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // the clipboard rides along; one flat match
fn text_field_keys(
    keys: &mut MessageReader<KeyboardInput>,
    codes: &ButtonInput<KeyCode>,
    state: &mut ResMut<LobbyState>,
    prefs: &mut ResMut<crate::prefs::Prefs>,
    mailbox: &Mailbox,
    form: Form,
    mut clipboard: Option<&mut bevy::clipboard::Clipboard>,
    paste: &mut Option<super::editing::FormPaste>,
) {
    // The three modifiers a text field reads, and they are read once for the
    // whole batch because a key event carries no modifier state of its own.
    // Which one means what is the platform's convention and not a preference:
    // shift extends a selection everywhere, and the two reaches past a single
    // character are ⌥/Ctrl for a word and ⌘/Home-End for the line.
    let shift = codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let word = codes.any_pressed([
        KeyCode::AltLeft,
        KeyCode::AltRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ]);
    let line = codes.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]);
    let table = form == Form::Table;
    let door = form == Form::Door;
    // ⌘A and Ctrl+A. The same chord has to keep its "a" out of the field,
    // which is why it is answered before the text arm below ever sees it.
    let command = crate::shellkit::keys::command_held(codes);
    let reach = if line {
        Reach::Line
    } else if word {
        Reach::Word
    } else {
        Reach::Char
    };
    for key in keys.read() {
        if !key.state.is_pressed() {
            continue;
        }
        // The front door's Esc goes back a face whatever has the focus
        // (`docs/client/front.md`): the create and guest faces to sign in, sign
        // in to the gateways.
        if door && key.logical_key == Key::Escape && state.lobby.deleting_account().is_none() {
            back_at_the_door(state);
            continue;
        }
        // Tab is the kit's focus walker on the front door and on the table
        // screen (Play, Decks, the room and their sheets; `front::keys`,
        // `focusing`); only the account deletion's password box, a lobby
        // field with no stop, still moves the caret with it.
        if key.logical_key == Key::Tab {
            if state.lobby.deleting_account().is_some() {
                cycle_form_focus(state, if shift { Tab::Back } else { Tab::Next });
            }
            continue;
        }
        // Everything else needs the caret in a field this screen is drawing.
        if !state.lobby.typing_here() || (table && !field_drawn(state)) {
            continue;
        }
        let in_place = matches!(
            state.lobby.focus(),
            Field::Username
                | Field::DisplayName
                | Field::OwnName
                | Field::Password
                | Field::PasswordAgain
                | Field::GuestName
                | Field::Gateway
                | Field::RoomName
                | Field::RoomPassword
        );
        match &key.logical_key {
            Key::Backspace => {
                if in_place {
                    state.bypass_change_detection().lobby.backspace();
                } else {
                    state.lobby.backspace();
                }
            }
            Key::Delete => {
                if in_place {
                    state.bypass_change_detection().lobby.delete_forward();
                } else {
                    state.lobby.delete_forward();
                }
            }
            // A caret that moves changes only the field it stands in, and
            // `ui::retrace_runs` redraws that field's runs in place: marking
            // the whole state changed for it rebuilt every node on the
            // screen per arrow key (§10 #3 of the shell design).
            Key::ArrowLeft | Key::ArrowRight | Key::Home | Key::End => {
                let (reach, dir) = match &key.logical_key {
                    Key::ArrowLeft => (reach, Dir::Left),
                    Key::ArrowRight => (reach, Dir::Right),
                    Key::Home => (Reach::Line, Dir::Left),
                    _ => (Reach::Line, Dir::Right),
                };
                state
                    .bypass_change_detection()
                    .lobby
                    .move_caret(reach, dir, shift);
            }
            Key::Escape if state.lobby.deleting_account().is_some() => {
                state.lobby.cancel_account_deletion();
            }
            Key::Enter if state.lobby.deleting_account().is_some() => {
                let request = state.lobby.submit();
                dispatch(state, mailbox, request);
            }
            Key::Enter if form == Form::Settings && state.lobby.focus() == Field::OwnName => {
                crate::account::AccountPress::TakeName.handle(state);
            }
            // The settings search filters as it is typed: Enter asks nothing.
            Key::Enter | Key::ArrowUp | Key::ArrowDown | Key::Escape if form == Form::Settings => {}
            Key::Enter if door && !state.lobby.gateway_chosen() => {
                submit_gateway(state, prefs, mailbox);
            }
            Key::Escape
                if table && matches!(state.lobby.focus(), Field::DeckFolder | Field::DeckTags) =>
            {
                super::decks::organizer::close(state);
            }
            Key::Enter if table && state.lobby.focus() == Field::DeckFolder => {
                state.lobby.focus_on(Field::DeckTags);
            }
            Key::Enter if table && state.lobby.focus() == Field::DeckTags => {
                super::decks::organizer::save(state, prefs);
            }
            Key::Enter if table && matches!(state.lobby.focus(), Field::RoomBoard(_)) => {
                if let Field::RoomBoard(seat) = state.lobby.focus()
                    && let Some(slot) = state.lobby.room_matches(seat).first().copied()
                {
                    state.lobby.room_add_card(seat, slot);
                }
            }
            Key::Escape if table && matches!(state.lobby.focus(), Field::RoomBoard(_)) => {
                let focus = state.lobby.focus();
                state.lobby.set_field(focus, "");
            }
            // A search box: Esc clears its text first, then parks the caret so
            // shell shortcuts work again.
            Key::Escape
                if table
                    && matches!(
                        state.lobby.focus(),
                        Field::Search
                            | Field::DeckSearch
                            | Field::ReplaySearch
                            | Field::DraftSearch
                    ) =>
            {
                let focus = state.lobby.focus();
                if state.lobby.field(focus).is_empty() {
                    state.lobby.park_caret();
                } else {
                    state.lobby.set_field(focus, "");
                    if focus == Field::Search {
                        let request = state.lobby.search_again();
                        dispatch(state, mailbox, request);
                    }
                }
            }
            // In an existing room Enter shares text only where the host's
            // words have no other way to go and the sheet says who gets them.
            Key::Enter if table && state.lobby.focus() == Field::TeamName => {
                super::room::teams::save(state, mailbox, false);
            }
            Key::Enter if table && state.lobby.focus() == Field::RoomAssist => {
                super::room::presets::local(state);
            }
            Key::Enter if table && state.lobby.focus() == Field::TableAssist => {
                super::assistant::table::send(state);
            }
            // The Create-table sheet's default button (`docs/client-lobby/create.md`).
            Key::Enter if table && state.play.password_for.is_some() => {
                if let Some(game) = state.play.password_for.clone() {
                    let request = state.lobby.join(&game);
                    dispatch(state, mailbox, request);
                }
            }
            Key::Enter
                if table
                    && state.lobby.focus() == Field::RoomPassword
                    && state.draft.takes_a_password(state) =>
            {
                super::drafting::password_entered(state, mailbox);
            }
            Key::Enter if table && state.play.sheet.is_some() => {
                let field = state.lobby.focus();
                if matches!(field, Field::TableLife | Field::TableTime) {
                    play::values::read(state);
                    if play::values::valid(state, field) {
                        play::values::write(state, field);
                        state.lobby.select_all();
                    }
                } else {
                    play::submit_sheet(state, mailbox);
                }
            }
            // The shelf's search filters as it is typed; Enter has nothing
            // more to ask, and in the book goes to what is left
            // (`focusing::down_from_search`).
            Key::Enter
                if table
                    && matches!(
                        state.lobby.focus(),
                        Field::DeckSearch | Field::ReplaySearch | Field::DraftSearch
                    ) => {}
            Key::Enter => {
                let request = if table {
                    state.lobby.search_again()
                } else {
                    state.lobby.submit()
                };
                dispatch(state, mailbox, request);
            }
            Key::Character(text) if command => {
                if text.eq_ignore_ascii_case("a") {
                    if in_place {
                        state.bypass_change_detection().lobby.select_all();
                    } else {
                        state.lobby.select_all();
                    }
                } else if text.eq_ignore_ascii_case("v")
                    && let Some(cb) = clipboard.as_deref_mut()
                {
                    paste_into_form(state, cb, paste);
                }
            }
            // Everything else is text or nothing. `type_char` drops the
            // control characters Tab and Enter also produce.
            _ => {
                if let Some(text) = key.text.as_ref() {
                    // Caps Lock, inferred: a letter whose case disagrees
                    // with Shift (the platform reports the key, not the lock).
                    if let Some(letter) = text.chars().find(|c| c.is_alphabetic())
                        && letter.is_uppercase() != letter.is_lowercase()
                    {
                        let locked = letter.is_uppercase() != shift;
                        if state.caps_lock != locked {
                            state.caps_lock = locked;
                        }
                    }
                    if in_place {
                        let lobby = &mut state.bypass_change_detection().lobby;
                        for ch in text.chars() {
                            lobby.type_char(ch);
                        }
                    } else {
                        for ch in text.chars() {
                            state.lobby.type_char(ch);
                        }
                    }
                }
            }
        }
    }
}
