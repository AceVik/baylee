//! Keyboard focus on the shell's own controls (`docs/client/shell.md`).
//!
//! Every focusable control the kit draws carries a [`Stop`]: the name of
//! the [`TabOrder`] table it belongs to and its place in it. The table is
//! the one source: the walker moves through it, and the tests read the
//! same table (§9.5) — a drawn stop the table does not name, or a name
//! nothing draws, fails them.
//!
//! - **Tab / Shift+Tab** walk the active table in its order, wrapping; a
//!   modal table (a sheet, the `?` overlay) is the active one while any of
//!   its stops is drawn, so Tab cycles inside it (§2.4).
//! - A **composite** is several items under one name (a tablist, a radio
//!   group, a toolbar): one Tab stop, its items walked with the arrows,
//!   Home and End (§1.4).
//! - **A direction** of a controller goes to what lies there on the screen
//!   ([`spatial`]).
//! - **A pointer press** focuses the stop it lands in and hides the ring;
//!   a key shows it (`InputFocusVisible`, the browser's `:focus-visible`,
//!   §1.2). The ring is an [`Outline`] in `ACCENT`, 2 px wide and 2 px out,
//!   toggled by colour so a focus move inserts nothing.
//! - A stop that is also a [`ShellField`] owns typing while focused: every
//!   printable key and the editing keys (§2.3).
//! - **Enter / Space** on a stop that is not a field, and a click, say
//!   [`Activated`]; what that does is the drawing screen's.
//!
//! Not `bevy_input_focus`'s `TabNavigationPlugin`: its window-wide Tab
//! observer would fight the table's Tab (next phase). The walker here acts
//! only while a table with drawn stops is on screen and no duel is, or the
//! settings stand over the duel (`lobby::table_settings`).

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

use super::look::Kept;
use super::metrics::px_fixed;
use super::tokens;

pub mod spatial;

/// One screen's or sheet's focus order (`docs/client/shell.md`: the human copy
/// of these tables).
#[derive(Debug)]
pub struct TabOrder {
    /// The table's name, which every [`Stop`] drawn for it names.
    pub name: &'static str,
    /// The stops, in reading order.
    pub stops: &'static [&'static str],
    /// A sheet, menu or overlay: while any of its stops is drawn it is the
    /// active table and Tab cycles inside it.
    pub modal: bool,
}

/// Every table the walker knows, so a stop's table name finds its order:
/// the shell's own (the overlay, the gallery, the tower's inventory) and
/// each screen's, which the screen's plugin adds ([`register`]; the lobby's
/// are `lobby::orders::register`).
#[derive(Resource, Default, Debug)]
pub struct TabTables(Vec<&'static TabOrder>);

impl TabTables {
    /// The table named `name`.
    #[must_use]
    pub fn table(&self, name: &str) -> Option<&'static TabOrder> {
        self.0.iter().copied().find(|t| t.name == name)
    }

    /// Walks `order` from now on under its table's name: a screen whose
    /// parts change places with the window reads in more than one order.
    pub fn walk(&mut self, order: &'static TabOrder) {
        for known in &mut self.0 {
            if known.name == order.name {
                *known = order;
            }
        }
    }
}

