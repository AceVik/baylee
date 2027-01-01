//! A controller in hand (`docs/client/input.md`).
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

pub mod android;
pub mod glance;
pub mod lead;
pub mod letters;
pub mod overlay;
pub mod reach;
pub mod shell;
pub mod wheel;

use std::collections::BTreeMap;

use baylee_client_core::interaction::Prompt;
use baylee_client_core::padfamily::{self, PadFamily};
use baylee_client_core::padmap::reader::{Buttons, Heard, Reader, Snapshot};
use baylee_client_core::padmap::{
    self, Ask, AtTable, Counts, Door, InShell, PadButton, Skipped, Way,
};
use baylee_client_core::prefs::Action;
use baylee_core::ids::ObjectId;
use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::shellkit::focus::Stop;
use crate::shellkit::focus::spatial::Steer;
pub use crate::shellkit::hands::PadChoice;
use crate::shellkit::hands::{self, PadSign};

/// A controller that is played by the harness: heard while the window is not
/// in front too.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Harness;

/// The controller in hand, for what is drawn: its maker's signs, and which
/// button confirms on it.
#[derive(bevy::ecs::system::SystemParam)]
pub struct InHand<'w> {
    hands: Option<Res<'w, hands::Hands>>,
    choice: Option<Res<'w, PadChoice>>,
    density: Option<Res<'w, crate::shellkit::InputClass>>,
}

/// What a control at the table is marked with, beside its words.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Marks {
    /// The keys that do the same.
    #[default]
    Keys,
    /// The controller's buttons.
    Pad(Signs),
    /// Nothing: a finger presses the control itself.
    Bare,
}

impl Marks {
    /// What the control that does `action` is marked with.
    #[must_use]
    pub fn of(self, prefs: Option<&crate::prefs::Prefs>, action: Action) -> Option<String> {
        match self {
            Self::Keys => {
                let key = prefs?.keymap().chords(action).first();
                key.map(baylee_client_core::prefs::Chord::display)
            }
            Self::Pad(pad) => sign(pad, action),
            Self::Bare => None,
        }
    }
}

/// A controller's maker and the player's choice of buttons.
pub type Signs = (PadFamily, PadChoice);

impl InHand<'_> {
    /// `None` while the player uses anything else.
    #[must_use]
    pub fn signs(&self) -> Option<Signs> {
        let family = self.hands.as_ref()?.pad()?;
        Some((family, self.choice.as_deref().copied().unwrap_or_default()))
    }

    /// What the controls are marked with.
    #[must_use]
    pub fn marks(&self) -> Marks {
        if let Some(pad) = self.signs() {
            return Marks::Pad(pad);
        }
        let density = self.density.as_deref().copied().unwrap_or_default();
        let hands = self.hands.as_deref().copied().unwrap_or(hands::Hands::Keys);
        match hands.shown(density) {
            hands::Shown::Nothing => Marks::Bare,
            hands::Shown::Key | hands::Shown::Button(_) => Marks::Keys,
        }
    }
}

/// The picture of the button that does `action` at the table. Most deeds have
/// none, because the ring goes to them and Accept presses them.
#[must_use]
pub fn sign((family, choice): Signs, action: Action) -> Option<String> {
    use baylee_client_kit::glyph::pad::button;
    let (door, shifted) = padmap::door_of(action)?;
    let sign = |door: Door| button(door.button(choice.side(family)), family);
    Some(if shifted {
        [sign(Door::Shift), sign(door)].iter().collect()
    } else {
        sign(door).to_string()
    })
}

/// The picture of the button that holds a card's picture open.
#[must_use]
pub fn reads((family, choice): Signs) -> String {
    let button = Door::Read.button(choice.side(family));
    baylee_client_kit::glyph::pad::button(button, family).to_string()
}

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
    /// The one in hand was unplugged, or the window went behind another: what
    /// is no longer held was not let go of.
    broke: bool,
    /// Whether the table has the buttons, and not a page or a sheet over it.
    at_table: bool,
    /// How long what has just come up does not hear the button that answers it.
    guard: f64,
    /// Whether what stands hears it by now.
    ripe: bool,
}

impl Pads {
    /// The family of the controller used last, while it is connected.
    #[must_use]
    pub fn family(&self) -> Option<PadFamily> {
        self.leads.map(|_| self.family)
    }

