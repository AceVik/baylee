//! Two main phases on the same device, with no spells or combat. The
//! exercise exposes a trigger before resolution, including a separate
//! arrival on Panopticon. Only real rolls advance the random stream.

use super::{Deck, Face, Plane, Rng};

/// A sample creature identified by its position on the training board.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Creature {
    /// Seat one's 3/3.
    Wolf,
    /// Seat one's 6/6.
    Wurm,
    /// Seat two's 4/4.
    Beast,
    /// Seat two's 7/7.
    Giant,
}

impl Creature {
    /// Creatures belonging to each seat in presentation order.
    pub const ROWS: [[Self; 2]; 2] = [[Self::Wolf, Self::Wurm], [Self::Beast, Self::Giant]];

    /// Unmodified power and toughness are equal for these sample creatures.
    #[must_use]
    pub const fn size(self) -> i16 {
        match self {
            Self::Wolf => 3,
            Self::Wurm => 6,
            Self::Beast => 4,
            Self::Giant => 7,
        }
    }
}

/// One outstanding decision or ability. A second roll is blocked until
/// this is empty. The exercise assumes both seats pass on resolution.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pending {
    /// Travel to the next plane.
    Walk,
    /// An optional five-colour mana grant.
    Mana,
    /// Choose a creature before the chaos ability can resolve.
    Target,
    /// The chosen creature. Power is tested at resolution.
    Destroy(Creature),
    /// Draw on arrival, at the beginning of a draw step or for chaos.
    Draw,
}

/// Local actions. Rehearsals are explicitly separate from random rolls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Pay generic mana and roll during an empty main phase.
    Roll,
    /// Demonstrate the travel trigger without rolling.
    TryWalk,
    /// Demonstrate the current plane's chaos ability without rolling.
    TryChaos,
    /// Select any remaining creature on either side.
    Choose(Creature),
    /// Resolve the pending ability, accepting an optional effect.
    Resolve,
    /// Decline an optional effect.
    Decline,
    /// Hand over to the next player.
    NextTurn,
}

/// A self-contained, hot-seat exercise. Hands just count cards, and each
/// new main phase supplies six mana for rolls. No game clock or accounts.
pub struct Table {
    deck: Deck,
    rng: Rng,
    turn: u32,
    hands: [u32; 2],
    mana: u8,
    rolls: u8,
    last: Option<Face>,
    pending: Option<Pending>,
    gone: [bool; 4],
}

impl Table {
    /// Start immediately after the first player's opening draw was skipped.
    /// Revealing the first plane is not planeswalking to it.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        Self {
            deck: Deck::deal(&mut rng),
            rng,
            turn: 1,
            hands: [7; 2],
            mana: 6,
            rolls: 0,
            last: None,
            pending: None,
            gone: [false; 4],
        }
    }

    /// The face-up plane only.
    #[must_use]
    pub fn plane(&self) -> Plane {
        self.deck.current()
    }
    /// One-based turn number.
    #[must_use]
    pub const fn turn(&self) -> u32 {
        self.turn
    }
    /// Zero-based active seat.
    #[must_use]
    pub const fn active(&self) -> usize {
        ((self.turn - 1) % 2) as usize
    }
    /// Both public hand sizes.
    #[must_use]
    pub const fn hands(&self) -> [u32; 2] {
        self.hands
    }
    /// Mana usable toward a generic cost.
    #[must_use]
    pub const fn mana(&self) -> u8 {
        self.mana
    }
    /// Number of previous paid or free special actions this turn.
    #[must_use]
    pub const fn cost(&self) -> u8 {
        self.rolls
    }
    /// The latest real die result, cleared on a rehearsal or a new turn.
    #[must_use]
    pub const fn last(&self) -> Option<Face> {
        self.last
    }
    /// The current decision, if any.
    #[must_use]
    pub const fn pending(&self) -> Option<Pending> {
        self.pending
    }
    /// Live power and toughness. Do not clamp negative power to zero.
    #[must_use]
    pub fn stats(&self, creature: Creature) -> Option<(i16, i16)> {
        let size = creature.size();
        let (p, t) = self.plane().modifier();
        (!self.gone[creature as usize]).then_some((size + p, size + t))
    }

    /// One source of truth for both the controls and transition guards.
    #[must_use]
    pub fn allows(&self, action: Action) -> bool {
        match (self.pending, action) {
            (None, Action::Roll) => self.mana >= self.cost(),
            (Some(Pending::Target), Action::Choose(c)) => self.stats(c).is_some(),
            (None, Action::TryChaos | Action::TryWalk | Action::NextTurn)
            | (Some(Pending::Mana | Pending::Destroy(_)), Action::Decline)
            | (
                Some(Pending::Walk | Pending::Draw | Pending::Mana | Pending::Destroy(_)),
                Action::Resolve,
            ) => true,
            _ => false,
        }
    }

    /// Reject stale choices without spending mana or consuming randomness.
    pub fn act(&mut self, action: Action) -> bool {
        if !self.allows(action) {
            return false;
        }
        match action {
            Action::Roll => {
                self.mana -= self.cost();
                self.rolls = self.rolls.saturating_add(1);
                let face = Face::SIDES[self.rng.below(Face::SIDES.len())];
                self.last = Some(face);
                self.trigger(face);
            }
            Action::TryChaos | Action::TryWalk => {
                self.last = None;
                self.trigger(if action == Action::TryChaos {
                    Face::Chaos
                } else {
                    Face::Walk
                });
            }
            Action::Choose(target) => self.pending = Some(Pending::Destroy(target)),
            Action::Decline => self.pending = None,
            Action::Resolve => self.resolve(),
            Action::NextTurn => {
                self.turn = self.turn.saturating_add(1);
                self.last = None;
                self.mana = 6;
                self.rolls = 0;
                self.draw();
                if self.plane() == Plane::Panopticon {
                    self.pending = Some(Pending::Draw);
                }
            }
        }
        true
    }

    fn draw(&mut self) {
        let count = &mut self.hands[self.active()];
        *count = count.saturating_add(1);
    }

    fn trigger(&mut self, face: Face) {
        self.pending = match face {
            Face::Walk => Some(Pending::Walk),
            Face::Blank => None,
            Face::Chaos => match self.plane() {
                Plane::Krosa => Some(Pending::Mana),
                Plane::Panopticon => Some(Pending::Draw),
                Plane::Hippodrome if self.gone.iter().all(|&gone| gone) => None,
                Plane::Hippodrome => Some(Pending::Target),
            },
        };
    }

    fn resolve(&mut self) {
        match self.pending.take() {
            Some(Pending::Walk) => {
                self.deck.walk();
                if self.plane() == Plane::Panopticon {
                    self.pending = Some(Pending::Draw);
                }
            }
            Some(Pending::Draw) => self.draw(),
            Some(Pending::Mana) => self.mana = self.mana.saturating_add(5),
            Some(Pending::Destroy(target)) => {
                if self.stats(target).is_some_and(|(power, _)| power <= 0) {
                    self.gone[target as usize] = true;
                }
            }
            None | Some(Pending::Target) => unreachable!("checked by allows"),
        }
    }
}
