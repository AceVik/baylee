//! What each button of a controller does (`docs/client/input.md` has the table
//! for people). One fixed table, outside the stored keymap: a player rebinds
//! keys, not buttons.
//!
//! Three steps, each a value of its own:
//!
//! - a [`PadButton`] is where a thumb or finger lies, whatever is printed on it;
//! - a [`Door`] is what it is for: accept, back, send … Which face button
//!   accepts is the only thing that differs between controllers ([`Side`]);
//! - what a door opens depends on where the player is: [`at_table`] answers
//!   with the table's [`Action`], [`in_shell`] with an [`Ask`] of the shell.
//!
//! No renderer and no clock here. [`reader`] turns a controller's state into
//! presses, steps and holds.

pub mod asks;
pub mod reader;
pub mod wheel;

use crate::padfamily::PadFamily;
use crate::prefs::Action;
use crate::shellkeys::{Context, ShellAction};

/// A button by its place on the controller.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum PadButton {
    /// The lower one of the four under the right thumb.
    South,
    /// The right one.
    East,
    /// The left one.
    West,
    /// The upper one.
    North,
    /// The upper one behind on the left.
    BumperLeft,
    /// The upper one behind on the right.
    BumperRight,
    /// The lower, long one behind on the left.
    TriggerLeft,
    /// The lower, long one behind on the right.
    TriggerRight,
    /// The left stick pressed in.
    StickLeft,
    /// The right stick pressed in.
    StickRight,
    /// The small one left of the centre.
    View,
    /// The small one right of the centre.
    Menu,
    /// The cross of directions, up.
    Up,
    /// The cross of directions, down.
    Down,
    /// The cross of directions, left.
    Left,
    /// The cross of directions, right.
    Right,
}

impl PadButton {
    /// Every button.
    pub const ALL: [Self; 16] = [
        Self::South,
        Self::East,
        Self::West,
        Self::North,
        Self::BumperLeft,
        Self::BumperRight,
        Self::TriggerLeft,
        Self::TriggerRight,
        Self::StickLeft,
        Self::StickRight,
        Self::View,
        Self::Menu,
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
    ];

    /// The stable name dev-control takes and the tests print.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::South => "south",
            Self::East => "east",
            Self::West => "west",
            Self::North => "north",
            Self::BumperLeft => "bumper-left",
            Self::BumperRight => "bumper-right",
            Self::TriggerLeft => "trigger-left",
            Self::TriggerRight => "trigger-right",
            Self::StickLeft => "stick-left",
            Self::StickRight => "stick-right",
            Self::View => "view",
            Self::Menu => "menu",
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// The button of a name.
    #[must_use]
    pub fn of_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|button| button.name() == name)
    }

    /// The direction a button of the cross stands for.
    #[must_use]
    pub const fn way(self) -> Option<Way> {
        match self {
            Self::Up => Some(Way::Up),
            Self::Down => Some(Way::Down),
            Self::Left => Some(Way::Left),
            Self::Right => Some(Way::Right),
            _ => None,
        }
    }
}

/// A direction.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Way {
    /// Up.
    Up,
    /// Down.
    Down,
    /// Left.
    Left,
    /// Right.
    Right,
}

impl Way {
    /// All four.
    pub const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];
}

/// The face button that accepts; the other one of the two goes back.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Side {
    /// The lower one.
    Lower,
    /// The right one, as the family of [`PadFamily::LettersRight`] has it.
    Right,
}

impl Side {
    /// The side a family accepts on when the player has not said otherwise.
    #[must_use]
    pub const fn of(family: PadFamily) -> Self {
        match family {
            PadFamily::LettersRight => Self::Right,
            PadFamily::Letters | PadFamily::Shapes | PadFamily::Neutral => Self::Lower,
        }
    }
}

/// What a button is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Door {
    /// Press what the focus or the cursor stands on. It never sends an answer
    /// that was built and never passes.
    Accept,
    /// One step back.
    Back,
    /// The third button: search, undo, one fewer.
    Third,
    /// Send: the screen's lead action, the built answer, the pass.
    Send,
    /// The previous place, tab, leaf or zone.
    Previous,
    /// The next one.
    Next,
    /// Held, it changes what the others do.
    Shift,
    /// Held, it skips ahead.
    Skip,
    /// The left stick pressed: the legend, the hand.
    Legend,
    /// The right stick pressed: the card's picture, held open.
    Read,
    /// The small left button.
    View,
    /// The small right button.
    Menu,
}

