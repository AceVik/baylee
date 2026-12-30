use super::{CardIdentity, PlayerId, Reveals};

/// Local controls shared by every input device.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    /// Next or previous reveal.
    Page(bool),
    /// Dismiss all waiting reveals.
    Finish,
    /// Open the notebook, optionally on the hand.
    Book(PlayerId, bool),
    /// Toggle a card at a seat.
    Pin(PlayerId, CardIdentity),
    /// Switch between list and pictures.
    Tiles,
    /// Show the two display preferences.
    Options,
    /// Change one preference, true for the team.
    Cycle(bool),
}

impl Reveals {
    /// Respond without touching the game's interaction.
    pub fn act(&mut self, action: Action) {
        match action {
            Action::Page(forward) => self.step(forward),
            Action::Finish => self.dismiss_all(),
            Action::Book(player, hand) => {
                self.notebook.open(player, hand);
                self.options = false;
            }
            Action::Pin(player, card) => self.notebook.pin(player, card),
            Action::Tiles => {
                self.tiles = !self.tiles;
            }
            Action::Options => self.options = !self.options,
            Action::Cycle(team) => {
                let mode = if team {
                    &mut self.preferences.teammates
                } else {
                    &mut self.preferences.others
                };
                *mode = mode.next();
                self.changed_preferences = true;
            }
        }
    }
}
