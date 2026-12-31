//! What a filmed scene says of the game it was dealt into: how many turns
//! went by, which cards lie in the graveyards, who sits in the chairs.
//!
//! A position for a picture is dealt, not played into, so the host knows it
//! as turn one of a game with empty graveyards between house players. This
//! lays the rest over each view and roster as it arrives, on this client's
//! table alone: the engine, the log and every other seat know nothing of it.
//! It exists in `dev-control` builds only (`/seed {"past":…}`).

use baylee_view::{GameStatic, PlayerView};

/// The staged past of one table.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Past {
    /// Turns played before the deal.
    pub turns: u32,
    /// Cards dealt onto the battlefield that lie in their owner's graveyard
    /// instead, the last named on top. Only a card that does nothing while
    /// it is shown belongs here, since the engine still has it in play.
    pub buried: Vec<String>,
    /// The chairs' names by seat: a named chair is drawn as a person's,
    /// whoever plays it. An empty name leaves a chair as it is.
    pub names: Vec<String>,
}

impl Past {
    /// Whether nothing is staged.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Lays the turns and the buried cards over a view the host sent.
    pub fn lay_over_view(&self, view: &mut PlayerView) {
        view.turn += self.turns;
        for name in &self.buried {
            let Some(at) = view.battlefield.iter().position(|o| o.name == *name) else {
                continue;
            };
            let card = view.battlefield.remove(at);
            if let Some(pile) = view.graveyards.get_mut(usize::from(card.owner.get())) {
                pile.push(card);
            }
        }
    }

    /// Names the chairs of a roster the host sent.
    pub fn lay_over_roster(&self, roster: &mut GameStatic) {
        for chair in &mut roster.seats {
            if let Some(name) = self
                .names
                .get(usize::from(chair.player.get()))
                .filter(|name| !name.is_empty())
            {
                chair.display_name.clone_from(name);
                chair.is_ai = false;
            }
        }
    }
}

/// Whether the table is being filmed (`/shell {"filming":…}`).
static FILMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Takes the tools out of the picture, or gives them back. Two things of the
/// table follow it beside what the harness hides: a name plate takes the step
/// tiles' place on a board's edge, which a board drawn large at the free table
/// otherwise has no room for; and nothing of ours lies on a print: a hit is
/// drawn between the cards, and a keyword strip its lane has no room for is
/// left out (`docs/legal/images.md` §3, the conditions for a published
/// recording).
pub fn film(on: bool) {
    FILMED.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the table is being filmed.
#[must_use]
pub fn filmed() -> bool {
    FILMED.load(std::sync::atomic::Ordering::Relaxed)
}
