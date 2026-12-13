//! Waiting-room seating shared by the authoritative gateway and offline host.
//! Chair numbers and teams stay at the table. Occupants (including their
//! deck, grant and arrival order) move only after the last required decision.
use serde::{Deserialize, Serialize};

mod teams;
pub use teams::{TEAM_NAME_LIMIT, TeamNameCommand, TeamNameFault, TeamNames};

/// @description The requested seating operation. Choose asks another person
/// first. Place assigns a fixed position as host. Keep, follow and copy
/// resolve setup choices. `swap_setup` exchanges just the two positions.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatAction {
    /// Move to an open chair, exchange with the house, or ask a person.
    Choose,
    /// Host moves and pins the occupant from the source chair.
    Place,
    /// Fix the current player or house AI to their chair.
    Lock,
    /// Release a previous host assignment.
    Unlock,
    /// Agree to the incoming request.
    Accept,
    /// Decline, withdraw, or dismiss as host.
    Cancel,
    /// Keep both positions on the chairs.
    Keep,
    /// Let the positions travel with the occupants.
    Follow,
    /// Give both the source's setup.
    CopyFrom,
    /// Give both the target's setup.
    CopyTo,
    /// Exchange starting setups without moving occupants.
    SwapSetup,
}

/// @description A command against the exact seating revision shown to the caller.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeatCommand {
    /// @description Current seating revision from the listing.
    pub revision: u64,
    /// @description Source chair, zero based.
    pub from: u8,
    /// @description Destination chair, or the same chair for lock and unlock.
    pub to: u8,
    /// @description The choice being made.
    pub action: SeatAction,
}

/// @description A pending decision visible to the two participants and the host.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeatOffer {
    /// @description Origin of the move.
    pub from: u8,
    /// @description Destination of the move.
    pub to: u8,
    /// @description The players agreed and the host must choose how to move the setups.
    pub setup: bool,
    /// @description An explicit host assignment will fix the source occupant at the destination.
    pub assign: bool,
}
impl SeatOffer {
    /// Whether a chair participates.
    #[must_use]
    pub fn involves(self, seat: u8) -> bool {
        seat == self.from || seat == self.to
    }
}

/// @description Seating controls for a participant in an ordinary waiting room.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeatLayout {
    /// @description Reject commands drawn for an earlier arrangement.
    pub revision: u64,
    /// @description Bit zero locks chair one. Dedicated external bridges remain fixed.
    pub locked: u8,
    /// @description Active requests relevant to the caller.
    pub offers: Vec<SeatOffer>,
}

/// Identity-free classification made by the host while the room is locked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occupant {
    /// Unreserved human chair.
    Open,
    /// Human holding their own grant.
    Player,
    /// Automatic opponent.
    House,
    /// Seat-specific bridge or reserved seat.
    Bound,
}

/// The authority's own observations, never read from the command.
#[derive(Clone, Copy)]
pub struct Seating<'a> {
    /// Chair holding the session.
    pub actor: u8,
    /// Whether this caller owns the table.
    pub host: bool,
    /// Chair occupants in seat order.
    pub chairs: &'a [Occupant],
}

/// Apply this outcome under the same lock as the command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Only the layout changed.
    Layout,
    /// Starting positions changed. Reset human readiness.
    Setup,
    /// Exchange occupants and reset readiness.
    Exchange,
}

