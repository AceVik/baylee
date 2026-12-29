//! A controller in hand (`docs/input.md`).
//!
//! Three steps, none of which knows the next:
//!
//! - [`read_pads`] turns every connected [`Gamepad`] into presses, steps and
//!   holds ([`reader`](baylee_client_core::padmap::reader)) and tells the kit
//!   whose hands it is in. Where the state comes from is not its concern:
//!   `bevy_gilrs` on a desktop and in a browser, dev-control's `/pad`, a
//!   phone's own reader.
//! - [`decide`] says what they mean where the player is
//!   ([`padmap`](baylee_client_core::padmap)).
//! - Nothing here answers. At the table the actions join the keys inside
//!   [`crate::keys::Fired`]; in the shell a button is one of the shell's own
//!   keys ([`shell`]) or a shell action the resolver lets through
//!   ([`crate::shellkit::keys`]). So a text field, a sheet, an empty attack
//!   and a held question guard themselves against a button as against a key.

pub mod lead;
pub mod shell;

use std::collections::BTreeMap;

use baylee_client_core::padfamily::{self, PadFamily};
use baylee_client_core::padmap::reader::{Buttons, Heard, Reader, Snapshot};
use baylee_client_core::padmap::{self, Ask, AtTable, Door, InShell, PadButton, Skipped, Way};
use baylee_client_core::prefs::Action;
use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::shellkit::focus::spatial::Steer;
pub use crate::shellkit::hands::PadChoice;
use crate::shellkit::hands::{self, PadSign};

/// A controller that is played by the harness: heard while the window is not
/// in front too.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Harness;

/// The controllers, and what the frame's leading one says.
#[derive(Resource, Clone, Debug, Default)]
pub struct Pads {
    /// One memory for each connected controller.
    readers: BTreeMap<Entity, Reader>,
    /// The one used last.
    leads: Option<Entity>,
    /// Its pictures.
    family: PadFamily,
    /// What this frame says.
    heard: Heard,
}

impl Pads {
    /// The family of the controller used last, while it is connected.
    #[must_use]
    pub fn family(&self) -> Option<PadFamily> {
        self.leads.map(|_| self.family)
    }

    /// How far the skip's ring is filled ([`Heard::filling`]).
    #[must_use]
    pub const fn filling(&self) -> Option<f32> {
        self.heard.filling
    }
}

/// What the buttons of this frame ask for.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct PadAsks {
    /// The table's actions, which join the keys in [`crate::keys::Fired`].
    pub table: Vec<Action>,
    /// What the shell is asked for beside its keys.
    pub shell: Vec<Ask>,
}

impl PadAsks {
    fn clear(&mut self) {
        self.table.clear();
        self.shell.clear();
    }
}

/// The systems that read and decide, in [`PreUpdate`] after bevy's own.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PadSystems;

/// Installs the controller's half of the input.
pub fn install(app: &mut App) {
    app.init_resource::<PadChoice>()
        .init_resource::<Pads>()
        .init_resource::<PadAsks>()
        .init_resource::<shell::PadKeys>()
        .add_message::<Steer>()
        .add_message::<PadSign>()
        .add_systems(
            PreUpdate,
            (
                shell::deliver.before(bevy::input::InputSystems),
                (read_pads, decide)
                    .chain()
                    .in_set(PadSystems)
                    .after(bevy::input::InputSystems)
                    .before(hands::follow_the_input),
            ),
        );
    lead::install(app);
}

/// Bevy's name for a place on the controller.
const fn bevys(button: PadButton) -> GamepadButton {
    match button {
        PadButton::South => GamepadButton::South,
        PadButton::East => GamepadButton::East,
        PadButton::West => GamepadButton::West,
        PadButton::North => GamepadButton::North,
        PadButton::BumperLeft => GamepadButton::LeftTrigger,
        PadButton::BumperRight => GamepadButton::RightTrigger,
        PadButton::TriggerLeft => GamepadButton::LeftTrigger2,
        PadButton::TriggerRight => GamepadButton::RightTrigger2,
        PadButton::StickLeft => GamepadButton::LeftThumb,
        PadButton::StickRight => GamepadButton::RightThumb,
        PadButton::View => GamepadButton::Select,
        PadButton::Menu => GamepadButton::Start,
        PadButton::Up => GamepadButton::DPadUp,
        PadButton::Down => GamepadButton::DPadDown,
        PadButton::Left => GamepadButton::DPadLeft,
        PadButton::Right => GamepadButton::DPadRight,
    }
}

