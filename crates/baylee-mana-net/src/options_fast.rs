//! A fast, allocation-free engine for static payability.
//!
//! [`options::Prepared`] is the *definition* of what a payment leaves
//! payable. [`Fast`] answers exactly the same questions
//! ([`Fast::outcome`] is `Prepared::outcome_priced`, [`Fast::covers`] is
//! `Prepared::covers`) with the same bits, but owns all of its storage at a
//! fixed capacity, so a call allocates nothing, and it does the work once
//! where the reference repeats it (one supply per demand group instead of one
//! per form, one shared supply for all demands whose mana is the plain mana).
//!
//! Every answer equals the reference's; the fuzz tests at the bottom of this
//! file compare them on tens of thousands of random situations and boards.
//! Where the reference's arithmetic wraps (release builds), so does this
//! engine.
//!
//! # Capacities
//!
//! A situation outside them is refused by [`Fast::prepare`] with an
//! [`Overflow`]; the caller then uses the reference.
//!
//! * at most [`MAX_CLASSES`] classes ([`Overflow::Classes`]);
//! * at most [`MAX_DEMANDS`] demands are kept, as the reference does (the rest
//!   are dropped, not refused); a payer that is not among the kept demands is
//!   refused ([`Overflow::Demands`]);
//! * at most [`MAX_ALSO`] `also` entries per class and per converter
//!   ([`Overflow::Also`]);
//! * at most [`MAX_RESTRICTED`] restricted entries per class
//!   ([`Overflow::Restricted`]);
//! * at most [`MAX_WAYS`] ways per class ([`Overflow::Ways`]);
//! * at most [`FORMS_PER_DEMAND`] forms per demand: a demand with more (the
//!   reference truncates it) is refused with [`Overflow::Forms`], as is a cost
//!   with more than [`MAX_PIPS`] pip entries (with its Phyrexian and `{2/W}`
//!   groups), or more than [`KEPT_CAP`] forms alive while dominated ones are
//!   pruned.

use crate::options::{self, Class, Convert, Demand, Outcome, Way};

/// Colour subsets: six colours, so 64.
const SUBSETS: usize = 64;
/// All six colour bits.
const ALL: u8 = 63;
/// Most classes of a situation.
pub const MAX_CLASSES: usize = 48;
/// Most `also` entries of a class or a converter.
pub const MAX_ALSO: usize = 4;
/// Most restricted entries of a class.
pub const MAX_RESTRICTED: usize = 4;
/// Most ways of a class.
pub const MAX_WAYS: usize = 4;
/// Forms of one demand kept (the reference's `FORM_CAP`).
pub const FORMS_PER_DEMAND: usize = 24;
/// Pip entries of one reading of a cost while its forms are built.
pub const MAX_PIPS: usize = 16;
/// Forms alive at once while dominated ones are pruned.
pub const KEPT_CAP: usize = 96;
/// Colour choices of the indivisible taps tried before the relaxed answer is kept.
const CONFIG_CAP: usize = 512;
/// Converter use counts tried before only none and all are.
const COMBO_CAP: usize = 64;
/// Leaves of the ways recursion.
const WAYS_BUDGET: usize = 256;
/// Most supply entries: one per class, plus one per way of every flexible class.
const MAX_ITEMS: usize = MAX_CLASSES * (1 + MAX_WAYS);
/// Demands one outcome reports.
const DEMANDS: usize = options::MAX_DEMANDS;

/// Why a situation is outside the fast engine's fixed capacities; the caller
/// then uses the reference.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Overflow {
    /// More than [`MAX_CLASSES`] classes.
    Classes,
    /// The payer is not one of the demands kept.
    Demands,
    /// More than [`MAX_ALSO`] `also` entries in a class or a converter.
    Also,
    /// More than [`MAX_RESTRICTED`] restricted entries in a class.
    Restricted,
    /// More than [`MAX_WAYS`] ways in a class.
    Ways,
    /// A cost's forms do not fit the scratch space.
    Forms,
}

/// `ROW[colors][subset]` is 1 when the colour mask meets the subset.
static ROW: [[u32; SUBSETS]; SUBSETS] = rows();

const fn rows() -> [[u32; SUBSETS]; SUBSETS] {
    let mut table = [[0; SUBSETS]; SUBSETS];
    let mut colors = 0;
    while colors < SUBSETS {
        let mut subset = 0;
        while subset < SUBSETS {
            if colors & subset != 0 {
                table[colors][subset] = 1;
            }
            subset += 1;
        }
        colors += 1;
    }
    table
}

#[derive(Clone, Copy)]
struct Form {
    need: [u32; SUBSETS],
    generic: u32,
    life: u32,
}

const EMPTY_FORM: Form = Form {
    need: [0; SUBSETS],
    generic: 0,
    life: 0,
};

impl Form {
    #[inline]
    fn dominates(&self, other: &Self) -> bool {
        let mut ok = self.generic <= other.generic && self.life <= other.life;
        for (a, b) in self.need.iter().zip(&other.need) {
            ok &= a <= b;
        }
        ok
    }
}

#[derive(Clone, Copy)]
struct ConvRec {
    colors: u8,
    amount: u8,
    also: [(u8, u8); MAX_ALSO],
    also_n: u8,
    consumes: u8,
    consumes_colors: u8,
}

#[derive(Clone, Copy)]
struct ClassRec {
    left: u16,
    colors: u8,
    amount: u8,
    life: i32,
    permanents: i32,
    creature: bool,
    power: i32,
    floating: bool,
    priced: bool,
    also: [(u8, u8); MAX_ALSO],
    also_n: u8,
    conv: Option<ConvRec>,
    restricted: [(u64, u8, u8); MAX_RESTRICTED],
    restricted_n: u8,
    ways: [Way; MAX_WAYS],
    ways_n: u8,
}

const NO_WAY: Way = Way {
    colors: 0,
    amount: 0,
    life: 0,
    permanents: 0,
    priced: false,
};

const EMPTY_CLASS: ClassRec = ClassRec {
    left: 0,
    colors: 0,
    amount: 0,
    life: 0,
    permanents: 0,
    creature: false,
    power: 0,
    floating: false,
    priced: false,
    also: [(0, 0); MAX_ALSO],
    also_n: 0,
    conv: None,
    restricted: [(0, 0, 0); MAX_RESTRICTED],
    restricted_n: 0,
    ways: [NO_WAY; MAX_WAYS],
    ways_n: 0,
};

impl ClassRec {
    fn also(&self) -> &[(u8, u8)] {
        &self.also[..usize::from(self.also_n)]
    }

    fn restricted(&self) -> &[(u64, u8, u8)] {
        &self.restricted[..usize::from(self.restricted_n)]
    }

    fn ways(&self) -> &[Way] {
        &self.ways[..usize::from(self.ways_n)]
    }
}

fn len8(n: usize) -> u8 {
    u8::try_from(n).unwrap_or(u8::MAX)
}

