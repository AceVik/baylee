//! What the interface around the table tells the table.
//!
//! The table's half of the renderer (`hud`, `input`, the shell kit's walker)
//! does not know the lobby, the chat or the report form; what it needs of
//! them is written here by that interface (`lobby::outside`), in
//! [`TellTheTable`], which runs after the systems that change it (the chat's
//! keys open the composer there) and before every reader here. A key that
//! opens the chat's composer is therefore held from the table on the frame
//! it is pressed, as it was when the table read the chat's own state.

use bevy::prelude::*;

/// Who besides the table holds the keyboard this frame.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
#[allow(clippy::struct_excessive_bools)] // independent claims, any of them at once
pub struct OuterKeys {
    /// One of the chat's boxes has the caret, or let go of it this frame.
    pub chat: bool,
    /// A message box owns the controller as well as the keys.
    pub composer: Option<baylee_client_core::padmap::MessageBox>,
    /// The keyboard cursor stands on the chat's own buttons or its list of
    /// older tables: the chat's as much as its boxes are, but `Enter` and
    /// `Space` press what the cursor stands on.
    pub chat_buttons: bool,
    /// The report form is up.
    pub report: bool,
    /// The Ranked profile page holds the keys.
    pub profile: bool,
    /// Another account page holds them: the deck's appearance, the Advent
    /// book, the invitations.
    pub account: bool,
    /// The settings stand over the table (`lobby::table_settings`): their
    /// search, their rebinding rows and their `Esc` are theirs.
    pub settings_over_table: bool,
}

impl OuterKeys {
    /// Whether the table's own keys are held: the profile page, the report
    /// form, the chat or the settings over the table has them.
    #[must_use]
    pub fn hold_the_table(self) -> bool {
        self.profile || self.report || self.chat || self.chat_buttons || self.settings_over_table
    }

    /// Whether a foreground page of the shell holds the keyboard: the chat,
    /// or any account page.
    #[must_use]
    pub fn hold_the_shell(self) -> bool {
        self.chat || self.chat_buttons || self.profile || self.account
    }
}

/// What the chat tells the table's tray.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct ChatNews {
    /// A social session exists: the chat's door is drawn.
    pub door: bool,
    /// The chat window is open and not minimised.
    pub lit: bool,
    /// Unread lines across every tab.
    pub unread: u32,
    /// One of them is urgent (a whisper or a mention).
    pub urgent: bool,
}

/// What stands behind the table.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
#[allow(clippy::struct_excessive_bools)] // independent facts about what stands behind
pub struct Behind {
    /// A lobby stands behind the table, to draw the settings over it: a
    /// client seated straight into its game has none.
    pub lobby: bool,
    /// The table is a duel of the Tower run the lobby is on
    /// (`lobby::echoes::current`): leaving it pauses the run for a rejoin.
    pub tower_run: bool,
    /// The lobby's entrance is moving the screen under the pointer
    /// (`lobby::entrance`): the wheel holds still meanwhile.
    pub entrance: bool,
    /// The table is a local Advent puzzle (`advent_duel`), whose own overlay
    /// says how it ended instead of the finish screen.
    pub advent_puzzle: bool,
    /// Who goes first was given with the game and not left to chance: a
    /// puzzle, a duel of a Tower run, a day's or a week's challenge.
    pub starter_given: bool,
}

/// Where the interface around the table writes [`OuterKeys`], [`ChatNews`]
/// and [`Behind`]; every reader here runs after it.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TellTheTable;

/// Makes the resources, so the table reads "nothing outside" until the
/// interface around it says otherwise.
pub fn install(app: &mut App) {
    app.init_resource::<OuterKeys>()
        .init_resource::<ChatNews>()
        .init_resource::<Behind>();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table's keys and the shell's are held by different pages: an
    /// account page holds the shell's walker but leaves the table alone, the
    /// report form the other way round.
    #[test]
    fn each_claim_holds_what_it_covers() {
        let none = OuterKeys::default();
        assert!(!none.hold_the_table() && !none.hold_the_shell());
        let chat = OuterKeys { chat: true, ..none };
        assert!(chat.hold_the_table() && chat.hold_the_shell());
        let buttons = OuterKeys {
            chat_buttons: true,
            ..none
        };
        assert!(buttons.hold_the_table() && buttons.hold_the_shell());
        let account = OuterKeys {
            account: true,
            ..none
        };
        assert!(!account.hold_the_table() && account.hold_the_shell());
        let report = OuterKeys {
            report: true,
            ..none
        };
        assert!(report.hold_the_table() && !report.hold_the_shell());
        let over = OuterKeys {
            settings_over_table: true,
            ..none
        };
        assert!(over.hold_the_table() && !over.hold_the_shell());
    }
}