/// Adds `tables` to the ones the walker knows. A table already known is
/// known once.
pub fn register(app: &mut App, tables: &[&'static TabOrder]) {
    let mut known = app.world_mut().get_resource_or_init::<TabTables>();
    for table in tables {
        if known.table(table.name).is_none() {
            known.0.push(table);
        }
    }
}

pub use baylee_client_kit::focus::{FieldWords, ShellField, Stop};

/// Never put this field's value into a text node.
#[derive(Component)]
pub struct Concealed;

/// A [`ShellField`] whose screen edits it with an editor of its own
/// ([`entry`](super::entry)). The walker leaves it the keys as it does for any
/// field, and the kit types nothing into it.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct OwnEditor;

/// Whether a composite's item holds the composite's place: Tab enters the
/// composite at the one that does (the selected tab, the chosen radio);
/// without one, at the first item.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Current(pub bool);

/// A stop whose screen moves the arrows itself, along its lists too, like the
/// lobby's painted table. The walker keeps Tab, Home and End there.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct OwnArrows;

/// A screen's own editor has the keys (the settings screen's seat panel,
/// whose boxes walk with Tab themselves): the walker leaves Tab alone.
/// Written every frame by the screen, before the walker runs.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct WalkerYields(pub bool);

/// The stop focus last stood on. A screen that rebuilds its tree draws the
/// same stop on a new entity, and focus follows it there. Whoever moves
/// focus outside the walker (a screen's initial focus) may write it too.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Remembered(pub Option<Stop>);

/// A focused stop was activated: Enter or Space on it, or a click.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Activated {
    /// The stop's entity.
    pub entity: Entity,
    /// Its table and name.
    pub stop: Stop,
    /// Enter or Space, not a click. A screen whose controls already answer
    /// a click (the lobby's `Press`) acts only on these, so a click is never
    /// answered twice.
    pub by_key: bool,
}

/// Where focus stands, for `/state` and the tests: the active table, the
/// focused stop's name and item, and whether the ring shows.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct FocusReport {
    /// The active table, when one has drawn stops.
    pub table: Option<&'static str>,
    /// The focused stop.
    pub stop: Option<Stop>,
    /// Whether the ring is drawn.
    pub visible: bool,
    /// A kit field has focus (it owns every printable key).
    pub field: bool,
}

/// The walker alone, for a screen's own tests; the client installs the kit
/// ([`super::ShellKitPlugin`]).
pub fn install(app: &mut App) {
    // The shell's own tables; the screens add theirs.
    register(
        app,
        &[
            &super::overlay::OVERLAY_ORDER,
            &crate::hud::tower::keys::ORDER,
            #[cfg(any(test, feature = "dev-control"))]
            &super::gallery::GALLERY_ORDER,
        ],
    );
    app.init_resource::<InputFocus>()
        .init_resource::<InputFocusVisible>()
        .init_resource::<FocusReport>()
        .init_resource::<Remembered>()
        .init_resource::<WalkerYields>()
        .add_message::<Activated>()
        .add_message::<PointerPress>()
        .add_message::<PointerClick>()
        .add_message::<spatial::Steer>()
        .add_message::<spatial::Stayed>()
        .add_message::<baylee_client_kit::scroll::ListScrolled>()
        .init_resource::<spatial::WalkedPlaces>()
        .init_resource::<crate::pad::shell::PadKeys>()
        .add_observer(give_a_ring)
        .add_systems(
            Update,
            (pointer_focus, edit_fields, walk, spatial::steer, activate)
                .chain()
                .in_set(FocusSystems)
                .after(crate::outside::TellTheTable),
        )
        // After every system that moves focus this frame (the walker, the
        // overlay that takes it, a screen's initial focus), so the ring and
        // the report say where it ended up, not where it was. And after the
        // frame's visibility is passed down: the report counts the stops
        // that are shown, and a tree rebuilt this frame is shown only once
        // its screen's visibility has reached it. Unpinned, the report of a
        // rebuild frame named the page under a sheet as the active table
        // whenever it ran first, and the page took the sheet's focus.
        .add_systems(
            PostUpdate,
            (draw_ring, report)
                .chain()
                .in_set(FocusVisuals)
                .after(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
        );
}

/// The kit's focus systems, which the shell's key resolver runs after: a
/// key typed into a focused field is the field's before any shortcut is
/// asked about it.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FocusSystems;

/// Ring/report pass after a rebuilt modal has rebound its semantic focus.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FocusVisuals;

/// Every stop gets its ring hidden, so focusing it later changes a colour
/// and inserts nothing. `try_insert` guards stops despawned in the same
/// command flush before their observer's deferred insert lands.
fn give_a_ring(added: On<Add<Stop>>, mut commands: Commands) {
    commands.entity(added.entity).try_insert(Outline::new(
        px_fixed(tokens::RING_WIDTH),
        px_fixed(tokens::RING_OFFSET),
        Color::NONE,
    ));
}

/// Whether the shell's screens have the keyboard: no table stands, or the
/// settings stand over it (`lobby::table_settings`, told through
/// `crate::outside`), whose screen walks and answers as it does in the lobby.
/// Otherwise only a modal kit sheet over the table does.
fn table_open(
    phase: Option<&State<crate::DuelPhase>>,
    outside: Option<&crate::outside::OuterKeys>,
) -> bool {
    phase.is_none_or(|p| *p.get() == crate::DuelPhase::Closed)
        || outside.is_some_and(|o| o.settings_over_table)
}

/// Bare logical stops in headless tests have no visibility component.
/// Rendered stops must inherit visibility from their screen: a hidden lobby
/// must not compete with the gallery or another page for Tab and Enter.
fn shown(visibility: Option<&InheritedVisibility>) -> bool {
    visibility.is_none_or(|visibility| visibility.get())
}

type StopQuery<'w, 's> =
    Query<'w, 's, (Entity, &'static Stop, Option<&'static InheritedVisibility>)>;

fn visible_stops(stops: &StopQuery<'_, '_>) -> Vec<(Entity, Stop)> {
    stops
        .iter()
        .filter(|(_, _, visibility)| shown(*visibility))
        .map(|(e, stop, _)| (e, *stop))
        .collect()
}

fn visible_stop(stops: &StopQuery<'_, '_>, entity: Entity) -> Option<(Entity, Stop)> {
    stops
        .get(entity)
        .ok()
        .filter(|(_, _, visibility)| shown(*visibility))
        .map(|(e, stop, _)| (e, *stop))
}

/// The active table among the drawn stops: a modal one if any of its stops
/// is drawn, else the page's.
fn active(stops: &[(Entity, Stop)], tables: &TabTables) -> Option<&'static TabOrder> {
    let drawn = |modal: bool| {
        stops
            .iter()
            .filter_map(|(_, s)| tables.table(s.table))
            .find(|t| t.modal == modal)
    };
    drawn(true).or_else(|| drawn(false))
}

