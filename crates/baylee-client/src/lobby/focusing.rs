//! The keyboard on Play, Decks, the room and their sheets (WP2, WP3;
//! `docs/client/shell.md`): the kit's walker moves a ring over the [`Stop`]s
//! these screens draw (`orders`), and this module is the lobby's side of it.
//!
//! - **Enter / Space** on a focused control is its press; on a tile or a
//!   row, its [`Primary`] (a deck tile: Use for next game, the next game's
//!   own tile: Edit; a house tile: Preview). A pointer's click is the
//!   `clicks` system's and is not answered twice.
//! - **A field and the ring agree**: the walker landing on the search box
//!   puts the lobby's caret there; the caret going into a field (`/`, a
//!   tap) moves the ring onto it; the ring leaving a field takes the caret
//!   out, so a letter typed with a tile focused is a shortcut, not a search.
//! - **A rebuilt screen keeps its focus**: the tree is rebuilt on every
//!   change, and the stop that had the ring gets it back by its name.
//! - **A tile's keys**: `Delete` (`⌫` on macOS) deletes with an Undo,
//!   in the book `⇧F10` and the context-menu key lead to what it can be used for.
//! - **Initial focus** (§1.7): the home's Play, or the thing on its table
//!   whose page was open; Play's first table row (else Create table),
//!   Decks' next-game tile (else the first), the room's first seat.

use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::focus::{Activated, Current, Stop};
use bevy::input::ButtonState;
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};

/// The stop that last had the ring, so a rebuilt screen gives it back. It is
/// written as soon as the ring moves (`keys_press`, the frame the walker
/// moved it) and not only after the frame: a press that the move made can
/// rebuild the tree in that same frame.
#[derive(Resource, Default)]
pub(crate) struct Kept(Option<Stop>);

impl Kept {
    /// The ring was moved to `stop` by a system that is not the walker (the
    /// terms sheet's Esc): kept at once, for the same reason.
    pub(super) fn keep(&mut self, stop: Stop) {
        if self.0 != Some(stop) {
            self.0 = Some(stop);
        }
    }
}

/// What Enter or Space means on a focused control that is not itself a
/// button: a tile, a table row.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Primary(pub Press);

/// What Space means where it is not what Enter means: a card of an open pack
/// is shown large.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct OnSpace(pub Press);

/// A deck, by its index in the deck list: `Delete` and Edit's key act on it.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct TileOf(pub usize);

/// The keys that are down, what the player holds, and whether the ring shows.
type Held<'w> = (
    Option<Res<'w, ButtonInput<KeyCode>>>,
    Option<Res<'w, crate::shellkit::hands::Hands>>,
    Option<Res<'w, bevy::input_focus::InputFocusVisible>>,
);

