//! Static payability: what one candidate payment leaves payable, from plain
//! integers alone (`MANA-V2-DECISION` section 2, extended by P2c).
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
//!   (bits 0 to 4 are white, blue, black, red, green, bit 5 is colourless),
//!   and in addition every mana of [`Class::also`] (a Signet's second colour).
//! * A [`Demand`] is a cost: coloured pips, each a colour mask (a hybrid pip
//!   has two bits), plus generic mana. Its *effective* cost is the caller's to
//!   give (after reductions and increases). It may carry alternative whole
//!   costs, Phyrexian pips (a colour or two life) and `{2/W}` pips (a colour
//!   or two generic).
//! * A demand is payable out of the taps that are left when the bipartite
//!   supply problem has a solution. By Hall's theorem it is enough to check,
//!   for every colour subset `T` of the six (at most 64 subsets), that the pips
//!   whose masks lie inside `T` fit into the supply of the classes whose mask
//!   meets `T`, and that all pips plus the generic mana fit into all supply.
//! * Two demands are payable together when their sum is.
//!
//! # Richer fields (P2c)
//!
//! * [`Class::restricted`]: for the demands named by a bit mask the tap makes
//!   other mana instead of, or besides, its plain mana (Cavern of Souls for
//!   an Elf, Ancient Ziggurat for a creature spell, Powerstone for an
//!   ability). Demands the mask does not name see the plain mana only.
//! * [`Class::convert`]: mana the tap spends first (a Signet's `{1}`, a
//!   filter land's `{W/U}`). Using `k` taps adds `k * consumes` pips to the
//!   demand and `k` taps' output to the supply; the first tap needs a seed
//!   from permanents that spend nothing.
//! * An indivisible tap (several colours to choose from, `amount > 1`: all the
//!   mana of one tap has one colour) is enumerated over the colours each of
//!   its taps picks.
//! * [`Class::life`] and [`Class::permanents`] are the price of one tap, which
//!   the adapter reads off the permanent (a painland's is -1 life, a
//!   Treasure's -1 permanent). Phyrexian pips draw on the life that is left.
//!
//! # Not modelled
//!
//! * Cost reductions or increases that depend on what else is cast, snow,
//!   `{C}` other than from a colourless producer, anything a payment does to
//!   the board beyond [`Class::life`] and [`Class::permanents`] per tap, and
//!   what a pair of demands does to each other's restrictions (a pair uses
//!   the mana both demands may use).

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
/// Forms of one demand kept (alternatives times Phyrexian and `{2/W}` readings).
const FORM_CAP: usize = 24;
/// Colour choices of the indivisible taps tried before the relaxed answer is kept.
const CONFIG_CAP: usize = 512;
/// Converter use counts tried before only none and all are.
const COMBO_CAP: usize = 64;

/// The place of the pair `a < b` among [`PAIRS`].
#[must_use]
pub const fn pair_index(a: usize, b: usize) -> usize {
    debug_assert!(a < b && b < PAIR_DEMANDS);
    a * PAIR_DEMANDS - a * (a + 1) / 2 + (b - a - 1)
}

/// Interchangeable permanents that make mana.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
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
    /// Whether a tap of this class is priced in that sense (a class with
    /// several [`Self::ways`] says it per way).
    pub priced: bool,
    /// More mana one tap makes beside the first, all of it at once: a Signet's
    /// second colour, as `(colour mask, amount)`.
    pub also: Vec<(u8, u8)>,
    /// The permanent's other way to tap, which spends mana first: a Signet,
    /// a filter land. A tap is one way or the other.
    pub convert: Option<Convert>,
    /// Restricted mana: for each entry, the demands named by the bit mask
    /// (bit `d` is demand `d`) may take `(colour mask, amount)` from one tap
    /// of this class instead of its plain mana, or besides it.
    pub restricted: Vec<(u64, u8, u8)>,
    /// The ways of tapping one with their own price, when they differ: a
    /// painland's free colourless tap and its coloured one that costs life.
    /// The price of a payment is the cheapest one among the ways that pay
    /// the spell ([`Prepared::paying`]); empty reads `life` and `permanents`.
    pub ways: Vec<Way>,
    /// Mana floating in the pool: never tapped, always there.
    pub floating: bool,
}