/// The entry of each composite of `order` that is drawn, in the table's
/// order: its [`Current`] item, else its first.
fn entries(
    order: &TabOrder,
    stops: &[(Entity, Stop)],
    current: &Query<&Current>,
) -> Vec<(Entity, Stop)> {
    order
        .stops
        .iter()
        .filter_map(|id| {
            let mut items: Vec<&(Entity, Stop)> = stops
                .iter()
                .filter(|(_, s)| s.table == order.name && s.id == *id)
                .collect();
            items.sort_by_key(|(_, s)| s.item);
            items
                .iter()
                .find(|(e, _)| current.get(*e).is_ok_and(|c| c.0))
                .or_else(|| items.first())
                .map(|found| **found)
        })
        .collect()
}

/// The stop `forward` (or back) of `from` in `order`, wrapping.
#[must_use]
pub fn next_in(
    order: &TabOrder,
    drawn: &[&'static str],
    from: Option<&str>,
    forward: bool,
) -> Option<&'static str> {
    let walk: Vec<&'static str> = order
        .stops
        .iter()
        .copied()
        .filter(|id| drawn.contains(id))
        .collect();
    if walk.is_empty() {
        return None;
    }
    let at = from.and_then(|f| walk.iter().position(|id| *id == f));
    let index = match (at, forward) {
        (None, true) => 0,
        (None, false) => walk.len() - 1,
        (Some(i), true) => (i + 1) % walk.len(),
        (Some(i), false) => (i + walk.len() - 1) % walk.len(),
    };
    Some(walk[index])
}

fn held(codes: &ButtonInput<KeyCode>, keys: [KeyCode; 2]) -> bool {
    codes.any_pressed(keys)
}

