//! The lobby's half of the shell keymap (`KEYBOARD.md` §2, §7.1): it says
//! what is open, and it answers the screen moves a shell key asks for.
//!
//! The stack is read off the lobby's own state, conservatively: wherever
//! the lobby types into a field today (the sign-in form, Play's search box,
//! the builder) the field owns every printable key, so only the chords that
//! edit no text reach the keymap there (`Ctrl/Cmd + = − 0`, `Ctrl/Cmd+/`,
//! `Ctrl/Cmd+,`, `Ctrl/Cmd+R`). Each screen's package gives its screen a
//! focus model of its own (§1.7) and with it the bare keys.
//!
//! The doors this module opens: `1 2 3` (Play, Decks, Replays) and `Ctrl/Cmd+,`
//! (Settings), Refresh, New deck, Search (the search box takes the caret),
//! and `r`, the seated strip's Return.
//! The others resolve and are logged (`/state.shell.fired`); their doors are
//! the screens' own, built by the packages that own those screens.

use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::keys::{ShellFired, ShellStack};
use baylee_client_core::shellkeys::{Context, ShellAction, Stack};

/// What the lobby has open, as the resolver's stack.
pub(super) fn stack_of(state: &LobbyState) -> ShellStack {
    let screen = match state.lobby.screen() {
        Screen::Seated(_) | Screen::Replay(_) => {
            return ShellStack::default();
        }
        _ if state.settings.is_open() => Context::Settings,
        #[cfg(not(target_arch = "wasm32"))]
        Screen::SignIn { .. } if state.hub == Hub::Ranked => Context::Play,
        Screen::SignIn { .. } if !state.central_ready() || state.showing_gateway_hub() => {
            Context::Front
        }
        Screen::SignIn { .. } => Context::Play,
        Screen::Build => Context::Builder,
        Screen::Table if state.lobby.awaiting().is_some() && !state.room_away => Context::Room,
        Screen::Table => match state.hub {
            #[cfg(not(target_arch = "wasm32"))]
            Hub::Ranked => Context::Play,
            Hub::Play | Hub::Tables | Hub::Challenges => Context::Play,
            Hub::Gateways => Context::Front,
            Hub::Decks => Context::Decks,
            Hub::Replays => Context::Replays,
        },
    };
    // The house list is the Decks screen's data, not a sheet (WP3); a
    // deck's history, a house deck's cards, the Create-table sheet and the
    // deck picker are.
    let modal = !modal_by(state, screen).is_empty();
    let menu = state.front_menu
        || state.header_menu.is_some()
        || state.menu.is_some()
        || (screen == Context::Builder
            && (state.build.menu.is_some() || state.build.syntax || state.build.rail));
    // Settings types only into its own boxes (the key capture, the seat
    // panel); behind it the lobby's caret is idle (`keyboard` returns early).
    let field = if screen == Context::Settings {
        state.settings.capturing().is_some() || state.seat.typing()
    } else if screen == Context::Builder {
        // Only while the caret is in the search or the name: on a list row
        // the bare keys are the keymap's (`/`, `?`, `r`).
        state.build.nav == crate::buildui::Nav::Field
    } else if state.chair_sheet.is_some() && state.seat.typing() {
        // The chair sheet's key box (`room::chair`) types as the seat
        // panel's boxes do.
        true
    } else {
        api_typing(state)
            || state.lobby.typing_here()
                && (!matches!(state.lobby.screen(), Screen::Table)
                    || super::keyboard::field_drawn(state))
    };
    ShellStack {
        stack: Stack {
            screen: Some(screen),
            modal,
            menu,
            field,
            typeahead: false,
        },
        live: true,
        sheet: modal,
    }
}

/// The stack as the lobby writes it, for the tests of what reads it.
#[cfg(test)]
pub(crate) fn install_stack(app: &mut App) {
    app.init_resource::<crate::shellkit::focus::WalkerYields>()
        .init_resource::<crate::shellkit::focus::FocusReport>()
        .init_resource::<super::entrance::Entrance>()
        .init_resource::<ShellStack>()
        .add_systems(Update, write_stack);
}

