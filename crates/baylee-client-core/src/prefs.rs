//! What a player has told the client to do, and how they want to say it.
//!
//! Two things live here, and they belong together because they are the two
//! halves of the same promise: the **keymap** (how an intent is expressed) and
//! the **standing orders** (which intents are answered without asking). Both
//! follow the account rather than the machine — a player who has bound their
//! keys and set their phase rail should find both waiting on a friend's
//! laptop — so this whole struct is what the gateway stores per account.
//!
//! Deliberately *not* here: anything about this particular screen. The
//! preview's size, the interface language and the gateway address are
//! properties of a device, not of a player, and they stay in the client's own
//! local settings. Storing them per account would mean a phone and a desktop
//! fighting over one number.
//!
//! No renderer type appears in this module. A [`Chord`] names a key with a
//! string that the shell maps onto whatever its windowing library calls it,
//! which is what lets the whole thing be tested without a window.

use crate::automation::{PhaseOrders, RAIL_ROWS, RailRow, RailSide};
use crate::i18n::Phrase;
use std::collections::BTreeMap;

mod dice;
mod motion;
pub use dice::{CoinMaterial, DiceMaterial, DicePrefs, DiceThrows};
pub use motion::MotionSpeed;

/// Everything a player can ask the client to do with one keystroke.
///
/// One flat list rather than per-screen sets: a player rebinding "confirm"
/// means confirm everywhere, and a binding UI that asked them to do it once
/// per context would be answering a question nobody has.
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    /// The one-key "do the obvious thing": the card under the cursor, then
    /// the selected rail button, then confirm.
    Primary,
    /// Confirm the answer being built, or pass priority — with two windows
    /// where it does neither, both of them for the same reason.
    ///
    /// Carrying both meanings is what makes it the key a player presses in a
    /// rhythm to walk a turn forward, and a question that arrives inside that
    /// rhythm is answered by the next press without being read. A
    /// `ChooseCards { min: 0 }` was answered "nothing found" that way, and a
    /// combat declaration was answered "no attacks". So the sheet holding a
    /// choice keeps this key for ticking a row, and an *empty* combat
    /// declaration is sent only by [`Action::CombatNone`].
    Confirm,
    /// Explicitly confirm the selected targets for the current repeated series.
    ConfirmTargetBatch,
    /// Take back the answer being built, close a preview, drop a selection.
    Cancel,
    /// Act on the card under the cursor.
    ActivateCard,
    /// Open temporary actions available until end of turn.
    GrantedActions,
    /// Act on the whole card under the cursor: every permanent a merged card
    /// stands for, at once, where a choice takes more than one of them.
    ActivateGroup,
    /// Move the card cursor.
    CursorLeft,
    /// Move the card cursor.
    CursorRight,
    /// Move the card cursor.
    CursorUp,
    /// Move the card cursor.
    CursorDown,
    /// Aim the next attack (or block) at the next defender (or attacker).
    CombatFocusNext,
    /// Aim it at the previous one.
    CombatFocusPrev,
    /// Declare no attackers / no blockers and move on.
    CombatNone,
    /// Fast-forward to the next phase.
    NextPhase,
    /// Fast-forward to the start of the next turn.
    NextTurn,
    /// Latch the constructed card face on.
    ToggleTextView,
    /// Open the zone browser, or shut it again.
    ToggleBrowser,
    /// Open the game log, or shut it again (#262).
    ToggleLog,
    /// Inspect run equipment and use available supplies.
    ToggleTowerItems,
    /// Stop being asked until the stack has resolved — or, if a hold is
    /// already running, start being asked again.
    HoldForStack,
    /// Stop being asked for the rest of this turn — or cancel a running hold.
    HoldForTurn,
    /// Keep the opening hand.
    MulliganKeep,
    /// Take another one.
    MulliganTake,
    /// Answer yes.
    AnswerYes,
    /// Answer no.
    AnswerNo,
    /// Step a number choice up.
    NumberUp,
    /// Step a number choice down.
    NumberDown,
    /// Move the phase-rail selection up.
    RailUp,
    /// Move the phase-rail selection down.
    RailDown,
    /// Visit the next seat in ring order (the camera, never a card).
    FocusNextSeat,
    /// Visit the previous seat in ring order.
    FocusPrevSeat,
    /// Bring the camera home.
    FocusHome,
    /// Open the arrangement menu (DESIGN-v8 §2.3).
    ArrangementMenu,
    /// Switch to the next offered arrangement.
    NextArrangement,
    /// Open or shut the hand's drawer on a phone (DESIGN-v8 WA11).
    HandDrawer,
    /// Fold the question's sheet to its pill, or open it again (the owner,
    /// 08.10.2026: the table under it visible and clickable).
    FoldDecision,
    /// Open the report form (#309), from the lobby or the table.
    Report,
    /// Scroll a long text a box back: the sentence of the stack entry the
    /// cursor is on (the owner, 08.10.2026). Last in the enum, so a stored
    /// keymap's order does not move.
    TextPageUp,
    /// Scroll it a box on.
    TextPageDown,
    /// A replay: a turn back (mid-turn, to its start). Resolves to nothing
    /// at a live table. The replay's actions are last in the enum, so a
    /// stored keymap's order does not move.
    ReplayTurnBack,
    /// A replay: a turn on.
    ReplayTurnForward,
    /// A replay: to its first moment.
    ReplayStart,
    /// A replay: to its last moment.
    ReplayEnd,
    /// A replay: slower.
    ReplaySlower,
    /// A replay: faster.
    ReplayFaster,
    /// A replay: the next perspective (your seat, the table, all hands).
    ReplayPerspective,
    /// Open the chat on the last chat tab with `/` typed (the beta.8 chat
    /// design §4.2; bound by the character, so `⇧7` on a German keyboard).
    ChatCommand,
    /// Open the chat with `/r <last whisperer> ` typed.
    ChatReply,
    /// Open the chat on the last chat tab, the box empty (`Ctrl`/`Cmd`+
    /// `Enter`; never `⇧Enter`, which is [`Action::ConfirmTargetBatch`]).
    ChatOpen,
    /// Open or shut the friends drawer (unbound by default; `/friends` and
    /// the game menu's row open it too).
    Friends,
    /// Show the table from the next player this seat controls, or from its
    /// own chair again (CR 724.5; `perspective::Perspective::cycle`).
    CyclePerspective,
    /// Undo one gesture inside this question, never a submitted answer.
    UndoDraft,
    /// Take the boards of the free table into the pointer's hands, or give
    /// them back to play (the owner, 16.12.2026).
    ArrangeBoards,
    /// Pay one more Phyrexian symbol of the payment being drafted with
    /// 2 life, then none again (CR 107.4f).
    PayLife,
    /// Remember the answer to the question that stands, for longer with each
    /// press (`recall`).
    Remember,
    /// Turn [`AutoRule::SkipOpponentTurns`] on or off, as its switch on the
    /// shelf does (unbound by default, like [`Action::Friends`]).
    AutoPassTurns,
    /// The same for [`AutoRule::PassStack`].
    AutoPassStack,
    /// Take the planar die offer on the plane's plate.
    RollPlanarDie,
    /// Stop at reveal offers in this game. Only the binding is a preference.
    KeepRevealReady,
    /// Read the player at the cursor or the seat the camera visits.
    PlayerBook,
}

impl Action {
    /// Every action, in the order a settings screen should list them.
    pub const ALL: [Self; 61] = [
        Self::Primary,
        Self::Confirm,
        Self::ConfirmTargetBatch,
        Self::UndoDraft,
        Self::Cancel,
        Self::ActivateCard,
        Self::GrantedActions,
        Self::RollPlanarDie,
        Self::ActivateGroup,
        Self::PayLife,
        Self::FoldDecision,
        Self::CursorUp,
        Self::CursorDown,
        Self::CursorLeft,
        Self::CursorRight,
        Self::PlayerBook,
        Self::FocusNextSeat,
        Self::FocusPrevSeat,
        Self::FocusHome,
        Self::CyclePerspective,
        Self::ArrangementMenu,
        Self::NextArrangement,
        Self::ArrangeBoards,
        Self::HandDrawer,
        Self::CombatFocusNext,
        Self::CombatFocusPrev,
        Self::CombatNone,
        Self::NextPhase,
        Self::NextTurn,
        Self::RailUp,
        Self::RailDown,
        Self::HoldForStack,
        Self::HoldForTurn,
        Self::AutoPassTurns,
        Self::AutoPassStack,
        Self::KeepRevealReady,
        Self::MulliganKeep,
        Self::MulliganTake,
        Self::AnswerYes,
        Self::AnswerNo,
        Self::Remember,
        Self::NumberUp,
        Self::NumberDown,
        Self::TextPageUp,
        Self::TextPageDown,
        Self::ToggleTextView,
        Self::ToggleBrowser,
        Self::ToggleLog,
        Self::ToggleTowerItems,
        Self::Report,
        Self::ReplayTurnBack,
        Self::ReplayTurnForward,
        Self::ReplayStart,
        Self::ReplayEnd,
        Self::ReplaySlower,
        Self::ReplayFaster,
        Self::ReplayPerspective,
        Self::ChatOpen,
        Self::ChatCommand,
        Self::ChatReply,
        Self::Friends,
    ];

    /// How the action is named to a player.
    ///
    /// A [`Phrase`] rather than a string, because the settings screen is
    /// drawn in whichever language the player picked and a `&'static str`
    /// here would be English wherever it landed.
    #[must_use]
    pub const fn label(self) -> Phrase {
        match self {
            Self::Primary => Phrase::ActPrimary,
            Self::Confirm => Phrase::ActConfirm,
            Self::ConfirmTargetBatch => Phrase::ActConfirmTargetBatch,
            Self::UndoDraft => Phrase::ShellUndo,
            Self::Cancel => Phrase::ActCancel,
            Self::ActivateCard => Phrase::ActActivateCard,
            Self::GrantedActions => Phrase::GrantedActions,
            Self::RollPlanarDie => Phrase::PlaneRoll,
            Self::ActivateGroup => Phrase::ActActivateGroup,
            Self::CursorLeft => Phrase::ActCursorLeft,
            Self::CursorRight => Phrase::ActCursorRight,
            Self::CursorUp => Phrase::ActCursorUp,
            Self::CursorDown => Phrase::ActCursorDown,
            Self::CombatFocusNext => Phrase::ActCombatFocusNext,
            Self::CombatFocusPrev => Phrase::ActCombatFocusPrev,
            Self::CombatNone => Phrase::ActCombatNone,
            Self::NextPhase => Phrase::ActNextPhase,
            Self::NextTurn => Phrase::ActNextTurn,
            Self::ToggleTextView => Phrase::ActToggleTextView,
            Self::ToggleBrowser => Phrase::ActToggleBrowser,
            Self::ToggleLog => Phrase::ActToggleLog,
            Self::ToggleTowerItems => Phrase::ActToggleTowerItems,
            Self::HoldForStack => Phrase::ActHoldForStack,
            Self::HoldForTurn => Phrase::ActHoldForTurn,
            Self::MulliganKeep => Phrase::ActMulliganKeep,
            Self::MulliganTake => Phrase::ActMulliganTake,
            Self::AnswerYes => Phrase::ActAnswerYes,
            // The button of that name says only "No".
            Self::AnswerNo => Phrase::ActAnswerNoKey,
            Self::NumberUp => Phrase::ActNumberUp,
            Self::NumberDown => Phrase::ActNumberDown,
            Self::TextPageUp => Phrase::ActTextPageUp,
            Self::TextPageDown => Phrase::ActTextPageDown,
            Self::RailUp => Phrase::ActRailUp,
            Self::RailDown => Phrase::ActRailDown,
            Self::PlayerBook => Phrase::RankedPlayerProfile,
            Self::FocusNextSeat => Phrase::ActFocusNextSeat,
            Self::FocusPrevSeat => Phrase::ActFocusPrevSeat,
            Self::FocusHome => Phrase::ActFocusHome,
            Self::ArrangementMenu => Phrase::ActArrangementMenu,
            Self::NextArrangement => Phrase::ActNextArrangement,
            Self::HandDrawer => Phrase::ActHandDrawer,
            Self::FoldDecision => Phrase::ActFoldDecision,
            Self::Report => Phrase::ReportButton,
            Self::ReplayTurnBack => Phrase::ActReplayTurnBack,
            Self::ReplayTurnForward => Phrase::ActReplayTurnForward,
            Self::ReplayStart => Phrase::ActReplayStart,
            Self::ReplayEnd => Phrase::ActReplayEnd,
            Self::ReplaySlower => Phrase::ActReplaySlower,
            Self::ReplayFaster => Phrase::ActReplayFaster,
            Self::ReplayPerspective => Phrase::ActReplayPerspective,
            Self::ChatCommand => Phrase::ActChatCommand,
            Self::ChatReply => Phrase::ActChatReply,
            Self::ChatOpen => Phrase::ActChatOpen,
            Self::Friends => Phrase::ActFriends,
            Self::CyclePerspective => Phrase::ActCyclePerspective,
            Self::ArrangeBoards => Phrase::ActArrangeBoards,
            Self::PayLife => Phrase::ActPayLife,
            Self::Remember => Phrase::RecallChip,
            Self::AutoPassTurns => Phrase::AutoPassTurnsSwitch,
            Self::AutoPassStack => Phrase::AutoPassStackSwitch,
            Self::KeepRevealReady => Phrase::KeepRevealReady,
        }
    }