/// The stops of one composite, in their order.
fn beside(drawn: &[(Entity, Stop)], here: Stop) -> Vec<(Entity, Stop)> {
    let mut items: Vec<(Entity, Stop)> = drawn
        .iter()
        .copied()
        .filter(|(_, s)| s.table == here.table && s.id == here.id)
        .collect();
    items.sort_by_key(|(_, s)| s.item);
    items
}

/// Command modifiers reserve navigation and activation for shortcuts.
fn command_held(codes: Option<&ButtonInput<KeyCode>>) -> bool {
    codes.is_some_and(|c| {
        c.any_pressed([
            KeyCode::ControlLeft,
            KeyCode::ControlRight,
            KeyCode::AltLeft,
            KeyCode::AltRight,
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
        ])
    })
}

/// Tab and Shift+Tab over the active table; arrows, Home and End inside a
/// composite.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn walk(
    mut keys: MessageReader<KeyboardInput>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    stops: StopQuery<'_, '_>,
    current: Query<&Current>,
    own: Query<(Has<ShellField>, Has<OwnArrows>)>,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
    mut remembered: ResMut<Remembered>,
    mut last: Local<Option<Entity>>,
    yields: Res<WalkerYields>,
    outside: Option<Res<crate::outside::OuterKeys>>,
    tables: Res<TabTables>,
) {
    if yields.0 {
        keys.clear();
        return;
    }
    let drawn = visible_stops(&stops);
    let live_stop = |entity| visible_stop(&stops, entity);
    // A screen rebuilt from its state (the lobby redraws its tree on every
    // change) despawns the focused stop and draws the same one anew: focus
    // follows it to the new entity, ring and all, rather than being lost to
    // every keystroke. `bevy_input_focus` clears the focus of a despawned
    // entity itself, so a focus that went to nothing is followed too —
    // while the table it stood in is still the one drawn.
    // (A focus cleared on purpose, its stop still drawn, stays cleared.)
    let lost = match focus.get() {
        Some(f) => live_stop(f).is_none(),
        None => {
            last.is_some_and(|e| live_stop(e).is_none())
                && remembered
                    .0
                    .is_some_and(|r| active(&drawn, &tables).is_some_and(|t| t.name == r.table))
        }
    };
    if lost
        && let Some(stop) = remembered.0
        && let Some((entity, _)) = drawn.iter().find(|(_, s)| *s == stop)
    {
        focus.set(*entity, FocusCause::Navigated);
    }
    if let Some((entity, stop)) = focus.get().and_then(live_stop) {
        remembered.0 = Some(stop);
        *last = Some(entity);
    }
    // At a table only a modal kit sheet walks (a sheet over the table, such
    // as a chooser with a field — the table design's amendment to KEYBOARD
    // §6); the table's own Tab is next phase, and nothing else keeps focus.
    // The settings over a table are the shell's screen (`table_open`).
    let at_table = !table_open(phase.as_deref(), outside.as_deref());
    let order = active(&drawn, &tables).filter(|t| t.modal || !at_table);
    // A focused stop that went away (its screen redrew, its sheet closed)
    // leaves nothing focused rather than a dangling entity.
    if focus.get().is_some()
        && (focus.get().is_some_and(|f| live_stop(f).is_none()) || (at_table && order.is_none()))
    {
        focus.clear();
    }
    let Some(order) = order else {
        keys.clear();
        remembered.0 = None;
        return;
    };
    let ctrl_alt_meta = command_held(codes.as_deref());
    let shift = codes
        .as_deref()
        .is_some_and(|c| held(c, [KeyCode::ShiftLeft, KeyCode::ShiftRight]));
    for key in keys.read() {
        if key.state != ButtonState::Pressed {
            continue;
        }
        let here = focus.get().and_then(live_stop).map(|(_, stop)| stop);
        match &key.logical_key {
            Key::Tab if !key.repeat && !ctrl_alt_meta => {
                let entries = entries(order, &drawn, &current);
                let ids: Vec<&'static str> = entries.iter().map(|(_, s)| s.id).collect();
                let from = here.filter(|s| s.table == order.name).map(|s| s.id);
                if let Some(id) = next_in(order, &ids, from, !shift)
                    && let Some((entity, _)) = entries.iter().find(|(_, s)| s.id == id)
                {
                    focus.set(*entity, FocusCause::Navigated);
                    visible.0 = true;
                }
            }
            Key::ArrowLeft
            | Key::ArrowRight
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::Home
            | Key::End
                if !ctrl_alt_meta =>
            {
                let Some(here) = here else { continue };
                let along = !matches!(key.logical_key, Key::Home | Key::End);
                let own = focus.get().and_then(|f| own.get(f).ok());
                if own.is_some_and(|(field, arrows)| field || arrows && along) {
                    continue;
                }
                let items = beside(&drawn, here);
                if items.len() < 2 {
                    continue;
                }
                let at = items
                    .iter()
                    .position(|(_, s)| s.item == here.item)
                    .unwrap_or(0);
                let to = match &key.logical_key {
                    Key::Home => 0,
                    Key::End => items.len() - 1,
                    Key::ArrowLeft | Key::ArrowUp => (at + items.len() - 1) % items.len(),
                    _ => (at + 1) % items.len(),
                };
                focus.set(items[to].0, FocusCause::Navigated);
                visible.0 = true;
            }
            _ => {}
        }
    }
    if let Some((entity, stop)) = focus.get().and_then(live_stop) {
        remembered.0 = Some(stop);
        *last = Some(entity);
    }
}