impl Door {
    /// Every door.
    pub const ALL: [Self; 12] = [
        Self::Accept,
        Self::Back,
        Self::Third,
        Self::Send,
        Self::Previous,
        Self::Next,
        Self::Shift,
        Self::Skip,
        Self::Legend,
        Self::Read,
        Self::View,
        Self::Menu,
    ];

    /// The button that opens it. Only accept and back change places.
    #[must_use]
    pub const fn button(self, side: Side) -> PadButton {
        match (self, side) {
            (Self::Accept, Side::Lower) | (Self::Back, Side::Right) => PadButton::South,
            (Self::Accept, Side::Right) | (Self::Back, Side::Lower) => PadButton::East,
            (Self::Third, _) => PadButton::West,
            (Self::Send, _) => PadButton::North,
            (Self::Previous, _) => PadButton::BumperLeft,
            (Self::Next, _) => PadButton::BumperRight,
            (Self::Shift, _) => PadButton::TriggerLeft,
            (Self::Skip, _) => PadButton::TriggerRight,
            (Self::Legend, _) => PadButton::StickLeft,
            (Self::Read, _) => PadButton::StickRight,
            (Self::View, _) => PadButton::View,
            (Self::Menu, _) => PadButton::Menu,
        }
    }

    /// The door a button opens, `None` for the four directions.
    #[must_use]
    pub fn of(button: PadButton, side: Side) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|door| door.button(side) == button)
    }
}

/// What of the question a direction counts.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Counts {
    /// Nothing: there is no number in it.
    #[default]
    Nothing,
    /// The question is a number.
    Number,
    /// Each of its rows has a number: up and down go to the row, right and left
    /// count.
    Rows,
}

/// What the table asks at the moment, as far as the buttons care.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct AtTable {
    /// The next attack or block needs an aim, or a player can be a target.
    pub aims: bool,
    /// What a direction counts.
    pub counts: Counts,
    /// A sheet holds the answer, where `Confirm` ticks a row and
    /// [`Action::Primary`] is what sends.
    pub sheet: bool,
}

/// What a door opens at the table; `shifted` while [`Door::Shift`] is held.
///
/// [`Door::Skip`] is a hold and not a press ([`Skipped::action`]).
#[must_use]
pub const fn at_table(door: Door, shifted: bool, now: AtTable) -> Option<Action> {
    Some(match door {
        Door::Accept if shifted => Action::ActivateGroup,
        // Never `Action::Primary`: its last rung sends.
        Door::Accept => Action::ActivateCard,
        Door::Back => Action::Cancel,
        Door::Third => Action::UndoDraft,
        // The whole run of equal questions at once, as `⇧Enter` does.
        Door::Send if shifted => Action::ConfirmTargetBatch,
        Door::Send if now.sheet => Action::Primary,
        Door::Send => Action::Confirm,
        Door::Legend => Action::HandDrawer,
        Door::Read if shifted => Action::ToggleTextView,
        Door::View if shifted => Action::PlayerBook,
        Door::View if now.aims => Action::CombatFocusNext,
        Door::View => Action::FocusNextSeat,
        // The table's own: the parts of it, the menus, and the picture of the
        // card the focus rests on.
        Door::Previous | Door::Next | Door::Shift | Door::Skip | Door::Menu | Door::Read => {
            return None;
        }
    })
}

/// What a direction does at the table: the cursor walks, or a number in the
/// question is counted.
#[must_use]
pub const fn way_at_table(way: Way, now: AtTable) -> Action {
    match (way, now.counts) {
        (Way::Up, Counts::Number) | (Way::Right, Counts::Number | Counts::Rows) => Action::NumberUp,
        (Way::Down, Counts::Number) | (Way::Left, Counts::Number | Counts::Rows) => {
            Action::NumberDown
        }
        (Way::Up, Counts::Nothing | Counts::Rows) => Action::CursorUp,
        (Way::Down, Counts::Nothing | Counts::Rows) => Action::CursorDown,
        (Way::Left, Counts::Nothing) => Action::CursorLeft,
        (Way::Right, Counts::Nothing) => Action::CursorRight,
    }
}