/// Enter or Space on a focused control: its [`Primary`], else its press.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn keys_press(
    mut activated: MessageReader<Activated>,
    mut clicks: MessageReader<PointerClick>,
    parents: Query<&ChildOf>,
    presses: Query<&Press>,
    primaries: Query<(Option<&Primary>, Option<&OnSpace>)>,
    disabled: Query<(), With<crate::shellkit::controls::Disabled>>,
    focus: Res<InputFocus>,
    stops: Query<&Stop>,
    (codes, hands, ring): Held<'_>,
    mut was: Local<Option<Stop>>,
    mut kept: ResMut<Kept>,
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut scrolled: ResMut<Scrolled>,
    mailbox: Res<Mailbox>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
) {
    // A click activates its stop too; that press is `clicks`' own.
    let clicked: Vec<Entity> = clicks
        .read()
        .flat_map(|click| {
            std::iter::successors(Some(click.entity), |e| {
                parents.get(*e).ok().map(ChildOf::parent)
            })
        })
        .collect();
    let in_pad = hands.is_some_and(|hands| hands.pad().is_some());
    let enter = codes
        .as_deref()
        .is_some_and(|c| c.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]))
        // A controller has a button of its own for the sheet's answer: the
        // one that accepts chooses.
        && !in_pad;
    let mut fired: Vec<Press> = activated
        .read()
        .filter(|a| !clicked.contains(&a.entity) && !disabled.contains(a.entity))
        // The front door and the settings screen answer their own keys
        // (`front::keys::activate_by_key`): a press is never run twice.
        .filter(|a| !super::front::keys::ours(a.stop.table))
        // Enter in a line that is being written in is its own
        // (`keyboard`, [`down_from_search`]), and no press to begin.
        .filter(|a| {
            let field = field_of(a.entity, &presses);
            field.is_none_or(|field| !state.lobby.caret_in(field))
        })
        .filter_map(|a| {
            // Enter on a choice of the Create-table sheet is the sheet's
            // default button (`docs/client-lobby/create.md`); Space chooses.
            if enter && radio(&a.stop, presses.get(a.entity).ok()) {
                return Some(Press::Play(super::play::PlayPress::Open));
            }
            let (primary, space) = primaries.get(a.entity).unwrap_or_default();
            space
                .filter(|_| !enter)
                .map(|p| p.0)
                .or_else(|| primary.map(|p| p.0))
                .or_else(|| presses.get(a.entity).ok().copied())
        })
        .collect();
    // The sheet's choices are radio groups: an arrow that moves the ring
    // along one chooses what it lands on (`docs/client-lobby/create.md`). A
    // controller has no `Tab` to leave one by, so it passes through on its way
    // and chooses with the button that accepts. A finger or a mouse that goes
    // down moves the focus too, and hides the ring: it may be about to swipe,
    // and chooses by its click.
    let now = focus.get().and_then(|f| stops.get(f).ok().map(|s| (f, *s)));
    if let Some((entity, stop)) = now
        && let Some(before) = *was
        && before != stop
        && before.table == stop.table
        && before.id == stop.id
        && let Ok(press) = presses.get(entity)
        && !in_pad
        && ring.is_none_or(|ring| ring.0)
        && radio(&stop, Some(press))
        && !clicked.contains(&entity)
    {
        fired.push(*press);
    }
    // A move along the same screen is remembered at once (a press it made
    // may rebuild the tree this frame); a move into a menu is left to
    // `follow_focus`, which keeps the opener.
    if let Some((_, stop)) = now
        && was.is_some_and(|w| w.table == stop.table)
        && kept.0 != Some(stop)
    {
        kept.0 = Some(stop);
    }
    *was = now.map(|(_, s)| s);
    for press in fired {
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
    }
}

/// A choice in one of the Create-table page's radio groups (the seats, the
/// type), not a stepper's buttons (a phone's players, the clock), and no type
/// that opens packs: that one leads to another page.
fn radio(stop: &Stop, press: Option<&Press>) -> bool {
    use super::play::PlayPress;
    let Some(Press::Play(press)) = press else {
        return false;
    };
    stop.table == super::orders::CREATE.name
        && match press {
            PlayPress::Kind(kind) => kind.row().packs.is_none(),
            PlayPress::Players(_)
            | PlayPress::Divide(_)
            | PlayPress::Decks(_)
            | PlayPress::LifePreset(_)
            | PlayPress::ClockPreset(_)
            | PlayPress::MulliganPreset(_)
            | PlayPress::LoopPolicy(_) => true,
            _ => false,
        }
}

/// The field a focused control types into, if it is a field's box.
fn field_of(entity: Entity, presses: &Query<&Press>) -> Option<Field> {
    match presses.get(entity).ok()? {
        Press::Shared(SharedPress::Focus(field)) => Some(*field),
        _ => None,
    }
}