impl SeatLayout {
    /// A changed occupant, host, or setup invalidates earlier consent.
    pub fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.offers.clear();
    }
    /// Release the outgoing player's lock when a chair is vacated.
    pub fn vacate(&mut self, seat: usize) {
        if seat < 8 {
            self.locked &= !(1 << seat);
        }
        self.changed();
    }
    /// A seat set by the host remains fixed until explicitly released.
    #[must_use]
    pub fn pinned(&self, at: u8) -> bool {
        at < 8 && self.locked & (1 << at) != 0
    }

    /// Project only requests the reader can act on.
    #[must_use]
    pub fn visible(&self, at: u8, host: bool) -> Self {
        let mut copy = self.clone();
        if !host {
            copy.offers.retain(|o| o.involves(at));
        }
        copy
    }

    /// Check consent and make a single transition. Rejected requests leave
    /// both layout and positions untouched. Each chair belongs to at most
    /// one outstanding offer, bounding the list by four.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn apply<T: Default + Clone + Eq>(
        &mut self,
        room: Seating<'_>,
        cmd: SeatCommand,
        positions: &mut Vec<T>,
    ) -> Option<Outcome> {
        use Occupant::{Bound, Open, Player};
        use SeatAction::{
            Accept, Cancel, Choose, CopyFrom, CopyTo, Follow, Keep, Lock, Place, SwapSetup, Unlock,
        };
        let SeatCommand {
            revision,
            from,
            to,
            action,
        } = cmd;
        let Seating {
            actor,
            host,
            chairs,
        } = room;
        let n = chairs.len();
        if !(2..=8).contains(&n)
            || revision != self.revision
            || chairs.get(usize::from(actor)) != Some(&Player)
            || positions.len() > n
        {
            return None;
        }
        let (a, b) = (usize::from(from), usize::from(to));
        let (source, target) = (*chairs.get(a)?, *chairs.get(b)?);
        let request = self
            .offers
            .iter()
            .copied()
            .find(|o| o.from == from && o.to == to);
        if action == Cancel {
            let offer = request?;
            if !host && !offer.involves(actor) {
                return None;
            }
            self.offers.retain(|o| *o != offer);
            self.revision = self.revision.wrapping_add(1);
            return Some(Outcome::Layout);
        }
        let busy = |i| self.offers.iter().any(|o| o.involves(i));
        if matches!(action, Lock | Unlock) {
            if !host
                || a != b
                || matches!(source, Open | Bound)
                || self.pinned(from) == (action == Lock)
            {
                return None;
            }
            self.locked ^= 1 << from;
            self.offers.retain(|o| !o.involves(from));
            self.revision = self.revision.wrapping_add(1);
            return Some(Outcome::Layout);
        }
        if a == b {
            return None;
        }
        if action == SwapSetup {
            if !host || busy(from) || busy(to) {
                return None;
            }
            positions.resize_with(n, T::default);
            positions.swap(a, b);
            self.revision = self.revision.wrapping_add(1);
            return Some(Outcome::Setup);
        }
        if matches!(source, Open | Bound) || target == Bound || self.pinned(from) || self.pinned(to)
        {
            return None;
        }
        let custom = |i| positions.get(i).is_some_and(|s| *s != T::default());
        let needs_setup = custom(a) || custom(b);
        let mut offer = SeatOffer {
            from,
            to,
            setup: false,
            assign: action == Place,
        };
        match action {
            Choose | Place => {
                if busy(from)
                    || busy(to)
                    || (action == Place && !host)
                    || (action == Choose && actor != from)
                {
                    return None;
                }
                if action == Choose && target == Player {
                    self.offers.push(offer);
                    self.revision = self.revision.wrapping_add(1);
                    return Some(Outcome::Layout);
                }
            }
            Accept => {
                offer = request?;
                if actor != to || offer.setup || target != Player || source != Player {
                    return None;
                }
            }
            Keep | Follow | CopyFrom | CopyTo => {
                offer = request?;
                if !host
                    || !offer.setup
                    || (action == CopyFrom && !custom(a))
                    || (action == CopyTo && !custom(b))
                {
                    return None;
                }
            }
            _ => return None,
        }
        if needs_setup && !offer.setup {
            self.offers.retain(|o| !o.involves(from));
            offer.setup = true;
            self.offers.push(offer);
            self.revision = self.revision.wrapping_add(1);
            return Some(Outcome::Layout);
        }
        if matches!(action, Follow | CopyFrom | CopyTo) {
            positions.resize_with(n, T::default);
            match action {
                Follow => positions.swap(a, b),
                CopyFrom => positions[b] = positions[a].clone(),
                _ => positions[a] = positions[b].clone(),
            }
        }
        if offer.assign {
            self.locked |= 1 << to;
        }
        self.offers.retain(|o| !o.involves(from));
        self.revision = self.revision.wrapping_add(1);
        Some(Outcome::Exchange)
    }
}