    /// Which group a settings screen files it under.
    ///
    /// Also the key the screen groups *by*, which is why it is a `Phrase` and
    /// not its text: two actions are in the same group when they name the same
    /// phrase, whatever language it is being read in.
    #[must_use]
    pub const fn group(self) -> Phrase {
        match self {
            Self::Primary
            | Self::Confirm
            | Self::ConfirmTargetBatch
            | Self::UndoDraft
            | Self::Cancel
            | Self::GrantedActions
            | Self::RollPlanarDie
            | Self::ActivateCard
            | Self::ActivateGroup
            | Self::PayLife
            | Self::FoldDecision => Phrase::GroupAnswering,
            Self::CursorLeft
            | Self::CursorRight
            | Self::CursorUp
            | Self::CursorDown
            | Self::PlayerBook
            | Self::FocusNextSeat
            | Self::FocusPrevSeat
            | Self::FocusHome
            | Self::CyclePerspective
            | Self::ArrangementMenu
            | Self::NextArrangement
            | Self::ArrangeBoards
            | Self::HandDrawer => Phrase::GroupMovingAround,
            Self::CombatFocusNext | Self::CombatFocusPrev | Self::CombatNone => Phrase::GroupCombat,
            Self::NextPhase
            | Self::NextTurn
            | Self::RailUp
            | Self::RailDown
            | Self::HoldForStack
            | Self::HoldForTurn
            | Self::AutoPassTurns
            | Self::AutoPassStack
            | Self::KeepRevealReady => Phrase::GroupPhases,
            Self::MulliganKeep
            | Self::MulliganTake
            | Self::AnswerYes
            | Self::AnswerNo
            | Self::Remember
            | Self::NumberUp
            | Self::NumberDown => Phrase::GroupQuestions,
            Self::ToggleTextView
            | Self::ToggleBrowser
            | Self::ToggleLog
            | Self::ToggleTowerItems
            | Self::Report
            | Self::TextPageUp
            | Self::TextPageDown => Phrase::GroupDisplay,
            Self::ReplayTurnBack
            | Self::ReplayTurnForward
            | Self::ReplayStart
            | Self::ReplayEnd
            | Self::ReplaySlower
            | Self::ReplayFaster
            | Self::ReplayPerspective => Phrase::GroupReplay,
            Self::ChatCommand | Self::ChatReply | Self::ChatOpen | Self::Friends => {
                Phrase::GroupChat
            }
        }
    }
}

/// One key, with the modifiers that must be held with it.
///
/// `key` is a stable name — `"KeyA"`, `"Space"`, `"Digit1"`, `"ArrowUp"` — and
/// not a character: a character depends on the layout, and a player who binds
/// a key on a German keyboard should not find it somewhere else on an English
/// one. The shell owns the table from these names to its own key codes.
#[derive(
    Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, serde::Serialize, serde::Deserialize,
)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a keyboard has exactly these four modifiers and they are independent; \
              a state machine over them would be a worse model of a keyboard"
)]
pub struct Chord {
    /// The physical key's stable name.
    pub key: String,
    /// Whether shift must be held.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shift: bool,
    /// Whether control must be held.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ctrl: bool,
    /// Whether alt/option must be held.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub alt: bool,
    /// Whether command/super must be held.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub meta: bool,
}

impl Chord {
    /// A plain key with no modifiers.
    #[must_use]
    pub fn key(name: &str) -> Self {
        Self {
            key: name.to_string(),
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
        }
    }

    /// The same key with shift held.
    #[must_use]
    pub fn shift(name: &str) -> Self {
        Self {
            shift: true,
            ..Self::key(name)
        }
    }

    /// Whether any modifier at all is required.
    #[must_use]
    pub const fn plain(&self) -> bool {
        !self.shift && !self.ctrl && !self.alt && !self.meta
    }

    /// Whether a field that has the keyboard takes this key for itself, as a
    /// letter of what is being written. Everything but the keys that write
    /// nothing, whatever is held with it: a layout may write with any of them.
    #[must_use]
    pub fn writes(&self) -> bool {
        let function = self
            .key
            .strip_prefix('F')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        let silent = [
            "Enter",
            "Escape",
            "Tab",
            "Insert",
            "Home",
            "End",
            "Page",
            "Arrow",
            "Delete",
            "Backspace",
            "NumpadEnter",
        ];
        !function && !silent.iter().any(|name| self.key.starts_with(name))
    }

    /// How the chord reads wherever a key is named: `Shift+W`, `Space`,
    /// `Esc`.
    ///
    /// The modifiers are **words and not the Mac marks**, and that is a
    /// correction rather than a preference. It was `⌃⌥⇧⌘`, and this interface
    /// is set in Alegreya Sans, which carries **none of those four
    /// codepoints**: each one drew an empty `.notdef` advance and nothing
    /// else. So the settings screen listed `W` for `KeyW` and `W` for
    /// `Chord::shift("KeyW")` — two rows a player could not tell apart — and
    /// the ledge's keycap said `Tab` for a turn that is skipped with
    /// `Shift+Tab`. A cap promising a key that does not do the thing is worse
    /// than no cap at all.
    ///
    /// The arrows stay, because the face *does* have those (U+2190 to
    /// U+2193, measured out of the shipped file); it is only the modifier
    /// marks that are absent. `every_chord_this_names_can_be_drawn` in the
    /// renderer reads the `cmap` and holds both halves of that.
    ///
    /// `Cmd` keeps `⌘`'s meaning. The alternative — shipping a face that has
    /// the marks — is a licence decision (`docs/legal.md` §2) rather than a
    /// rename, so it is noted and not taken here.
    #[must_use]
    pub fn display(&self) -> String {
        let mut out = String::new();
        if self.ctrl {
            out.push_str("Ctrl+");
        }
        if self.alt {
            out.push_str("Alt+");
        }
        if self.shift {
            out.push_str("Shift+");
        }
        if self.meta {
            out.push_str("Cmd+");
        }
        out.push_str(&pretty_key(&self.key));
        out
    }
}

/// A key's name as a player would recognise it.
fn pretty_key(name: &str) -> String {
    match name {
        "Space" => "Space".to_string(),
        "Escape" => "Esc".to_string(),
        "Enter" => "Enter".to_string(),
        "Tab" => "Tab".to_string(),
        "ArrowUp" => "↑".to_string(),
        "ArrowDown" => "↓".to_string(),
        "ArrowLeft" => "←".to_string(),
        "ArrowRight" => "→".to_string(),
        // What the keys say on most keyboards, and short enough for a cap.
        "PageUp" => "PgUp".to_string(),
        "PageDown" => "PgDn".to_string(),
        other => other
            .strip_prefix("Key")
            .or_else(|| other.strip_prefix("Digit"))
            .unwrap_or(other)
            .to_string(),
    }
}

/// Which keys do what.
///
/// Stored as action → chords rather than the reverse, because that is the
/// question the client asks sixty times a second ("was *confirm* pressed?")
/// and because an action may honestly have two bindings — `Enter` and the
/// numeric keypad's, say — while a chord doing two things is a bug.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(transparent)]
pub struct Keymap {
    /// The bindings. A `BTreeMap` so the stored JSON is byte-stable and two
    /// saves of an unchanged keymap do not look like a change.
    bindings: BTreeMap<Action, Vec<Chord>>,
}

/// Reads a stored keymap, **dropping rows this client no longer understands**.
///
/// The derived implementation would refuse the whole map instead, and a
/// refused map is not a missing row — `Preferences::from_json` falls back to
/// the defaults wholesale, so every key a player ever rebound goes with it.
/// That is a real hazard rather than a theoretical one in both directions: an
/// action removed here (`toggle-overlay` went with the sliding board panel)
/// is still written in every stored blob and every account's `/settings`,
/// and a player running an older client after playing on a newer one has a
/// blob naming actions their binary has never heard of.
///
/// So an unknown name is dropped and the rest of the map is kept, which is
/// the same bargain `#[serde(default)]` makes for every other field here.
/// `the_shipped_keymap_is_still_recognised` reads a literal blob that names
/// `toggle-overlay`, so the day this stops being tolerant is the day that
/// test goes red.
impl<'de> serde::Deserialize<'de> for Keymap {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        use serde::Deserialize as _;

        struct Rows;
        impl<'de> serde::de::Visitor<'de> for Rows {
            type Value = Keymap;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a map of action names to the chords bound to them")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Keymap, A::Error> {
                let mut bindings = BTreeMap::new();
                while let Some(name) = map.next_key::<String>()? {
                    // The value is read either way: skipping the key without
                    // consuming what it points at desynchronises the reader.
                    let chords = map.next_value::<Vec<Chord>>()?;
                    if let Ok(action) = Action::deserialize(serde::de::value::StrDeserializer::<
                        A::Error,
                    >::new(&name))
                    {
                        bindings.insert(action, chords);
                    }
                }
                Ok(Keymap { bindings })
            }
        }

        de.deserialize_map(Rows)
    }
}

impl Default for Keymap {
    fn default() -> Self {
        Self::standard()
    }
}

impl Keymap {
    /// The bindings a player who has never opened the settings screen gets.
    ///
    /// `docs/keyboard-map.md` is the commitment these keep: every choice the
    /// game can ask is answerable without a pointer, and nothing needs a drag.
    ///
    /// Space is `Confirm` and Enter is `Primary`, which is both the MTGO and
    /// Arena convention and the way round that does not generate misclicks:
    /// `Primary` means "the card under the cursor, else pass", so on Space it
    /// was a pass key whose meaning depended on where the mouse was resting.
    #[must_use]
    pub fn standard() -> Self {
        let mut bindings = BTreeMap::new();
        let mut bind = |action, chords: Vec<Chord>| {
            bindings.insert(action, chords);
        };
        bind(Action::Primary, vec![Chord::key("Enter")]);
        bind(Action::Confirm, vec![Chord::key("Space")]);
        bind(Action::ConfirmTargetBatch, vec![Chord::shift("Enter")]);
        bind(
            Action::UndoDraft,
            vec![Chord {
                ctrl: !cfg!(target_os = "macos"),
                meta: cfg!(target_os = "macos"),
                ..Chord::key("KeyZ")
            }],
        );
        bind(Action::Cancel, vec![Chord::key("Escape")]);
        bind(Action::ActivateCard, vec![Chord::key("KeyE")]);
        bind(Action::GrantedActions, vec![Chord::key("KeyJ")]);
        bind(Action::RollPlanarDie, vec![Chord::shift("KeyJ")]);
        bind(Action::ActivateGroup, vec![Chord::shift("KeyE")]);
        bind(Action::CursorLeft, vec![Chord::key("KeyA")]);
        bind(Action::CursorRight, vec![Chord::key("KeyD")]);
        bind(Action::CursorUp, vec![Chord::key("KeyW")]);
        bind(Action::CursorDown, vec![Chord::key("KeyS")]);
        bind(Action::CombatFocusNext, vec![Chord::key("KeyC")]);
        bind(Action::CombatFocusPrev, vec![Chord::shift("KeyC")]);
        bind(Action::CombatNone, vec![Chord::key("KeyO")]);
        bind(Action::NextPhase, vec![Chord::key("Tab")]);
        bind(Action::NextTurn, vec![Chord::shift("Tab")]);
        bind(Action::ToggleTextView, vec![Chord::key("KeyT")]);
        bind(Action::ToggleBrowser, vec![Chord::key("KeyG")]);
        bind(Action::ToggleLog, vec![Chord::key("KeyL")]);
        bind(Action::ToggleTowerItems, vec![Chord::shift("KeyI")]);
        bind(Action::HoldForStack, vec![Chord::key("F6")]);
        bind(Action::HoldForTurn, vec![Chord::key("F7")]);
        bind(Action::MulliganKeep, vec![Chord::key("KeyK")]);
        bind(Action::MulliganTake, vec![Chord::key("KeyB")]);
        bind(Action::AnswerYes, vec![Chord::key("KeyY")]);
        bind(Action::AnswerNo, vec![Chord::key("KeyN")]);
        bind(
            Action::NumberUp,
            vec![Chord::key("ArrowUp"), Chord::key("ArrowRight")],
        );
        bind(
            Action::NumberDown,
            vec![Chord::key("ArrowDown"), Chord::key("ArrowLeft")],
        );
        bind(Action::RailUp, vec![Chord::shift("KeyW")]);
        bind(Action::RailDown, vec![Chord::shift("KeyS")]);
        bind(Action::PlayerBook, vec![Chord::key("F4")]);
        bind(Action::FocusNextSeat, vec![Chord::key("KeyF")]);
        bind(Action::FocusPrevSeat, vec![Chord::shift("KeyF")]);
        bind(Action::FocusHome, vec![Chord::key("KeyH")]);
        bind(Action::CyclePerspective, vec![Chord::key("KeyU")]);
        bind(Action::ArrangementMenu, vec![Chord::key("KeyP")]);
        bind(Action::NextArrangement, vec![Chord::shift("KeyP")]);
        bind(Action::ArrangeBoards, vec![Chord::key("KeyM")]);
        bind(Action::PayLife, vec![Chord::key("KeyQ")]);
        bind(Action::Remember, vec![Chord::shift("KeyR")]);
        bind(Action::HandDrawer, vec![Chord::key("KeyI")]);
        bind(Action::FoldDecision, vec![Chord::key("KeyX")]);
        bind(Action::Report, vec![Chord::key("F8")]);
        bind(Action::TextPageUp, vec![Chord::key("PageUp")]);
        bind(Action::TextPageDown, vec![Chord::key("PageDown")]);
        bind(Action::ReplayTurnBack, vec![Chord::shift("ArrowLeft")]);
        bind(Action::ReplayTurnForward, vec![Chord::shift("ArrowRight")]);
        bind(Action::ReplayStart, vec![Chord::key("Home")]);
        bind(Action::ReplayEnd, vec![Chord::key("End")]);
        bind(Action::ReplaySlower, vec![Chord::key("Minus")]);
        bind(Action::ReplayFaster, vec![Chord::key("Equal")]);
        bind(Action::ReplayPerspective, vec![Chord::key("KeyV")]);
        bind(Action::ChatCommand, vec![Chord::key("Slash")]);
        bind(Action::ChatReply, vec![Chord::key("KeyR")]);
        // Cmd on a Mac, Ctrl elsewhere: the platform's own "send" chord.
        bind(
            Action::ChatOpen,
            vec![Chord {
                ctrl: !cfg!(target_os = "macos"),
                meta: cfg!(target_os = "macos"),
                ..Chord::key("Enter")
            }],
        );
        bind(Action::Friends, Vec::new());
        bind(Action::AutoPassTurns, Vec::new());
        bind(Action::AutoPassStack, Vec::new());
        bind(Action::KeepRevealReady, Vec::new());
        Self { bindings }
    }

