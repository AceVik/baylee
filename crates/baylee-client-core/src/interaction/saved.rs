//! A half-built answer as it is written down, and read back into the same
//! question (`docs/client/zones.md` §"While a question waits").
//!
//! What is read back goes through the same edits a player makes, each held
//! to what the question offers. An answer that does not come out as it was
//! written is none.

use super::{Interaction, Mode, Pick};
use baylee_core::ids::{CardIndex, Defender, ObjectId, PlayerId};
use baylee_engine::choice::Pending;
use serde::{Deserialize, Serialize};

/// Everything a player can have chosen without sending it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    picks: Vec<Mark>,
    number: u32,
    row: Option<usize>,
    attacks: Vec<(ObjectId, Defender)>,
    blocks: Vec<(ObjectId, ObjectId)>,
    piles: Vec<Vec<ObjectId>>,
    unplaced: Vec<ObjectId>,
    amounts: Vec<u32>,
    words: (Option<u8>, Option<u8>),
    name: Option<(CardIndex, u8)>,
}

/// A [`Pick`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Mark {
    Object(ObjectId),
    Seat(PlayerId),
}

impl Interaction {
    /// What is chosen so far.
    #[must_use]
    pub fn saved(&self) -> Saved {
        let mut saved = Saved {
            picks: self
                .picks
                .iter()
                .map(|pick| match *pick {
                    Pick::Object(id) => Mark::Object(id),
                    Pick::Seat(seat) => Mark::Seat(seat),
                })
                .collect(),
            number: self.number,
            row: self.choice_index,
            ..Saved::default()
        };
        match &self.mode {
            Mode::TextReplacement(draft) => saved.words = (draft.from, draft.to),
            Mode::Prevention(allocation) => saved.amounts = allocation.amounts().to_vec(),
            Mode::Arrange(arrangement) => {
                (saved.piles, saved.unplaced) = arrangement.placed();
            }
            Mode::Attackers { pairs, .. } => saved.attacks.clone_from(pairs),
            Mode::Blockers { pairs, .. } => saved.blocks.clone_from(pairs),
            Mode::CardName { named } => saved.name = *named,
            _ => {}
        }
        saved
    }

    /// The answer `saved` holds, built for `pending` as `seat` sees it.
    /// `None` when it does not fit the question.
    #[must_use]
    pub fn restored(pending: Pending, seat: PlayerId, saved: &Saved) -> Option<Self> {
        let mut built = Self::new(pending, seat);
        for mark in &saved.picks {
            match *mark {
                Mark::Object(id) => drop(built.toggle(id)),
                Mark::Seat(seat) => drop(built.toggle_player(seat)),
            }
        }
        match &mut built.mode {
            Mode::TextReplacement(draft) => {
                let (from, to) = saved.words;
                for row in from.into_iter().chain(to.map(|to| to.saturating_add(5))) {
                    draft.select(usize::from(row));
                }
            }
            Mode::Prevention(allocation) => {
                for (part, amount) in saved.amounts.iter().enumerate() {
                    if allocation.select(part) {
                        allocation.set_number(*amount);
                    }
                }
            }
            Mode::Arrange(arrangement) => {
                arrangement.place_as(&saved.piles, &saved.unplaced);
            }
            Mode::CardName { named } => *named = saved.name,
            _ => {}
        }
        for &(attacker, defender) in &saved.attacks {
            built.declare_attacker(attacker, defender);
        }
        for &(blocker, attacker) in &saved.blocks {
            built.declare_blocker(blocker, attacker);
        }
        if matches!(built.mode, Mode::Number { .. }) {
            built.set_number(saved.number);
        }
        if let Some(row) = saved.row {
            // The words are chosen above, and picking a row would choose one
            // of them again.
            if matches!(built.mode, Mode::TextReplacement(_)) {
                built.choice_index = Some(row);
            } else {
                built.choose_index(row);
            }
        }
        built.history = super::undo::History::default();
        (built.is_mine() && built.saved() == *saved).then_some(built)
    }
}