    /// Whether somebody holds the one used last: a button of it is down or a
    /// stick held over, which says nothing new from frame to frame.
    #[must_use]
    pub fn in_hand(&self) -> bool {
        self.leads
            .and_then(|leads| self.readers.get(&leads))
            .is_some_and(Reader::in_hand)
    }

    /// What the skip was held for is over: it counts again once it is pressed
    /// anew.
    fn drop_the_skip(&mut self) {
        for reader in self.readers.values_mut() {
            reader.drop_the_skip();
        }
        self.heard.skipped = None;
        self.heard.filling = None;
    }

    /// How long what has just come up is not answered ([`TOO_SOON`]).
    pub(crate) const fn guard(&self) -> f64 {
        self.guard
    }

    /// Whether the question hears the send button by now.
    #[must_use]
    pub const fn ripe(&self) -> bool {
        self.ripe
    }

    /// Whether the buttons are the table's now.
    #[must_use]
    pub const fn at_table(&self) -> bool {
        self.at_table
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

/// The system's own way back was taken: Android's button or its swipe. It is an
/// Escape as well.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub struct WentBack;

/// Leaves what no Escape leaves ([`InShell::bare`]), as a controller's button
/// does.
fn leave_by_back(mut went: MessageReader<WentBack>, place: Where, mut asks: ResMut<PadAsks>) {
    if went.read().last().is_none() || place.table().is_some() {
        return;
    }
    let ask = padmap::in_shell(Door::Back, false, place.in_shell());
    asks.shell
        .extend(ask.filter(|ask| !matches!(ask, Ask::Key(_))));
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
        .add_message::<WentBack>()
        .add_systems(
            PreUpdate,
            (
                shell::deliver.before(bevy::input::InputSystems),
                (read_pads, decide, leave_by_back)
                    .chain()
                    .in_set(PadSystems)
                    .after(bevy::input::InputSystems)
                    .before(hands::follow_the_input),
            ),
        );
    lead::install(app);
    reach::install(app);
    overlay::install(app);
    letters::install(app);
    app.init_resource::<glance::Glance>()
        .init_resource::<glance::Looked>()
        .add_systems(Update, glance::look.before(crate::hud::sync_overlay));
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
            // One that went down and came up again within the frame counts.
            .filter(|button| {
                let button = bevys(*button);
                pad.pressed(button) || pad.just_pressed(button)
            })
            .fold(Buttons::default(), Buttons::with),
        left: (left.x, left.y),
        right: (right.x, right.y),
    }
}

/// Reads every controller and says who is in hand: the one that was taken up
/// last, by a button or by a stick that is held. Only that one is heard, or the
/// stick of one would choose in the menu that another's trigger holds open. The
/// rest are read all the same, so that what is held on them is no press later.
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
            pads.broke = true;
            signs.write(PadSign::Lost);
        }
    }
    let front = windows.single().is_ok_and(crate::quality::in_front);
    let now = clock.elapsed_secs_f64();
    let led = pads.leads;
    let (mut mine, mut other) = (Heard::default(), None);
    for (entity, pad, _, harness) in &connected {
        let reader = pads.readers.entry(entity).or_default();
        if !front && !harness {
            reader.forget();
            pads.broke |= led == Some(entity);
            continue;
        }
        let heard = reader.step(snapshot(pad), now);
        if led == Some(entity) {
            mine = heard;
        } else if heard.taken_up {
            other = Some((entity, heard));
        }
    }
    // Pressed in one frame, the one in hand stays there.
    if let Some((entity, heard)) = other.filter(|_| !mine.used) {
        // What the one before holds open or holds down is over.
        pads.broke |= led.is_some();
        if let Some(before) = led.and_then(|led| pads.readers.get_mut(&led)) {
            before.drop_the_skip();
        }
        pads.leads = Some(entity);
        mine = heard;
    }
    pads.heard = mine;
    if let Some((_, pad, name, _)) = pads
        .leads
        .filter(|_| mine.taken_up)
        .and_then(|leads| connected.get(leads).ok())
    {
        pads.family = choice.family.unwrap_or_else(|| {
            padfamily::recognise(pad.vendor_id(), name.map_or("", |name| name.as_str()))
        });
        signs.write(PadSign::Used(pads.family));
    }
}

/// How long a new question does not hear the send button, in seconds, nor a
/// sheet that has just opened. The press that comes with it was meant for the
/// one before.
pub const TOO_SOON: f64 = 0.35;
/// The same while the last [`LAST`] seconds of a clock run.
const HURRIES: f64 = 0.15;
const LAST: f32 = 3.0;
/// The same for a pass that follows a pass, with nothing new to be seen.
const PASSES_ON: f64 = 0.12;