/// A pointer press focuses the stop it lands in and hides the ring.
fn pointer_focus(
    mut presses: MessageReader<PointerPress>,
    stops: Query<(), With<Stop>>,
    parents: Query<&ChildOf>,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
) {
    for press in presses.read() {
        let mut at = Some(press.entity);
        while let Some(e) = at {
            if stops.contains(e) {
                if focus.get() != Some(e) {
                    focus.set(e, FocusCause::Pressed);
                }
                if visible.0 {
                    visible.0 = false;
                }
                break;
            }
            at = parents.get(e).ok().map(ChildOf::parent);
        }
    }
}

/// Whether `key` carries text a field takes: a printable character with no
/// command held (`AltGr` arrives as Ctrl and Alt together and still types).
fn typed_text(key: &KeyboardInput, ctrl: bool, alt: bool, meta: bool) -> Option<String> {
    let text = key.text.as_ref()?;
    if meta || (ctrl && !alt) {
        return None;
    }
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    (!text.is_empty()).then_some(text)
}

type KitField = (
    &'static mut ShellField,
    Option<&'static InheritedVisibility>,
    Has<Concealed>,
);

/// The kit's one-line field editor: typing and Backspace into the focused
/// [`ShellField`]; Esc clears a field with text (a search's Esc, §2.5).
fn edit_fields(
    mut keys: MessageReader<KeyboardInput>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    focus: Res<InputFocus>,
    mut fields: Query<KitField, Without<OwnEditor>>,
    soft: Option<ResMut<crate::softkeys::SoftKeyboard>>,
) {
    let Some((mut field, _, concealed)) = focus
        .get()
        .and_then(|f| fields.get_mut(f).ok())
        .filter(|(_, visibility, _)| shown(*visibility))
    else {
        keys.clear();
        return;
    };
    let (ctrl, alt, meta) = codes.as_deref().map_or((false, false, false), |c| {
        (
            held(c, [KeyCode::ControlLeft, KeyCode::ControlRight]),
            held(c, [KeyCode::AltLeft, KeyCode::AltRight]),
            held(c, [KeyCode::SuperLeft, KeyCode::SuperRight]),
        )
    });
    for key in keys.read() {
        if key.state != ButtonState::Pressed {
            continue;
        }
        match &key.logical_key {
            Key::Backspace => {
                field.value.pop();
            }
            Key::Escape if !field.value.is_empty() => field.value.clear(),
            Key::Tab | Key::Enter | Key::Escape => {}
            _ => {
                if let Some(text) = typed_text(key, ctrl, alt, meta) {
                    field.value.push_str(&text);
                }
            }
        }
    }
    // A finger has no other keyboard.
    if let Some(mut soft) = soft {
        use baylee_client_core::{lobby::FieldKind, textbuf::TextBuffer};
        let kind = if concealed {
            FieldKind::Secret
        } else {
            FieldKind::Name
        };
        soft.serve(
            crate::softkeys::Place::Shell,
            kind,
            &TextBuffer::new(&field.value),
        );
    }
}