fn record(class: &Class) -> Result<ClassRec, Overflow> {
    if class.also.len() > MAX_ALSO
        || class
            .convert
            .as_ref()
            .is_some_and(|c| c.also.len() > MAX_ALSO)
    {
        return Err(Overflow::Also);
    }
    if class.restricted.len() > MAX_RESTRICTED {
        return Err(Overflow::Restricted);
    }
    if class.ways.len() > MAX_WAYS {
        return Err(Overflow::Ways);
    }
    let mut rec = EMPTY_CLASS;
    rec.left = class.left;
    rec.colors = class.colors;
    rec.amount = class.amount;
    rec.life = class.life;
    rec.permanents = class.permanents;
    rec.creature = class.creature;
    rec.power = class.power;
    rec.floating = class.floating;
    rec.priced = class.priced;
    rec.also_n = len8(class.also.len());
    for (slot, &e) in rec.also.iter_mut().zip(&class.also) {
        *slot = e;
    }
    rec.conv = class.convert.as_ref().map(conv_record);
    rec.restricted_n = len8(class.restricted.len());
    for (slot, &e) in rec.restricted.iter_mut().zip(&class.restricted) {
        *slot = e;
    }
    rec.ways_n = len8(class.ways.len());
    for (slot, &e) in rec.ways.iter_mut().zip(&class.ways) {
        *slot = e;
    }
    Ok(rec)
}

fn conv_record(conv: &Convert) -> ConvRec {
    let mut rec = ConvRec {
        colors: conv.colors,
        amount: conv.amount,
        also: [(0, 0); MAX_ALSO],
        also_n: len8(conv.also.len()),
        consumes: conv.consumes,
        consumes_colors: conv.consumes_colors,
    };
    for (slot, &e) in rec.also.iter_mut().zip(&conv.also) {
        *slot = e;
    }
    rec
}