/// What the right stick does at the table: it turns the pages of a long text.
#[must_use]
pub const fn read_at_table(way: Way) -> Option<Action> {
    match way {
        Way::Up => Some(Action::TextPageUp),
        Way::Down => Some(Action::TextPageDown),
        Way::Left | Way::Right => None,
    }
}

/// How far ahead [`Door::Skip`] was held to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skipped {
    /// Held once round: the next phase.
    Phase,
    /// Held on: the next turn.
    Turn,
}

impl Skipped {
    /// The table's action for it.
    #[must_use]
    pub const fn action(self) -> Action {
        match self {
            Self::Phase => Action::NextPhase,
            Self::Turn => Action::NextTurn,
        }
    }
}

/// A key of the shell a button stands for. Every sheet, menu, list and page
/// closes, answers and walks by these, so a controller reaches all of them the
/// way the keyboard does.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ShellKey {
    /// Press what has the focus.
    Enter,
    /// A row's other answer: the other zone of the deck builder.
    ShiftEnter,
    /// Step through the selected card's printings.
    ShiftRight,
    /// Open the smiley picker.
    ShiftSpace,
    /// One step back.
    Escape,
    /// A row's window.
    Space,
    /// One copy fewer.
    Minus,
    /// The focus one stop on.
    Tab,
    /// One stop back.
    BackTab,
    /// One page up.
    PageUp,
    /// One page down.
    PageDown,
    /// An arrow, where the screen walks its own list.
    Arrow(Way),
    /// A digit: a bookmark of the profile's book.
    Digit(u8),
}

/// Which action is safe under the cursor in a message box. Only Send may
/// confirm a snapshot or invitation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MessageBox {
    /// Editing the draft.
    Draft,
    /// Insert a link.
    Insert,
    /// Offer to send something immediately.
    Confirm,
    /// Send or mark a sticker.
    Sticker,
}

impl MessageBox {
    /// The composer's controller map while the caret owns the keys.
    pub fn key(self, door: Door, ripe: bool) -> Option<ShellKey> {
        use ShellKey as K;
        match door {
            Door::Third => Some(K::Space),
            Door::Read if self == Self::Draft => Some(K::ShiftSpace),
            Door::Read if self != Self::Confirm => Some(K::ShiftRight),
            Door::Previous => Some(K::BackTab),
            Door::Next => Some(K::Tab),
            Door::Back => Some(K::Escape),
            Door::Accept if ripe && self == Self::Insert => Some(K::Enter),
            Door::Send if ripe && self == Self::Insert => Some(K::ShiftEnter),
            Door::Send if ripe => Some(K::Enter),
            _ => None,
        }
    }
}

/// What a button asks of the shell.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    /// A key.
    Key(ShellKey),
    /// A shell action, through the resolver's own rules ([`crate::shellkeys::allows`]).
    Act(ShellAction),
    /// The lead action of what is on show, or this one where nothing drawn is
    /// marked as leading.
    Lead(Option<ShellAction>),
    /// Out of the settings, where they are a screen of their own. No key does
    /// that: whoever has a keyboard has the header beside it.
    Leave,
}

/// Where the player is in the shell.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct InShell {
    /// The screen on show.
    pub screen: Option<Context>,
    /// A sheet stands over it.
    pub modal: bool,
    /// The focus is on a row of the deck builder's lists or on the card
    /// window: the buttons count copies there.
    pub cards: bool,
    /// Nothing on the deck builder or in the settings takes an `Escape`, which
    /// leaves neither: a player with a keyboard has the header beside it.
    pub bare: bool,
    /// The bookmark the profile's book is open at, and how many there are.
    pub marks: Option<(u8, u8)>,
}