/// Enter or Space on a focused stop that is not a field, and every click on
/// a stop, say [`Activated`] — never on one marked
/// [`Disabled`](super::controls::Disabled).
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn activate(
    mut keys: MessageReader<KeyboardInput>,
    mut clicks: MessageReader<PointerClick>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    focus: Res<InputFocus>,
    stops: Query<(&Stop, Option<&InheritedVisibility>)>,
    fields: Query<(), With<ShellField>>,
    off: Query<(), With<super::controls::Disabled>>,
    parents: Query<&ChildOf>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    mut out: MessageWriter<Activated>,
    outside: Option<Res<crate::outside::OuterKeys>>,
    tables: Res<TabTables>,
) {
    // The chat's composer holds the keys when it has the caret.
    if outside.as_deref().is_some_and(|o| o.chat) {
        keys.clear();
    }
    // At a table a stop answers only inside a modal kit sheet, or on the
    // settings standing over it.
    let at_table = !table_open(phase.as_deref(), outside.as_deref());
    let answers = |stop: &Stop| !at_table || tables.table(stop.table).is_some_and(|t| t.modal);
    // A chord is the shell's, never the focused stop's: `Cmd/Ctrl+Enter` is
    // the room's Start, and taken as Enter it pressed whatever had focus.
    let chord = command_held(codes.as_deref());
    let shift = codes
        .as_deref()
        .is_some_and(|c| c.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]));
    for key in keys.read() {
        if key.state != ButtonState::Pressed || key.repeat || chord {
            continue;
        }
        if !matches!(key.logical_key, Key::Enter | Key::Space) {
            continue;
        }
        // `⇧Enter` is a sheet's second action (the card window's other
        // zone, the builder rows' other list), never the focused stop's.
        if key.logical_key == Key::Enter && shift {
            continue;
        }
        let Some(entity) = focus.get() else { continue };
        if fields.contains(entity) || off.contains(entity) {
            continue;
        }
        if let Some((stop, _)) = stops
            .get(entity)
            .ok()
            .filter(|(s, visibility)| answers(s) && shown(*visibility))
        {
            out.write(Activated {
                entity,
                stop: *stop,
                by_key: true,
            });
        }
    }
    for click in clicks.read() {
        let mut at = Some(click.entity);
        while let Some(e) = at {
            if let Ok((stop, visibility)) = stops.get(e) {
                if shown(visibility) && !off.contains(e) && answers(stop) {
                    out.write(Activated {
                        entity: e,
                        stop: *stop,
                        by_key: false,
                    });
                }
                break;
            }
            at = parents.get(e).ok().map(ChildOf::parent);
        }
    }
}