/// Keeps the ring and the lobby's caret in one place, and gives a rebuilt
/// screen back the stop that had the ring.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn follow_focus(
    mut focus: ResMut<InputFocus>,
    stops: Query<(Entity, &Stop)>,
    current: Query<&Current>,
    presses: Query<&Press>,
    mut state: ResMut<LobbyState>,
    mut kept: ResMut<Kept>,
    mut ring_was: Local<Option<Stop>>,
    mut caret_was: Local<Option<(Field, u64)>>,
    mut opener: Local<Option<Stop>>,
    mut sheet_fallback: Local<Option<Stop>>,
    remembered: Res<crate::shellkit::focus::Remembered>,
) {
    if !matches!(state.lobby.screen(), Screen::Table) || state.settings_open() {
        kept.0 = None;
        return;
    }
    // The account deletion's confirmation over the terms sheet (its
    // Decline) holds the keyboard and no stop: nothing under it gets the
    // ring back while it stands, and the stop kept is Decline's again once
    // it is cancelled (`front::terms::place_sheet_focus`).
    //
    // The terms sheet over the screen keeps its own focus
    // (`front::terms::place_sheet_focus` and the kit's walker): this screen's
    // memory stands aside while it is up, and does not learn its stops. It
    // did, and then gave "text" back over the Not now an Esc had just put
    // the ring on, whenever it ran after the rebuild that Esc made (a
    // schedule order no system pinned; found when the front-polish round
    // added systems, 09.10.2026).
    if state.terms.up() {
        return;
    }
    let drawn = |stop: &Stop| stops.iter().find(|(_, s)| *s == stop).map(|(e, _)| e);
    // A menu or Create-table sheet that closed gives the ring back to the
    // control that opened it (`docs/client/shell.md`).
    let in_menu = kept.0.is_some_and(|s| s.table == super::orders::MENU.name);
    if state.menu.is_none() && in_menu {
        kept.0 = opener.take();
    } else if state.menu.is_none() {
        *opener = None;
    } else if !in_menu && opener.is_none() {
        *opener = kept.0;
    }
    let in_sheet = kept
        .0
        .is_some_and(|s| s.table == super::orders::CREATE.name);
    let sheet_open = state.play.sheet.is_some() || state.play.password_for.is_some();
    if !sheet_open && in_sheet {
        kept.0 = state
            .bypass_change_detection()
            .play
            .sheet_opener
            .take()
            // A text box is no opener to go back to: the ring on it would put
            // the caret in it, the trap this hand-back exists to avoid.
            .or_else(|| {
                sheet_fallback
                    .take()
                    .filter(|s| drawn(s).is_none_or(|e| field_of(e, &presses).is_none()))
            });
    } else if !sheet_open {
        if state.play.sheet_opener.is_some() {
            state.bypass_change_detection().play.sheet_opener = None;
        }
        *sheet_fallback = None;
    } else if !in_sheet && sheet_fallback.is_none() {
        *sheet_fallback = remembered.0.or(kept.0);
    }
    // A rebuilt screen: the stop that had the ring has a new entity. The
    // kit's own memory first: a screen that moved focus this frame after
    // the walker (the terms sheet's Esc onto Not now) wrote it there, and
    // `kept` still names the stop before; a closed menu's or sheet's opener
    // is `kept`'s alone.
    let restored = remembered
        .0
        .filter(|s| !in_menu && !in_sheet && drawn(s).is_some())
        .or(kept.0);
    if focus.get().is_none_or(|f| !stops.contains(f))
        && let Some(stop) = restored
        && let Some(entity) = drawn(&stop)
    {
        focus.set(entity, FocusCause::Navigated);
    }
    let ring = focus.get().filter(|f| stops.contains(*f));
    let ring_stop = ring.and_then(|e| stops.get(e).ok().map(|(_, s)| *s));
    if let Some(stop) = ring_stop
        && kept.0 != Some(stop)
    {
        kept.0 = Some(stop);
    }
    // The caret went into a field (a tap, `/`): the ring follows it.
    let caret = (state.lobby.focus(), state.lobby.focus_epoch());
    let typing = state.lobby.typing_here() && super::keyboard::field_drawn(&state);
    if *caret_was != Some(caret) {
        *caret_was = Some(caret);
        if typing
            && ring.and_then(|e| field_of(e, &presses)) != Some(caret.0)
            && let Some((entity, stop)) = stops
                .iter()
                .find(|(e, _)| field_of(*e, &presses) == Some(caret.0))
        {
            focus.set(entity, FocusCause::Navigated);
            *ring_was = Some(*stop);
            kept.0 = Some(*stop);
            return;
        }
    }
    // The ring moved (the walker, a press): the caret follows it into a
    // field, or out of one.
    if *ring_was == ring_stop {
        return;
    }
    *ring_was = ring_stop;
    let Some(entity) = ring else {
        return;
    };
    match field_of(entity, &presses) {
        Some(field) if state.lobby.focus() != field || state.lobby.caret_parked() => {
            state.lobby.focus_on(field);
        }
        None if typing => {
            // Out of the field: park the caret so a letter is a shortcut
            // again (`docs/client/shell.md`).
            state.lobby.park_caret();
        }
        Some(_) | None => {}
    }
    let _ = &current;
}

