//! Static payability: what one candidate payment leaves payable, from plain
//! integers alone (`MANA-V2-DECISION` section 2).
//!
//! This is the *input* side of the Mana-AI. It needs no session, no engine and
//! no card database, so the labeler, the client and a wasm build compute the
//! same bits. The engine walk (`baylee_train::mana4::explore`) stays the
//! label; the gap between the two is what `mana_census4` measures.
//!
//! # Model
//!
//! * A [`Class`] is a group of `left` interchangeable untapped permanents. One
//!   tap makes `amount` mana of one colour out of the colour mask `colors`
//!   (bits 0 to 4 are white, blue, black, red, green, bit 5 is colourless).
//! * A [`Demand`] is a cost: coloured pips, each a colour mask (a hybrid pip
//!   has two bits), plus generic mana. `{X}` is **given**: the caller adds the
//!   X it wants asked about to `generic` ([`Demand::with_x`]).
//! * A demand is payable out of the taps that are left when the bipartite
//!   supply problem has a solution. By Hall's theorem it is enough to check,
//!   for every colour subset `T` of the six (at most 64 subsets), that the pips
//!   whose masks lie inside `T` fit into the supply of the classes whose mask
//!   meets `T`, and that all pips plus the generic mana fit into all supply.
//! * Two demands are payable together when their sum is.
//!
//! # Not modelled
//!
//! These make the static answer differ from the engine's, and the census
//! counts how often:
//!
//! * `amount > 1` from a multi-colour class (Harabaz Druid's X producers): all
//!   `amount` mana of one tap have the same colour, and the model lets a tap's
//!   mana be split between colours. It over-counts.
//! * Bundles (a Karoo makes both colours) are the caller's to split into one
//!   class per colour with the same `left`.
//! * Conditional mana (spend only on creatures), cost reductions and
//!   increases that depend on what else is cast, snow, `{2/W}` (read as `{W}`),
//!   Phyrexian pips (read as paid with life, so no mana is asked), `{C}` other than from a colourless
//!   producer, mana abilities that need mana first (Signets, filter lands), and
//!   anything a payment does to the board beyond [`Class::life`] and
//!   [`Class::permanents`] per tap.

/// Colour subsets: six colours, so 64.
const SUBSETS: usize = 64;
/// All six colour bits.
const ALL: u8 = 63;
/// Demands whose pairs are reported (`28` pairs of the first eight).
pub const PAIR_DEMANDS: usize = 8;
/// Pairs among [`PAIR_DEMANDS`] demands.
pub const PAIRS: usize = PAIR_DEMANDS * (PAIR_DEMANDS - 1) / 2;
/// Demands one [`Outcome`] reports (a bit each).
pub const MAX_DEMANDS: usize = 64;

/// The place of the pair `a < b` among [`PAIRS`].
#[must_use]
pub const fn pair_index(a: usize, b: usize) -> usize {
    debug_assert!(a < b && b < PAIR_DEMANDS);
    a * PAIR_DEMANDS - a * (a + 1) / 2 + (b - a - 1)
}

/// Interchangeable permanents that make mana.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Class {
    /// Untapped permanents of the class.
    pub left: u16,
    /// Colours one tap may make (bit 5 is colourless).
    pub colors: u8,
    /// Mana of one colour one tap makes.
    pub amount: u8,
    /// Whether they are creatures (for [`Outcome::creatures`]).
    pub creature: bool,
    /// A creature's power, never negative.
    pub power: i32,
    /// Life one tap changes (a painland's is -1).
    pub life: i32,
    /// Permanents one tap changes (a Treasure's sacrifice is -1).
    pub permanents: i32,
}

impl Class {
    /// A class with nothing but its mana.
    #[must_use]
    pub const fn new(left: u16, colors: u8, amount: u8) -> Self {
        Self {
            left,
            colors,
            amount,
            creature: false,
            power: 0,
            life: 0,
            permanents: 0,
        }
    }