/// What a door opens in the shell.
#[must_use]
pub fn in_shell(door: Door, shifted: bool, at: InShell) -> Option<Ask> {
    use ShellKey as K;
    let builder = at.screen == Some(Context::Builder) && !at.modal;
    Some(match door {
        Door::Accept if shifted && at.cards => Ask::Key(K::ShiftEnter),
        Door::Accept => Ask::Key(K::Enter),
        Door::Back if at.bare && !at.modal => match at.screen {
            Some(Context::Settings) => Ask::Leave,
            _ => Ask::Act(ShellAction::Back),
        },
        Door::Back => Ask::Key(K::Escape),
        Door::Third if at.cards => Ask::Key(K::Minus),
        Door::Third => Ask::Act(ShellAction::Search),
        Door::Send if at.cards && !at.modal => Ask::Key(K::Space),
        Door::Send => Ask::Lead(at.screen.filter(|_| !at.modal).and_then(lead)),
        Door::Previous => beside(at, false).unwrap_or(Ask::Key(K::BackTab)),
        Door::Next => beside(at, true).unwrap_or(Ask::Key(K::Tab)),
        Door::Skip if at.cards => Ask::Key(K::PageDown),
        // The third button counts there.
        Door::Legend if builder => Ask::Act(ShellAction::Search),
        Door::Legend => Ask::Act(ShellAction::Overlay),
        Door::View => Ask::Act(ShellAction::Friends),
        Door::Menu => Ask::Act(ShellAction::OpenSettings),
        Door::Shift | Door::Skip | Door::Read => return None,
    })
}

/// The place of the header beside this one, or the bookmark of an open book,
/// round and round. `None` where the player is at neither: the focus goes from stop to stop there, which
/// leaves also what has the directions for itself.
fn beside(at: InShell, forward: bool) -> Option<Ask> {
    const PLACES: [(Context, ShellAction); 3] = [
        (Context::Play, ShellAction::GoPlay),
        (Context::Decks, ShellAction::GoDecks),
        (Context::Replays, ShellAction::GoReplays),
    ];
    if at.modal {
        return None;
    }
    if let Some((mark, of @ 1..)) = at.marks {
        let step = if forward { 1 } else { of - 1 };
        return Some(Ask::Key(ShellKey::Digit((mark + step) % of + 1)));
    }
    let here = PLACES
        .iter()
        .position(|(screen, _)| at.screen == Some(*screen))?;
    let step = if forward { 1 } else { PLACES.len() - 1 };
    Some(Ask::Act(PLACES[(here + step) % PLACES.len()].1))
}

/// The one thing a screen is there for, as a shell action.
#[must_use]
pub const fn lead(screen: Context) -> Option<ShellAction> {
    match screen {
        Context::Play => Some(ShellAction::CreateTable),
        Context::Room => Some(ShellAction::StartGame),
        Context::Decks => Some(ShellAction::NewDeck),
        Context::Builder => Some(ShellAction::SaveDeck),
        Context::Global | Context::Front | Context::Settings | Context::Replays => None,
    }
}

/// The door a prompt names for an action of the table, and whether it is held
/// with [`Door::Shift`].
#[must_use]
pub const fn door_of(action: Action) -> Option<(Door, bool)> {
    Some(match action {
        Action::ActivateCard => (Door::Accept, false),
        Action::ActivateGroup => (Door::Accept, true),
        Action::Cancel => (Door::Back, false),
        Action::UndoDraft => (Door::Third, false),
        Action::Confirm | Action::Primary => (Door::Send, false),
        Action::ConfirmTargetBatch => (Door::Send, true),
        Action::NextPhase | Action::NextTurn => (Door::Skip, false),
        Action::PlayerBook => (Door::View, true),
        Action::HandDrawer => (Door::Legend, false),
        Action::ToggleTextView => (Door::Read, true),
        Action::CombatFocusNext | Action::FocusNextSeat => (Door::View, false),
        _ => return None,
    })
}

/// The door a prompt names for an action of the shell.
#[must_use]
pub const fn shell_door_of(action: ShellAction) -> Option<Door> {
    Some(match action {
        ShellAction::Back => Door::Back,
        ShellAction::Search => Door::Third,
        ShellAction::Overlay => Door::Legend,
        ShellAction::OpenSettings => Door::Menu,
        ShellAction::Friends => Door::View,
        ShellAction::CreateTable
        | ShellAction::StartGame
        | ShellAction::NewDeck
        | ShellAction::SaveDeck => Door::Send,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