/// The initial focus of a screen as it appears (`docs/client/shell.md`), the
/// ring hidden until a key is pressed.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn initial_focus(
    mut focus: ResMut<InputFocus>,
    report: Res<crate::shellkit::focus::FocusReport>,
    stops: Query<(Entity, &Stop)>,
    current: Query<&Current>,
    state: Res<LobbyState>,
    heat: Option<Res<super::home::Heat>>,
    mut was: Local<Option<&'static str>>,
    mut kept: ResMut<Kept>,
) {
    // A frame between two trees reports no table; that is no new screen.
    if report.table.is_none() || *was == report.table {
        return;
    }
    if focus.get().is_some_and(|f| {
        stops
            .get(f)
            .is_ok_and(|(_, s)| Some(s.table) == report.table)
    }) {
        *was = report.table;
        return;
    }
    // The caret is already in a field the screen draws: that is the focus.
    if state.lobby.typing_here() && super::keyboard::field_drawn(&state) {
        *was = report.table;
        return;
    }
    let first = |table: &str, id: &str| {
        let mut items: Vec<(Entity, Stop)> = stops
            .iter()
            .filter(|(_, s)| s.table == table && s.id == id)
            .map(|(e, s)| (e, *s))
            .collect();
        items.sort_by_key(|(_, s)| s.item);
        items
            .iter()
            .find(|(e, _)| current.get(*e).is_ok_and(|c| c.0))
            .or_else(|| items.first())
            .map(|(e, _)| *e)
    };
    let pick = match report.table {
        // Back on the thing whose page was open, and on Play at first.
        Some("home") => heat
            .and_then(|heat| heat.left)
            .and_then(|place| first("home", place.id()))
            .or_else(|| first("home", "play")),
        Some("step") => heat
            .and_then(|heat| heat.left)
            .and_then(|thing| first("step", thing.id()))
            .or_else(|| first("step", "table")),
        Some("play") => first("play", "tables")
            .or_else(|| first("play", "minis"))
            .or_else(|| first("play", "create")),
        Some("decks") => first("decks", "tiles").or_else(|| first("decks", "new")),
        Some("challenges") => first("challenges", "tasks")
            .or_else(|| first("challenges", "play"))
            .or_else(|| first("challenges", "refresh")),
        Some("draft") => first("draft", "pack")
            .or_else(|| first("draft", "sets"))
            .or_else(|| first("draft", "start"))
            .or_else(|| first("draft", "play"))
            .or_else(|| first("draft", "build"))
            .or_else(|| first("draft", "segments"))
            .or_else(|| first("draft", "leave")),
        Some("draft-sheet") => {
            first("draft-sheet", "create").or_else(|| first("draft-sheet", "close"))
        }
        Some("challenge-confirm") => first("challenge-confirm", "cancel"),
        Some("echoes") => {
            let chosen = first("echoes", "play")
                .or_else(|| first("echoes", "offers"))
                .or_else(|| first("echoes", "starters"))
                .or_else(|| first("echoes", "badges"))
                .or_else(|| first("echoes", "ranking-lane"))
                .or_else(|| first("echoes", "back"));
            if chosen.is_none() && stops.iter().any(|(_, s)| s.table == "echoes") {
                *was = report.table;
            }
            chosen
        }
        Some("echoes-confirm") => first("echoes-confirm", "cancel"),
        Some("echoes-inspect") => first("echoes-inspect", "close-preview"),
        Some("echoes-reward") => {
            first("echoes-reward", "rewards").or_else(|| first("echoes-reward", "claim-reward"))
        }
        Some("room") => first("room", "seats"),
        Some("create-table") => first("create-table", "name"),
        Some("history") => first("history", "versions"),
        Some("preview") => first("preview", "add"),
        Some("picker") => first("picker", "tiles"),
        Some("menu") => first("menu", "items"),
        _ => {
            *was = report.table;
            None
        }
    };
    // The cloud can already name the room while its seat tree is being built.
    // Do not consume that screen change until its actual first stop exists.
    if let Some(entity) = pick {
        *was = report.table;
        focus.set(entity, FocusCause::Navigated);
        // Remembered now: the tree may be rebuilt before the frame ends.
        kept.0 = stops.get(entity).ok().map(|(_, s)| *s);
    }
}