/// What the send button would answer.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Answers {
    /// The table's question of this number.
    Question(u64),
    /// The lead action of this screen and this table of stops.
    Lead(
        Option<baylee_client_core::shellkeys::Context>,
        Option<&'static str>,
        Option<Stop>,
    ),
}

/// Since when what the send button answers has stood.
#[derive(Default)]
struct Standing {
    of: Option<Answers>,
    since: f64,
    /// The stack as the player passed on it last, until the next question.
    passed: Option<Vec<ObjectId>>,
    /// The question is the same pass again.
    passes_on: bool,
    /// It has not been looked at yet whether the question is a list that
    /// begins on its first row.
    comes: bool,
}

impl Standing {
    /// Whether `of` is another one than in the frame before.
    fn turn_to(&mut self, of: Answers, table: Option<&crate::Duel>, now: f64) -> bool {
        let another = self.of != Some(of);
        if another {
            self.of = Some(of);
            self.since = now;
            self.comes = true;
            self.passes_on = self
                .passed
                .take()
                .zip(table.and_then(passes))
                .is_some_and(|(before, stack)| stack.iter().all(|one| before.contains(one)));
        }
        another
    }

    /// How long it has to stand first.
    fn guard(&self, table: Option<&crate::Duel>) -> f64 {
        if self.passes_on {
            return PASSES_ON;
        }
        let left = table.and_then(|duel| duel.clock.left());
        if left.is_some_and(|left| left <= LAST) {
            HURRIES
        } else {
            TOO_SOON
        }
    }
}

/// What is on the stack, if the send button passes on it: not where it carries
/// out an armed deed or pays for one.
fn passes(duel: &crate::Duel) -> Option<Vec<ObjectId>> {
    let question = duel.interaction.as_ref().filter(|i| i.is_mine())?;
    let passes = matches!(question.prompt(), Prompt::Priority);
    if !passes || duel.armed.is_some() || duel.paying() {
        return None;
    }
    let stack = &duel.view.as_ref()?.stack;
    Some(stack.iter().map(|one| one.id).collect())
}

/// Where the player is, as far as the buttons care.
#[derive(bevy::ecs::system::SystemParam)]
struct Where<'w, 's> {
    hands: Option<Res<'w, hands::Hands>>,
    phase: Option<Res<'w, State<crate::DuelPhase>>>,
    duel: Option<Res<'w, crate::Duel>>,
    outside: Option<Res<'w, crate::outside::OuterKeys>>,
    focus: Option<Res<'w, crate::shellkit::focus::FocusReport>>,
    tables: Option<Res<'w, crate::shellkit::focus::TabTables>>,
    shell: Option<Res<'w, crate::shellkit::keys::ShellStack>>,
    lead: Option<Res<'w, crate::shellkit::prompt::LeadStop>>,
    stops: Query<'w, 's, &'static Stop>,
}

impl Where<'_, '_> {
    /// What the send button answers here.
    fn answers(&self, table: Option<&crate::Duel>) -> Answers {
        if let Some(duel) = table {
            return Answers::Question(duel.question_number);
        }
        Answers::Lead(
            self.shell.as_deref().and_then(|shell| shell.stack.screen),
            self.focus.as_deref().and_then(|focus| focus.table),
            self.lead
                .as_deref()
                .and_then(|lead| self.stops.get(lead.0?).ok().copied()),
        )
    }

    /// Whether the player cannot see what a button that acts on the focus
    /// would act on: no ring is drawn, or it is behind the sheet that stands.
    fn unseen(&self) -> bool {
        let Some((focus, table)) = self
            .focus
            .as_deref()
            .and_then(|focus| Some((focus, focus.table?)))
        else {
            return false;
        };
        let modal = self
            .tables
            .as_deref()
            .and_then(|tables| tables.table(table))
            .is_some_and(|table| table.modal);
        !focus.visible || focus.stop.is_none_or(|stop| modal && stop.table != table)
    }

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
        counts: match question {
            Some(question) if question.allocation().is_some() => Counts::Rows,
            Some(question) if question.edits_number() => Counts::Number,
            _ => Counts::Nothing,
        },
        sheet: duel.browser.answers_here(duel.interaction.as_ref()) && !duel.question_is_aside()
            || crate::modesheet::standing(duel).is_some(),
    }
}