/// Bevy's button for one of ours, for whoever plays a controller.
#[must_use]
pub const fn button(of: PadButton) -> GamepadButton {
    bevys(of)
}

fn snapshot(pad: &Gamepad) -> Snapshot {
    let (left, right) = (pad.left_stick(), pad.right_stick());
    Snapshot {
        held: PadButton::ALL
            .into_iter()
            .filter(|button| pad.pressed(bevys(*button)))
            .fold(Buttons::default(), Buttons::with),
        left: (left.x, left.y),
        right: (right.x, right.y),
    }
}

/// Reads every controller and says who is in hand.
///
/// A window behind others hears nothing: the same controller plays the game in
/// front of it. What is still held as it comes back is no press either.
fn read_pads(
    connected: Query<(Entity, &Gamepad, Option<&Name>, Has<Harness>)>,
    mut gone: RemovedComponents<Gamepad>,
    windows: Query<&Window, With<PrimaryWindow>>,
    clock: Res<Time<Real>>,
    choice: Res<PadChoice>,
    mut pads: ResMut<Pads>,
    mut signs: MessageWriter<PadSign>,
) {
    if connected.is_empty() && gone.is_empty() {
        return;
    }
    for left in gone.read() {
        pads.readers.remove(&left);
        if pads.leads == Some(left) {
            pads.leads = None;
            pads.heard = Heard::default();
            signs.write(PadSign::Lost);
        }
    }
    let front = windows.single().is_ok_and(crate::quality::in_front);
    let now = clock.elapsed_secs_f64();
    let mut all = Heard::default();
    let mut used = None;
    for (entity, pad, name, harness) in &connected {
        let reader = pads.readers.entry(entity).or_default();
        if !front && !harness {
            reader.forget();
            continue;
        }
        let heard = reader.step(snapshot(pad), now);
        if heard.used {
            let family = choice.family.unwrap_or_else(|| {
                padfamily::recognise(pad.vendor_id(), name.map_or("", |name| name.as_str()))
            });
            used = Some((entity, family));
        }
        all = together(all, heard);
    }
    pads.heard = all;
    if let Some((entity, family)) = used {
        pads.leads = Some(entity);
        pads.family = family;
        signs.write(PadSign::Used(family));
    }
}

/// Two controllers in one frame: both are heard.
fn together(a: Heard, b: Heard) -> Heard {
    Heard {
        pressed: a.pressed.and(b.pressed),
        held: a.held.and(b.held),
        way: a.way.or(b.way),
        read: a.read.or(b.read),
        skipped: a.skipped.or(b.skipped),
        filling: a.filling.or(b.filling),
        used: a.used || b.used,
    }
}

/// How long a new question does not hear the send button, in seconds. The
/// press that comes with it was meant for the one before.
pub const TOO_SOON: f64 = 0.35;

/// Since when the question that stands has stood.
#[derive(Default)]
pub struct Standing {
    number: u64,
    since: f64,
}

impl Standing {
    /// Whether the question numbered `number` has stood long enough at `now`.
    fn long_enough(&mut self, number: u64, now: f64) -> bool {
        if number != self.number {
            self.number = number;
            self.since = now;
        }
        now - self.since >= TOO_SOON
    }
}