    /// The bindings this client shipped before Space and Enter were swapped.
    ///
    /// Kept only so [`Keymap::migrated`] can recognise a player who never
    /// touched their keys. It is not offered anywhere and nothing binds to it.
    ///
    /// Written as the current standard *minus* everything added since, which
    /// carries one hazard worth naming: every new action has to be removed
    /// here too, or this stops being the map that actually shipped and the
    /// migration quietly matches nobody. A test builds the old blob out of
    /// literal JSON and puts it through [`Preferences::from_json`], so the
    /// day that is forgotten is the day the suite goes red rather than the
    /// day a player's keys stop being upgraded.
    fn legacy() -> Self {
        let mut map = Self::standard();
        map.bindings
            .insert(Action::Primary, vec![Chord::key("Space")]);
        map.bindings
            .insert(Action::Confirm, vec![Chord::key("Enter")]);
        map.bindings.remove(&Action::ToggleBrowser);
        map.bindings.remove(&Action::ToggleLog);
        map.bindings.remove(&Action::ToggleTowerItems);
        map.bindings.remove(&Action::HoldForStack);
        map.bindings.remove(&Action::HoldForTurn);
        map.bindings.remove(&Action::ActivateGroup);
        map.bindings.remove(&Action::Report);
        map.bindings.remove(&Action::ConfirmTargetBatch);
        map.bindings.remove(&Action::UndoDraft);
        map.bindings.remove(&Action::Remember);
        map.bindings.remove(&Action::GrantedActions);
        map.bindings.remove(&Action::RollPlanarDie);
        map.bindings.remove(&Action::FocusPrevSeat);
        map.bindings.remove(&Action::ArrangementMenu);
        map.bindings.remove(&Action::NextArrangement);
        map.bindings.remove(&Action::HandDrawer);
        map.bindings.remove(&Action::FoldDecision);
        map.bindings.remove(&Action::ReplayTurnBack);
        map.bindings.remove(&Action::ReplayTurnForward);
        map.bindings.remove(&Action::ReplayStart);
        map.bindings.remove(&Action::ReplayEnd);
        map.bindings.remove(&Action::ReplaySlower);
        map.bindings.remove(&Action::ReplayFaster);
        map.bindings.remove(&Action::ReplayPerspective);
        map.bindings.remove(&Action::TextPageUp);
        map.bindings.remove(&Action::TextPageDown);
        map.bindings.remove(&Action::ChatCommand);
        map.bindings.remove(&Action::ChatReply);
        map.bindings.remove(&Action::ChatOpen);
        map.bindings.remove(&Action::Friends);
        map.bindings.remove(&Action::CyclePerspective);
        map.bindings.remove(&Action::ArrangeBoards);
        map.bindings.remove(&Action::PayLife);
        map.bindings.remove(&Action::AutoPassTurns);
        map.bindings.remove(&Action::AutoPassStack);
        map.bindings.remove(&Action::KeepRevealReady);
        map.bindings.remove(&Action::PlayerBook);
        map
    }

    /// Brings a stored keymap up to the current standard, if it is safe to.
    ///
    /// The problem this solves: [`Keymap`] is `#[serde(transparent)]`, so a
    /// stored map *replaces* the defaults whole rather than merging into
    /// them. A player who saved anything at all before the Space/Enter swap
    /// would keep the old bindings for ever, and would never see a key bound
    /// to an action added later.
    ///
    /// So the rule is all-or-nothing and needs no heuristic: a map that is
    /// exactly the previous standard belongs to someone who never customised
    /// anything, and becomes the new standard. Every other map is a player's
    /// own and keeps every row it has — including one that only *looks*
    /// close, because guessing which rows of somebody's keymap to overwrite
    /// is how a settings screen loses a binding without saying so.
    ///
    /// What it gains is the rows it never had ([`Self::with_new_actions`]),
    /// which overwrite nothing.
    #[must_use]
    pub fn migrated(self) -> Self {
        if self == Self::legacy() {
            Self::standard()
        } else {
            self.with_new_actions()
        }
    }

    /// Binds every action this map has no row for to its standard chords,
    /// where no action in the map answers to them already.
    ///
    /// A stored map replaces the defaults whole, so an action added after it
    /// was saved had no key at all: `⇧E` (#210) was dead on the one machine
    /// it was first tried on, whose keymap had been saved the week before.
    /// A row with no chords is an action the player unbound and stays that
    /// way; only a *missing* row is filled, and only with a chord nothing
    /// else holds, so no binding the player made is taken or shadowed. A
    /// row that finds every chord taken stays missing, and is tried again on
    /// the next read.
    fn with_new_actions(mut self) -> Self {
        let standard = Self::standard();
        for action in Action::ALL {
            if self.bindings.contains_key(&action) {
                continue;
            }
            let free: Vec<Chord> = standard
                .chords(action)
                .iter()
                .filter(|chord| self.holder_of(chord).is_none())
                .cloned()
                .collect();
            if !free.is_empty() {
                self.bindings.insert(action, free);
            }
        }
        self
    }

    /// The chords bound to an action. Empty means the player unbound it,
    /// which is allowed: a pointer can still reach everything.
    #[must_use]
    pub fn chords(&self, action: Action) -> &[Chord] {
        self.bindings.get(&action).map_or(&[], Vec::as_slice)
    }

    /// Replaces an action's bindings.
    ///
    /// Rebinding steals the chord from whatever else held it, rather than
    /// refusing: a player pressing a key expects that key, and being told
    /// "already taken" without being told by what is the worst of both.
    /// [`Keymap::holder_of`] is there so the screen can say what it took.
    pub fn bind(&mut self, action: Action, chords: Vec<Chord>) {
        for chord in &chords {
            for (other, existing) in &mut self.bindings {
                if *other != action {
                    existing.retain(|c| c != chord);
                }
            }
        }
        self.bindings.insert(action, chords);
    }

    /// Which action currently owns a chord, if any.
    #[must_use]
    pub fn holder_of(&self, chord: &Chord) -> Option<Action> {
        self.bindings
            .iter()
            .find(|(_, chords)| chords.contains(chord))
            .map(|(action, _)| *action)
    }

    /// Puts one action back to its default binding.
    pub fn reset(&mut self, action: Action) {
        let standard = Self::standard();
        self.bind(action, standard.chords(action).to_vec());
    }

    /// Any chord bound to more than one action.
    ///
    /// Should always be empty — [`Keymap::bind`] maintains that — but a
    /// keymap can also arrive over the wire from an older client, and a
    /// settings screen should be able to show the damage rather than
    /// silently picking a winner.
    #[must_use]
    pub fn conflicts(&self) -> Vec<(Chord, Vec<Action>)> {
        let mut seen: BTreeMap<&Chord, Vec<Action>> = BTreeMap::new();
        for (action, chords) in &self.bindings {
            for chord in chords {
                seen.entry(chord).or_default().push(*action);
            }
        }
        seen.into_iter()
            .filter(|(_, actions)| actions.len() > 1)
            .map(|(chord, actions)| (chord.clone(), actions))
            .collect()
    }
}

/// How much the client answers on the player's behalf.
///
/// Separate from the phase rail, which says *where* to stop; this says what
/// to do about the questions that are not really questions.
///
/// What a fresh account has is the owner's own automation, read off his
/// account on the live server on 12.11.2026 and made every player's start by
/// his word of that day: the two empty declarations are answered, and
/// neither pass is made. [`Self::pass_when_nothing_to_do`] was on until then;
/// with [`RailPreset::Standard`](crate::automation::RailPreset::Standard)
/// the rail already passes the steps where nothing is decided, and at a step
/// it stops in, it stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent checkboxes on a settings screen, and named fields keep \
              a stored blob readable and forward-compatible"
)]
pub struct AutoRules {
    /// Pass priority in a window that offers you nothing at all.
    ///
    /// "Nothing" is literal: no land, no spell, no ability, nothing to
    /// suspend. It is the common case of a player pressing pass forty times
    /// a turn for want of anything else to press.
    ///
    /// Not a decision: the window it answers has exactly one legal action in
    /// it, the one being answered. It was on by default for that reason and
    /// is off since the owner's word of 12.11.2026 (see the type): a stop
    /// the rail keeps is a stop, and a player who would rather not press
    /// pass there turns this on. Every field is written out whole
    /// (`AutoRules` skips none of them), so either way it stays as set.
    pub pass_when_nothing_to_do: bool,
    /// Pass priority through your opponents' turns.
    ///
    /// Priority only. It never declines a block: losing a creature you
    /// would have blocked with is not a decision a client may make for you.
    pub skip_opponent_turns: bool,
    /// Answer "no attackers" automatically when nothing you control can
    /// attack — the engine still asks, because it must.
    pub skip_empty_attacks: bool,
    /// Answer "no blockers" automatically when nothing you control can block.
    pub skip_empty_blocks: bool,
    /// Pass priority whenever anything is on the stack, on any turn.
    ///
    /// The shelf's second switch (owner, 15.12.2026;
    /// `docs/keyboard-map/turn.md` §Automation): a window with a spell or an
    /// ability on the stack is passed, whoever's it is, so the seat is asked
    /// only where it has to decide something. Priority only, like every rule
    /// here: a target, a mode, a "may", a block or a discard is still asked.
    /// Last, so a client from before it reads the blob as it always did
    /// (`#[serde(default)]`) and, saving, drops it, as with a hard stop.
    pub pass_stack: bool,
}

impl Default for AutoRules {
    fn default() -> Self {
        Self {
            pass_when_nothing_to_do: false,
            skip_opponent_turns: false,
            skip_empty_attacks: true,
            skip_empty_blocks: true,
            pass_stack: false,
        }
    }
}

/// The round of shipped defaults an account is brought to
/// ([`Preferences::adopt_defaults`]).
///
/// One: the open betas' start (`0.2.0-beta.o1`), where every account, those
/// already playing included, starts on the owner's own stops and automation
/// (his word of 12.11.2026: "initial soll es die settings der bestehenden
/// Spieler auch überschreiben").
///
/// A number of its own and not the client's version. A version says which
/// program is running; this says what an account has already been through,
/// on whichever of the player's devices, and it is stored with the account
/// ([`Preferences::defaults_epoch`]). Raise it only for a round that is to
/// overwrite what players chose, and say here what it overwrites.
pub const DEFAULTS_EPOCH: u32 = 1;

/// One switch on the automation panel.
///
/// Named separately from the fields so a settings screen can draw four rows
/// from one loop instead of four near-identical blocks — and so adding a
/// fifth rule is one arm here rather than a fifth copy of the same code.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AutoRule {
    /// [`AutoRules::pass_when_nothing_to_do`].
    PassWhenNothingToDo,
    /// [`AutoRules::skip_opponent_turns`].
    SkipOpponentTurns,
    /// [`AutoRules::skip_empty_attacks`].
    SkipEmptyAttacks,
    /// [`AutoRules::skip_empty_blocks`].
    SkipEmptyBlocks,
    /// [`AutoRules::pass_stack`].
    PassStack,
}