/// What stands over the screen as a sheet and so makes the stack modal, by
/// name: the one list `stack_of` reads, which `/state` reports beside the
/// flag (a modal nothing draws looked like a frozen client, 09.10.).
pub(crate) fn modal_by(state: &LobbyState, screen: Context) -> Vec<&'static str> {
    [
        ("confirmation", state.confirmation.is_some()),
        (
            "tower_starter_preview",
            screen == Context::Play
                && state.hub == Hub::Challenges
                && state.can_enter_tower()
                && state.echoes.inspecting(),
        ),
        (
            "tower_reward",
            state.hub == Hub::Challenges && state.echoes.rewarding(),
        ),
        (
            "tower_confirmation",
            state.hub == Hub::Challenges
                && state.echoes.opened
                && state.echoes.confirmation.is_some(),
        ),
        ("pairing", state.pairing_up()),
        ("terms", state.terms.up()),
        ("about", state.about_open),
        ("memorial", state.memorial.open),
        ("ban_lists", state.lobby.bans_open()),
        (
            "profile_sheet",
            state.settings_open() && state.settings_view.profile_sheet,
        ),
        ("deleting_account", state.lobby.deleting_account().is_some()),
        (
            "history",
            matches!(
                state.lobby.library().page,
                Some(client_core::lobby::library::Page::History(_))
            ),
        ),
        ("deck_preview", state.decks.preview.is_some()),
        (
            state.draft.sheet().unwrap_or("draft_set"),
            screen == Context::Play && state.draft.visible(state) && state.draft.sheet().is_some(),
        ),
        (
            "create_sheet",
            state.play.sheet.is_some() || state.play.password_for.is_some(),
        ),
        ("deck_picker", state.play.picker),
        #[cfg(not(target_arch = "wasm32"))]
        (
            "ranked_deck_picker",
            state.hub == Hub::Ranked && state.ranked.show_decks,
        ),
        ("chair_sheet", state.chair_sheet.is_some()),
        (
            "room_sheet",
            screen == Context::Room
                && (state.room_detail.is_some()
                    || state.mcp_sheet_open()
                    || state.room_target.is_some()
                    || state.room_deck_seat.is_some()
                    || state.room_setup_seat.is_some()
                    || state.place_picker.is_some()
                    || super::room::presets::here(state)),
        ),
        (
            "builder",
            screen == Context::Builder && builder_modal(state),
        ),
    ]
    .into_iter()
    .filter_map(|(name, holds)| holds.then_some(name))
    .collect()
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn api_typing(state: &LobbyState) -> bool {
    state
        .api
        .as_ref()
        .is_some_and(super::room::api::Sheet::typing)
        && state.menu.is_none()
}

#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
fn api_typing(_: &LobbyState) -> bool {
    false
}

/// Whether something of the builder's stands over it as a sheet: the
/// printing picker, import or export, the card, "Discard changes?", the
/// phone's Stats.
fn builder_modal(state: &LobbyState) -> bool {
    let deck = state.lobby.builder();
    deck.picker().is_some()
        || deck.transfer().is_some()
        || deck.inspecting().is_some()
        || state.confirm_leave
        || state.build.stats_sheet
        || state.build.check_sheet
        || deck.list_editor().is_some()
}

/// The kit's focus walker is shared with Adventure. It must not continue
/// to resolve lobby shortcuts while those controls are gone.
pub(super) fn clear_stack(
    mut shell: ResMut<ShellStack>,
    mut yields: ResMut<crate::shellkit::focus::WalkerYields>,
) {
    *shell = ShellStack::default();
    yields.0 = false;
}

/// Writes [`ShellStack`] from the lobby every frame, and stands it down
/// while the arrival, the entrance or the report form holds the keyboard.
#[allow(clippy::too_many_arguments)] // a Bevy system: the stack and everything that may hold the keys
pub(super) fn write_stack(
    mut yields: ResMut<crate::shellkit::focus::WalkerYields>,
    focus: Res<crate::shellkit::focus::FocusReport>,
    state: Res<LobbyState>,
    entrance: Res<super::entrance::Entrance>,
    journey: Option<Res<crate::arrival::Journey>>,
    desk: Option<Res<crate::report::ReportDesk>>,
    chat: Option<Res<crate::social::ChatUi>>,
    #[cfg(not(target_arch = "wasm32"))] appearance: Option<Res<super::deck_appearance::Page>>,
    #[cfg(not(target_arch = "wasm32"))] advent: Option<Res<super::advent::Book>>,
    mut shell: ResMut<ShellStack>,
) {
    let held = journey.as_ref().is_some_and(|j| j.active())
        || entrance.active()
        || desk.is_some_and(|d| d.holds_keyboard())
        || chat.is_some_and(|c| c.holds_keyboard());
    #[cfg(not(target_arch = "wasm32"))]
    let held = held
        || appearance.is_some_and(|p| p.holds_keys())
        || advent.is_some_and(|book| book.holds_keys());
    // The seat panel's boxes walk with Tab themselves.
    // So does the account deletion's confirmation over the terms sheet
    // (its Decline): its password box is a lobby field with no stop, and
    // the walker would take Tab back to the sheet under it.
    let seat = api_typing(&state)
        || ((state.settings_open() || state.chair_sheet.is_some()) && state.seat.typing())
        || (state.terms.up() && state.lobby.deleting_account().is_some());
    if yields.0 != seat {
        yields.0 = seat;
    }
    let mut now = stack_of(&state);
    if held {
        now = ShellStack {
            sheet: now.sheet,
            ..ShellStack::default()
        };
    }
    // Settings' nav takes letters as type-ahead (`KEYBOARD.md` §1.5);
    // digits and `?` stay shortcuts.
    if state.settings_open()
        && focus
            .stop
            .is_some_and(|s| s.table == crate::settingsui::keys::SETTINGS.name && s.id == "nav")
    {
        now.stack.typeahead = true;
    }
    if *shell != now {
        *shell = now;
    }
}