/// Where the player is, as far as the buttons care.
#[derive(bevy::ecs::system::SystemParam)]
struct Where<'w> {
    phase: Option<Res<'w, State<crate::DuelPhase>>>,
    duel: Option<Res<'w, crate::Duel>>,
    outside: Option<Res<'w, crate::outside::OuterKeys>>,
    focus: Option<Res<'w, crate::shellkit::focus::FocusReport>>,
    tables: Option<Res<'w, crate::shellkit::focus::TabTables>>,
    shell: Option<Res<'w, crate::shellkit::keys::ShellStack>>,
}

impl Where<'_> {
    /// The table that is played at, or `None` where the shell has the keys: no
    /// duel stands, a page of the shell lies over it, or a sheet of the kit
    /// does, whose controls take the focus.
    fn table(&self) -> Option<&crate::Duel> {
        let open = self
            .phase
            .as_deref()
            .is_some_and(|phase| *phase.get() != crate::DuelPhase::Closed);
        let covered = self
            .outside
            .as_deref()
            .is_some_and(|outside| outside.hold_the_table());
        let sheet = self
            .focus
            .as_deref()
            .and_then(|focus| focus.table)
            .zip(self.tables.as_deref())
            .and_then(|(name, tables)| tables.table(name))
            .is_some_and(|table| table.modal);
        self.duel.as_deref().filter(|_| open && !covered && !sheet)
    }

    fn in_shell(&self) -> InShell {
        self.shell
            .as_deref()
            .map_or_else(InShell::default, |shell| InShell {
                screen: shell.stack.screen,
                modal: shell.sheet || shell.stack.modal,
                cards: shell.cards,
                bare: shell.bare,
                marks: shell.marks,
            })
    }
}

/// What the table's question asks of the buttons.
fn asked(duel: &crate::Duel) -> AtTable {
    let question = duel.interaction.as_ref().filter(|i| i.is_mine());
    AtTable {
        aims: question.is_some_and(|i| i.offers_seats() || i.is_combat()),
        number: question.is_some_and(baylee_client_core::Interaction::edits_number),
    }
}

/// Turns what was heard into what is asked for, where the player is.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn decide(
    pads: Res<Pads>,
    place: Where,
    choice: Res<PadChoice>,
    clock: Res<Time<Real>>,
    mut asks: ResMut<PadAsks>,
    mut keys: ResMut<shell::PadKeys>,
    mut steps: MessageWriter<Steer>,
    mut standing: Local<Standing>,
) {
    if !asks.table.is_empty() || !asks.shell.is_empty() {
        asks.clear();
    }
    let table = place.table();
    let ripe = table
        .is_none_or(|duel| standing.long_enough(duel.question_number, clock.elapsed_secs_f64()));
    let heard = pads.heard;
    if heard.pressed.is_empty()
        && heard.way.is_none()
        && heard.read.is_none()
        && heard.skipped.is_none()
    {
        return;
    }
    let side = choice.side(pads.family);
    let shifted = heard.held.has(Door::Shift.button(side));
    let doors = heard.pressed.iter().filter_map(|b| Door::of(b, side));
    if let Some(duel) = table {
        let now = asked(duel);
        let ripe = |door: &Door| ripe || *door != Door::Send;
        asks.table.extend(
            doors
                .filter(ripe)
                .filter_map(|door| padmap::at_table(door, shifted, now)),
        );
        asks.table
            .extend(heard.way.map(|way| padmap::way_at_table(way, now)));
        asks.table
            .extend(heard.read.and_then(padmap::read_at_table));
        asks.table.extend(heard.skipped.map(Skipped::action));
        return;
    }
    let at = place.in_shell();
    for ask in doors.filter_map(|door| padmap::in_shell(door, shifted, at)) {
        match ask {
            Ask::Key(key) => keys.press(key),
            ask => asks.shell.push(ask),
        }
    }
    if let Some(way) = heard.way {
        steps.write(Steer { way, pad: true });
    }
    match heard.read {
        Some(Way::Up) => keys.press(padmap::ShellKey::PageUp),
        Some(Way::Down) => keys.press(padmap::ShellKey::PageDown),
        Some(Way::Left | Way::Right) | None => {}
    }
}

#[cfg(test)]
mod tests;