/// `Delete` (`⌫` on macOS) on a focused deck (`docs/client/decks.md`).
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn tile_keys(
    mut keys: MessageReader<bevy::input::keyboard::KeyboardInput>,
    focus: Res<InputFocus>,
    tiles: Query<&TileOf>,
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut scrolled: ResMut<Scrolled>,
    mailbox: Res<Mailbox>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
    held: Option<Res<ButtonInput<KeyCode>>>,
) {
    let Some(tile) = focus.get().and_then(|f| tiles.get(f).ok()).copied() else {
        keys.clear();
        return;
    };
    let mut fired = None;
    for key in keys.read() {
        if key.state != ButtonState::Pressed || key.repeat || state.menu.is_some() {
            continue;
        }
        let command = held
            .as_deref()
            .is_some_and(crate::shellkit::keys::command_held);
        if deletes(key.key_code, command, crate::shellkit::keys::mac()) {
            fired = Some(Press::Decks(super::decks::DecksPress::Delete(tile.0)));
        }
    }
    if let Some(press) = fired {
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
    }
}

/// Whether this key takes away the deck the keys are on. A Mac's keyboard has
/// no Delete of its own, and `⌘⌫` stands for it there; `⌫` alone takes back a
/// letter, for a hand that has just left the search.
const fn deletes(key: KeyCode, command: bool, mac: bool) -> bool {
    match key {
        KeyCode::Delete => true,
        KeyCode::Backspace => mac && command,
        _ => false,
    }
}

/// The tile the ring is on, for `e` / `F2` (Edit, the shell keymap's).
pub(super) fn focused_tile(focus: &InputFocus, tiles: &Query<&TileOf>) -> Option<usize> {
    focus.get().and_then(|f| tiles.get(f).ok()).map(|t| t.0)
}

/// `↓` in a search goes to the first table row, set or entry of the book
/// (`docs/client/shell.md`): the search filters as it is typed, and the
/// list under it is where the arrow points. In the book Enter goes there too.
pub(super) fn down_from_search(
    mut keys: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
    stops: Query<(Entity, &Stop)>,
    mut kept: ResMut<Kept>,
) {
    let (mut down, mut enter) = (false, false);
    for key in keys.read().filter(|k| k.state == ButtonState::Pressed) {
        down |= key.key_code == KeyCode::ArrowDown;
        enter |= key.key_code == KeyCode::Enter;
    }
    if !down && !enter {
        return;
    }
    let Some(here) = focus.get().and_then(|f| stops.get(f).ok()).map(|(_, s)| *s) else {
        return;
    };
    let on = |stop: &Stop| match (here.table, here.id) {
        ("play", "search") => down && stop.id == "tables",
        ("draft", "search") => down && stop.id == "sets",
        // The list on the page is the answer, for Enter as well.
        ("book", "search") => super::profilebook::keys::is_row(stop.id),
        _ => false,
    };
    let first = stops
        .iter()
        .filter(|(_, s)| s.table == here.table && on(s))
        .min_by_key(|(_, s)| (s.item, s.id));
    if let Some((entity, stop)) = first {
        focus.set(entity, FocusCause::Navigated);
        visible.0 = true;
        kept.0 = Some(*stop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_taken_back_after_the_search_takes_no_deck_away() {
        for mac in [false, true] {
            assert!(deletes(KeyCode::Delete, false, mac));
            assert!(!deletes(KeyCode::Backspace, false, mac));
            assert_eq!(deletes(KeyCode::Backspace, true, mac), mac);
        }
    }
}