/// Whether the question is a list of its own rows on none of which it stands:
/// a player who has a controller in hand sees neither a focus nor the button
/// that sends then.
fn stands_nowhere(duel: &crate::Duel) -> bool {
    use baylee_client_core::padmap::asks::{Begins, begins};
    let Some(question) = duel.interaction.as_ref().filter(|i| i.is_mine()) else {
        return false;
    };
    let prompt = duel
        .view
        .as_ref()
        .map_or_else(|| question.prompt(), |view| question.prompt_in(view));
    begins(&prompt) == Begins::Itself
        && asked(duel).counts == Counts::Nothing
        && question.arrangement().is_none()
        && question.chosen_index().is_none()
}

/// The ring, the menu round the stick and the picture, which the buttons of a
/// frame change.
type Shown<'w> = (
    Res<'w, reach::Reached>,
    ResMut<'w, reach::Went>,
    MessageWriter<'w, reach::Reach>,
    ResMut<'w, wheel::Wheel>,
    ResMut<'w, glance::Glance>,
);

/// Turns the picture on by one frame. Says whether *back* puts it away: held
/// open, it is what the button closes, and nothing under it.
fn pictures(
    glance: &mut ResMut<glance::Glance>,
    table: Option<&crate::Duel>,
    does: glance::Does,
    back: bool,
    now: f64,
) -> bool {
    let closes = glance.held() && back;
    let mut looks = **glance;
    match table {
        Some(duel) => looks.turn(
            does,
            (
                duel.question_number,
                duel.view.as_ref().map(|view| view.seq),
            ),
            now,
        ),
        None => looks = glance::Glance::default(),
    }
    glance.set_if_neq(looks);
    closes
}

/// What the frame means for the picture of the card the focus rests on.
/// `steps` says that the directions are the focus's and not the menu's.
fn does(heard: &Heard, side: padmap::Side, steps: bool) -> glance::Does {
    use glance::Does;
    let mut doors = heard
        .pressed
        .iter()
        .map(|button| Door::of(button, side))
        // Held, it changes what the next one does.
        .filter(|door| *door != Some(Door::Shift))
        .peekable();
    let shifted = heard.held.has(Door::Shift.button(side));
    if doors.peek().is_some() {
        return if doors.all(|door| matches!(door, Some(Door::Previous | Door::Next))) {
            Does::Moves
        } else if heard.pressed.has(Door::Read.button(side)) {
            // With the other one held it turns the card into its text.
            if shifted { Does::Reads } else { Does::Holds }
        } else {
            Does::Acts
        };
    }
    if heard.way.is_some() && steps {
        Does::Moves
    } else if heard.read.is_some() {
        Does::Reads
    } else if heard.skipped.is_some() || !steps {
        Does::Acts
    } else {
        Does::Nothing
    }
}