/// The ring on the focused stop while it is visible; none anywhere else. A
/// field shows its text, or its hint while empty, and the field that takes
/// the keys wears the accent on its edge however it got them, a press
/// included: a field typed into must say so, ring or not.
#[allow(clippy::type_complexity)] // two queries over one kind of node
fn draw_ring(
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    mut rings: Query<(Entity, &mut Outline, Option<&Kept>), With<Stop>>,
    changed: Query<(&ShellField, &Children, Has<Concealed>), Changed<ShellField>>,
    mut edges: Query<(Entity, &mut BorderColor, Option<&Kept>), With<ShellField>>,
    mut words: Query<(&mut Text, &mut TextColor), With<FieldWords>>,
) {
    if focus.is_changed() || visible.is_changed() {
        for (entity, mut ring, kept) in &mut rings {
            let want = if visible.0 && focus.get() == Some(entity) {
                Kept::look(kept).accent
            } else {
                Color::NONE
            };
            if ring.color != want {
                ring.color = want;
            }
        }
        for (entity, mut edge, kept) in &mut edges {
            let want = BorderColor::all(if focus.get() == Some(entity) {
                Kept::look(kept).accent
            } else {
                Kept::look(kept).border
            });
            if *edge != want {
                *edge = want;
            }
        }
    }
    for (field, children, concealed) in &changed {
        for child in children.iter() {
            if let Ok((mut text, mut ink)) = words.get_mut(child) {
                let (shown, colour) = if field.value.is_empty() {
                    (field.hint.as_str(), tokens::MUTED)
                } else if concealed {
                    ("••••••••", tokens::INK)
                } else {
                    (field.value.as_str(), tokens::INK)
                };
                if text.0 != shown {
                    shown.clone_into(&mut text.0);
                }
                if ink.0 != colour {
                    ink.0 = colour;
                }
            }
        }
    }
}

/// Keeps [`FocusReport`] true for `/state` and the tests.
fn report(
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    stops: StopQuery<'_, '_>,
    fields: Query<(), With<ShellField>>,
    tables: Res<TabTables>,
    mut out: ResMut<FocusReport>,
) {
    let drawn = visible_stops(&stops);
    let now = FocusReport {
        table: active(&drawn, &tables).map(|t| t.name),
        stop: focus
            .get()
            .and_then(|f| drawn.iter().find(|(e, _)| *e == f).map(|(_, s)| *s)),
        visible: visible.0,
        field: focus.get().is_some_and(|f| fields.contains(f)),
    };
    if *out != now {
        *out = now;
    }
}

