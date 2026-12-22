//! Team turns are opt-in. The lower seat speaks for a team when the
//! protocol needs a single player, but both players are active (CR 805).
use super::GameState;
use baylee_core::ids::PlayerId;

impl GameState {
    /// Whether this game uses the Two-Headed Giant variant.
    #[must_use]
    pub const fn two_headed_giant(&self) -> bool {
        self.two_headed_giant
    }

    /// The other player sharing this player's turn and totals, if any.
    #[must_use]
    pub fn other_head(&self, player: PlayerId) -> Option<PlayerId> {
        if !self.two_headed_giant {
            return None;
        }
        let index = usize::from(player.get());
        let team = self.players.get(index)?.team?;
        self.players
            .iter()
            .enumerate()
            .find(|(i, p)| *i != index && p.team == Some(team))
            .map(|(i, _)| PlayerId::new(i as u8))
    }

    /// A turn's participants, with the specified player first.
    pub fn heads(&self, leader: PlayerId) -> impl Iterator<Item = PlayerId> + use<> {
        std::iter::once(leader).chain(self.other_head(leader))
    }

    /// Whether a player participates in the turn represented by this seat.
    #[must_use]
    pub fn turn_member(&self, player: PlayerId, leader: PlayerId) -> bool {
        player == leader || (self.two_headed_giant && self.side_of(player) == self.side_of(leader))
    }

    /// Whether this is the player's own turn.
    #[must_use]
    pub fn is_active_player(&self, player: PlayerId) -> bool {
        self.turn_member(player, self.turn.active)
    }
}