/// Turns what was heard into what is asked for, where the player is.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
#[allow(clippy::too_many_lines)] // one reading of a frame, at the table and off it
fn decide(
    mut pads: ResMut<Pads>,
    place: Where,
    choice: Res<PadChoice>,
    clock: Res<Time<Real>>,
    mut asks: ResMut<PadAsks>,
    mut keys: ResMut<shell::PadKeys>,
    mut steps: MessageWriter<Steer>,
    (reached, mut went, mut reaches, mut wheel, mut glance): Shown,
    mut standing: Local<Standing>,
) {
    if !asks.table.is_empty() || !asks.shell.is_empty() {
        asks.clear();
    }
    let table = place.table();
    let now = clock.elapsed_secs_f64();
    if standing.turn_to(place.answers(table), table, now) {
        // The skip was held for a question that is over.
        pads.drop_the_skip();
    }
    let guard = standing.guard(table);
    let ripe = now - standing.since >= guard;
    if (pads.guard, pads.ripe) != (guard, ripe) {
        (pads.guard, pads.ripe) = (guard, ripe);
    }
    if pads.at_table != table.is_some() {
        pads.at_table = table.is_some();
    }
    let heard = pads.heard;
    let side = choice.side(pads.family);
    // Keep the ordinary walk between parts available even with a queue open.
    if table.is_some_and(crate::hud::revealed::can_page)
        && !heard.held.has(Door::Shift.button(side))
    {
        for (button, way) in [
            (PadButton::BumperLeft, Way::Left),
            (PadButton::BumperRight, Way::Right),
        ] {
            if heard.pressed.has(button) {
                keys.press(padmap::ShellKey::Arrow(way));
                return;
            }
        }
    }
    let mut turned = *wheel;
    let broke = std::mem::take(&mut pads.broke) || table.is_none();
    let deed = turned.turn(&heard, Door::Shift.button(side), broke, now);
    asks.table
        .extend(deed.filter(|deed| ripe || wheel::only_opens(*deed)));
    wheel.set_if_neq(turned);
    let in_hand = place
        .hands
        .as_deref()
        .is_some_and(|hands| hands.pad().is_some());
    if in_hand && let Some(duel) = table.filter(|_| std::mem::take(&mut standing.comes)) {
        // It begins on its first row, as the ring does on a question with
        // buttons, and Send is heard once it has been seen.
        let first = stands_nowhere(duel).then(|| padmap::way_at_table(Way::Down, asked(duel)));
        asks.table.extend(first);
    }
    let closes = pictures(
        &mut glance,
        table,
        does(&heard, side, !turned.has_the_stick()),
        heard.pressed.has(Door::Back.button(side)),
        now,
    );
    if heard.pressed.is_empty()
        && heard.way.is_none()
        && heard.read.is_none()
        && heard.skipped.is_none()
    {
        return;
    }
    let shifted = heard.held.has(Door::Shift.button(side));
    let doors = heard.pressed.iter().filter_map(|b| Door::of(b, side));
    if let Some(duel) = table {
        // Something else is in hand: a press, or a stick that is held, brings
        // the ring back to where it stood and does nothing there.
        if went.rests.is_some() {
            return;
        }
        let asked = asked(duel);
        for door in doors {
            // An answer that has only just come up is not what the button was
            // pressed for, nor is a card if the ring has just been lost.
            let hears = match door {
                Door::Send => ripe,
                Door::Accept if reached.0.is_some() => ripe,
                Door::Accept => went.lost.is_none_or(|lost| now - lost >= guard),
                _ => true,
            };
            if !hears || closes && door == Door::Back {
                continue;
            }
            went.lost = None;
            if let Some(reach) = reach::at_control(door, shifted, reached.0, duel) {
                reaches.write(reach);
                continue;
            }
            asks.table.extend(padmap::at_table(door, shifted, asked));
            if door == Door::Send {
                standing.passed = passes(duel);
            }
        }
        if let Some(way) = heard.way.filter(|_| !turned.has_the_stick()) {
            went.lost = None;
            if reached.0.is_some() && reach::holds(duel).is_none() {
                reaches.write(reach::Reach::Step(way));
            } else {
                asks.table.push(padmap::way_at_table(way, asked));
            }
        }
        asks.table
            .extend(heard.read.and_then(padmap::read_at_table));
        asks.table.extend(heard.skipped.map(Skipped::action));
        return;
    }
    if let Some(composer) = place
        .outside
        .as_deref()
        .filter(|o| !o.profile && !o.report && !o.account && !o.settings_over_table)
        .and_then(|o| o.composer)
    {
        // The text box owns arrows and Tab, even over a game or the deck builder.
        use padmap::ShellKey as K;
        for key in doors.filter_map(|door| composer.key(door, ripe)) {
            keys.press(key);
        }
        if let Some(way) = heard.way {
            keys.press(K::Arrow(way));
        }
        match heard.read {
            Some(Way::Up) => keys.press(K::PageUp),
            Some(Way::Down) => keys.press(K::PageDown),
            _ => {}
        }
        return;
    }
    let at = place.in_shell();
    let unseen = place.unseen();
    for ask in doors.filter_map(|door| padmap::in_shell(door, shifted, at)) {
        match ask {
            Ask::Lead(_) if !ripe => {}
            Ask::Key(
                padmap::ShellKey::Enter
                | padmap::ShellKey::ShiftEnter
                | padmap::ShellKey::Space
                | padmap::ShellKey::Minus,
            ) if unseen => {
                steps.write(Steer::Show);
            }
            Ask::Key(key) => keys.press(key),
            ask => asks.shell.push(ask),
        }
    }
    if let Some(way) = heard.way {
        steps.write(Steer::Step(way));
    }
    match heard.read {
        Some(Way::Up) => keys.press(padmap::ShellKey::PageUp),
        Some(Way::Down) => keys.press(padmap::ShellKey::PageDown),
        Some(Way::Left | Way::Right) | None => {}
    }
}

#[cfg(test)]
mod tests;