fn hub_sheet_open(state: &LobbyState) -> bool {
    state.play.sheet.is_some()
        || state.play.password_for.is_some()
        || state.play.picker
        || state.decks.preview.is_some()
        || matches!(
            state.lobby.library().page,
            Some(client_core::lobby::library::Page::History(_))
        )
}

/// The press a shell action means on the lobby's current screen, if it has
/// a door there yet.
#[allow(clippy::too_many_lines)] // one arm per action, read top to bottom
pub(super) fn press_for(state: &LobbyState, action: ShellAction) -> Option<Press> {
    #[cfg(not(target_arch = "wasm32"))]
    if state.hub == Hub::Ranked && state.ranked.show_decks {
        return None;
    }
    let table = matches!(state.lobby.screen(), Screen::Table) && !state.settings.is_open();
    let in_room = table
        && !state.room_away
        && state.lobby.awaiting().is_some_and(|h| {
            state
                .lobby
                .games()
                .iter()
                .any(|g| g.id == h.game_id && g.state == "waiting")
        });
    let hub = table && !in_room && state.lobby.awaiting().is_none_or(|_| state.room_away);
    let sheet = hub_sheet_open(state);
    let play = hub
        && (state.hub == Hub::Tables
            || super::home::painted(state)
            || (state.hub == Hub::Play && !state.can_enter_challenges()))
        && !sheet;
    let decks = hub && state.hub == Hub::Decks && !sheet;
    let builder = matches!(state.lobby.screen(), Screen::Build)
        && !state.settings.is_open()
        && state.confirmation.is_none()
        && state.build.menu.is_none()
        && !builder_modal(state);
    match action {
        // The screens a key goes to: through the header's nav, which steps
        // away from a room and keeps the seat (M-7).
        ShellAction::GoPlay
            if table && (in_room || state.hub != Hub::Play || super::home::in_book(state)) =>
        {
            Some(Press::Header(super::header::HeaderPress::Nav(0)))
        }
        ShellAction::GoDecks if table && (in_room || state.hub != Hub::Decks) => {
            Some(Press::Header(super::header::HeaderPress::Nav(1)))
        }
        ShellAction::GoReplays
            if super::replays::SHOWN && table && (in_room || state.hub != Hub::Replays) =>
        {
            super::header::nav_press_for(state, super::header::NavTab::Replays)
        }
        ShellAction::Search if table && state.hub == Hub::Replays && !in_room => {
            Some(Press::Shared(SharedPress::Focus(Field::ReplaySearch)))
        }
        ShellAction::Search if table && !in_room && state.draft.searches(state) => {
            Some(Press::Shared(SharedPress::Focus(Field::DraftSearch)))
        }
        ShellAction::Undo if state.undo.is_some() => {
            Some(Press::Decks(super::decks::DecksPress::Undo))
        }
        ShellAction::CreateTable if play => Some(Press::Play(super::play::PlayPress::CreateTable)),
        ShellAction::NewDeck if decks => Some(Press::Decks(super::decks::DecksPress::NewDeck)),
        ShellAction::ImportDeck if decks => Some(Press::Decks(super::decks::DecksPress::Import)),
        ShellAction::Search if decks => Some(Press::Shared(SharedPress::Focus(Field::DeckSearch))),
        ShellAction::StartGame if in_room => super::room::start_press(state),
        ShellAction::OpenSettings
            if !state.settings.is_open()
                && !matches!(state.lobby.screen(), Screen::Build | Screen::Seated(_)) =>
        {
            Some(Press::Settings(SettingsPress::OpenSettings))
        }
        ShellAction::GoPlay | ShellAction::GoDecks | ShellAction::GoReplays
            if state.settings.is_open() =>
        {
            Some(Press::Settings(SettingsPress::CloseSettings))
        }
        ShellAction::Refresh
            if hub
                && (state.hub != Hub::Play
                    || state.can_play_online()
                    || state.can_enter_challenges()) =>
        {
            Some(Press::Hub(HubPress::Refresh))
        }
        // From the painted tables the list is a page away.
        ShellAction::Search if play && super::home::painted(state) => {
            Some(Press::Play(super::play::PlayPress::FindTable))
        }
        ShellAction::Search if play && state.can_play_online() => {
            Some(Press::Shared(SharedPress::Focus(Field::Search)))
        }
        // The builder's doors (`KEYBOARD.md` §7.7), while nothing stands
        // over it.
        ShellAction::Search if builder => Some(Press::Build(BuildPress::FocusBuild(
            baylee_client_core::deckbuilder::BuildField::Search,
        ))),
        ShellAction::SaveDeck if builder => Some(Press::Build(BuildPress::SaveDeck)),
        ShellAction::ImportDeck if builder && !state.lobby.busy() => {
            Some(Press::Build(BuildPress::OpenImport))
        }
        ShellAction::ExportDeck if builder && !state.lobby.busy() => {
            Some(Press::Build(BuildPress::OpenExport))
        }
        // Inert where Central offers no assistant (`assistant`).
        ShellAction::Assist
            if builder
                && state
                    .assist
                    .off(baylee_client_core::assistant::Task::Search)
                    .is_none() =>
        {
            Some(Press::Assist(super::assistant::Action::Toggle))
        }
        ShellAction::Back if builder => Some(Press::Build(BuildPress::CloseBuilder)),
        // `r`: the seated strip's Return, wherever the strip stands.
        ShellAction::ReturnToGame if super::header::seated(state).is_some() => {
            Some(Press::Header(super::header::HeaderPress::Return))
        }
        _ => None,
    }
}

