//! A followed table as an administrator of its gateway sees it
//! (`docs/protocol/watching.md` §"What the administrator sees"): what the
//! duel does with the hidden cards its host brings.
//!
//! They stay in [`Duel::administrator`] and never enter [`Duel::view`]: what
//! draws the table draws what a spectator sees. Only the administrator's
//! card displays and seat bars also read the separate view.

use crate::Duel;
use crate::hud::MenuAction;
use baylee_client_core::administrator::{Administrator, Told};
use baylee_core::ids::ObjectId;
use baylee_view::HiddenCard;

impl Duel {
    /// Takes in what the followed game's socket brought at `now`, the
    /// client's clock in seconds. Answers whether pictures can be looked up
    /// that could not be before.
    pub(crate) fn hear_hidden(&mut self, told: Told, now: f64) -> bool {
        self.administrator.get_or_insert_default().hear(told, now);
        self.lend_the_browser();
        self.lend_the_prints()
    }

    /// Puts the hidden cards' printings into this client's own copy of the
    /// print table, where the picture of any card is looked up.
    fn lend_the_prints(&mut self) -> bool {
        let (Some(administrator), Some(statics)) = (&self.administrator, &mut self.statics) else {
            return false;
        };
        let lent = administrator.lend_prints(statics);
        if lent {
            self.participant_names.refresh(statics);
        }
        lent
    }

    fn lend_the_browser(&mut self) {
        let shown = self.administrator.as_ref().and_then(Administrator::shown);
        self.browser.show_hidden(shown);
    }

    /// Whether this is a followed table that its administrator looks at as one,
    /// and not as a spectator: with the names, the ranks and what each seat
    /// wears, as its players see it. It does not hang on the hidden cards, which
    /// the gateway's operator may keep back.
    #[must_use]
    pub fn sees_as_administrator(&self) -> bool {
        self.replay.is_none()
            && self
                .administrator
                .as_ref()
                .is_some_and(|administrator| !administrator.as_spectator())
    }

    /// The switch in the administrator's mark: the table as a spectator sees
    /// it, and back. It is this client's own, and nobody is told. Answers
    /// whether there is one to throw.
    pub(crate) fn see_as_a_spectator(&mut self) -> bool {
        let Some(administrator) = self.administrator.as_mut().filter(|a| a.has_cards()) else {
            return false;
        };
        administrator.switch();
        self.participant_names.look_again();
        self.lend_the_browser();
        true
    }

    /// A press on one of the administrator's own controls: the switch, or a
    /// pile's button, which shuts what it opened.
    pub(crate) fn administrators_click(&mut self, action: MenuAction) {
        match action {
            MenuAction::AsASpectator => {
                self.see_as_a_spectator();
            }
            MenuAction::OpenHidden(zone) => {
                if self.browser.is_open() && self.browser.ticked().iter().eq([&zone]) {
                    self.browser.close();
                } else {
                    self.browser.open_hidden(zone);
                }
            }
            _ => {}
        }
    }

    /// The hidden card `id`, where an administrator is shown it.
    #[must_use]
    pub fn hidden_card(&self, id: ObjectId) -> Option<&HiddenCard> {
        self.administrator.as_ref()?.card(id)
    }

    /// Whether the hands of every seat stand at the bottom of the window.
    #[must_use]
    pub fn shows_every_hand(&self) -> bool {
        self.ending().is_none()
            && self
                .administrator
                .as_ref()
                .is_some_and(|administrator| administrator.shown().is_some())
    }
}