    const fn capacity(&self, left: u16) -> u32 {
        left as u32 * self.amount as u32
    }
}

/// A cost.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Demand {
    /// Coloured pips: a colour mask and how many pips ask for it.
    pub pips: Vec<(u8, u16)>,
    /// Generic mana, `{X}` as given included.
    pub generic: u32,
    /// For an ability that needs its own permanent untapped: its class.
    pub own: Option<usize>,
}

impl Demand {
    /// `generic` mana and no pips.
    #[must_use]
    pub fn generic(generic: u32) -> Self {
        Self {
            generic,
            ..Self::default()
        }
    }

    /// Adds `count` pips that any colour of `mask` pays (a hybrid pip has two
    /// bits). An empty mask can never be paid.
    #[must_use]
    pub fn pip(mut self, mask: u8, count: u16) -> Self {
        self.pips.push((mask & ALL, count));
        self
    }

    /// Adds the X this demand is asked about, `x` per `{X}` written.
    #[must_use]
    pub const fn with_x(mut self, x: u32) -> Self {
        self.generic += x;
        self
    }

    /// Marks the ability as needing its own permanent of class `class`.
    #[must_use]
    pub const fn from_class(mut self, class: usize) -> Self {
        self.own = Some(class);
        self
    }
}

/// What one candidate leaves, in the order [`Prepared::outcome`] answers.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Outcome {
    /// Bit `i`: demand `i` is payable out of what is left.
    pub pay: u64,
    /// Bit [`pair_index`]`(a, b)`: demands `a` and `b` are payable together.
    pub pair: u32,
    /// Untapped creatures left.
    pub creatures: i32,
    /// Their power.
    pub power: i32,
    /// Life change of the payment.
    pub life: i32,
    /// Change in permanents of the payment.
    pub permanents: i32,
}

/// The classes and the demands, with each demand's needs per colour subset
/// worked out once for every candidate.
#[derive(Clone, Debug)]
pub struct Prepared {
    classes: Vec<Class>,
    need: Vec<[u32; SUBSETS]>,
    generic: Vec<u32>,
    own: Vec<Option<usize>>,
    never: Vec<bool>,
}

impl Prepared {
    /// At most [`MAX_DEMANDS`] demands are kept.
    #[must_use]
    pub fn new(classes: &[Class], demands: &[Demand]) -> Self {
        let demands = &demands[..demands.len().min(MAX_DEMANDS)];
        let mut need = Vec::with_capacity(demands.len());
        for demand in demands {
            let mut row = [0_u32; SUBSETS];
            for (subset, slot) in row.iter_mut().enumerate() {
                *slot = demand
                    .pips
                    .iter()
                    .filter(|&&(mask, _)| usize::from(mask) & !subset == 0)
                    .map(|&(_, count)| u32::from(count))
                    .sum();
            }
            need.push(row);
        }
        Self {
            classes: classes.to_vec(),
            generic: demands.iter().map(|d| d.generic).collect(),
            own: demands.iter().map(|d| d.own).collect(),
            never: demands
                .iter()
                .map(|d| d.pips.iter().any(|&(mask, count)| mask == 0 && count > 0))
                .collect(),
            need,
        }
    }

    /// Demands kept.
    #[must_use]
    pub fn demands(&self) -> usize {
        self.need.len()
    }

    /// Supply per colour subset: what the classes with a colour in the subset
    /// can make, after `used` taps.
    fn supply(&self, used: &[u16]) -> [u32; SUBSETS] {
        let mut supply = [0_u32; SUBSETS];
        for (class, &used) in self.classes.iter().zip(used) {
            let capacity = class.capacity(class.left.saturating_sub(used));
            if capacity == 0 {
                continue;
            }
            for (subset, slot) in supply.iter_mut().enumerate() {
                if usize::from(class.colors & ALL) & subset != 0 {
                    *slot += capacity;
                }
            }
        }
        supply
    }