/// What one tap makes for demand `d`, from the plain mana and the restrictions.
fn output_of(colors: u8, amount: u8, restricted: &[(u64, u8, u8)], d: usize) -> (u8, u8) {
    let (mut colors, mut amount) = (colors & ALL, amount);
    for &(mask, c, a) in restricted {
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

#[inline]
fn add_units(units: &mut [u32; SUBSETS], colors: u8, count: u32) {
    let row = &ROW[usize::from(colors & ALL)];
    for (slot, &r) in units.iter_mut().zip(row) {
        *slot = slot.wrapping_add(count.wrapping_mul(r));
    }
}

#[inline]
fn sub_units_saturating(units: &mut [u32; SUBSETS], colors: u8, count: u32) {
    let row = &ROW[usize::from(colors & ALL)];
    for (slot, &r) in units.iter_mut().zip(row) {
        *slot = slot.saturating_sub(count.wrapping_mul(r));
    }
}

/// One tap group that goes into a supply.
#[derive(Clone, Copy)]
struct Tap {
    taps: u32,
    colors: u8,
    amount: u8,
    src: u8,
    conv: bool,
}

#[derive(Clone, Copy)]
struct Conv {
    taps: u32,
    src: u8,
    plain_on: bool,
    colors: u8,
    amount: u8,
}

/// What the taps left make, ready for the Hall check.
struct Supply {
    units: [u32; SUBSETS],
    seed: u32,
    choosers: [(u32, u8, u8); MAX_ITEMS],
    nch: usize,
    convs: [Conv; MAX_CLASSES],
    nconv: usize,
}

impl Supply {
    const EMPTY: Self = Self {
        units: [0; SUBSETS],
        seed: 0,
        choosers: [(0, 0, 0); MAX_ITEMS],
        nch: 0,
        convs: [Conv {
            taps: 0,
            src: 0,
            plain_on: false,
            colors: 0,
            amount: 0,
        }; MAX_CLASSES],
        nconv: 0,
    };

    #[inline]
    fn clear(&mut self) {
        self.units = [0; SUBSETS];
        self.seed = 0;
        self.nch = 0;
        self.nconv = 0;
    }

    #[inline]
    fn add(&mut self, classes: &[ClassRec], tap: Tap, indivisible: bool) {
        let Tap {
            taps,
            colors,
            amount,
            src,
            conv,
        } = tap;
        let class = &classes[usize::from(src)];
        let plain_on = amount > 0 && colors != 0;
        if plain_on {
            if indivisible && colors.count_ones() > 1 && amount > 1 {
                self.choosers[self.nch] = (taps, colors, amount);
                self.nch += 1;
            }
            let count = taps * u32::from(amount);
            add_units(&mut self.units, colors, count);
            self.seed += count;
            for &(c, a) in class.also() {
                let count = taps * u32::from(a);
                add_units(&mut self.units, c, count);
                self.seed += count;
            }
        }
        if conv && class.conv.is_some() {
            self.convs[self.nconv] = Conv {
                taps,
                src,
                plain_on,
                colors,
                amount,
            };
            self.nconv += 1;
        }
    }
}

/// Whether `need` and `generic` fit into `units`.
#[inline]
fn hall(need: &[u32; SUBSETS], generic: u32, units: &[u32; SUBSETS]) -> bool {
    let mut bad = false;
    for (n, u) in need[..SUBSETS - 1].iter().zip(&units[..SUBSETS - 1]) {
        bad |= n > u;
    }
    bad |= need[SUBSETS - 1] + generic > units[SUBSETS - 1];
    !bad
}

/// Whether the indivisible taps can pick colours so that the Hall check holds.
fn with_choosers(
    need: &[u32; SUBSETS],
    generic: u32,
    units: &[u32; SUBSETS],
    choosers: &[(u32, u8, u8)],
    budget: &mut usize,
) -> bool {
    let Some((&(taps, colors, amount), rest)) = choosers.split_first() else {
        return hall(need, generic, units);
    };
    let mut base = *units;
    let row = &ROW[usize::from(colors & ALL)];
    let count = taps.wrapping_mul(u32::from(amount));
    for (slot, &r) in base.iter_mut().zip(row) {
        *slot = slot.wrapping_sub(count.wrapping_mul(r));
    }
    deal(need, generic, &base, rest, colors, amount, taps, budget)
}

/// Deals `taps` taps out over the colours of `colours`, then asks the next choosers.
#[allow(clippy::too_many_arguments, reason = "One recursion's whole state")]
fn deal(
    need: &[u32; SUBSETS],
    generic: u32,
    base: &[u32; SUBSETS],
    rest: &[(u32, u8, u8)],
    colours: u8,
    amount: u8,
    taps: u32,
    budget: &mut usize,
) -> bool {
    if *budget == 0 {
        return true;
    }
    if colours == 0 {
        return false;
    }
    let colour = colours.isolate_lowest_one();
    let others = colours & !colour;
    if others == 0 {
        *budget = budget.saturating_sub(1);
        let mut with = *base;
        add_units(&mut with, colour, taps.wrapping_mul(u32::from(amount)));
        return with_choosers(need, generic, &with, rest, budget);
    }
    for n in 0..=taps {
        let mut with = *base;
        add_units(&mut with, colour, n.wrapping_mul(u32::from(amount)));
        if deal(need, generic, &with, rest, others, amount, taps - n, budget) {
            return true;
        }
    }
    false
}

/// The Hall check, then the indivisible taps if the relaxed one passes.
#[inline]
fn plain_fits(
    need: &[u32; SUBSETS],
    generic: u32,
    units: &[u32; SUBSETS],
    choosers: &[(u32, u8, u8)],
) -> bool {
    if !hall(need, generic, units) {
        return false;
    }
    choosers.is_empty() || {
        let mut budget = CONFIG_CAP;
        with_choosers(need, generic, units, choosers, &mut budget)
    }
}

/// Whether the reading `need` + `generic` fits `sup`, converters included.
fn solve(classes: &[ClassRec], need: &[u32; SUBSETS], generic: u32, sup: &Supply) -> bool {
    let choosers = &sup.choosers[..sup.nch];
    if plain_fits(need, generic, &sup.units, choosers) {
        return true;
    }
    if sup.nconv == 0 {
        return false;
    }
    let convs = &sup.convs[..sup.nconv];
    let total = convs
        .iter()
        .map(|c| c.taps as usize + 1)
        .try_fold(1_usize, usize::checked_mul)
        .unwrap_or(usize::MAX);
    let exhaustive = total <= COMBO_CAP;
    let tries = if exhaustive { total } else { 2 };
    let mut counts_buf = [0_u32; MAX_CLASSES];
    let counts = &mut counts_buf[..convs.len()];
    for combo in 1..tries {
        if exhaustive {
            let mut rest = combo;
            for (count, conv) in counts.iter_mut().zip(convs) {
                *count = u32::try_from(rest % (conv.taps as usize + 1)).unwrap_or(0);
                rest /= conv.taps as usize + 1;
            }
        } else {
            for (count, conv) in counts.iter_mut().zip(convs) {
                *count = conv.taps;
            }
        }
        if counts.iter().all(|&n| n == 0) {
            continue;
        }
        let mut units = sup.units;
        let mut need = *need;
        let mut generic = generic;
        let mut least = u32::MAX;
        let mut seed = sup.seed;
        for (conv, &n) in convs.iter().zip(counts.iter()) {
            if n == 0 {
                continue;
            }
            let class = &classes[usize::from(conv.src)];
            let Some(way) = &class.conv else { continue };
            least = least.min(u32::from(way.consumes));
            // A tap converts or makes its plain mana, not both.
            if conv.plain_on {
                let count = n * u32::from(conv.amount);
                sub_units_saturating(&mut units, conv.colors, count);
                seed = seed.saturating_sub(count);
                for &(c, a) in class.also() {
                    let count = n * u32::from(a);
                    sub_units_saturating(&mut units, c, count);
                    seed = seed.saturating_sub(count);
                }
            }
            add_units(&mut units, way.colors, n * u32::from(way.amount));
            for &(c, a) in &way.also[..usize::from(way.also_n)] {
                add_units(&mut units, c, n * u32::from(a));
            }
            let count = n * u32::from(way.consumes);
            if way.consumes_colors & ALL == ALL {
                generic += count;
            } else {
                let cc = usize::from(way.consumes_colors & ALL);
                for (subset, slot) in need.iter_mut().enumerate() {
                    if cc & !subset == 0 {
                        *slot += count;
                    }
                }
            }
        }
        // The first activation needs mana from a permanent that spends none.
        if seed < least {
            continue;
        }
        if plain_fits(&need, generic, &units, choosers) {
            return true;
        }
    }
    false
}

/// Whether the `life` a reading asks is there after the payment (`after`).
#[inline]
fn life_ok(life: u32, after: i32) -> bool {
    life == 0 || i32::try_from(life).unwrap_or(i32::MAX) <= after
}

/// The situation, read-only once prepared.
struct Model {
    nc: usize,
    nd: usize,
    life: i32,
    indivisible: bool,
    payer: Option<usize>,
    classes: [ClassRec; MAX_CLASSES],
    /// What one tap of class `c` makes for demand `d`: `out[d][c]`.
    out: [[(u8, u8); MAX_CLASSES]; DEMANDS],
    own: [Option<usize>; DEMANDS],
    /// What one tap of class `c` makes for a demand no restriction names.
    plain_out: [(u8, u8); MAX_CLASSES],
    /// Whether demand `d` sees the plain mana only and has no own permanent.
    plain: [bool; DEMANDS],
    forms: Box<[Form]>,
    nforms: [u8; DEMANDS],
}

/// Reused scratch, never reallocated.
struct Scratch {
    shared: Supply,
    shared_ready: bool,
    tmp: Supply,
    leaf: Supply,
    kept: Box<[Form]>,
}

/// A fast drop-in for [`options::Prepared`]'s `outcome_priced` and `covers`.
pub struct Fast {
    model: Model,
    scratch: Scratch,
}

impl Default for Fast {
    fn default() -> Self {
        Self::new()
    }
}

impl Fast {
    /// Empty engine; allocates its scratch once.
    #[must_use]
    pub fn new() -> Self {
        Self {
            model: Model {
                nc: 0,
                nd: 0,
                life: 0,
                indivisible: true,
                payer: None,
                classes: [EMPTY_CLASS; MAX_CLASSES],
                out: [[(0, 0); MAX_CLASSES]; DEMANDS],
                own: [None; DEMANDS],
                plain_out: [(0, 0); MAX_CLASSES],
                plain: [false; DEMANDS],
                forms: vec![EMPTY_FORM; DEMANDS * FORMS_PER_DEMAND].into_boxed_slice(),
                nforms: [0; DEMANDS],
            },
            scratch: Scratch {
                shared: Supply::EMPTY,
                shared_ready: false,
                tmp: Supply::EMPTY,
                leaf: Supply::EMPTY,
                kept: vec![EMPTY_FORM; KEPT_CAP].into_boxed_slice(),
            },
        }
    }

    /// Loads a situation, replacing the previous one: the reference's
    /// `Prepared::with_life(classes, demands, life)`, with `.splittable()` when
    /// `splittable` and `.paying(d)` for `payer`. Allocates nothing. On `Err`
    /// the engine holds no situation (zero classes and demands).
    ///
    /// # Errors
    ///
    /// An [`Overflow`] when the situation exceeds a capacity.
    pub fn prepare(
        &mut self,
        classes: &[Class],
        demands: &[Demand],
        life: i32,
        splittable: bool,
        payer: Option<usize>,
    ) -> Result<(), Overflow> {
        self.model.nc = 0;
        self.model.nd = 0;
        let result = self.load(classes, demands, life, splittable, payer);
        if result.is_err() {
            self.model.nc = 0;
            self.model.nd = 0;
        }
        result
    }

    fn load(
        &mut self,
        classes: &[Class],
        demands: &[Demand],
        life: i32,
        splittable: bool,
        payer: Option<usize>,
    ) -> Result<(), Overflow> {
        if classes.len() > MAX_CLASSES {
            return Err(Overflow::Classes);
        }
        let demands = &demands[..demands.len().min(DEMANDS)];
        if payer.is_some_and(|p| p >= demands.len()) {
            return Err(Overflow::Demands);
        }
        let m = &mut self.model;
        for (slot, class) in m.classes.iter_mut().zip(classes) {
            *slot = record(class)?;
        }
        for (d, demand) in demands.iter().enumerate() {
            build_forms(
                demand,
                &mut self.scratch.kept,
                &mut m.forms[d * FORMS_PER_DEMAND..(d + 1) * FORMS_PER_DEMAND],
                &mut m.nforms[d],
            )?;
        }
        m.nc = classes.len();
        m.nd = demands.len();
        m.life = life;
        m.indivisible = !splittable;
        m.payer = payer;
        for (plain, rec) in m.plain_out.iter_mut().zip(&m.classes[..m.nc]) {
            *plain = output_of(rec.colors, rec.amount, &[], 0);
        }
        for (d, demand) in demands.iter().enumerate() {
            let mut plain = demand.own.is_none();
            for (c, rec) in m.classes[..m.nc].iter().enumerate() {
                let out = output_of(rec.colors, rec.amount, rec.restricted(), d);
                m.out[d][c] = out;
                plain &= out == m.plain_out[c];
            }
            m.own[d] = demand.own;
            m.plain[d] = plain;
        }
        Ok(())
    }

    /// Demands kept (`Prepared::demands()`).
    #[must_use]
    pub fn demands(&self) -> usize {
        self.model.nd
    }

    /// `Prepared::outcome_priced(used, priced)`.
    ///
    /// # Panics
    ///
    /// When `used.len()` is not the number of classes.
    #[must_use]
    pub fn outcome(&mut self, used: &[u16], priced: Option<u16>) -> Outcome {
        let m = &self.model;
        assert_eq!(used.len(), m.nc, "one used count per class");
        let sc = &mut self.scratch;
        sc.shared_ready = false;
        let after = m.life_after(used);
        let mut out = Outcome::default();
        for d in 0..m.nd {
            if m.payer != Some(d) && m.fits_single(sc, used, after, d) {
                out.pay |= 1_u64 << d;
            }
        }
        let paired = m.nd.min(options::PAIR_DEMANDS);
        for a in 0..paired {
            // A pair needs each of its demands to be payable alone.
            if out.pay >> a & 1 == 0 {
                continue;
            }
            for b in a + 1..paired {
                if out.pay >> b & 1 == 1 && m.fits_pair(sc, used, after, a, b) {
                    out.pair |= 1 << options::pair_index(a, b);
                }
            }
        }
        let mut flex = [0_u8; MAX_CLASSES];
        let mut nflex = 0;
        let mut flex_mask = 0_u64;
        for (at, (class, &used)) in m.classes[..m.nc].iter().zip(used).enumerate() {
            let left = i32::from(class.left.saturating_sub(used));
            if class.creature {
                out.creatures += left;
                out.power += class.power * left;
            }
            if class.ways_n > 1 && used > 0 {
                flex[nflex] = len8(at);
                nflex += 1;
                flex_mask |= 1 << at;
            } else {
                let way = class.ways().first();
                out.life += i32::from(used) * way.map_or(class.life, |w| w.life);
                out.permanents += i32::from(used) * way.map_or(class.permanents, |w| w.permanents);
            }
        }
        if nflex > 0 {
            let flex = &flex[..nflex];
            let first = m.first_price(used, flex);
            let (life, permanents) = match m.payer {
                None => first,
                Some(payer) => {
                    let mut walk =
                        Walk::new(m, &mut sc.leaf, used, flex, flex_mask, payer, priced, false);
                    walk.assign(0);
                    walk.best.unwrap_or(first)
                }
            };
            out.life += life;
            out.permanents += permanents;
        }
        out
    }

    /// `Prepared::covers(used, priced)`.
    ///
    /// # Panics
    ///
    /// When `used.len()` is not the number of classes.
    #[must_use]
    pub fn covers(&mut self, used: &[u16], priced: Option<u16>) -> bool {
        let m = &self.model;
        assert_eq!(used.len(), m.nc, "one used count per class");
        let Some(payer) = m.payer else {
            return false;
        };
        let mut flex = [0_u8; MAX_CLASSES];
        let mut nflex = 0;
        let mut flex_mask = 0_u64;
        for (at, (class, &used)) in m.classes[..m.nc].iter().zip(used).enumerate() {
            if class.ways_n > 1 && used > 0 {
                flex[nflex] = len8(at);
                nflex += 1;
                flex_mask |= 1 << at;
            }
        }
        let mut walk = Walk::new(
            m,
            &mut self.scratch.leaf,
            used,
            &flex[..nflex],
            flex_mask,
            payer,
            priced,
            true,
        );
        walk.assign(0);
        walk.best.is_some()
    }
}

impl Model {
    /// The seat's life after every tap of `used` (the reference's `after`).
    fn life_after(&self, used: &[u16]) -> i32 {
        self.life
            + self.classes[..self.nc]
                .iter()
                .zip(used)
                .map(|(class, &used)| i32::from(used) * class.life)
                .sum::<i32>()
    }

    /// The life and permanents the taps of the flexible classes change with
    /// the first way of each.
    fn first_price(&self, used: &[u16], flex: &[u8]) -> (i32, i32) {
        flex.iter().fold((0, 0), |(life, perms), &c| {
            let c = usize::from(c);
            let way = self.classes[c].ways[0];
            (
                life + i32::from(used[c]) * way.life,
                perms + i32::from(used[c]) * way.permanents,
            )
        })
    }

    /// Whether the group's own permanents are left: `group` has one or two demands.
    fn own_ok(&self, used: &[u16], group: &[usize]) -> bool {
        for (at, &d) in group.iter().enumerate() {
            let Some(own) = self.own[d] else { continue };
            if own >= self.nc {
                return false;
            }
            let taken = group[..=at]
                .iter()
                .filter(|&&e| self.own[e] == Some(own))
                .count();
            if taken > usize::from(self.classes[own].left.saturating_sub(used[own])) {
                return false;
            }
        }
        true
    }

    /// Builds what the taps left make for the group (`a`, and `b` for a pair).
    fn build_supply(
        &self,
        sup: &mut Supply,
        used: &[u16],
        a: usize,
        b: Option<usize>,
        shared: bool,
    ) {
        sup.clear();
        for (at, class) in self.classes[..self.nc].iter().enumerate() {
            let mut taps = u32::from(class.left.saturating_sub(used[at]));
            if !shared {
                if self.own[a] == Some(at) {
                    taps = taps.saturating_sub(1);
                }
                if let Some(b) = b
                    && self.own[b] == Some(at)
                {
                    taps = taps.saturating_sub(1);
                }
            }
            if taps == 0 {
                continue;
            }
            let (colors, amount) = if shared {
                self.plain_out[at]
            } else if let Some(b) = b {
                let (x, y) = (self.out[a][at], self.out[b][at]);
                (x.0 & y.0, x.1.min(y.1))
            } else {
                self.out[a][at]
            };
            sup.add(
                &self.classes[..self.nc],
                Tap {
                    taps,
                    colors,
                    amount,
                    src: len8(at),
                    conv: true,
                },
                self.indivisible,
            );
        }
    }

    fn forms_of(&self, d: usize) -> &[Form] {
        &self.forms[d * FORMS_PER_DEMAND..d * FORMS_PER_DEMAND + usize::from(self.nforms[d])]
    }

    /// Whether demand `d` fits into what `used` leaves.
    fn fits_single(&self, sc: &mut Scratch, used: &[u16], after: i32, d: usize) -> bool {
        let forms = self.forms_of(d);
        if !forms.iter().any(|f| life_ok(f.life, after)) || !self.own_ok(used, &[d]) {
            return false;
        }
        let sup: &Supply = if self.plain[d] {
            if !sc.shared_ready {
                self.build_supply(&mut sc.shared, used, d, None, true);
                sc.shared_ready = true;
            }
            &sc.shared
        } else {
            self.build_supply(&mut sc.tmp, used, d, None, false);
            &sc.tmp
        };
        forms.iter().any(|f| {
            life_ok(f.life, after) && solve(&self.classes[..self.nc], &f.need, f.generic, sup)
        })
    }

    /// Whether demands `a < b` fit into what `used` leaves, together.
    fn fits_pair(&self, sc: &mut Scratch, used: &[u16], after: i32, a: usize, b: usize) -> bool {
        let (fa, fb) = (self.forms_of(a), self.forms_of(b));
        if fa.is_empty() || fb.is_empty() || !self.own_ok(used, &[a, b]) {
            return false;
        }
        let sup: &Supply = if self.plain[a] && self.plain[b] {
            if !sc.shared_ready {
                self.build_supply(&mut sc.shared, used, a, None, true);
                sc.shared_ready = true;
            }
            &sc.shared
        } else {
            self.build_supply(&mut sc.tmp, used, a, Some(b), false);
            &sc.tmp
        };
        let mut need = [0_u32; SUBSETS];
        for x in fa {
            for y in fb {
                let life = x.life + y.life;
                if !life_ok(life, after) {
                    continue;
                }
                for ((slot, p), q) in need.iter_mut().zip(&x.need).zip(&y.need) {
                    *slot = p + q;
                }
                if solve(&self.classes[..self.nc], &need, x.generic + y.generic, sup) {
                    return true;
                }
            }
        }
        false
    }
}

/// A group of taps of the derived situation the ways recursion checks.
#[derive(Clone, Copy)]
struct Derived {
    tap: Tap,
    life: i32,
    permanents: i32,
    priced: u16,
}

/// The recursion over the flexible classes: the ways their taps take.
struct Walk<'a> {
    m: &'a Model,
    sup: &'a mut Supply,
    used: &'a [u16],
    flex: &'a [u8],
    flex_mask: u64,
    payer: usize,
    priced: Option<u16>,
    best: Option<(i32, i32)>,
    budget: usize,
    stop_first: bool,
    picks: [[u16; MAX_WAYS]; MAX_CLASSES],
}

impl<'a> Walk<'a> {
    #[allow(clippy::too_many_arguments, reason = "One recursion's whole state")]
    fn new(
        m: &'a Model,
        sup: &'a mut Supply,
        used: &'a [u16],
        flex: &'a [u8],
        flex_mask: u64,
        payer: usize,
        priced: Option<u16>,
        stop_first: bool,
    ) -> Self {
        Self {
            m,
            sup,
            used,
            flex,
            flex_mask,
            payer,
            priced,
            best: None,
            budget: WAYS_BUDGET,
            stop_first,
            picks: [[0; MAX_WAYS]; MAX_CLASSES],
        }
    }

    fn assign(&mut self, at: usize) {
        if self.budget == 0 {
            return;
        }
        let Some(&class) = self.flex.get(at) else {
            self.budget -= 1;
            self.leaf();
            return;
        };
        let class = usize::from(class);
        let ways = usize::from(self.m.classes[class].ways_n);
        let mut counts = [0_u16; MAX_WAYS];
        self.deal_ways(at, self.used[class], 0, ways, &mut counts);
    }

    /// Recurses for every way of dealing `taps` taps out over the ways from `w` on.
    fn deal_ways(
        &mut self,
        at: usize,
        taps: u16,
        w: usize,
        ways: usize,
        counts: &mut [u16; MAX_WAYS],
    ) {
        if w + 1 == ways {
            counts[w] = taps;
            self.picks[at] = *counts;
            self.assign(at + 1);
            return;
        }
        for n in 0..=taps {
            if self.budget == 0 {
                return;
            }
            counts[w] = n;
            self.deal_ways(at, taps - n, w + 1, ways, counts);
        }
    }

    /// Calls `f` for every tap group of the derived situation, in the
    /// reference's order: floating classes as they are, the used taps of the
    /// other classes, then one group per way taken of every flexible class.
    fn derived(
        (m, used, flex, flex_mask, payer): (&Model, &[u16], &[u8], u64, usize),
        picks: &[[u16; MAX_WAYS]; MAX_CLASSES],
        mut f: impl FnMut(Derived),
    ) {
        let used_all = used;
        for (c, class) in m.classes[..m.nc].iter().enumerate() {
            let (colors, amount) = m.out[payer][c];
            let conv = class.conv.is_some();
            let src = len8(c);
            if class.floating {
                let tap = Tap {
                    taps: u32::from(class.left),
                    colors,
                    amount,
                    src,
                    conv,
                };
                f(Derived {
                    tap,
                    life: 0,
                    permanents: 0,
                    priced: 0,
                });
            } else if used_all[c] > 0 && flex_mask >> c & 1 == 0 {
                let used = used_all[c];
                let way = class.ways().first();
                let tap = Tap {
                    taps: u32::from(used),
                    colors,
                    amount,
                    src,
                    conv,
                };
                f(Derived {
                    tap,
                    life: i32::from(used) * way.map_or(class.life, |w| w.life),
                    permanents: i32::from(used) * way.map_or(class.permanents, |w| w.permanents),
                    priced: if way.map_or(class.priced, |w| w.priced) {
                        used
                    } else {
                        0
                    },
                });
            }
        }
        for (&c, taken) in flex.iter().zip(picks) {
            let class = &m.classes[usize::from(c)];
            for (way, &n) in class.ways().iter().zip(taken) {
                if n == 0 {
                    continue;
                }
                let (colors, amount) = output_of(way.colors, way.amount, class.restricted(), payer);
                let tap = Tap {
                    taps: u32::from(n),
                    colors,
                    amount,
                    src: c,
                    conv: false,
                };
                f(Derived {
                    tap,
                    life: i32::from(n) * way.life,
                    permanents: i32::from(n) * way.permanents,
                    priced: if way.priced { n } else { 0 },
                });
            }
        }
    }

    /// One way for every tap is chosen: its price, and whether the payer's
    /// cost is paid by the taps `used` and the floating mana alone.
    fn leaf(&mut self) {
        let mut price = (0_i32, 0_i32);
        let mut priced = 0_u16;
        let ctx = (self.m, self.used, self.flex, self.flex_mask, self.payer);
        Self::derived(ctx, &self.picks, |d| {
            price.0 += d.life;
            price.1 += d.permanents;
            priced += d.priced;
        });
        if self.priced.is_some_and(|wanted| wanted != priced) {
            return;
        }
        if self.best.is_some_and(|seen| price <= seen) {
            return;
        }
        let m = self.m;
        let nf = usize::from(m.nforms[self.payer]);
        let forms = &m.forms[self.payer * FORMS_PER_DEMAND..self.payer * FORMS_PER_DEMAND + nf];
        if !forms.iter().any(|f| life_ok(f.life, m.life)) {
            return;
        }
        let classes = &m.classes[..m.nc];
        let indivisible = m.indivisible;
        let sup = &mut *self.sup;
        sup.clear();
        Self::derived(ctx, &self.picks, |d| {
            // A group of no taps is no supply (the reference skips it).
            if d.tap.taps > 0 {
                sup.add(classes, d.tap, indivisible);
            }
        });
        let sup = &*self.sup;
        if forms
            .iter()
            .any(|f| life_ok(f.life, m.life) && solve(classes, &f.need, f.generic, sup))
        {
            self.best = Some(price);
            if self.stop_first {
                self.budget = 0;
            }
        }
    }
}

/// One reading of a cost while its forms are built.
#[derive(Clone, Copy)]
struct Choice {
    pips: [(u8, u16); MAX_PIPS],
    n: usize,
    generic: u32,
    life: u32,
}

const EMPTY_CHOICE: Choice = Choice {
    pips: [(0, 0); MAX_PIPS],
    n: 0,
    generic: 0,
    life: 0,
};

impl Choice {
    fn push(&mut self, mask: u8, count: u16) -> Result<(), Overflow> {
        let slot = self.pips.get_mut(self.n).ok_or(Overflow::Forms)?;
        *slot = (mask, count);
        self.n += 1;
        Ok(())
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

/// Which optional pips a cost pays in its other way: `by_life` Phyrexian, or
/// `by_generic` pips `{2/colour}`.
#[derive(Clone, Copy)]
enum Other {
    Life,
    Generic,
}

/// Expands every choice by one optional-pip group, keeping the first
/// [`FORMS_PER_DEMAND`] (the reference truncates after each group).
fn expand(
    cur: &[Choice; FORMS_PER_DEMAND],
    ncur: usize,
    group: (u8, u16),
    other: Other,
    next: &mut [Choice; FORMS_PER_DEMAND],
) -> Result<usize, Overflow> {
    let (mask, count) = group;
    let mut made = 0;
    for choice in &cur[..ncur] {
        for by_other in 0..=count {
            if made == FORMS_PER_DEMAND {
                // One form more than a demand keeps: the reference truncates
                // here, so this is refused and the engine uses the reference.
                return Err(Overflow::Forms);
            }
            let mut c = *choice;
            if count > by_other {
                c.push(mask, count - by_other)?;
            }
            match other {
                Other::Life => c.life += 2 * u32::from(by_other),
                Other::Generic => c.generic += 2 * u32::from(by_other),
            }
            next[made] = c;
            made += 1;
        }
    }
    Ok(made)
}

/// The reference's `forms_of`, into fixed storage: `slot` receives the forms
/// and `nforms` their number. `kept` is scratch for the pruning.
fn build_forms(
    demand: &Demand,
    kept: &mut [Form],
    slot: &mut [Form],
    nforms: &mut u8,
) -> Result<(), Overflow> {
    let mut kept_n = 0_usize;
    let main = (!demand.only_alternatives || demand.alternatives.is_empty()).then_some(demand);
    for cost in main.into_iter().chain(&demand.alternatives) {
        if cost.pips.len() > MAX_PIPS {
            return Err(Overflow::Forms);
        }
        let mut cur = [EMPTY_CHOICE; FORMS_PER_DEMAND];
        let mut next = [EMPTY_CHOICE; FORMS_PER_DEMAND];
        cur[0].generic = cost.generic;
        for &(mask, count) in &cost.pips {
            cur[0].push(mask, count)?;
        }
        let mut ncur = 1;
        for &group in &cost.phyrexian {
            ncur = expand(&cur, ncur, group, Other::Life, &mut next)?;
            std::mem::swap(&mut cur, &mut next);
        }
        for &group in &cost.two_generic {
            ncur = expand(&cur, ncur, group, Other::Generic, &mut next)?;
            std::mem::swap(&mut cur, &mut next);
        }
        for choice in &cur[..ncur] {
            let pips = &choice.pips[..choice.n];
            if pips.iter().any(|&(mask, count)| mask == 0 && count > 0) {
                continue;
            }
            let form = Form {
                need: need_row(pips),
                generic: choice.generic,
                life: choice.life,
            };
            if kept[..kept_n].iter().any(|other| other.dominates(&form)) {
                continue;
            }
            let mut keep = 0;
            for i in 0..kept_n {
                if !form.dominates(&kept[i]) {
                    kept[keep] = kept[i];
                    keep += 1;
                }
            }
            if keep == KEPT_CAP {
                return Err(Overflow::Forms);
            }
            kept[keep] = form;
            kept_n = keep + 1;
        }
    }
    if kept_n > FORMS_PER_DEMAND {
        return Err(Overflow::Forms);
    }
    let n = kept_n;
    slot[..n].copy_from_slice(&kept[..n]);
    *nforms = len8(n);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::Prepared;

    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        /// Uniform in `0..n` (n > 0).
        fn below(&mut self, n: u64) -> u64 {
            (self.next() >> 11) % n
        }

        fn range(&mut self, lo: i64, hi: i64) -> i64 {
            lo + i64::try_from(self.below(u64::try_from(hi - lo + 1).unwrap())).unwrap()
        }

        fn usize(&mut self, n: usize) -> usize {
            usize::try_from(self.below(n as u64)).unwrap()
        }

        fn chance(&mut self, percent: u64) -> bool {
            self.below(100) < percent
        }

        fn mask(&mut self) -> u8 {
            u8::try_from(self.below(64)).unwrap()
        }

        fn u8(&mut self, n: u64) -> u8 {
            u8::try_from(self.below(n)).unwrap()
        }

        fn u16(&mut self, n: u64) -> u16 {
            u16::try_from(self.below(n)).unwrap()
        }
    }

    struct Case {
        classes: Vec<Class>,
        demands: Vec<Demand>,
        life: i32,
        splittable: bool,
        payer: Option<usize>,
    }

    impl std::fmt::Debug for Case {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            writeln!(f, "classes: {:#?}", self.classes)?;
            writeln!(f, "demands: {:#?}", self.demands)?;
            write!(
                f,
                "life {} splittable {} payer {:?}",
                self.life, self.splittable, self.payer
            )
        }
    }

    fn reference(case: &Case) -> Prepared {
        let mut p = Prepared::with_life(&case.classes, &case.demands, case.life);
        if let Some(d) = case.payer {
            p = p.paying(d);
        }
        if case.splittable {
            p = p.splittable();
        }
        p
    }

    fn random_pair(rng: &mut Rng) -> (u8, u8) {
        let colors = if rng.chance(10) {
            rng.u8(256)
        } else {
            rng.mask()
        };
        (colors, rng.u8(3))
    }

    fn random_class(rng: &mut Rng, demands: usize) -> Class {
        let mut class = Class::new(rng.u16(5), rng.mask(), rng.u8(4));
        class.creature = rng.chance(25);
        class.power = i32::try_from(rng.below(4)).unwrap();
        class.life = -i32::try_from(rng.below(3)).unwrap();
        class.permanents = -i32::try_from(rng.below(2)).unwrap();
        class.priced = rng.chance(30);
        class.floating = rng.chance(10);
        for _ in 0..rng.below(3) {
            class.also.push(random_pair(rng));
        }
        if rng.chance(15) {
            class.convert = Some(Convert {
                colors: rng.mask(),
                amount: rng.u8(3),
                also: (0..rng.below(3)).map(|_| random_pair(rng)).collect(),
                consumes: rng.u8(3),
                consumes_colors: if rng.chance(50) { 63 } else { rng.mask() },
            });
        }
        for _ in 0..rng.below(3) {
            let named = rng.next() & ((1_u64 << demands) - 1);
            class.restricted.push((named, rng.mask(), rng.u8(3)));
        }
        if rng.chance(20) {
            for _ in 0..if rng.chance(50) { 2 } else { 3 } {
                class.ways.push(Way {
                    colors: rng.mask(),
                    amount: rng.u8(3),
                    life: -i32::try_from(rng.below(3)).unwrap(),
                    permanents: -i32::try_from(rng.below(2)).unwrap(),
                    priced: rng.chance(50),
                });
            }
        }
        class
    }

    fn random_simple(rng: &mut Rng) -> Demand {
        let mut demand = Demand::generic(u32::try_from(rng.below(6)).unwrap());
        for _ in 0..rng.below(4) {
            let mask = if rng.chance(3) { 0 } else { rng.mask() };
            demand.pips.push((mask, rng.u16(4)));
        }
        demand
    }

    fn random_demand(rng: &mut Rng, classes: usize) -> Demand {
        let mut demand = random_simple(rng);
        if rng.chance(15) {
            demand.own = Some(rng.usize(classes + 2));
        }
        for _ in 0..rng.below(3) {
            demand.phyrexian.push((rng.mask(), rng.u16(4)));
        }
        for _ in 0..rng.below(3) {
            demand.two_generic.push((rng.mask(), rng.u16(4)));
        }
        for _ in 0..rng.below(3) {
            demand.alternatives.push(random_simple(rng));
        }
        demand.only_alternatives = rng.chance(10);
        demand
    }

    fn random_case(rng: &mut Rng) -> Case {
        let nd = 1 + rng.usize(10);
        let nc = 1 + rng.usize(10);
        Case {
            classes: (0..nc).map(|_| random_class(rng, nd)).collect(),
            demands: (0..nd).map(|_| random_demand(rng, nc)).collect(),
            life: i32::try_from(rng.range(-2, 25)).unwrap(),
            splittable: rng.chance(50),
            payer: rng.chance(50).then(|| rng.usize(nd)),
        }
    }

    /// Lands only: basics, duals, painlands as ways, a Signet; 12 demands.
    fn realistic_case(rng: &mut Rng) -> Case {
        let mut classes = Vec::new();
        for _ in 0..=rng.below(3) {
            classes.push(Class::new(1 + rng.u16(4), 1 << rng.below(5), 1));
        }
        for _ in 0..rng.below(3) {
            let (a, b) = (rng.below(5), rng.below(5));
            classes.push(Class::new(1 + rng.u16(2), (1 << a) | (1 << b), 1));
        }
        for _ in 0..rng.below(3) {
            let colour = 1_u8 << rng.below(5);
            let mut pain = Class::new(1 + rng.u16(2), colour | 32, 1);
            pain.ways = vec![
                Way {
                    colors: 32,
                    amount: 1,
                    life: 0,
                    permanents: 0,
                    priced: false,
                },
                Way {
                    colors: colour,
                    amount: 1,
                    life: -1,
                    permanents: 0,
                    priced: true,
                },
            ];
            classes.push(pain);
        }
        if rng.chance(40) {
            let mut signet = Class::new(1, 0, 0);
            signet.convert = Some(Convert {
                colors: 1 << rng.below(5),
                amount: 1,
                also: vec![(1 << rng.below(5), 1)],
                consumes: 1,
                consumes_colors: 63,
            });
            classes.push(signet);
        }
        let demands = (0..12)
            .map(|_| {
                let mut d = Demand::generic(u32::try_from(rng.below(5)).unwrap());
                for _ in 0..rng.below(3) {
                    let mask = if rng.chance(20) {
                        (1 << rng.below(5)) | (1 << rng.below(5))
                    } else {
                        1 << rng.below(5)
                    };
                    d = d.pip(mask, 1 + rng.u16(2));
                }
                if rng.chance(10) {
                    d = d.phyrexian(1 << rng.below(5), 1);
                }
                d
            })
            .collect::<Vec<_>>();
        Case {
            classes,
            payer: rng.chance(60).then(|| rng.usize(demands.len())),
            demands,
            life: i32::try_from(rng.range(1, 20)).unwrap(),
            splittable: rng.chance(30),
        }
    }

    /// Runs the reference, `None` when it panics (debug builds trap overflow).
    #[cfg(not(target_family = "wasm"))]
    fn guarded<T>(f: impl FnOnce() -> T) -> Option<T> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
    }

    /// wasm aborts on a panic, so a panicking reference cannot be skipped:
    /// only the cases that never reach it run there (see `fuzz_random_situations`).
    #[cfg(target_family = "wasm")]
    fn guarded<T>(f: impl FnOnce() -> T) -> Option<T> {
        Some(f())
    }

    fn fuzz(rng: &mut Rng, cases: usize, make: fn(&mut Rng) -> Case) -> (usize, usize) {
        let mut fast = Fast::new();
        let (mut checks, mut skipped, mut refused) = (0, 0, 0_usize);
        let mut stats = [0_usize; 5];
        for _ in 0..cases {
            let case = make(rng);
            let loaded = fast.prepare(
                &case.classes,
                &case.demands,
                case.life,
                case.splittable,
                case.payer,
            );
            if loaded == Err(Overflow::Forms) {
                // Past the forms a demand keeps: the reference truncates, the
                // fast path refuses (and the engine asks the reference).
                refused += 1;
                continue;
            }
            loaded.unwrap();
            let prepared = reference(&case);
            assert_eq!(fast.demands(), prepared.demands());
            for _ in 0..6 {
                let used: Vec<u16> = case
                    .classes
                    .iter()
                    .map(|c| rng.u16(u64::from(c.left) + 2))
                    .collect();
                let priced = rng.chance(50).then(|| rng.u16(4));
                let want = guarded(|| {
                    (
                        prepared.outcome_priced(&used, priced),
                        prepared.covers(&used, priced),
                    )
                });
                let Some((outcome, covers)) = want else {
                    skipped += 1;
                    continue;
                };
                checks += 1;
                stats[0] += usize::from(covers);
                stats[1] += usize::from(outcome.pay != 0);
                stats[2] += usize::from(outcome.pair != 0);
                stats[3] += usize::from(outcome.life != 0);
                stats[4] += usize::from(
                    case.classes.iter().any(|c| c.convert.is_some()) && outcome.pay != 0,
                );
                let got = fast.outcome(&used, priced);
                assert_eq!(
                    got, outcome,
                    "outcome: used {used:?} priced {priced:?}\n{case:?}"
                );
                assert_eq!(
                    fast.covers(&used, priced),
                    covers,
                    "covers: used {used:?} priced {priced:?}\n{case:?}"
                );
            }
        }
        eprintln!("stats covers/pay/pair/life/conv: {stats:?}, {refused} refused for forms");
        (checks, skipped)
    }

    /// The random cases reach the reference's debug-only overflow (C3), which
    /// native builds skip by catching the panic; wasm has panic=abort.
    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn fuzz_random_situations() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let (checks, skipped) = fuzz(&mut rng, 24_000, random_case);
        eprintln!("random: {checks} checks, {skipped} skipped (reference panicked)");
        assert!(checks > 80_000);
    }

    #[test]
    fn fuzz_realistic_boards() {
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        let (checks, skipped) = fuzz(&mut rng, 6_000, realistic_case);
        eprintln!("realistic: {checks} checks, {skipped} skipped (reference panicked)");
        assert!(checks > 20_000);
    }

    #[test]
    fn one_engine_survives_different_situations() {
        // A big situation, then a small one, then the big one again.
        let mut rng = Rng(77);
        let mut fast = Fast::new();
        let big: Vec<Case> = (0..4).map(|_| random_case(&mut rng)).collect();
        for round in 0..30 {
            let case = &big[round % big.len()];
            let loaded = fast.prepare(
                &case.classes,
                &case.demands,
                case.life,
                case.splittable,
                case.payer,
            );
            if loaded == Err(Overflow::Forms) {
                continue;
            }
            loaded.unwrap();
            let prepared = reference(case);
            let used = vec![0_u16; case.classes.len()];
            if let Some(want) = guarded(|| prepared.outcome_priced(&used, None)) {
                assert_eq!(fast.outcome(&used, None), want);
            }
        }
    }

    #[test]
    fn overflows_are_reported() {
        let mut fast = Fast::new();
        let ok = vec![Class::new(1, 1, 1)];
        let demand = vec![Demand::generic(1)];
        assert_eq!(
            fast.prepare(
                &vec![Class::new(1, 1, 1); MAX_CLASSES + 1],
                &demand,
                20,
                false,
                None
            ),
            Err(Overflow::Classes)
        );
        assert_eq!(
            fast.prepare(
                &vec![Class::new(1, 1, 1); MAX_CLASSES],
                &demand,
                20,
                false,
                None
            ),
            Ok(())
        );
        let mut also = Class::new(1, 1, 1);
        also.also = vec![(1, 1); MAX_ALSO + 1];
        assert_eq!(
            fast.prepare(&[also], &demand, 20, false, None),
            Err(Overflow::Also)
        );
        let mut conv = Class::new(1, 1, 1);
        conv.convert = Some(Convert {
            also: vec![(1, 1); MAX_ALSO + 1],
            ..Convert::default()
        });
        assert_eq!(
            fast.prepare(&[conv], &demand, 20, false, None),
            Err(Overflow::Also)
        );
        let mut restricted = Class::new(1, 1, 1);
        restricted.restricted = vec![(1, 1, 1); MAX_RESTRICTED + 1];
        assert_eq!(
            fast.prepare(&[restricted], &demand, 20, false, None),
            Err(Overflow::Restricted)
        );
        let mut ways = Class::new(1, 1, 1);
        ways.ways = vec![Way::default(); MAX_WAYS + 1];
        assert_eq!(
            fast.prepare(&[ways], &demand, 20, false, None),
            Err(Overflow::Ways)
        );
        let mut pips = Demand::generic(0);
        pips.pips = vec![(1, 1); MAX_PIPS + 1];
        assert_eq!(
            fast.prepare(&ok, &[pips], 20, false, None),
            Err(Overflow::Forms)
        );
        assert_eq!(
            fast.prepare(&ok, &demand, 20, false, Some(1)),
            Err(Overflow::Demands)
        );
        // Too many demands are dropped, as the reference does.
        let many = vec![Demand::generic(1); DEMANDS + 5];
        assert_eq!(fast.prepare(&ok, &many, 20, false, None), Ok(()));
        assert_eq!(fast.demands(), DEMANDS);
        // And an engine that refused holds nothing, yet loads again.
        assert_eq!(
            fast.prepare(&ok, &demand, 20, false, Some(1)),
            Err(Overflow::Demands)
        );
        assert_eq!(fast.demands(), 0);
        assert_eq!(fast.prepare(&ok, &demand, 20, false, None), Ok(()));
        assert_eq!(fast.outcome(&[0], None).pay, 1);
    }

    #[test]
    fn forms_past_the_capacity_are_refused() {
        // Eight Phyrexian groups: past 24 forms, which the reference truncates
        // and the fast path refuses.
        let mut demand = Demand::generic(2).pip(3, 1);
        for i in 0..8 {
            demand = demand.phyrexian(1 << (i % 5), 3);
        }
        demand.alternatives.push(Demand::generic(1));
        let classes = [Class::new(3, 31, 1)];
        let mut fast = Fast::new();
        assert_eq!(
            fast.prepare(&classes, &[demand], 20, false, None),
            Err(Overflow::Forms)
        );
    }

    /// Timing smoke: nanoseconds per `outcome`, reference against fast.
    #[test]
    #[ignore = "prints timings; run with --release -- --ignored --nocapture"]
    fn timing_smoke() {
        let mut rng = Rng(12345);
        let mut cases = Vec::new();
        let mut uses = Vec::new();
        for _ in 0..300 {
            let case = realistic_case(&mut rng);
            let used: Vec<Vec<u16>> = (0..4)
                .map(|_| {
                    case.classes
                        .iter()
                        .map(|c| rng.u16(u64::from(c.left) + 1))
                        .collect()
                })
                .collect();
            cases.push(case);
            uses.push(used);
        }
        let prepared: Vec<Prepared> = cases.iter().map(reference).collect();
        let started = std::time::Instant::now();
        let mut sink = 0_u64;
        let mut calls = 0_u32;
        for (p, used) in prepared.iter().zip(&uses) {
            for u in used {
                sink ^= p.outcome_priced(u, None).pay;
                calls += 1;
            }
        }
        let reference_ns = started.elapsed().as_nanos() / u128::from(calls);
        let mut fast = Fast::new();
        let started = std::time::Instant::now();
        for (case, used) in cases.iter().zip(&uses) {
            fast.prepare(
                &case.classes,
                &case.demands,
                case.life,
                case.splittable,
                case.payer,
            )
            .unwrap();
            for u in used {
                sink ^= fast.outcome(u, None).pay;
            }
        }
        let fast_ns = started.elapsed().as_nanos() / u128::from(calls);
        println!(
            "outcome: reference {reference_ns} ns, fast {fast_ns} ns (prepare included) [{sink}]"
        );
        let started = std::time::Instant::now();
        for (case, used) in cases.iter().zip(&uses) {
            fast.prepare(
                &case.classes,
                &case.demands,
                case.life,
                case.splittable,
                case.payer,
            )
            .unwrap();
            for u in used {
                sink ^= u64::from(fast.covers(u, None));
            }
        }
        println!(
            "covers (fast, prepare included): {} ns [{sink}]",
            started.elapsed().as_nanos() / u128::from(calls)
        );
    }
}