impl AutoRule {
    /// Every switch, in the order a settings screen should list them.
    pub const ALL: [Self; 5] = [
        Self::PassWhenNothingToDo,
        Self::SkipOpponentTurns,
        Self::PassStack,
        Self::SkipEmptyAttacks,
        Self::SkipEmptyBlocks,
    ];

    /// The switch's name.
    #[must_use]
    pub const fn label(self) -> Phrase {
        match self {
            Self::PassWhenNothingToDo => Phrase::AutoPassLabel,
            Self::SkipOpponentTurns => Phrase::AutoSkipTurnsLabel,
            Self::SkipEmptyAttacks => Phrase::AutoSkipAttacksLabel,
            Self::SkipEmptyBlocks => Phrase::AutoSkipBlocksLabel,
            Self::PassStack => Phrase::AutoPassStackLabel,
        }
    }

    /// The sentence under it, saying exactly what it will and will not do.
    #[must_use]
    pub const fn detail(self) -> Phrase {
        match self {
            Self::PassWhenNothingToDo => Phrase::AutoPassDetail,
            Self::SkipOpponentTurns => Phrase::AutoSkipTurnsDetail,
            Self::SkipEmptyAttacks => Phrase::AutoSkipAttacksDetail,
            Self::SkipEmptyBlocks => Phrase::AutoSkipBlocksDetail,
            Self::PassStack => Phrase::AutoPassStackDetail,
        }
    }

    /// The key row that turns it, for the two that stand on the table's shelf.
    #[must_use]
    pub const fn action(self) -> Option<Action> {
        match self {
            Self::SkipOpponentTurns => Some(Action::AutoPassTurns),
            Self::PassStack => Some(Action::AutoPassStack),
            Self::PassWhenNothingToDo | Self::SkipEmptyAttacks | Self::SkipEmptyBlocks => None,
        }
    }

    /// Whether the switch is on.
    #[must_use]
    pub const fn get(self, rules: &AutoRules) -> bool {
        match self {
            Self::PassWhenNothingToDo => rules.pass_when_nothing_to_do,
            Self::SkipOpponentTurns => rules.skip_opponent_turns,
            Self::SkipEmptyAttacks => rules.skip_empty_attacks,
            Self::SkipEmptyBlocks => rules.skip_empty_blocks,
            Self::PassStack => rules.pass_stack,
        }
    }

    /// Flips it.
    pub const fn toggle(self, rules: &mut AutoRules) {
        match self {
            Self::PassWhenNothingToDo => {
                rules.pass_when_nothing_to_do = !rules.pass_when_nothing_to_do;
            }
            Self::SkipOpponentTurns => rules.skip_opponent_turns = !rules.skip_opponent_turns,
            Self::SkipEmptyAttacks => rules.skip_empty_attacks = !rules.skip_empty_attacks,
            Self::SkipEmptyBlocks => rules.skip_empty_blocks = !rules.skip_empty_blocks,
            Self::PassStack => rules.pass_stack = !rules.pass_stack,
        }
    }
}

/// What a Central account shares with friends across game gateways.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TableSharing {
    /// Friends see a public table in the account's presence.
    pub share_table: bool,
    /// Friends may also follow a game that allows spectators.
    pub friend_watch: bool,
}

/// A player's account-level preferences, as stored by the gateway.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// Which keys do what.
    pub keymap: Keymap,
    /// Which steps to stop at, per side of the table.
    pub orders: PhaseOrders,
    /// What the client answers on the player's behalf.
    pub auto: AutoRules,
    /// Where clients before `recall` kept "always yes", "always no" and
    /// "always pass". Read once and emptied ([`crate::recall::Kept::adopt`]).
    pub ability_orders: Vec<crate::automation::AbilityOrder>,
    /// What the client remembers of the player's answers for a deck and for
    /// always (`recall`).
    pub recall: crate::recall::Kept,
    /// How the player sorts simultaneous triggers (CR 603.3b), with the
    /// account like the answers above: a habit belongs to the player, not
    /// to the machine they happen to sit at.
    pub trigger_order: crate::triggerorder::memory::TriggerMemory,
    /// Whether the table holds still: cards and the camera go straight to
    /// where they belong instead of moving there.
    ///
    /// Off by default, and a real preference rather than only an
    /// accessibility one — a player reading a wide board wants the board, not
    /// the movement. It is stored the negative way round so the default stays
    /// `false` and an old settings blob keeps loading.
    pub reduce_motion: bool,
    /// Pace of visual movement. Never changes the game clock or a player's deadlines.
    pub motion_speed: MotionSpeed,
    /// How the player's own dice look and how throws are shown. With the
    /// account like the pace above: they are the player's dice, wherever
    /// they sit down.
    pub dice: DicePrefs,
    /// What is drawn behind the table.
    ///
    /// Weather, not rules: see [`crate::sky`] for why a client may decide
    /// this on its own and why the default follows the player's own clock.
    pub sky: crate::sky::SkyMode,
    /// How much weather is in the air over the table.
    ///
    /// Beside [`Self::sky`] and not in `ClientSettings`, which is the choice
    /// worth stating: this travels with the **account** over `GET`/`PUT
    /// /settings`, so a player who turned the leaves down on one machine has
    /// them down on the next. `ClientSettings` is per device, and is where a
    /// setting belongs when the *machine* is what decides it.
    ///
    /// Defaults to [`Atmosphere::Soft`](crate::atmosphere::Atmosphere::Soft)
    /// rather than to `Full`, for the reason given there: the default is what
    /// a player who never opens this screen lives with.
    pub atmosphere: crate::atmosphere::Atmosphere,
    /// How loud the table is.
    ///
    /// Stored as a named step rather than a number, and defaulting to
    /// [`Loudness::Full`](crate::cue::Loudness::Full), so a settings blob
    /// written before there was sound opens a client that makes some.
    pub sound: crate::cue::Loudness,
    /// The shell's own shortcuts, beside the table's [`Self::keymap`]
    /// (`docs/client/shell.md`): with the account, so a rebind made at home
    /// holds at a friend's machine, and bound by `command` rather than Ctrl
    /// or ⌘, so one map means the same on a Mac and a PC.
    ///
    /// Always written, as [`Self::keymap`] is: the gateway merges a `PUT
    /// /settings` per top-level key (WG-5), so a key left out means "keep
    /// what is stored", and a player who rebinds and then resets would get
    /// the rebind back from the account on the next load.
    pub shell_keys: crate::shellkeys::ShellKeymap,
    /// The decks marked as favourites (S-11), by deck id: with the account,
    /// so the star follows the player to their other device. A deck that is
    /// gone is dropped from it (`lobby::shelf::kept_favourites`).
    ///
    /// Always written, empty included: the gateway merges a `PUT /settings`
    /// per top-level key, so leaving it out when the last star goes would
    /// keep the stored list.
    pub favourites: Vec<String>,
    /// Private shelf metadata. It never forms part of a deck export or game submission.
    pub deck_labels: BTreeMap<String, crate::lobby::shelf::labels::Labels>,
    /// Cards marked as general/global favourites across all decks, by
    /// canonical English card name: synced with the account in Baylee Central
    /// and over `GET`/`PUT /settings`.
    pub card_favourites: Vec<String>,
    /// Cards marked as favourites for a specific deck (`deck_id` -> canonical
    /// English card names; `"new"` while a brand-new deck is unsaved), synced
    /// with the account in Baylee Central and over `GET`/`PUT /settings`.
    pub deck_card_favourites: BTreeMap<String, Vec<String>>,
    /// Per-deck match statistics (`deck_id` -> games played, wins, streaks),
    /// synced with the account in Baylee Central and over `GET`/`PUT /settings`.
    pub deck_stats: BTreeMap<String, DeckPlayStats>,
    /// Per-deck cover choices. Keep explicit yeses so a later change
    /// overwrites a previous no in the account's additive preferences.
    #[serde(default)]
    pub profile_covers: BTreeMap<String, bool>,
    /// UTC days of completed games, by deck. A save is never a game.
    pub deck_last_played: BTreeMap<String, u32>,
    /// Multi-format deck variants (`deck_id` -> saved format variants such as
    /// Commander vs. Highlander with their own banlist and card swaps), synced
    /// with the account in Baylee Central and over `GET`/`PUT /settings`.
    pub deck_variants: BTreeMap<String, Vec<DeckFormatVariant>>,
    /// The chat's settings that follow the account (the beta.8 chat window
    /// design §3.5): each tab's filter, the history length, the sounds.
    /// A top-level key of its own, so an old blob keeps loading and the
    /// gateway's per-key merge keeps it whole.
    pub chat: crate::social::ChatPrefs,
    /// Absent on older accounts. Take the switches from the first gateway
    /// once, so upgrading there preserves a choice the player already made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sharing: Option<TableSharing>,
    /// Which round of shipped defaults this account has taken
    /// ([`DEFAULTS_EPOCH`]): nought for an account from before there were
    /// rounds, and for one that has never been stored.
    ///
    /// With the account and not the device, which is the point of it: a
    /// round is taken once per account, by whichever of its devices comes
    /// first, and every device after it finds the mark and leaves the
    /// player's own choices alone ([`Self::adopt_defaults`]). A top-level key
    /// of its own, so the gateway's per-key merge keeps it and a client from
    /// before it carries it in [`Self::rest`] and writes it back.
    pub defaults_epoch: u32,
    /// Every top-level key this client does not know, kept as it came.
    ///
    /// A newer client on the player's other device may have stored a
    /// preference this one has never heard of. Carrying it here means this
    /// client's next save writes it back unchanged rather than dropping it
    /// (M4-7); the gateway's per-key merge (`PUT /settings`) is the other
    /// half, for a client older than this field. Written after the known
    /// fields, in the map's order.
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
    /// Known keys with a newer value format. Use local defaults for these
    /// controls, but put the originals back on every save.
    #[serde(skip)]
    pub unreadable: serde_json::Map<String, serde_json::Value>,
}

impl Preferences {
    /// Reads preferences from stored JSON, falling back to the defaults for
    /// anything missing or unreadable — **one field at a time**.
    ///
    /// Never an error: preferences are a convenience, and a player whose
    /// stored blob is from a client three versions old should get a working
    /// keymap rather than a screen that will not open.
    ///
    /// A top-level value this client cannot read costs that field and
    /// nothing else. The derived reader refuses a whole document over one bad
    /// value, and answering that with all the defaults would wipe the keymap,
    /// the automation and the stops because, say, `sound` changed its shape.
    /// So each entry is tried against the derived reader on top of the ones
    /// already accepted, and an entry that makes it fail is dropped and left
    /// to its `#[serde(default)]`. Field-agnostic on purpose: a list of the
    /// known fields would go stale with the next one added. A key this client
    /// does not know never fails (it lands in [`Self::rest`]). Only text that
    /// is not a JSON object at all falls back to the defaults whole.
    ///
    /// The one place [`Keymap::migrated`] is called, and deliberately so:
    /// both ways a stored blob reaches the client — this machine's file and
    /// the account's copy from the gateway — come through here.
    #[must_use]
    pub fn from_json(text: &str) -> Self {
        let stored = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(text)
            .map_or_default(Self::tolerant);
        let mut read = Self {
            keymap: stored.keymap.migrated(),
            ..stored
        };
        read.recall.adopt(&mut read.ability_orders);
        read
    }

    /// The preferences of an account's document, read one field at a time: a
    /// value this client cannot read costs that field, never the sign-in.
    /// Unlike [`Self::from_json`] it moves nothing from an older client's
    /// place to a newer one: this is the account as it is stored.
    #[must_use]
    pub fn from_account(stored: serde_json::Value) -> Self {
        match stored {
            serde_json::Value::Object(entries) => Self::tolerant(entries),
            _ => Self::default(),
        }
    }

    /// The per-field reading [`Self::from_json`] describes.
    fn tolerant(entries: serde_json::Map<String, serde_json::Value>) -> Self {
        let read = |doc: &serde_json::Map<String, serde_json::Value>| {
            serde_json::from_value::<Self>(serde_json::Value::Object(doc.clone()))
        };
        if let Ok(whole) = read(&entries) {
            return whole;
        }
        let mut accepted = serde_json::Map::new();
        let mut unreadable = serde_json::Map::new();
        for (key, value) in entries {
            accepted.insert(key.clone(), value);
            if read(&accepted).is_err()
                && let Some(value) = accepted.remove(&key)
            {
                tracing::warn!(?key, "keeping an unreadable preference");
                unreadable.insert(key, value);
            }
        }
        Self {
            unreadable,
            ..read(&accepted).unwrap_or_default()
        }
    }