    /// Whether the demands of `group` fit into `supply` together.
    fn fits(&self, supply: &[u32; SUBSETS], used: &[u16], group: &[usize]) -> bool {
        if group.iter().any(|&d| self.never[d]) {
            return false;
        }
        // An ability's own permanent must be left beyond what the payment taps.
        let mut reduced = *supply;
        for (at, &d) in group.iter().enumerate() {
            let Some(own) = self.own[d] else { continue };
            let Some(class) = self.classes.get(own) else {
                return false;
            };
            let taken = group[..=at].iter().filter(|&&e| self.own[e] == Some(own)).count();
            let left = usize::from(class.left.saturating_sub(used[own]));
            if taken > left {
                return false;
            }
            for (subset, slot) in reduced.iter_mut().enumerate() {
                if usize::from(class.colors & ALL) & subset != 0 {
                    *slot = slot.saturating_sub(class.capacity(1));
                }
            }
        }
        let generic: u32 = group.iter().map(|&d| self.generic[d]).sum();
        (0..SUBSETS).all(|subset| {
            let need: u32 = group.iter().map(|&d| self.need[d][subset]).sum();
            if subset == usize::from(ALL) {
                need + generic <= reduced[subset]
            } else {
                need <= reduced[subset]
            }
        })
    }

    /// What the payment that taps `used` (per class) leaves.
    #[must_use]
    pub fn outcome(&self, used: &[u16]) -> Outcome {
        let supply = self.supply(used);
        let mut out = Outcome::default();
        for d in 0..self.demands() {
            if self.fits(&supply, used, &[d]) {
                out.pay |= 1 << d;
            }
        }
        let paired = self.demands().min(PAIR_DEMANDS);
        for a in 0..paired {
            for b in a + 1..paired {
                if self.fits(&supply, used, &[a, b]) {
                    out.pair |= 1 << pair_index(a, b);
                }
            }
        }
        for (class, &used) in self.classes.iter().zip(used) {
            let left = i32::from(class.left.saturating_sub(used));
            if class.creature {
                out.creatures += left;
                out.power += class.power * left;
            }
            out.life += i32::from(used) * class.life;
            out.permanents += i32::from(used) * class.permanents;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: u8 = 1;
    const U: u8 = 2;
    const B: u8 = 4;
    const R: u8 = 8;
    const G: u8 = 16;
    const C: u8 = 32;

    fn pays(classes: &[Class], demand: Demand, used: &[u16]) -> bool {
        Prepared::new(classes, &[demand]).outcome(used).pay & 1 == 1
    }

    #[test]
    fn mono_colour_pays_what_it_has() {
        let forest = [Class::new(3, G, 1)];
        assert!(pays(&forest, Demand::generic(0).pip(G, 2).with_x(1), &[0]));
        assert!(!pays(&forest, Demand::generic(0).pip(G, 3).with_x(1), &[0]));
        // One forest tapped: two left, {G}{G} still fits, {1}{G}{G} does not.
        assert!(pays(&forest, Demand::generic(0).pip(G, 2), &[1]));
        assert!(!pays(&forest, Demand::generic(1).pip(G, 2), &[1]));
        assert!(!pays(&forest, Demand::generic(0).pip(R, 1), &[0]));
    }

    #[test]
    fn hybrid_takes_either_colour() {
        let island = [Class::new(1, U, 1)];
        assert!(pays(&island, Demand::generic(0).pip(W | U, 1), &[0]));
        assert!(!pays(&island, Demand::generic(0).pip(W | U, 2), &[0]));
        // {W/U}{U} out of an Island and a Plains: the hybrid takes the Plains.
        let both = [Class::new(1, U, 1), Class::new(1, W, 1)];
        assert!(pays(&both, Demand::generic(0).pip(W | U, 1).pip(U, 1), &[0, 0]));
    }

    #[test]
    fn x_is_the_one_given() {
        let lands = [Class::new(2, R, 1), Class::new(2, C, 1)];
        // {X}{R} with X = 3 takes all four lands, X = 4 does not fit.
        assert!(pays(&lands, Demand::generic(0).pip(R, 1).with_x(3), &[0, 0]));
        assert!(!pays(&lands, Demand::generic(0).pip(R, 1).with_x(4), &[0, 0]));
        assert!(!pays(&lands, Demand::generic(0).pip(R, 1).with_x(3), &[1, 0]));
    }

    #[test]
    fn a_source_making_two_counts_twice() {
        let druid = [Class::new(1, G, 2)];
        assert!(pays(&druid, Demand::generic(0).pip(G, 2), &[0]));
        assert!(pays(&druid, Demand::generic(1).pip(G, 1), &[0]));
        assert!(!pays(&druid, Demand::generic(1).pip(G, 2), &[0]));
        assert!(!pays(&druid, Demand::generic(0).pip(G, 1), &[1]));
    }

    #[test]
    fn two_blue_pips_need_two_blue_sources() {
        // Three mana, but only one of them blue: the total is no answer.
        let lands = [Class::new(1, U, 1), Class::new(2, R, 1)];
        assert!(!pays(&lands, Demand::generic(0).pip(U, 2), &[0, 0]));
        assert!(pays(&lands, Demand::generic(1).pip(U, 1), &[0, 0]));
        // {U}{B}{R} with a dual {U/B} and a Mountain only: Hall over {U,B}.
        let dual = [Class::new(1, U | B, 1), Class::new(1, R, 1)];
        assert!(!pays(&dual, Demand::generic(0).pip(U, 1).pip(B, 1).pip(R, 1), &[0, 0]));
    }

    #[test]
    fn pairs_need_both_to_fit_at_once() {
        let classes = [Class::new(1, U, 1), Class::new(1, B, 1)];
        let demands = [
            Demand::generic(0).pip(U, 1),
            Demand::generic(0).pip(B, 1),
            Demand::generic(0).pip(U, 1),
        ];
        let out = Prepared::new(&classes, &demands).outcome(&[0, 0]);
        assert_eq!(out.pay, 0b111);
        assert_ne!(out.pair & 1 << pair_index(0, 1), 0);
        assert_ne!(out.pair & 1 << pair_index(1, 2), 0);
        assert_eq!(out.pair & 1 << pair_index(0, 2), 0);
        // With the Swamp tapped only the blue ones are left.
        let out = Prepared::new(&classes, &demands).outcome(&[0, 1]);
        assert_eq!(out.pay, 0b101);
        assert_eq!(out.pair, 0);
    }

    #[test]
    fn an_ability_needs_its_own_permanent_left() {
        // A Mind Stone-like class of one: its ability {1} is payable by the
        // other land only while the stone itself stays untapped.
        let classes = [Class::new(1, C, 1), Class::new(1, G, 1)];
        let ability = Demand::generic(1).from_class(0);
        let prepared = Prepared::new(&classes, &[ability]);
        assert_eq!(prepared.outcome(&[0, 0]).pay, 1);
        assert_eq!(prepared.outcome(&[1, 0]).pay, 0);
        assert_eq!(prepared.outcome(&[0, 1]).pay, 0);
    }

    #[test]
    fn the_board_terms_follow_the_taps() {
        let mut bear = Class::new(2, G, 1);
        bear.creature = true;
        bear.power = 2;
        let mut pain = Class::new(2, R, 1);
        pain.life = -1;
        pain.permanents = -1;
        let out = Prepared::new(&[bear, pain], &[]).outcome(&[1, 2]);
        assert_eq!((out.creatures, out.power), (1, 2));
        assert_eq!((out.life, out.permanents), (-2, -2));
    }

    #[test]
    fn an_unpayable_pip_is_never_paid() {
        let lands = [Class::new(3, W | U | B | R | G | C, 1)];
        assert!(!pays(&lands, Demand::generic(0).pip(0, 1), &[0]));
    }
}