/// Answers the shell actions the lobby has doors for, through the same
/// handlers a click reaches. A move to Play or Decks from Settings closes
/// Settings and then switches the hub.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn run_fired(
    mut fired: MessageReader<ShellFired>,
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut scrolled: ResMut<Scrolled>,
    mailbox: Res<Mailbox>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
    focus: Option<Res<bevy::input_focus::InputFocus>>,
    tiles: Query<&super::focusing::TileOf>,
) {
    let tile = focus
        .as_deref()
        .and_then(|f| super::focusing::focused_tile(f, &tiles));
    for ShellFired(action) in fired.read() {
        // Settings closes first; the hub tab follows on the same key.
        for _ in 0..2 {
            // `e` / `F2` on the focused deck tile (`KEYBOARD.md` §7.6).
            let edit = (*action == ShellAction::EditTile)
                .then_some(tile)
                .flatten()
                .map(|i| Press::Decks(super::decks::DecksPress::Edit(i)));
            let Some(press) = edit.or_else(|| press_for(&state, *action)) else {
                break;
            };
            let closing = press == Press::Settings(SettingsPress::CloseSettings);
            super::press::run(
                press,
                Cx {
                    state: &mut state,
                    prefs: &mut prefs,
                    scrolled: &mut scrolled,
                    mailbox: &mailbox,
                    settings: &mut settings,
                },
            );
            if !closing {
                break;
            }
        }
    }
}

/// `/` and Ctrl/Cmd+F on the settings screen: its search takes focus
/// (`KEYBOARD.md` §7.8). After the kit's field editor, which has already
/// dropped this frame's keys, so the `/` is not typed into the box (§1.7).
pub(super) fn focus_the_settings_search(
    mut fired: MessageReader<ShellFired>,
    state: Res<LobbyState>,
    stops: Query<(Entity, &crate::shellkit::focus::Stop)>,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
    mut visible: ResMut<bevy::input_focus::InputFocusVisible>,
) {
    let asked = fired
        .read()
        .any(|ShellFired(action)| *action == ShellAction::Search);
    if !asked || !state.settings_open() {
        return;
    }
    let search = stops
        .iter()
        .find(|(_, s)| s.table == crate::settingsui::keys::SETTINGS.name && s.id == "search");
    if let Some((entity, _)) = search
        && focus.get() != Some(entity)
    {
        focus.set(entity, bevy::input_focus::FocusCause::Navigated);
        visible.0 = true;
    }
}