    /// Brings an account that has not taken the current round of shipped
    /// defaults to it, once ([`DEFAULTS_EPOCH`]): the stops and the
    /// automation go back to what a fresh account has, and the mark is
    /// written. Says whether anything was done, which is whether the caller
    /// has something to store.
    ///
    /// Nothing else is touched: the keys, the favourites, the decks' records,
    /// the standing answers and every key this client does not know stay as
    /// they are. An account already at this round, or at a later one a newer
    /// client wrote, is left alone, so a stop the player changes afterwards
    /// stays changed, on this device and on every other.
    pub fn adopt_defaults(&mut self) -> bool {
        if self.defaults_epoch >= DEFAULTS_EPOCH {
            return false;
        }
        self.orders = PhaseOrders::default();
        self.auto = AutoRules::default();
        self.defaults_epoch = DEFAULTS_EPOCH;
        true
    }

    /// The stored form. Stable for an unchanged value, so saving twice
    /// writes the same bytes.
    ///
    /// # Panics
    /// Never in practice: every field is a plain serialisable value.
    #[must_use]
    pub fn to_json(&self) -> String {
        if !self.unreadable.is_empty()
            && let Ok(serde_json::Value::Object(mut saved)) = serde_json::to_value(self)
        {
            saved.extend(self.unreadable.clone());
            return serde_json::Value::Object(saved).to_string();
        }
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Whether a deck is a favourite.
    #[must_use]
    pub fn favourite(&self, deck_id: &str) -> bool {
        self.favourites.iter().any(|id| id == deck_id)
    }

    /// Stars or unstars a deck.
    pub fn toggle_favourite(&mut self, deck_id: &str) {
        if self.favourite(deck_id) {
            self.favourites.retain(|id| id != deck_id);
        } else {
            self.favourites.push(deck_id.to_string());
        }
    }

    /// Whether a card is marked as a general/global favourite across all decks.
    #[must_use]
    pub fn card_favourite(&self, card_name: &str) -> bool {
        let trimmed = card_name.trim();
        !trimmed.is_empty()
            && self
                .card_favourites
                .iter()
                .any(|name| name.eq_ignore_ascii_case(trimmed))
    }

    /// Toggles a card in the general/global favourites list; returns `true` if now favourited.
    pub fn toggle_card_favourite(&mut self, card_name: &str) -> bool {
        let trimmed = card_name.trim();
        if trimmed.is_empty() {
            return false;
        }
        if self.card_favourite(trimmed) {
            self.card_favourites
                .retain(|name| !name.eq_ignore_ascii_case(trimmed));
            false
        } else {
            self.card_favourites.push(trimmed.to_string());
            true
        }
    }

    /// Whether a card is marked as a favourite for a specific deck (`deck_key`).
    #[must_use]
    pub fn deck_card_favourite(&self, deck_key: &str, card_name: &str) -> bool {
        let trimmed = card_name.trim();
        !trimmed.is_empty()
            && self
                .deck_card_favourites
                .get(deck_key)
                .is_some_and(|list| list.iter().any(|name| name.eq_ignore_ascii_case(trimmed)))
    }

    /// The cards marked as favourites for `deck_key`.
    #[must_use]
    pub fn deck_card_favourites_for(&self, deck_key: &str) -> &[String] {
        self.deck_card_favourites
            .get(deck_key)
            .map_or(&[], Vec::as_slice)
    }

    /// Toggles a card in a specific deck's favourites list; returns `true` if now favourited.
    pub fn toggle_deck_card_favourite(&mut self, deck_key: &str, card_name: &str) -> bool {
        let trimmed = card_name.trim();
        if trimmed.is_empty() || deck_key.trim().is_empty() {
            return false;
        }
        if self.deck_card_favourite(deck_key, trimmed) {
            if let Some(list) = self.deck_card_favourites.get_mut(deck_key) {
                list.retain(|name| !name.eq_ignore_ascii_case(trimmed));
                if list.is_empty() {
                    self.deck_card_favourites.remove(deck_key);
                }
            }
            false
        } else {
            self.deck_card_favourites
                .entry(deck_key.to_string())
                .or_default()
                .push(trimmed.to_string());
            true
        }
    }

    /// Moves per-deck card favourites from `from_key` (e.g. `"new"`) to `to_key`
    /// when a newly created deck receives its persistent `deck_id`.
    pub fn migrate_deck_card_favourites(&mut self, from_key: &str, to_key: &str) {
        if from_key == to_key || to_key.trim().is_empty() {
            return;
        }
        let Some(moved) = self.deck_card_favourites.remove(from_key) else {
            return;
        };
        let target = self
            .deck_card_favourites
            .entry(to_key.to_string())
            .or_default();
        for card in moved {
            if !target
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&card))
            {
                target.push(card);
            }
        }
        if target.is_empty() {
            self.deck_card_favourites.remove(to_key);
        }
    }

    /// Removes all per-deck card favourites stored for `deck_key`.
    pub fn remove_deck_card_favourites(&mut self, deck_key: &str) {
        self.deck_card_favourites.remove(deck_key);
    }

    /// Returns the play/win statistics for `deck_id`.
    #[must_use]
    pub fn stats_for_deck(&self, deck_id: &str) -> DeckPlayStats {
        self.deck_stats.get(deck_id).copied().unwrap_or_default()
    }

    /// Records the outcome of a finished game played with `deck_id`.
    pub fn record_deck_game(&mut self, deck_id: &str, won: bool) {
        let trimmed = deck_id.trim();
        if trimmed.is_empty() {
            return;
        }
        self.deck_stats
            .entry(trimmed.to_string())
            .or_default()
            .record_game(won);
    }

    /// Returns the saved format variants for `deck_key`.
    #[must_use]
    pub fn variants_for_deck(&self, deck_key: &str) -> &[DeckFormatVariant] {
        self.deck_variants.get(deck_key).map_or(&[], Vec::as_slice)
    }

    /// Saves or updates a format variant (matched by `format` + `label`) for `deck_key`.
    pub fn upsert_deck_variant(&mut self, deck_key: &str, variant: DeckFormatVariant) {
        if deck_key.trim().is_empty() {
            return;
        }
        let list = self.deck_variants.entry(deck_key.to_string()).or_default();
        if let Some(existing) = list.iter_mut().find(|v| {
            let key = baylee_cards::formats::canonical_format;
            key(&v.format).eq_ignore_ascii_case(key(&variant.format))
                && v.label.eq_ignore_ascii_case(&variant.label)
        }) {
            *existing = variant;
        } else {
            list.push(variant);
        }
    }

    /// Removes the variant at `index` for `deck_key`.
    pub fn remove_deck_variant(
        &mut self,
        deck_key: &str,
        index: usize,
    ) -> Option<DeckFormatVariant> {
        let list = self.deck_variants.get_mut(deck_key)?;
        if index >= list.len() {
            return None;
        }
        let removed = list.remove(index);
        if list.is_empty() {
            self.deck_variants.remove(deck_key);
        }
        Some(removed)
    }

    /// Migrates per-deck variants from `from_key` (e.g. `"new"`) to `to_key`
    /// when a newly created deck receives its persistent `deck_id`.
    pub fn migrate_deck_variants(&mut self, from_key: &str, to_key: &str) {
        if from_key == to_key || to_key.trim().is_empty() {
            return;
        }
        let Some(moved) = self.deck_variants.remove(from_key) else {
            return;
        };
        for variant in moved {
            self.capture_deck_variant(to_key, variant);
        }
    }

    /// Whether these are still exactly the defaults, so a client can avoid
    /// writing a row for a player who has changed nothing.
    #[must_use]
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
}

/// Per-deck match statistics stored with the player's account in Baylee Central.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct DeckPlayStats {
    /// Total games played with this deck.
    #[serde(default)]
    pub games_played: u32,
    /// Total games won with this deck.
    #[serde(default)]
    pub wins: u32,
    /// Current consecutive win streak with this deck.
    #[serde(default)]
    pub current_streak: u32,
    /// Best consecutive win streak achieved with this deck.
    #[serde(default)]
    pub best_streak: u32,
}

impl DeckPlayStats {
    /// Win percentage rounded to the nearest integer (`0..=100`), or `None` if unplayed.
    #[must_use]
    pub const fn win_rate_pct(self) -> Option<u32> {
        let num = self
            .wins
            .saturating_mul(100)
            .saturating_add(self.games_played / 2);
        let Some(pct) = num.checked_div(self.games_played) else {
            return None;
        };
        Some(if pct > 100 { 100 } else { pct })
    }

    /// Updates statistics after a finished game.
    pub fn record_game(&mut self, won: bool) {
        self.games_played = self.games_played.saturating_add(1);
        if won {
            self.wins = self.wins.saturating_add(1);
            self.current_streak = self.current_streak.saturating_add(1);
            if self.current_streak > self.best_streak {
                self.best_streak = self.current_streak;
            }
        } else {
            self.current_streak = 0;
        }
    }

    /// Computes the earned gamified achievement frame tier (`0..=11`) from
    /// games played and wins. Cannot be set manually; must be earned by playing
    /// and winning with the deck.
    #[must_use]
    pub const fn rank_tier(self) -> DeckRankTier {
        let g = self.games_played;
        let w = self.wins;
        if g >= 175 && w >= 110 {
            DeckRankTier::Transcendent
        } else if g >= 120 && w >= 75 {
            DeckRankTier::Mythic
        } else if g >= 85 && w >= 50 {
            DeckRankTier::Archmage
        } else if g >= 60 && w >= 35 {
            DeckRankTier::Grandmaster
        } else if g >= 40 && w >= 22 {
            DeckRankTier::Master
        } else if g >= 28 && w >= 15 {
            DeckRankTier::Champion
        } else if g >= 18 && w >= 9 {
            DeckRankTier::Tactician
        } else if g >= 10 && w >= 5 {
            DeckRankTier::Vanguard
        } else if g >= 5 && w >= 2 {
            DeckRankTier::Adept
        } else if g >= 3 && w >= 1 {
            DeckRankTier::Apprentice
        } else if g >= 1 {
            DeckRankTier::Initiate
        } else {
            DeckRankTier::Unranked
        }
    }
}

/// Gamified 12-stage achievement frame tier (`Stufe 0` .. `Stufe 11`) earned by
/// playing and winning games with a deck. Rendered on deck tiles via an
/// animated WGSL shader (`deck_frame.wgsl`) with increasing ornamentation.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum DeckRankTier {
    /// Stufe 0: 0 games played.
    #[default]
    Unranked,
    /// Stufe 1: >= 1 game played.
    Initiate,
    /// Stufe 2: >= 3 games & >= 1 win.
    Apprentice,
    /// Stufe 3: >= 5 games & >= 2 wins.
    Adept,
    /// Stufe 4: >= 10 games & >= 5 wins.
    Vanguard,
    /// Stufe 5: >= 18 games & >= 9 wins.
    Tactician,
    /// Stufe 6: >= 28 games & >= 15 wins.
    Champion,
    /// Stufe 7: >= 40 games & >= 22 wins.
    Master,
    /// Stufe 8: >= 60 games & >= 35 wins.
    Grandmaster,
    /// Stufe 9: >= 85 games & >= 50 wins.
    Archmage,
    /// Stufe 10: >= 120 games & >= 75 wins.
    Mythic,
    /// Stufe 11: >= 175 games & >= 110 wins.
    Transcendent,
}

impl DeckRankTier {
    /// Numeric tier level (`0..=11`).
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::Unranked => 0,
            Self::Initiate => 1,
            Self::Apprentice => 2,
            Self::Adept => 3,
            Self::Vanguard => 4,
            Self::Tactician => 5,
            Self::Champion => 6,
            Self::Master => 7,
            Self::Grandmaster => 8,
            Self::Archmage => 9,
            Self::Mythic => 10,
            Self::Transcendent => 11,
        }
    }

    /// Localized title of this achievement frame tier.
    #[must_use]
    pub fn title(self, lang: crate::i18n::Lang) -> &'static str {
        match self {
            Self::Unranked => Phrase::DeckTierUnranked,
            Self::Initiate => Phrase::DeckTierInitiate,
            Self::Apprentice => Phrase::DeckTierApprentice,
            Self::Adept => Phrase::DeckTierAdept,
            Self::Vanguard => Phrase::DeckTierVanguard,
            Self::Tactician => Phrase::DeckTierTactician,
            Self::Champion => Phrase::DeckTierChampion,
            Self::Master => Phrase::DeckTierMaster,
            Self::Grandmaster => Phrase::DeckTierGrandmaster,
            Self::Archmage => Phrase::DeckTierArchmage,
            Self::Mythic => Phrase::DeckTierMythic,
            Self::Transcendent => Phrase::DeckTierTranscendent,
        }
        .text(lang)
    }

    /// Requirement `(games_played, wins)` for the next tier, if any.
    #[must_use]
    pub const fn next_requirement(self) -> Option<(DeckRankTier, u32, u32)> {
        match self {
            Self::Unranked => Some((Self::Initiate, 1, 0)),
            Self::Initiate => Some((Self::Apprentice, 3, 1)),
            Self::Apprentice => Some((Self::Adept, 5, 2)),
            Self::Adept => Some((Self::Vanguard, 10, 5)),
            Self::Vanguard => Some((Self::Tactician, 18, 9)),
            Self::Tactician => Some((Self::Champion, 28, 15)),
            Self::Champion => Some((Self::Master, 40, 22)),
            Self::Master => Some((Self::Grandmaster, 60, 35)),
            Self::Grandmaster => Some((Self::Archmage, 85, 50)),
            Self::Archmage => Some((Self::Mythic, 120, 75)),
            Self::Mythic => Some((Self::Transcendent, 175, 110)),
            Self::Transcendent => None,
        }
    }

    /// Detailed tooltip describing the current achievement frame and progress
    /// toward the next tier.
    #[must_use]
    pub fn tooltip(self, stats: DeckPlayStats, lang: crate::i18n::Lang) -> String {
        let lvl = self.level().to_string();
        let title = self.title(lang);
        let rate = stats.win_rate_pct().unwrap_or(0).to_string();
        let games = stats.games_played.to_string();
        let wins = stats.wins.to_string();
        match self.next_requirement() {
            Some((next, req_g, req_w)) => Phrase::DeckTierTooltipNext.fill(
                lang,
                &[
                    &lvl,
                    title,
                    &games,
                    &wins,
                    &rate,
                    next.title(lang),
                    &req_g.to_string(),
                    &req_w.to_string(),
                ],
            ),
            None => Phrase::DeckTierTooltipMax.fill(lang, &[&lvl, title, &games, &wins, &rate]),
        }
    }
}

