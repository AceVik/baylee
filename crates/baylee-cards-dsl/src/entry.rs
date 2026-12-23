//! What a permanent's controller does with cards as it enters
//! ([`EnterModifier::Cards`](crate::EnterModifier::Cards)).

use crate::{Condition, CounterKind, Filter};

/// One choice among cards made before a permanent enters, what is done with
/// the chosen ones, and what the permanent gets for them (CR 614.1c, 614.12a).
/// The entering card itself and cards entering with it are never among them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EntryCards {
    /// Where the cards are.
    pub from: EntryFrom,
    /// Which of them can be chosen.
    pub filter: &'static Filter,
    /// How many.
    pub count: EntryCount,
    /// What happens to the chosen ones, to all at the same time.
    pub deed: EntryDeed,
    /// What the permanent gets for it.
    pub reward: EntryReward,
}

/// The zone an [`EntryCards`] choice reads.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EntryFrom {
    /// Its controller's hand.
    Hand,
    /// Its controller's graveyard.
    Graveyard,
    /// The permanents its controller controls.
    Battlefield,
    /// The exiled cards its controller's opponents own.
    OpponentsExile,
}

/// How many cards an [`EntryCards`] choice takes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EntryCount {
    /// From none up to this many; 255 for "any number".
    UpTo(u8),
    /// This many, or as many as there are.
    Exactly(u8),
    /// "You may [do it to] two cards": this many or none.
    AllOrNone(u8),
}

/// What happens to the cards of an [`EntryCards`] choice.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EntryDeed {
    /// Revealed; they stay where they are.
    Reveal,
    /// Returned to their owners' hands.
    ReturnToHand,
    /// Sacrificed.
    Sacrifice,
    /// Exiled with the permanent: "the exiled card" is linked to it (CR 607.2a).
    Exile,
    /// Put into their owners' graveyards.
    IntoGraveyard,
}

/// What a permanent gets for the cards of an [`EntryCards`] choice.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EntryReward {
    /// Nothing by itself; its other abilities may read the exiled cards.
    Nothing,
    /// One counter of this kind for each card.
    CounterEach(CounterKind),
    /// These counters if any card was chosen, or if the condition holds: "if
    /// you do or if you control a Dragon".
    Counters {
        /// Which counters.
        kind: CounterKind,
        /// How many.
        amount: u16,
        /// The other way to get them.
        or_if: Option<&'static Condition>,
    },
    /// Its power and toughness become the totals of the chosen ones, as they
    /// last were. A copiable value (CR 707.2).
    TotalSize,
}