/// How far a list has to be scrolled, in its own pixels, until a control in it
/// stands in view: below it is more, above it less, and `0` where it does.
/// What is higher than the list comes to stand in its middle.
#[must_use]
pub fn out_of_view(
    (control, at): (&ComputedNode, &UiGlobalTransform),
    (list, middle): (&ComputedNode, &UiGlobalTransform),
) -> f32 {
    let room = ((list.size().y - control.size().y) * 0.5).max(0.0);
    let off = at.translation.y - middle.translation.y;
    let hidden = off - off.clamp(-room, room);
    if hidden.abs() > 0.5 {
        hidden * list.inverse_scale_factor()
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: TabOrder = TabOrder {
        name: "test-page",
        stops: &["a", "b", "c"],
        modal: false,
    };

    #[test]
    fn the_walk_follows_the_table_and_wraps_both_ways() {
        let drawn = ["a", "b", "c"];
        assert_eq!(next_in(&PAGE, &drawn, None, true), Some("a"));
        assert_eq!(next_in(&PAGE, &drawn, None, false), Some("c"));
        assert_eq!(next_in(&PAGE, &drawn, Some("a"), true), Some("b"));
        assert_eq!(next_in(&PAGE, &drawn, Some("c"), true), Some("a"));
        assert_eq!(next_in(&PAGE, &drawn, Some("a"), false), Some("c"));
        // A stop the screen does not draw is skipped, not stopped at.
        assert_eq!(next_in(&PAGE, &["a", "c"], Some("a"), true), Some("c"));
        assert_eq!(next_in(&PAGE, &[], None, true), None);
    }

    #[test]
    fn hidden_pages_cannot_take_tab_or_edit_a_field_behind_the_visible_page() {
        // A page of a screen, as a screen registers its own.
        const PAGE: TabOrder = TabOrder {
            name: "page",
            stops: &["create"],
            modal: false,
        };
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<KeyboardInput>();
        install(&mut app);
        register(&mut app, &[&PAGE]);
        let hidden = app
            .world_mut()
            .spawn((Stop::new(PAGE.name, "create"), InheritedVisibility::HIDDEN))
            .id();
        let field = app
            .world_mut()
            .spawn((
                Stop::new("overlay", "search"),
                ShellField::new("keep", ""),
                InheritedVisibility::HIDDEN,
            ))
            .id();
        let nav = app
            .world_mut()
            .spawn((Stop::new("gallery", "nav"), InheritedVisibility::VISIBLE))
            .id();
        let create = app
            .world_mut()
            .spawn((Stop::new("gallery", "create"), InheritedVisibility::VISIBLE))
            .id();
        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(field, FocusCause::Navigated);
        let key = |key_code, logical_key, text| KeyboardInput {
            key_code,
            logical_key,
            state: ButtonState::Pressed,
            text,
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        app.world_mut().write_message(key(
            KeyCode::KeyQ,
            Key::Character("q".into()),
            Some("q".into()),
        ));
        app.update();
        assert_eq!(app.world().get::<ShellField>(field).unwrap().value, "keep");
        assert_eq!(app.world().resource::<FocusReport>().table, Some("gallery"));
        assert!(app.world().resource::<InputFocus>().get().is_none());
        app.world_mut()
            .write_message(key(KeyCode::Tab, Key::Tab, None));
        app.update();
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(nav));
        app.world_mut()
            .write_message(key(KeyCode::Tab, Key::Tab, None));
        app.update();
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(create));
        app.world_mut()
            .entity_mut(nav)
            .insert(InheritedVisibility::HIDDEN);
        app.world_mut()
            .entity_mut(create)
            .insert(InheritedVisibility::HIDDEN);
        app.world_mut()
            .entity_mut(hidden)
            .insert(InheritedVisibility::VISIBLE);
        app.world_mut()
            .write_message(key(KeyCode::Tab, Key::Tab, None));
        app.update();
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(hidden));
        assert_eq!(app.world().resource::<FocusReport>().table, Some(PAGE.name));
    }

    #[test]
    fn altgr_types_and_a_command_chord_does_not() {
        let key = |text: &str| KeyboardInput {
            key_code: KeyCode::KeyQ,
            logical_key: Key::Character(text.into()),
            state: ButtonState::Pressed,
            text: Some(text.into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        assert_eq!(
            typed_text(&key("@"), true, true, false).as_deref(),
            Some("@")
        );
        assert_eq!(typed_text(&key("q"), true, false, false), None);
        assert_eq!(typed_text(&key("q"), false, false, true), None);
        assert_eq!(
            typed_text(&key("q"), false, false, false).as_deref(),
            Some("q")
        );
    }

    /// Spawning a [`Stop`] and despawning it in the same command flush must
    /// never panic or fault inside [`give_a_ring`] (the `settingsui::rows::row`
    /// pattern before sign-in).
    #[test]
    fn stop_despawned_in_the_same_flush_never_faults() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<KeyboardInput>();
        install(&mut app);
        app.add_systems(Update, |mut commands: Commands| {
            let transient = commands.spawn(Stop::new("settings", "transient")).id();
            commands.entity(transient).try_despawn();
        });
        app.update();
    }

    /// A control wholly in the list leaves it lying; one past an edge scrolls it by
    /// just what is hidden.
    #[test]
    fn a_control_out_of_the_list_is_scrolled_in_by_what_is_hidden() {
        let node = |high| ComputedNode {
            size: Vec2::new(10.0, high),
            ..ComputedNode::DEFAULT
        };
        let at = |y| UiGlobalTransform::from_xy(0.0, y);
        let of = |y, high| out_of_view((&node(high), &at(y)), (&node(100.0), &at(100.0)));
        let by = |y| of(y, 20.0);
        assert!(by(100.0).abs() < 1e-3 && by(60.0).abs() < 1e-3 && by(140.0).abs() < 1e-3);
        assert!((by(155.0) - 15.0).abs() < 1e-3, "below: down");
        assert!((by(45.0) + 15.0).abs() < 1e-3, "above: up");
        assert!((of(110.0, 160.0) - 10.0).abs() < 1e-3, "higher: its middle");
    }
}