/// A saved format-specific variant of a deck (e.g. Commander vs. Highlander
/// configuration of the same deck, validated against its own format & banlist).
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct DeckFormatVariant {
    /// Human-readable variant label (e.g. `"Highlander"`, `"Commander"`).
    pub label: String,
    /// Wire format key (`"commander"`, `"highlander"`, `"modern"`, etc.).
    pub format: String,
    /// Optional custom banlist id associated with this variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub banlist_id: Option<String>,
    /// Main deck rows (`"1 Card Name"`).
    #[serde(default)]
    pub cards: Vec<String>,
    /// Sideboard rows (`"1 Card Name"`).
    #[serde(default)]
    pub sideboard: Vec<String>,
    /// Commander names (`Vec<String>`).
    #[serde(default)]
    pub commanders: Vec<String>,
}

/// The rail rows, as a settings screen lists them: both sides, in turn order.
#[must_use]
pub fn rail_rows() -> Vec<(RailSide, RailRow)> {
    RailSide::BOTH
        .into_iter()
        .flat_map(|side| RAIL_ROWS.into_iter().map(move |row| (side, row)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_another_setting_keeps_unreadable_values() {
        let stored = serde_json::json!({"sound": {"future": 42}, "defaults_epoch": "later"});
        let mut read = Preferences::from_account(stored.clone());
        read.reduce_motion = true;
        read.adopt_defaults();
        let saved: serde_json::Value = serde_json::from_str(&read.to_json()).unwrap();
        assert_eq!(saved["reduce_motion"], true);
        for key in ["sound", "defaults_epoch"] {
            assert_eq!(saved[key], stored[key], "{key}");
        }
    }

    #[test]
    fn an_account_whose_one_value_does_not_read_keeps_all_the_others() {
        let mut mine = Preferences {
            reduce_motion: true,
            favourites: vec!["deck".into()],
            ..Preferences::default()
        };
        mine.chat.history_days = 7;
        let mut stored = serde_json::to_value(&mine).unwrap();
        assert_eq!(Preferences::from_account(stored.clone()), mine);
        stored["sound"] = serde_json::json!({"from": "a later client"});
        mine.unreadable
            .insert("sound".into(), stored["sound"].clone());
        let read = Preferences::from_account(stored);
        assert_eq!(read, mine, "only the unreadable value is the default");
        assert_eq!(
            Preferences::from_account(serde_json::Value::Null),
            Preferences::default()
        );
    }

    #[test]
    fn a_key_that_writes_is_told_from_one_that_does_not() {
        for name in ["Space", "KeyE", "Digit1", "Minus", "Numpad1", "Slash"] {
            assert!(Chord::key(name).writes(), "{name}");
            assert!(Chord::shift(name).writes(), "shift and {name}");
        }
        for name in ["Enter", "Escape", "Tab", "F6", "F12", "ArrowUp", "PageDown"] {
            assert!(!Chord::key(name).writes(), "{name}");
        }
    }

    #[test]
    fn a_deck_tiers_tooltip_reads_the_same_in_both_languages_after_the_move_to_fluent() {
        use crate::i18n::Lang;
        let stats = DeckPlayStats {
            games_played: 5,
            wins: 3,
            ..DeckPlayStats::default()
        };
        let tier = stats.rank_tier();
        assert_eq!(tier, DeckRankTier::Adept);
        assert_eq!(
            tier.tooltip(stats, Lang::En),
            "Deck Rank Tier 3/11: Bronze Adept\n5 games · 3 wins (60% win rate)\nNext frame (Silver Vanguard): at 10 games & 5 wins"
        );
        assert_eq!(
            tier.tooltip(stats, Lang::De),
            "Deck-Rang Stufe 3/11: Bronze-Adept\n5 Spiele · 3 Siege (60% Siegrate)\nNächster Rahmen (Silber-Vorhut): ab 10 Spielen & 5 Siegen"
        );
        let top = DeckRankTier::Transcendent;
        assert_eq!(
            top.tooltip(stats, Lang::En),
            "Deck Rank Tier 11/11: Aether Eternal (Max Tier!)\n5 games · 3 wins (60% win rate)"
        );
        assert_eq!(
            top.tooltip(stats, Lang::De),
            "Deck-Rang Stufe 11/11: Äther-Ewiger (Höchste Stufe!)\n5 Spiele · 3 Siege (60% Siegrate)"
        );
    }

    #[test]
    fn the_standard_keymap_binds_every_action_exactly_once() {
        let map = Keymap::standard();
        // The friends drawer and the shelf's switches are pointer-first:
        // they ship with a row and no key (the player may bind one).
        let keyless = [
            Action::Friends,
            Action::AutoPassTurns,
            Action::AutoPassStack,
            Action::KeepRevealReady,
        ];
        for action in keyless {
            assert!(map.bindings.contains_key(&action), "{action:?} has no row");
            assert!(map.chords(action).is_empty(), "{action:?} ships with a key");
        }
        for action in Action::ALL.into_iter().filter(|a| !keyless.contains(a)) {
            assert!(
                !map.chords(action).is_empty(),
                "{action:?} has no default binding, so a keyboard player cannot reach it"
            );
        }
        assert!(
            map.conflicts().is_empty(),
            "two actions share a key by default: {:?}",
            map.conflicts()
        );
    }

    #[test]
    fn every_action_is_listed_for_the_settings_screen() {
        // `ALL` is what a rebinding screen iterates; an action missing from
        // it is an action nobody can rebind.
        assert_eq!(
            Action::ALL.len(),
            Action::ALL
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            "ALL lists an action twice"
        );
        let map = Keymap::standard();
        assert_eq!(
            Action::ALL.len(),
            map.bindings.len(),
            "the default keymap and the settings list disagree about what exists"
        );
    }

    #[test]
    fn rebinding_takes_the_key_off_whatever_had_it() {
        let mut map = Keymap::standard();
        let space = Chord::key("Space");
        assert_eq!(map.holder_of(&space), Some(Action::Confirm));
        map.bind(Action::AnswerYes, vec![space.clone()]);
        assert_eq!(map.holder_of(&space), Some(Action::AnswerYes));
        assert!(
            map.chords(Action::Confirm).is_empty(),
            "the old owner must lose it, or the same key does two things"
        );
        assert!(map.conflicts().is_empty());
    }

    #[test]
    fn an_action_can_be_reset_on_its_own() {
        let mut map = Keymap::standard();
        map.bind(Action::Confirm, vec![Chord::key("KeyZ")]);
        map.reset(Action::Confirm);
        assert_eq!(
            map.chords(Action::Confirm),
            Keymap::standard().chords(Action::Confirm)
        );
    }

    #[test]
    fn unbinding_is_allowed_because_a_pointer_can_still_reach_everything() {
        let mut map = Keymap::standard();
        map.bind(Action::ToggleTextView, vec![]);
        assert!(map.chords(Action::ToggleTextView).is_empty());
        assert!(map.conflicts().is_empty());
    }

    #[test]
    fn a_chord_reads_the_way_a_player_would_write_it() {
        assert_eq!(Chord::key("KeyW").display(), "W");
        assert_eq!(Chord::shift("KeyW").display(), "Shift+W");
        assert_eq!(Chord::key("Escape").display(), "Esc");
        assert_eq!(Chord::key("ArrowUp").display(), "↑");
        assert_eq!(Chord::key("PageDown").display(), "PgDn");
        assert_eq!(Chord::key("Digit3").display(), "3");
        assert!(Chord::key("Space").plain());
        assert!(!Chord::shift("Space").plain());
        // The one that was wrong for as long as the function existed: two
        // chords that differ only in a modifier have to *read* differently,
        // and `⇧` is not a character the interface's face can draw.
        assert_ne!(
            Chord::key("KeyW").display(),
            Chord::shift("KeyW").display(),
            "a modifier that renders as nothing makes two bindings one row"
        );
    }

    /// A player who never opened the settings screen gets the swap.
    /// The blob a client actually wrote before any of the migrations below
    /// existed, spelled out rather than derived.
    ///
    /// [`Keymap::legacy`] is built as the current standard minus what has
    /// been added since, which is only the real thing for as long as every
    /// addition remembers to subtract itself there. This constant does not
    /// move, so the day one forgets, `the_shipped_keymap_is_still_recognised`
    /// fails instead of the migration silently matching nobody.
    const SHIPPED_KEYMAP: &str = r#"{"keymap":{
        "primary":[{"key":"Space"}],
        "confirm":[{"key":"Enter"}],
        "cancel":[{"key":"Escape"}],
        "activate-card":[{"key":"KeyE"}],
        "cursor-left":[{"key":"KeyA"}],
        "cursor-right":[{"key":"KeyD"}],
        "cursor-up":[{"key":"KeyW"}],
        "cursor-down":[{"key":"KeyS"}],
        "combat-focus-next":[{"key":"KeyC"}],
        "combat-focus-prev":[{"key":"KeyC","shift":true}],
        "combat-none":[{"key":"KeyO"}],
        "next-phase":[{"key":"Tab"}],
        "next-turn":[{"key":"Tab","shift":true}],
        "toggle-overlay":[{"key":"KeyX"}],
        "toggle-text-view":[{"key":"KeyT"}],
        "mulligan-keep":[{"key":"KeyK"}],
        "mulligan-take":[{"key":"KeyB"}],
        "answer-yes":[{"key":"KeyY"}],
        "answer-no":[{"key":"KeyN"}],
        "number-up":[{"key":"ArrowUp"},{"key":"ArrowRight"}],
        "number-down":[{"key":"ArrowDown"},{"key":"ArrowLeft"}],
        "rail-up":[{"key":"KeyW","shift":true}],
        "rail-down":[{"key":"KeyS","shift":true}],
        "focus-next-seat":[{"key":"KeyF"}],
        "focus-home":[{"key":"KeyH"}]
    }}"#;

    #[test]
    fn the_shipped_keymap_is_still_recognised() {
        assert_eq!(
            serde_json::from_str::<Preferences>(SHIPPED_KEYMAP)
                .expect("the literal blob parses")
                .keymap,
            Keymap::legacy(),
            "`Keymap::legacy` has drifted from the map this client shipped: \
             an action was added to `standard()` without being removed there, \
             so no real player's keymap will be migrated any more"
        );
        assert_eq!(
            Preferences::from_json(SHIPPED_KEYMAP).keymap,
            Keymap::standard()
        );
    }

    #[test]
    fn an_untouched_keymap_is_brought_up_to_the_current_standard() {
        let stored = Preferences {
            keymap: Keymap::legacy(),
            ..Preferences::default()
        };
        let read = Preferences::from_json(&stored.to_json());
        assert_eq!(read.keymap, Keymap::standard());
        assert_eq!(read.keymap.chords(Action::Confirm), &[Chord::key("Space")]);
        assert_eq!(read.keymap.chords(Action::Primary), &[Chord::key("Enter")]);
        assert_eq!(
            read.keymap.chords(Action::ToggleBrowser),
            &[Chord::key("KeyG")],
            "an action added after the blob was stored has no key at all"
        );
    }

    /// And a player who changed *anything* keeps every row they had, including
    /// the two the swap is about — overwriting half of somebody's keymap
    /// because the other half looked untouched is the failure mode here.
    #[test]
    fn a_customised_keymap_keeps_every_row_it_had() {
        let mut keymap = Keymap::legacy();
        keymap.bind(Action::CombatNone, vec![Chord::key("KeyZ")]);
        let stored = Preferences {
            keymap: keymap.clone(),
            ..Preferences::default()
        };
        let read = Preferences::from_json(&stored.to_json());
        for action in Action::ALL {
            if !keymap.chords(action).is_empty() {
                assert_eq!(
                    read.keymap.chords(action),
                    keymap.chords(action),
                    "{action:?}"
                );
            }
        }
        assert_eq!(read.keymap.chords(Action::Primary), &[Chord::key("Space")]);
    }

    /// An action added after a keymap was saved gets its key, and nothing the
    /// player bound is taken for it. Measured on this client's own keymap,
    /// saved before `⇧E` existed: it had no row for it, so the key did
    /// nothing at all.
    #[test]
    fn an_action_added_later_gets_its_key_where_the_key_is_free() {
        let mut before = Keymap::standard();
        before.bindings.remove(&Action::ActivateGroup);
        before.bind(Action::CombatNone, vec![Chord::key("KeyZ")]);
        let read = before.clone().migrated();
        assert_eq!(read.chords(Action::ActivateGroup), &[Chord::shift("KeyE")]);
        assert_eq!(read.chords(Action::CombatNone), &[Chord::key("KeyZ")]);

        // The player gave ⇧E to something else: it stays theirs, and the new
        // action waits without a key rather than taking it.
        let mut taken = before.clone();
        taken.bind(Action::Confirm, vec![Chord::shift("KeyE")]);
        let read = taken.clone().migrated();
        assert_eq!(read.chords(Action::Confirm), &[Chord::shift("KeyE")]);
        assert!(read.chords(Action::ActivateGroup).is_empty());
        assert_eq!(read.holder_of(&Chord::shift("KeyE")), Some(Action::Confirm));

        // And an action the player unbound is a row with no chords, which
        // is theirs too.
        let mut unbound = Keymap::standard();
        unbound.bind(Action::ActivateGroup, vec![]);
        assert!(unbound.migrated().chords(Action::ActivateGroup).is_empty());
    }

    /// Reading twice must not do anything the second time.
    #[test]
    fn the_migration_leaves_a_current_keymap_alone() {
        assert_eq!(Keymap::standard().migrated(), Keymap::standard());
        let blob = Preferences::default().to_json();
        assert_eq!(Preferences::from_json(&blob), Preferences::default());
    }

    #[test]
    fn preferences_survive_a_round_trip_through_the_gateway() {
        let mut prefs = Preferences::default();
        prefs
            .keymap
            .bind(Action::Confirm, vec![Chord::shift("KeyP")]);
        prefs.orders.toggle(RailSide::Theirs, RailRow::Upkeep);
        prefs.auto.pass_when_nothing_to_do = true;
        let stored = prefs.to_json();
        assert_eq!(Preferences::from_json(&stored), prefs);
        // And the same value serialises the same way twice, so a client can
        // tell "unchanged" from "changed" by comparing the bytes.
        assert_eq!(stored, Preferences::from_json(&stored).to_json());
    }

    #[test]
    fn nonsense_from_the_store_gives_a_working_client_rather_than_no_client() {
        let prefs = Preferences::from_json("{\"keymap\": 7, not json at all");
        assert!(prefs.is_default());
        assert_eq!(prefs.keymap.chords(Action::Confirm), &[Chord::key("Space")]);
    }

    /// A row naming an action this client does not have costs that row, and
    /// nothing else.
    ///
    /// The derived reader refused the whole map, and `from_json` answers a
    /// refusal by throwing the file away — so removing one action (or reading
    /// a blob written by a newer client that has one more) silently reset
    /// every key the player had ever bound. Both directions are exercised
    /// here, because they are the same bug seen from either end of an
    /// upgrade.
    #[test]
    fn an_action_this_client_does_not_have_costs_one_row_and_not_the_map() {
        let stored = r#"{"keymap":{
            "confirm":[{"key":"KeyQ"}],
            "toggle-overlay":[{"key":"KeyX"}],
            "summon-a-dragon":[{"key":"KeyZ"}]
        }}"#;
        let prefs = Preferences::from_json(stored);
        assert_eq!(
            prefs.keymap.chords(Action::Confirm),
            &[Chord::key("KeyQ")],
            "the player's own binding was thrown away with the row beside it"
        );
        // A row the blob never had is filled in, which is not the same as
        // the map being thrown away: the player's `KeyQ` above still stands.
        assert_eq!(
            prefs.keymap.chords(Action::Cancel),
            Keymap::standard().chords(Action::Cancel)
        );
    }

    /// What a fresh account answers for its player is the owner's own
    /// automation, as his account stored it on the live server on
    /// 12.11.2026: the blob below is that account's `auto`, value for value.
    #[test]
    fn a_fresh_account_starts_on_the_owners_own_automation() {
        const LIVE: &str = r#"{"skip_empty_blocks": true, "skip_empty_attacks": true,
            "skip_opponent_turns": false, "pass_when_nothing_to_do": false}"#;
        let live: AutoRules = serde_json::from_str(LIVE).expect("the stored rules read");
        assert_eq!(AutoRules::default(), live);
    }

    /// The open betas' start overwrites an existing account's stops and
    /// automation, once: a second reading, on this device or the player's
    /// next, finds the mark and changes nothing, and what the player set
    /// after the round is theirs.
    #[test]
    fn an_account_takes_a_round_of_defaults_once() {
        use crate::automation::RailPreset;
        // An account from before the rounds: its own stops and automation,
        // other preferences beside them, a newer client's key, and no mark.
        let mut before = Preferences::default();
        before.orders.set_to(RailPreset::EveryStep);
        before.auto.skip_opponent_turns = true;
        before.reduce_motion = true;
        before.favourites = vec!["a-deck".to_string()];
        let mut stored: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&with_unknown(&before, r#""watchlist":["a","b"]"#))
                .expect("an object");
        assert!(stored.remove("defaults_epoch").is_some());

        let mut account = Preferences::from_json(&serde_json::Value::Object(stored).to_string());
        assert_eq!(
            account.defaults_epoch, 0,
            "a blob with no mark has taken none"
        );
        assert!(account.adopt_defaults());
        assert_eq!(account.orders, PhaseOrders::default());
        assert_eq!(account.auto, AutoRules::default());
        assert_eq!(account.defaults_epoch, DEFAULTS_EPOCH);
        // Nothing else moved.
        assert!(account.reduce_motion);
        assert_eq!(account.favourites, before.favourites);
        assert_eq!(account.keymap, before.keymap);
        assert_eq!(
            account.rest.get("watchlist"),
            Some(&serde_json::json!(["a", "b"]))
        );

        // The player's own again from here: a stop they change stays changed
        // when the next device reads what this one stored.
        account.orders.toggle(RailSide::Mine, RailRow::Upkeep);
        account.auto.skip_opponent_turns = true;
        let mut next = Preferences::from_json(&account.to_json());
        assert!(!next.adopt_defaults(), "the round was taken twice");
        assert_eq!(next, account);
    }

    /// A newer client's later round is not this client's to take back.
    #[test]
    fn a_later_round_is_left_alone() {
        use crate::automation::RailPreset;
        let mut newer = Preferences {
            defaults_epoch: DEFAULTS_EPOCH + 1,
            ..Preferences::default()
        };
        newer.orders.set_to(RailPreset::EveryStep);
        let before = newer.clone();
        assert!(!newer.adopt_defaults());
        assert_eq!(newer, before);
        assert_eq!(
            Preferences::from_json(&newer.to_json()).defaults_epoch,
            DEFAULTS_EPOCH + 1
        );
    }

    #[test]
    fn a_blob_from_an_older_client_keeps_what_it_knew_and_defaults_the_rest() {
        // Forward compatibility is the whole reason every field is
        // `#[serde(default)]`: a player mid-upgrade must not lose their keys.
        let prefs = Preferences::from_json("{\"auto\":{\"pass_when_nothing_to_do\":true}}");
        assert!(prefs.auto.pass_when_nothing_to_do);
        assert_eq!(prefs.keymap, Keymap::standard(), "the keymap fell back");
    }

    /// A settings blob written before there was sound opens a *loud* client.
    ///
    /// The `Loudness` doc promises exactly this and nothing tested it. It is
    /// the way round it has to be — a player who has been here longest would
    /// otherwise be the one the feature looks broken to — and it is one word
    /// away from the opposite, because `Off` is a variant like any other and
    /// `#[derive(Default)]` takes whichever one carries the attribute.
    #[test]
    fn a_blob_from_before_there_was_sound_opens_a_client_that_can_be_heard() {
        assert_eq!(
            Preferences::from_json("{}").sound,
            crate::cue::Loudness::Full
        );
        let prefs = Preferences {
            sound: crate::cue::Loudness::Off,
            ..Preferences::default()
        };
        assert_eq!(
            Preferences::from_json(&prefs.to_json()).sound,
            crate::cue::Loudness::Off,
            "the silence did not survive"
        );
    }

    /// A blob written before a field existed must lose only that field.
    ///
    /// The obvious version of this test — `from_json("{}")` gives the default
    /// — cannot fail, and that is exactly the trap. `from_json` answers an
    /// unreadable blob with `Default::default()`, so a struct that had *lost*
    /// `#[serde(default)]` would still pass it: a parse failure and a
    /// per-field default look identical from `{}`. The blob here therefore
    /// carries a **non-default sibling**, and the assertion is that the
    /// sibling survived beside the missing field. That is the `toggle-overlay`
    /// incident in one test — one unknown row, every preference gone.
    #[test]
    fn a_blob_from_before_the_air_had_weather_in_it_keeps_everything_else() {
        let stored = r#"{"sound":"off","sky":"night"}"#;
        let prefs = Preferences::from_json(stored);
        assert_eq!(prefs.atmosphere, crate::atmosphere::Atmosphere::Soft);
        assert_eq!(
            prefs.sound,
            crate::cue::Loudness::Off,
            "a missing field took the whole blob with it"
        );
        assert_eq!(prefs.sky, crate::sky::SkyMode::Night);
    }

    /// A canonical document with these unknown entries appended, as the
    /// writer orders them: the known fields first, then the rest by key.
    fn with_unknown(prefs: &Preferences, unknown: &str) -> String {
        let known = prefs.to_json();
        let open = known.strip_suffix('}').expect("an object");
        format!("{open},{unknown}}}")
    }

    /// The whole of M4-7's client half in one blob: a newer client's key
    /// this one has never heard of, and a known key in a shape this one
    /// cannot read. The unknown key comes back out byte for byte; the bad
    /// one, and only the bad one, is its default; a non-default sibling of
    /// each survives (a test that only read `{}` could not fail).
    #[test]
    fn an_unknown_key_rides_through_and_a_bad_one_costs_only_itself() {
        let unknown = r#""pinned":{"search":[{"key":"KeyF","meta":true}],"zoom":[]}"#;
        let stored = format!(
            r#"{{"sound":{{"level":3}},"sky":"night","auto":{{"pass_when_nothing_to_do":false}},{unknown}}}"#
        );
        let prefs = Preferences::from_json(&stored);
        assert_eq!(
            prefs.sound,
            crate::cue::Loudness::Full,
            "the unreadable field did not fall back"
        );
        assert_eq!(
            prefs.sky,
            crate::sky::SkyMode::Night,
            "a bad sibling cost a good field"
        );
        assert!(
            !prefs.auto.pass_when_nothing_to_do,
            "a bad sibling cost the automation"
        );
        assert!(prefs.rest.contains_key("pinned"), "{:?}", prefs.rest);
        assert!(
            prefs.to_json().contains(unknown),
            "the unknown key did not come back as it came: {}",
            prefs.to_json()
        );
    }

    /// `to_json(from_json(b)) == b` for every document in the writer's own
    /// form, unknown keys included: saving what was read writes what was
    /// stored, so two clients that disagree about which keys exist do not
    /// rewrite each other's bytes.
    #[test]
    fn a_stored_document_reads_and_writes_back_byte_for_byte() {
        let mut changed = Preferences {
            sky: crate::sky::SkyMode::Night,
            sound: crate::cue::Loudness::Half,
            reduce_motion: true,
            ..Preferences::default()
        };
        changed.auto.pass_when_nothing_to_do = false;
        changed
            .keymap
            .bind(Action::Confirm, vec![Chord::key("KeyQ")]);
        changed
            .shell_keys
            .take(
                crate::shellkeys::ShellAction::CreateTable,
                crate::shellkeys::ShellChord::ch("t"),
            )
            .expect("t is not a fixed key");
        let fixtures = [
            Preferences::default().to_json(),
            changed.to_json(),
            with_unknown(&Preferences::default(), r#""watchlist":["a","b"]"#),
            with_unknown(
                &changed,
                r#""a_newer_key":1.25,"graphics":{"msaa":4,"preset":"high"},"pinned":{}"#,
            ),
        ];
        for stored in fixtures {
            assert_eq!(Preferences::from_json(&stored).to_json(), stored);
        }
    }

    /// The shell's keymap is stored with the account beside the table's,
    /// always — a reset to the standard map must reach the gateway, whose
    /// per-key merge keeps a key that is left out — and a shell rebind
    /// leaves the table's keymap byte for byte as it was (`docs/client/shell.md`).
    #[test]
    fn the_shell_keys_ride_with_the_account_and_leave_the_table_keys_alone() {
        use crate::shellkeys::{ShellAction, ShellChord};
        let plain = Preferences::default();
        assert!(
            plain.to_json().contains(r#""shell_keys":{"go-play":"#),
            "a standard shell map was left out, so a reset would not reach the gateway: {}",
            plain.to_json()
        );
        let mut rebound = plain.clone();
        rebound
            .shell_keys
            .take(ShellAction::NewDeck, ShellChord::ch("+"))
            .expect("+ is not fixed");
        let stored = rebound.to_json();
        assert!(stored.contains(r#""shell_keys":{"#), "{stored}");
        let read = Preferences::from_json(&stored);
        assert_eq!(read.shell_keys, rebound.shell_keys);
        assert_eq!(
            serde_json::to_string(&read.keymap).expect("serialises"),
            serde_json::to_string(&plain.keymap).expect("serialises"),
            "a shell rebind touched the table's keymap"
        );
        // A newer client's action this one does not know is dropped, the
        // rest of the stored map kept.
        let newer = r#"{"shell_keys":{"new-deck":[{"char":"+"}],"teleport":[{"char":"t"}]}}"#;
        let read = Preferences::from_json(newer);
        assert_eq!(
            read.shell_keys.chords(ShellAction::NewDeck),
            [ShellChord::ch("+")]
        );
    }

    /// Text that is not an object at all is the one case that still falls
    /// back whole, and it falls back to a working client.
    #[test]
    fn a_document_that_is_not_an_object_falls_back_whole() {
        for text in ["[1,2]", "7", "\"keys\"", ""] {
            assert!(Preferences::from_json(text).is_default(), "{text}");
        }
    }

    #[test]
    fn every_real_decision_the_client_could_answer_for_you_starts_switched_off() {
        let auto = AutoRules::default();
        assert!(!auto.skip_opponent_turns);
        assert!(auto.skip_empty_attacks);
        assert!(auto.skip_empty_blocks);
        assert!(Preferences::default().is_default());
    }

    #[test]
    fn a_switch_set_against_its_default_survives_a_round_trip() {
        // The way that could go wrong is the one against the default: a
        // field omitted from the blob comes back as the default, so a
        // setting that was not written out would silently come back as it
        // started. `AutoRules` skips no fields, and this is what says so,
        // for each switch and whichever way its default lies.
        for rule in AutoRule::ALL {
            let mut prefs = Preferences::default();
            rule.toggle(&mut prefs.auto);
            let back = Preferences::from_json(&prefs.to_json());
            assert_eq!(
                rule.get(&back.auto),
                !rule.get(&AutoRules::default()),
                "{rule:?} came back as it started"
            );
        }
    }

    #[test]
    fn every_automation_switch_reads_and_writes_its_own_field() {
        // Four near-identical booleans is exactly the shape where a copied
        // arm reads one field and writes another, and nothing ever notices.
        for rule in AutoRule::ALL {
            let mut rules = AutoRules::default();
            // Against the default's own value rather than against `false`:
            // one of the four starts on, and a test that hard-codes which is
            // a test about the defaults wearing the name of one about wiring.
            let was = rule.get(&rules);
            rule.toggle(&mut rules);
            assert_eq!(rule.get(&rules), !was, "{rule:?} did not flip");
            for other in AutoRule::ALL {
                if other != rule {
                    assert_eq!(
                        other.get(&rules),
                        other.get(&AutoRules::default()),
                        "{rule:?} also flipped {other:?}"
                    );
                }
            }
            rule.toggle(&mut rules);
            assert_eq!(rules, AutoRules::default(), "{rule:?} did not flip back");
        }
    }

    #[test]
    fn the_settings_screen_can_list_both_rails_in_turn_order() {
        let rows = rail_rows();
        assert_eq!(rows.len(), RAIL_ROWS.len() * 2);
        // Opponents on top, you at the bottom — the order the rail is drawn in.
        assert_eq!(rows[0], (RailSide::Theirs, RailRow::Untap));
        assert_eq!(rows[RAIL_ROWS.len()], (RailSide::Mine, RailRow::Untap));
    }

    /// The favourites ride with the account (S-11), empty included, and a
    /// malformed list costs that list and nothing else.
    #[test]
    fn favourites_round_trip_and_a_bad_list_costs_only_itself() {
        let mut prefs = Preferences::default();
        assert!(
            prefs.to_json().contains(r#""favourites":[]"#),
            "always written"
        );
        prefs.toggle_favourite("d1");
        prefs.toggle_favourite("d2");
        prefs.toggle_favourite("d1");
        assert_eq!(prefs.favourites, vec!["d2".to_string()]);
        let read = Preferences::from_json(&prefs.to_json());
        assert!(read.favourite("d2") && !read.favourite("d1"));
        let bad = r#"{"favourites":"d2","reduce_motion":true}"#;
        let read = Preferences::from_json(bad);
        assert!(read.favourites.is_empty());
        assert!(read.reduce_motion, "the other field survives");
    }

    /// The chat's four actions (the beta.8 chat window): where they sit,
    /// what they are bound to, and that the settings list names them.
    #[test]
    fn the_chat_actions_are_listed_grouped_and_bound_as_the_design_says() {
        assert_eq!(Action::ALL.len(), 61);
        let chat = [
            Action::ChatCommand,
            Action::ChatReply,
            Action::ChatOpen,
            Action::Friends,
        ];
        for action in chat {
            assert!(Action::ALL.contains(&action), "{action:?} is not listed");
            assert_eq!(action.group(), Phrase::GroupChat, "{action:?}");
        }
        let in_chat: Vec<Action> = Action::ALL
            .into_iter()
            .filter(|a| a.group() == Phrase::GroupChat)
            .collect();
        assert_eq!(
            in_chat.len(),
            chat.len(),
            "no other action sits in the chat group"
        );

        let map = Keymap::standard();
        assert_eq!(map.chords(Action::ChatCommand), &[Chord::key("Slash")]);
        assert_eq!(map.chords(Action::ChatReply), &[Chord::key("KeyR")]);
        let send = &map.chords(Action::ChatOpen)[0];
        assert_eq!(send.key, "Enter");
        // The platform's own "send" chord: Cmd on a Mac, Ctrl elsewhere,
        // never both and never shift or alt.
        assert_eq!(send.meta, cfg!(target_os = "macos"));
        assert_eq!(send.ctrl, !cfg!(target_os = "macos"));
        assert!(!send.shift && !send.alt);
        assert_eq!(map.chords(Action::ChatOpen).len(), 1);
        assert!(
            map.chords(Action::Friends).is_empty(),
            "the friends drawer ships without a key, but with a row"
        );
        assert!(map.bindings.contains_key(&Action::Friends));
        assert!(
            map.conflicts().is_empty(),
            "a chat key shadows another action: {:?}",
            map.conflicts()
        );
        assert_ne!(
            map.chords(Action::ChatOpen)[0],
            *map.chords(Action::Confirm).first().unwrap(),
            "plain Enter stays the table's"
        );
    }

    /// The shelf's two switches came with a row each and no key. A keymap
    /// saved before them reads as it was, and one the player gives a key
    /// keeps it.
    #[test]
    fn a_keymap_from_before_the_shelf_switches_reads_as_it_was() {
        let rows = [AutoRule::SkipOpponentTurns, AutoRule::PassStack]
            .map(|rule| rule.action().expect("a switch on the shelf has a row"));
        assert_eq!(rows, [Action::AutoPassTurns, Action::AutoPassStack]);
        for action in rows {
            assert_eq!(action.group(), Phrase::GroupPhases, "{action:?}");
        }
        let mut before = Keymap::standard();
        before.bindings.retain(|action, _| !rows.contains(action));
        before.bind(Action::ToggleLog, vec![Chord::key("KeyO")]);
        let stored = |keymap: &Keymap| {
            Preferences::from_json(
                &Preferences {
                    keymap: keymap.clone(),
                    ..Preferences::default()
                }
                .to_json(),
            )
            .keymap
        };
        let read = stored(&before);
        assert_eq!(read, before);
        for action in rows {
            assert!(read.chords(action).is_empty(), "{action:?} took a key");
        }
        let mut own = read;
        own.bind(Action::AutoPassStack, vec![Chord::key("KeyY")]);
        assert_eq!(
            stored(&own).chords(Action::AutoPassStack),
            &[Chord::key("KeyY")]
        );
    }

    /// The map that shipped has none of the chat rows, so an untouched one
    /// migrates to the standard, chat keys included; a customised one keeps
    /// its rows, gains the chat keys where they are free and loses nothing.
    #[test]
    fn a_keymap_from_before_the_chat_gains_its_keys_only_where_they_are_free() {
        let legacy = Keymap::legacy();
        for action in [
            Action::ChatCommand,
            Action::ChatReply,
            Action::ChatOpen,
            Action::Friends,
        ] {
            assert!(!legacy.bindings.contains_key(&action), "{action:?}");
        }
        let untouched = Preferences::from_json(
            &Preferences {
                keymap: legacy.clone(),
                ..Preferences::default()
            }
            .to_json(),
        );
        assert_eq!(untouched.keymap, Keymap::standard());
        assert_eq!(
            untouched.keymap.chords(Action::ChatCommand),
            &[Chord::key("Slash")]
        );

        let mut own = legacy;
        own.bind(Action::CombatNone, vec![Chord::key("KeyZ")]);
        own.bind(Action::AnswerYes, vec![Chord::key("KeyR")]);
        let read = Preferences::from_json(
            &Preferences {
                keymap: own,
                ..Preferences::default()
            }
            .to_json(),
        )
        .keymap;
        assert_eq!(read.chords(Action::CombatNone), &[Chord::key("KeyZ")]);
        assert_eq!(read.chords(Action::AnswerYes), &[Chord::key("KeyR")]);
        assert_eq!(read.chords(Action::ChatCommand), &[Chord::key("Slash")]);
        assert!(
            read.chords(Action::ChatReply).is_empty(),
            "R is the player's now; the new action waits without a key"
        );
        assert_eq!(
            read.chords(Action::ChatOpen),
            Keymap::standard().chords(Action::ChatOpen)
        );
        assert!(read.conflicts().is_empty());
    }

    /// The chat settings ride in a top-level key of their own.
    #[test]
    fn a_blob_from_before_the_chat_loads_with_the_default_chat_settings() {
        let read = Preferences::from_json(r#"{"reduce_motion":true}"#);
        assert!(read.reduce_motion);
        assert_eq!(read.chat, crate::social::ChatPrefs::default());
        assert_eq!(read.chat.tabs, crate::social::TabFilter::standard_set());
    }

    #[test]
    fn chat_settings_round_trip_and_a_bad_chat_value_costs_only_the_chat() {
        let mut prefs = Preferences::default();
        prefs.chat.history_days = 365;
        prefs.chat.set_filter(
            crate::social::ChatTab::Log,
            crate::social::TabFilter::nothing(),
        );
        prefs.favourites.push("d1".to_string());
        let read = Preferences::from_json(&prefs.to_json());
        assert_eq!(read.chat, prefs.chat);
        assert_eq!(read, prefs);

        let bad = r#"{"chat":"loud","reduce_motion":true,"favourites":["d1"]}"#;
        let read = Preferences::from_json(bad);
        assert_eq!(read.chat, crate::social::ChatPrefs::default());
        assert!(read.reduce_motion, "the other fields survive");
        assert_eq!(read.favourites, ["d1".to_string()]);
        let bad_inside = r#"{"chat":{"history_days":"many"},"reduce_motion":true}"#;
        let read = Preferences::from_json(bad_inside);
        assert_eq!(read.chat, crate::social::ChatPrefs::default());
        assert!(read.reduce_motion);
    }

    #[test]
    fn card_favourites_and_per_deck_card_favourites_round_trip_and_migrate() {
        let mut prefs = Preferences::default();
        assert!(!prefs.card_favourite("Lightning Bolt"));
        assert!(prefs.toggle_card_favourite("Lightning Bolt"));
        assert!(prefs.card_favourite("Lightning Bolt"));

        assert!(!prefs.deck_card_favourite("new", "Counterspell"));
        assert!(prefs.toggle_deck_card_favourite("new", "Counterspell"));
        assert!(prefs.deck_card_favourite("new", "Counterspell"));
        prefs.migrate_deck_card_favourites("new", "deck-42");
        assert!(!prefs.deck_card_favourite("new", "Counterspell"));
        assert!(prefs.deck_card_favourite("deck-42", "Counterspell"));

        let round_tripped = Preferences::from_json(&prefs.to_json());
        assert_eq!(round_tripped, prefs);
        assert!(round_tripped.card_favourite("Lightning Bolt"));
        assert!(round_tripped.deck_card_favourite("deck-42", "Counterspell"));
    }
}