/// One way of tapping a permanent, and what that costs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Way {
    /// Colours one tap may make this way.
    pub colors: u8,
    /// Mana of one colour one tap makes this way.
    pub amount: u8,
    /// Life it changes.
    pub life: i32,
    /// Permanents it changes.
    pub permanents: i32,
    /// Whether the planner counts a tap this way as priced (it is in
    /// [`Outcome`]'s sense: the candidate's `priced` count).
    pub priced: bool,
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
            priced: false,
            also: Vec::new(),
            convert: None,
            restricted: Vec::new(),
            ways: Vec::new(),
            floating: false,
        }
    }

    /// What one tap makes for demand `d`: the plain mana, widened by every
    /// restriction that names `d`.
    fn output(&self, d: usize) -> (u8, u8) {
        let (mut colors, mut amount) = (self.colors & ALL, self.amount);
        for &(mask, c, a) in &self.restricted {
            if mask >> d & 1 == 1 && a > 0 {
                colors |= c & ALL;
                amount = amount.max(a);
            }
        }
        if amount == 0 {
            colors = 0;
        }
        (colors, amount)
    }
}

/// A way of tapping that spends mana first: a Signet's `{1}`, a filter
/// land's `{W/U}`.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Convert {
    /// Colours of the first mana it makes.
    pub colors: u8,
    /// Mana of that colour.
    pub amount: u8,
    /// More mana one activation makes, all of it: `(colour mask, amount)`.
    pub also: Vec<(u8, u8)>,
    /// Pips one activation spends.
    pub consumes: u8,
    /// Colours that pay those pips (63 asks generic mana).
    pub consumes_colors: u8,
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
    /// Phyrexian pips: each is one mana of the mask or two life.
    pub phyrexian: Vec<(u8, u16)>,
    /// `{2/W}` pips: each is one mana of the mask or two generic.
    pub two_generic: Vec<(u8, u16)>,
    /// Other whole costs that pay for the same thing (an alternative cost, a
    /// kicker-free way, a cheaper cast mode). Their own alternatives are not read.
    pub alternatives: Vec<Demand>,
    /// The cost itself cannot be paid alone, only through one of the
    /// alternatives (a spree card's base cost needs a mode's).
    pub only_alternatives: bool,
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

    /// Adds `count` Phyrexian pips of `mask`.
    #[must_use]
    pub fn phyrexian(mut self, mask: u8, count: u16) -> Self {
        self.phyrexian.push((mask & ALL, count));
        self
    }

    /// Adds `count` pips `{2/colour}`.
    #[must_use]
    pub fn two_generic(mut self, mask: u8, count: u16) -> Self {
        self.two_generic.push((mask & ALL, count));
        self
    }

    /// Adds another whole cost that pays as well.
    #[must_use]
    pub fn or(mut self, other: Self) -> Self {
        self.alternatives.push(other);
        self
    }

    /// Says the cost alone cannot be paid: one of the alternatives must.
    #[must_use]
    pub const fn only_through_alternatives(mut self) -> Self {
        self.only_alternatives = true;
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

/// One reading of a demand's cost: pips per colour subset, generic mana and
/// the life it asks.
#[derive(Clone, Debug)]
struct Form {
    need: [u32; SUBSETS],
    generic: u32,
    life: u32,
}

impl Form {
    fn dominates(&self, other: &Self) -> bool {
        self.generic <= other.generic
            && self.life <= other.life
            && self.need.iter().zip(&other.need).all(|(a, b)| a <= b)
    }
}

fn need_row(pips: &[(u8, u16)]) -> [u32; SUBSETS] {
    let mut row = [0_u32; SUBSETS];
    for (subset, slot) in row.iter_mut().enumerate() {
        *slot = pips
            .iter()
            .filter(|&&(mask, _)| usize::from(mask) & !subset == 0)
            .map(|&(_, count)| u32::from(count))
            .sum();
    }
    row
}

/// Pips left to mana, generic mana and life paid for optional pips.
type CostChoice = (Vec<(u8, u16)>, u32, u32);

/// Every reading of `demand` and its alternatives. Empty when none can ever
/// be paid (a pip no colour pays).
fn forms_of(demand: &Demand) -> Vec<Form> {
    let mut forms: Vec<Form> = Vec::new();
    let main = (!demand.only_alternatives || demand.alternatives.is_empty()).then_some(demand);
    for cost in main.into_iter().chain(&demand.alternatives) {
        let mut choices: Vec<CostChoice> = vec![(cost.pips.clone(), cost.generic, 0)];
        for &(mask, count) in &cost.phyrexian {
            let mut next = Vec::new();
            for (pips, generic, life) in &choices {
                for by_life in 0..=count {
                    let mut pips = pips.clone();
                    if count > by_life {
                        pips.push((mask, count - by_life));
                    }
                    next.push((pips, *generic, life + 2 * u32::from(by_life)));
                }
            }
            choices = next;
            choices.truncate(FORM_CAP);
        }
        for &(mask, count) in &cost.two_generic {
            let mut next = Vec::new();
            for (pips, generic, life) in &choices {
                for by_generic in 0..=count {
                    let mut pips = pips.clone();
                    if count > by_generic {
                        pips.push((mask, count - by_generic));
                    }
                    next.push((pips, generic + 2 * u32::from(by_generic), *life));
                }
            }
            choices = next;
            choices.truncate(FORM_CAP);
        }
        for (pips, generic, life) in choices {
            if pips.iter().any(|&(mask, count)| mask == 0 && count > 0) {
                continue;
            }
            forms.push(Form {
                need: need_row(&pips),
                generic,
                life,
            });
        }
    }
    let mut kept: Vec<Form> = Vec::new();
    for form in forms {
        if kept.iter().any(|other| other.dominates(&form)) {
            continue;
        }
        kept.retain(|other| !form.dominates(other));
        kept.push(form);
    }
    kept.truncate(FORM_CAP);
    kept
}

/// The classes and the demands, with each demand's needs per colour subset
/// worked out once for every candidate.
#[derive(Clone, Debug)]
pub struct Prepared {
    classes: Vec<Class>,
    forms: Vec<Vec<Form>>,
    /// What one tap of class `c` makes for demand `d`: `out[d][c]`.
    out: Vec<Vec<(u8, u8)>>,
    own: Vec<Option<usize>>,
    life: i32,
    indivisible: bool,
    payer: Option<usize>,
}

/// What the taps left make, ready for the Hall check.
struct Supply {
    /// Per colour subset, the units that can pay a pip of it.
    units: [u32; SUBSETS],
    /// Units that need no mana first.
    seed: u32,
    /// Classes whose tap picks one colour for several mana: `(taps, colours, amount)`.
    choosers: Vec<(u32, u8, u8)>,
    /// Classes whose tap spends mana first.
    converters: Vec<Converter>,
}

struct Converter {
    taps: u32,
    way: Convert,
    /// What the same taps make the plain way: `(colours, amount)` and the rest.
    plain: Vec<(u8, u8)>,
}

fn add_units(units: &mut [u32; SUBSETS], colors: u8, count: u32) {
    if count == 0 {
        return;
    }
    for (subset, slot) in units.iter_mut().enumerate() {
        if usize::from(colors & ALL) & subset != 0 {
            // Dealing a chooser can restore a wrapped subset (see #597).
            *slot = slot.wrapping_add(count);
        }
    }
}

impl Prepared {
    /// At most [`MAX_DEMANDS`] demands are kept; the seat has 20 life.
    #[must_use]
    pub fn new(classes: &[Class], demands: &[Demand]) -> Self {
        Self::with_life(classes, demands, 20)
    }

    /// As [`Self::new`], for a seat with `life` life before any tap.
    #[must_use]
    pub fn with_life(classes: &[Class], demands: &[Demand], life: i32) -> Self {
        let demands = &demands[..demands.len().min(MAX_DEMANDS)];
        Self {
            classes: classes.to_vec(),
            forms: demands.iter().map(forms_of).collect(),
            out: (0..demands.len())
                .map(|d| classes.iter().map(|class| class.output(d)).collect())
                .collect(),
            own: demands.iter().map(|d| d.own).collect(),
            life,
            indivisible: true,
            payer: None,
        }
    }

    /// Reads every tap's mana as splittable between colours, the way an
    /// earlier model did (it over-counts a tap that makes two mana of one
    /// chosen colour).
    #[must_use]
    pub const fn splittable(mut self) -> Self {
        self.indivisible = false;
        self
    }

    /// Demands kept.
    #[must_use]
    pub fn demands(&self) -> usize {
        self.forms.len()
    }

    /// What the taps left make for `group`, `used` taps gone.
    fn supply(&self, used: &[u16], group: &[usize]) -> Supply {
        let mut supply = Supply {
            units: [0; SUBSETS],
            seed: 0,
            choosers: Vec::new(),
            converters: Vec::new(),
        };
        for (at, class) in self.classes.iter().enumerate() {
            let mut taps = u32::from(class.left.saturating_sub(used[at]));
            // An ability's own permanent stays untapped for its cost.
            for &d in group {
                if self.own[d] == Some(at) {
                    taps = taps.saturating_sub(1);
                }
            }
            if taps == 0 {
                continue;
            }
            let (colors, amount) = match group {
                [d] => self.out[*d][at],
                [a, b] => {
                    let (x, y) = (self.out[*a][at], self.out[*b][at]);
                    (x.0 & y.0, x.1.min(y.1))
                }
                _ => (class.colors & ALL, class.amount),
            };
            let mut plain = Vec::new();
            if amount > 0 && colors != 0 {
                if self.indivisible && colors.count_ones() > 1 && amount > 1 {
                    supply.choosers.push((taps, colors, amount));
                }
                plain.push((colors, amount));
                plain.extend(class.also.iter().copied());
                // The relaxed reading: every unit of a tap may take another colour.
                for &(c, a) in &plain {
                    add_units(&mut supply.units, c, taps * u32::from(a));
                    supply.seed += taps * u32::from(a);
                }
            }
            if let Some(way) = &class.convert {
                supply.converters.push(Converter {
                    taps,
                    way: way.clone(),
                    plain,
                });
            }
        }
        supply
    }

    /// Whether `forms` of the group fit into `supply`.
    fn hall(need: &[u32; SUBSETS], generic: u32, units: &[u32; SUBSETS]) -> bool {
        (0..SUBSETS).all(|subset| {
            if subset == usize::from(ALL) {
                need[subset] + generic <= units[subset]
            } else {
                need[subset] <= units[subset]
            }
        })
    }

    /// Whether the indivisible taps can pick colours so that the Hall check
    /// holds: the relaxed `units` hold every chooser's mana as splittable, so
    /// they are taken out and each chooser's taps put back one colour at a time.
    fn with_choosers(
        need: &[u32; SUBSETS],
        generic: u32,
        units: &[u32; SUBSETS],
        choosers: &[(u32, u8, u8)],
        budget: &mut usize,
    ) -> bool {
        let Some((&(taps, colors, amount), rest)) = choosers.split_first() else {
            return Self::hall(need, generic, units);
        };
        let mut base = *units;
        for (subset, slot) in base.iter_mut().enumerate() {
            if usize::from(colors) & subset != 0 {
                // A converter may also be a chooser (#597). Match Fast and
                // the released training reference until both are relabelled.
                *slot = slot.wrapping_sub(taps * u32::from(amount));
            }
        }
        let colours: Vec<u8> = (0..6)
            .filter(|c| colors >> c & 1 == 1)
            .map(|c| 1 << c)
            .collect();
        Self::deal(need, generic, &base, rest, &colours, amount, taps, budget)
    }

    /// Deals `taps` taps out over `colours`, then asks the next choosers.
    #[allow(clippy::too_many_arguments, reason = "One recursion's whole state")]
    fn deal(
        need: &[u32; SUBSETS],
        generic: u32,
        base: &[u32; SUBSETS],
        rest: &[(u32, u8, u8)],
        colours: &[u8],
        amount: u8,
        taps: u32,
        budget: &mut usize,
    ) -> bool {
        if *budget == 0 {
            // Past the budget the relaxed answer stands.
            return true;
        }
        match colours.split_first() {
            None => false,
            Some((&last, [])) => {
                *budget = budget.saturating_sub(1);
                let mut with = *base;
                add_units(&mut with, last, taps * u32::from(amount));
                Self::with_choosers(need, generic, &with, rest, budget)
            }
            Some((&colour, others)) => (0..=taps).any(|n| {
                let mut with = *base;
                add_units(&mut with, colour, n * u32::from(amount));
                Self::deal(need, generic, &with, rest, others, amount, taps - n, budget)
            }),
        }
    }

    /// Check life and the permanents required by the abilities themselves
    /// before enumerating ways to produce their mana.
    fn prerequisites_fit(&self, used: &[u16], group: &[usize], life: u32) -> bool {
        if life > 0 {
            let after: i32 = self.life
                + self
                    .classes
                    .iter()
                    .zip(used)
                    .map(|(class, &used)| i32::from(used) * class.life)
                    .sum::<i32>();
            if i32::try_from(life).unwrap_or(i32::MAX) > after {
                return false;
            }
        }
        for (at, &d) in group.iter().enumerate() {
            let Some(own) = self.own[d] else { continue };
            let Some(class) = self.classes.get(own) else {
                return false;
            };
            let taken = group[..=at]
                .iter()
                .filter(|&&e| self.own[e] == Some(own))
                .count();
            if taken > usize::from(class.left.saturating_sub(used[own])) {
                return false;
            }
        }
        true
    }

    /// Whether one reading of each demand of `group` fits.
    fn fits_forms(&self, used: &[u16], group: &[usize], forms: &[&Form]) -> bool {
        let mut need = [0_u32; SUBSETS];
        let (mut generic, mut life) = (0_u32, 0_u32);
        for form in forms {
            for (slot, add) in need.iter_mut().zip(&form.need) {
                *slot += add;
            }
            generic += form.generic;
            life += form.life;
        }
        if !self.prerequisites_fit(used, group, life) {
            return false;
        }
        let supply = self.supply(used, group);
        // No converter in play: one check, with the indivisible taps if the
        // relaxed one passes.
        let plain = |need: &[u32; SUBSETS], generic: u32, units: &[u32; SUBSETS]| {
            if !Self::hall(need, generic, units) {
                return false;
            }
            supply.choosers.is_empty() || {
                let mut budget = CONFIG_CAP;
                Self::with_choosers(need, generic, units, &supply.choosers, &mut budget)
            }
        };
        if plain(&need, generic, &supply.units) {
            return true;
        }
        if supply.converters.is_empty() {
            return false;
        }
        // Converters: how many taps of each are used.
        let total_combos: usize = supply
            .converters
            .iter()
            .map(|c| c.taps as usize + 1)
            .try_fold(1_usize, usize::checked_mul)
            .unwrap_or(usize::MAX);
        let exhaustive = total_combos <= COMBO_CAP;
        let mut counts = vec![0_u32; supply.converters.len()];
        let tries = if exhaustive { total_combos } else { 2 };
        for combo in 1..tries {
            if exhaustive {
                let mut rest = combo;
                for (count, conv) in counts.iter_mut().zip(&supply.converters) {
                    *count = u32::try_from(rest % (conv.taps as usize + 1)).unwrap_or(0);
                    rest /= conv.taps as usize + 1;
                }
            } else {
                // Too many to try them all: every tap of every converter.
                for (count, conv) in counts.iter_mut().zip(&supply.converters) {
                    *count = conv.taps;
                }
            }
            if counts.iter().all(|&n| n == 0) {
                continue;
            }
            let mut units = supply.units;
            let mut need = need;
            let mut generic = generic;
            let mut least = u32::MAX;
            let mut seed = supply.seed;
            for (conv, &n) in supply.converters.iter().zip(&counts) {
                if n == 0 {
                    continue;
                }
                let way = &conv.way;
                least = least.min(u32::from(way.consumes));
                // A tap converts or makes its plain mana, not both.
                for &(c, a) in &conv.plain {
                    for (subset, slot) in units.iter_mut().enumerate() {
                        if usize::from(c & ALL) & subset != 0 {
                            *slot = slot.saturating_sub(n * u32::from(a));
                        }
                    }
                    seed = seed.saturating_sub(n * u32::from(a));
                }
                add_units(&mut units, way.colors, n * u32::from(way.amount));
                for &(c, a) in &way.also {
                    add_units(&mut units, c, n * u32::from(a));
                }
                let count = n * u32::from(way.consumes);
                if way.consumes_colors & ALL == ALL {
                    generic += count;
                } else {
                    for (subset, slot) in need.iter_mut().enumerate() {
                        if usize::from(way.consumes_colors & ALL) & !subset == 0 {
                            *slot += count;
                        }
                    }
                }
            }
            // The first activation needs mana from a permanent that spends none.
            if seed < least {
                continue;
            }
            if plain(&need, generic, &units) {
                return true;
            }
        }
        false
    }

    /// Whether the demands of `group` fit into what `used` leaves.
    fn fits(&self, used: &[u16], group: &[usize]) -> bool {
        match group {
            [d] => self.forms[*d]
                .iter()
                .any(|form| self.fits_forms(used, group, &[form])),
            [a, b] => self.forms[*a].iter().any(|fa| {
                self.forms[*b]
                    .iter()
                    .any(|fb| self.fits_forms(used, group, &[fa, fb]))
            }),
            _ => false,
        }
    }

    /// Marks demand `d` as the cost the payment itself pays (the spell being
    /// cast): a class with several priced [`Class::ways`] then costs what the
    /// cheapest way that still pays `d` costs. `d` is left out of what
    /// [`Outcome`] reports about the other demands.
    #[must_use]
    pub const fn paying(mut self, d: usize) -> Self {
        self.payer = Some(d);
        self
    }

    /// The life and permanents the taps of the classes with several ways
    /// change, when the cheapest ways that pay the payer's cost are used. With
    /// `priced`, only ways that make that many priced taps in all count (the
    /// payment is a candidate whose priced taps are known).
    fn flex_price(&self, used: &[u16], flex: &[usize], priced: Option<u16>) -> (i32, i32) {
        let first = |used: &[u16]| {
            flex.iter().fold((0, 0), |(life, perms), &c| {
                let way = self.classes[c].ways[0];
                (
                    life + i32::from(used[c]) * way.life,
                    perms + i32::from(used[c]) * way.permanents,
                )
            })
        };
        let Some(payer) = self.payer else {
            return first(used);
        };
        // Which way each tap of each flexible class takes: every composition.
        let mut best: Option<(i32, i32)> = None;
        let mut picks: Vec<Vec<u16>> = flex
            .iter()
            .map(|&c| vec![0; self.classes[c].ways.len()])
            .collect();
        let mut state = Assign {
            used,
            flex,
            payer,
            priced,
            best: &mut best,
            budget: 256,
        };
        self.assign(0, &mut picks, &mut state);
        best.unwrap_or_else(|| first(used))
    }

    /// One recursion over the flexible classes: the ways their taps take.
    fn assign(&self, at: usize, picks: &mut [Vec<u16>], state: &mut Assign<'_>) {
        if state.budget == 0 {
            return;
        }
        let Some(&class) = state.flex.get(at) else {
            state.budget -= 1;
            // Leaf: the used taps with the ways picked, floating mana, and
            // the payer's cost.
            let mut derived: Vec<Class> = Vec::new();
            let mut price = (0, 0);
            let mut priced = 0_u16;
            for (c, class) in self.classes.iter().enumerate() {
                if class.floating {
                    derived.push(class.clone());
                } else if state.used[c] > 0 && !state.flex.contains(&c) {
                    let mut taken = class.clone();
                    taken.left = state.used[c];
                    taken.ways.clear();
                    derived.push(taken);
                    let way = class.ways.first();
                    price.0 += i32::from(state.used[c]) * way.map_or(class.life, |w| w.life);
                    price.1 +=
                        i32::from(state.used[c]) * way.map_or(class.permanents, |w| w.permanents);
                    if way.map_or(class.priced, |w| w.priced) {
                        priced += state.used[c];
                    }
                }
            }
            for (&c, taken) in state.flex.iter().zip(picks.iter()) {
                for (way, &n) in self.classes[c].ways.iter().zip(taken) {
                    if n == 0 {
                        continue;
                    }
                    let mut part = Class::new(n, way.colors, way.amount);
                    part.also.clone_from(&self.classes[c].also);
                    part.restricted.clone_from(&self.classes[c].restricted);
                    derived.push(part);
                    price.0 += i32::from(n) * way.life;
                    price.1 += i32::from(n) * way.permanents;
                    if way.priced {
                        priced += n;
                    }
                }
            }
            if state.priced.is_some_and(|wanted| wanted != priced) {
                return;
            }
            let local = Self {
                out: vec![
                    derived
                        .iter()
                        .map(|class| class.output(state.payer))
                        .collect(),
                ],
                forms: vec![self.forms[state.payer].clone()],
                own: vec![None],
                classes: derived,
                life: self.life,
                indivisible: self.indivisible,
                payer: None,
            };
            let zero = vec![0_u16; local.classes.len()];
            if local.fits(&zero, &[0]) && state.best.is_none_or(|seen| price > seen) {
                *state.best = Some(price);
            }
            return;
        };
        let ways = self.classes[class].ways.len();
        let taps = state.used[class];
        let mut counts = vec![0_u16; ways];
        self.deal_ways(taps, 0, &mut counts, &mut |this, taken| {
            picks[at].clone_from_slice(taken);
            this.assign(at + 1, picks, state);
        });
    }

    /// Calls `then` with every way of dealing `taps` taps out over the ways.
    fn deal_ways(
        &self,
        taps: u16,
        at: usize,
        counts: &mut Vec<u16>,
        then: &mut dyn FnMut(&Self, &[u16]),
    ) {
        if at + 1 == counts.len() {
            counts[at] = taps;
            then(self, counts);
            return;
        }
        for n in 0..=taps {
            counts[at] = n;
            self.deal_ways(taps - n, at + 1, counts, then);
        }
    }

    /// Whether the taps `used` alone, with the mana that floats, pay the
    /// payer's cost ([`Self::paying`]); with `priced`, by ways that make
    /// exactly that many priced taps. `false` without a payer. This is what
    /// makes a multiset of taps a *payment*: the runtime lists its candidates
    /// with it (`baylee_ai::mana`), where the labeler reads them off the walk.
    #[must_use]
    pub fn covers(&self, used: &[u16], priced: Option<u16>) -> bool {
        let Some(payer) = self.payer else {
            return false;
        };
        let flex: Vec<usize> = self
            .classes
            .iter()
            .zip(used)
            .enumerate()
            .filter(|(_, (class, used))| class.ways.len() > 1 && **used > 0)
            .map(|(at, _)| at)
            .collect();
        let mut best: Option<(i32, i32)> = None;
        let mut picks: Vec<Vec<u16>> = flex
            .iter()
            .map(|&c| vec![0; self.classes[c].ways.len()])
            .collect();
        let mut state = Assign {
            used,
            flex: &flex,
            payer,
            priced,
            best: &mut best,
            budget: 256,
        };
        self.assign(0, &mut picks, &mut state);
        best.is_some()
    }
    /// What the payment that taps `used` (per class) leaves.
    #[must_use]
    pub fn outcome(&self, used: &[u16]) -> Outcome {
        self.outcome_priced(used, None)
    }

    /// As [`Self::outcome`] for a payment with `priced` priced taps.
    #[must_use]
    pub fn outcome_priced(&self, used: &[u16], priced: Option<u16>) -> Outcome {
        let mut out = Outcome::default();
        for d in 0..self.demands() {
            if self.payer != Some(d) && self.fits(used, &[d]) {
                out.pay |= 1 << d;
            }
        }
        let paired = self.demands().min(PAIR_DEMANDS);
        for a in 0..paired {
            // A pair needs each of its demands to be payable alone.
            if out.pay >> a & 1 == 0 {
                continue;
            }
            for b in a + 1..paired {
                if out.pay >> b & 1 == 1 && self.fits(used, &[a, b]) {
                    out.pair |= 1 << pair_index(a, b);
                }
            }
        }
        let mut flex = Vec::new();
        for (at, (class, &used)) in self.classes.iter().zip(used).enumerate() {
            let left = i32::from(class.left.saturating_sub(used));
            if class.creature {
                out.creatures += left;
                out.power += class.power * left;
            }
            if class.ways.len() > 1 && used > 0 {
                flex.push(at);
            } else {
                let way = class.ways.first();
                out.life += i32::from(used) * way.map_or(class.life, |w| w.life);
                out.permanents += i32::from(used) * way.map_or(class.permanents, |w| w.permanents);
            }
        }
        if !flex.is_empty() {
            let (life, permanents) = self.flex_price(used, &flex, priced);
            out.life += life;
            out.permanents += permanents;
        }
        out
    }
}

/// The state of the recursion over the ways that [`Prepared::assign`] walks.
struct Assign<'a> {
    used: &'a [u16],
    flex: &'a [usize],
    payer: usize,
    priced: Option<u16>,
    best: &'a mut Option<(i32, i32)>,
    budget: usize,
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
        assert!(pays(
            &both,
            Demand::generic(0).pip(W | U, 1).pip(U, 1),
            &[0, 0]
        ));
    }

    #[test]
    fn x_is_the_one_given() {
        let lands = [Class::new(2, R, 1), Class::new(2, C, 1)];
        // {X}{R} with X = 3 takes all four lands, X = 4 does not fit.
        assert!(pays(
            &lands,
            Demand::generic(0).pip(R, 1).with_x(3),
            &[0, 0]
        ));
        assert!(!pays(
            &lands,
            Demand::generic(0).pip(R, 1).with_x(4),
            &[0, 0]
        ));
        assert!(!pays(
            &lands,
            Demand::generic(0).pip(R, 1).with_x(3),
            &[1, 0]
        ));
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
        assert!(!pays(
            &dual,
            Demand::generic(0).pip(U, 1).pip(B, 1).pip(R, 1),
            &[0, 0]
        ));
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

    #[test]
    fn an_alternative_cost_pays_as_well() {
        // {2}{U}{U} or {1}{U}: the cheap way fits two lands.
        let lands = [Class::new(2, U, 1)];
        let dear = Demand::generic(2).pip(U, 2);
        assert!(!pays(&lands, dear.clone(), &[0]));
        let either = dear.or(Demand::generic(1).pip(U, 1));
        assert!(pays(&lands, either.clone(), &[0]));
        assert!(!pays(&lands, either, &[1]));
    }

    #[test]
    fn phyrexian_pips_draw_on_life_not_on_lands() {
        let lands = [Class::new(1, B, 1)];
        let spell = Demand::generic(1).phyrexian(B, 1);
        // One Swamp: {1} paid, {B/P} by life.
        assert!(pays(&lands, spell.clone(), &[0]));
        let thin = Prepared::with_life(&lands, &[spell], 1);
        assert_eq!(thin.outcome(&[0]).pay, 0);
    }

    #[test]
    fn two_generic_pips_pay_a_colour_or_two() {
        // {2/W}{2/W}: two Plains, or one Plains and two others, or four others.
        let spell = Demand::generic(0).two_generic(W, 2);
        assert!(pays(&[Class::new(2, W, 1)], spell.clone(), &[0]));
        assert!(pays(
            &[Class::new(1, W, 1), Class::new(2, R, 1)],
            spell.clone(),
            &[0, 0]
        ));
        assert!(pays(&[Class::new(4, R, 1)], spell.clone(), &[0]));
        assert!(!pays(&[Class::new(3, R, 1)], spell, &[0]));
    }

    #[test]
    fn restricted_mana_pays_only_what_names_it() {
        // A Ziggurat-like land: one mana for demand 0 only.
        let mut ziggurat = Class::new(1, 0, 0);
        ziggurat.restricted.push((0b01, C, 1));
        let demands = [Demand::generic(1), Demand::generic(1)];
        let out = Prepared::new(&[ziggurat], &demands).outcome(&[0]);
        assert_eq!(out.pay, 0b01);
    }

    #[test]
    fn a_signet_needs_a_seed_and_nets_one() {
        // {1},{T}: Add {W}{U}. A Mountain and a Signet pay {W}{U}.
        let mut signet = Class::new(1, 0, 0);
        signet.convert = Some(Convert {
            colors: W,
            amount: 1,
            also: vec![(U, 1)],
            consumes: 1,
            consumes_colors: ALL,
        });
        let classes = [Class::new(1, R, 1), signet.clone()];
        assert!(pays(
            &classes,
            Demand::generic(0).pip(W, 1).pip(U, 1),
            &[0, 0]
        ));
        // Alone, the Signet has no seed.
        assert!(!pays(&[signet], Demand::generic(0).pip(W, 1), &[0]));
    }

    #[test]
    fn a_payment_costs_the_cheapest_ways_that_pay_the_spell() {
        // A painland: a free colourless tap and a coloured one for a life.
        let mut pain = Class::new(2, R | C, 1);
        pain.ways = vec![
            Way {
                colors: C,
                amount: 1,
                life: 0,
                permanents: 0,
                priced: false,
            },
            Way {
                colors: R,
                amount: 1,
                life: -1,
                permanents: 0,
                priced: true,
            },
        ];
        let spell = Demand::generic(1).pip(R, 1);
        let prepared = Prepared::new(&[pain.clone()], &[spell]).paying(0);
        // Two taps pay {1}{R}: one coloured, one free.
        assert_eq!(prepared.outcome(&[2]).life, -1);
        // A generic spell is paid with the free ways alone.
        let generic = Prepared::new(&[pain], &[Demand::generic(2)]).paying(0);
        assert_eq!(generic.outcome(&[2]).life, 0);
        // A payment known to make both taps priced pays the coloured way twice.
        assert_eq!(generic.outcome_priced(&[2], Some(2)).life, -2);
        assert_eq!(generic.outcome_priced(&[2], Some(0)).life, 0);
    }

    #[test]
    fn an_indivisible_tap_gives_one_colour_for_all_its_mana() {
        // A tap making two mana of one colour of {G,W}: {G}{W} is not payable.
        let druid = [Class::new(1, G | W, 2)];
        assert!(pays(&druid, Demand::generic(0).pip(G, 2), &[0]));
        assert!(!pays(&druid, Demand::generic(0).pip(G, 1).pip(W, 1), &[0]));
        // With a second one it is.
        let two = [Class::new(2, G | W, 2)];
        assert!(pays(&two, Demand::generic(0).pip(G, 1).pip(W, 1), &[0]));
    }
}
