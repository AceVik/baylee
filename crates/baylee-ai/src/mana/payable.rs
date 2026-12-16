//! The census adapter of `baylee_mana_net::options`: the planner's reading of
//! a seat's mana sources (`manaplan::Source`), the classes of a walk and the
//! costs of the demands become the plain integers the static payability
//! function takes. The runtime adapter (client-core, baylee-ai) makes the
//! same mapping from the same `Source`s and the same `LegalActions`.
//!
//! [`Features`] switch the richer fields of P2c on one at a time, so that the
//! census can say which field closes how much of the gap to the walk (the
//! `BASE` set is what P2 measured):
//!
//! * `ALTERNATIVES`: the other ways to cast a card
//!   (`LegalActions::cast_ways`) as alternative costs of its demand; a spree
//!   card's printed cost alone is no way;
//! * `RESTRICTED`: restricted mana (`baylee_ai::spend::restricted_sources`
//!   with the spends `LegalActions::restricted_taps` names) pays only the
//!   demands that admit it;
//! * `SPENDING`: mana spent as another colour (`LegalActions::spell_spending`,
//!   the pool's `spending`) widens a demand's coloured pips;
//! * `CONVERT`: a converter (Signet, filter land) spends its cost first,
//!   instead of counting as a source of its net gain;
//! * `INDIVISIBLE`: a tap that makes several mana of one chosen colour does
//!   not split its mana between colours;
//! * `PHYREXIAN`: Phyrexian pips draw on life, `{2/W}` pips pay two generic;
//! * `X_ZERO`: `{X}` is asked at 0, not 1;
//! * `PRICE`: what one tap costs (the price kind and amount, per way: a
//!   painland's free tap and its coloured one) comes from the engine, and a
//!   payment costs the cheapest ways that still pay the spell;
//! * `POOL`: mana floating in the pool (restricted mana the engine names for
//!   a demand included) is there for every demand.
use std::collections::BTreeMap;

use baylee_client_core::manaplan::{Source, Tap};
use baylee_core::mana::{ManaColor, ManaCost, ManaSpending, ManaSymbol};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{LegalActions, Spend};
use baylee_mana_net::options::{Class, Convert, Demand, Outcome, Prepared, Way};
use baylee_view::PlayerView;

use super::classes::{Class as WalkClass, TapKind};

/// The X a variable cost is asked about by default.
pub const X_GIVEN: u32 = 1;

/// The richer fields in use, as bits.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Features(pub u32);

impl Features {
    /// What P2 measured: none of the richer fields.
    pub const BASE: Self = Self(0);
    /// Alternative costs of a card.
    pub const ALTERNATIVES: u32 = 1;
    /// Restricted mana.
    pub const RESTRICTED: u32 = 2;
    /// Spending mana as another colour.
    pub const SPENDING: u32 = 4;
    /// Converters spend first.
    pub const CONVERT: u32 = 8;
    /// Indivisible multi-mana taps.
    pub const INDIVISIBLE: u32 = 16;
    /// Phyrexian and `{2/W}` pips.
    pub const PHYREXIAN: u32 = 32;
    /// `{X}` at zero.
    pub const X_ZERO: u32 = 64;
    /// The price of a tap as the engine shows it.
    pub const PRICE: u32 = 128;
    /// Mana floating in the pool.
    pub const POOL: u32 = 256;
    /// Every field.
    pub const ALL: Self = Self(511);
    /// The names of the single fields, in bit order.
    pub const NAMES: [&'static str; 9] = [
        "alternative_costs",
        "restricted_mana",
        "spending_as_any_colour",
        "converters",
        "indivisible_taps",
        "phyrexian_two_generic",
        "x_zero",
        "tap_price",
        "floating_mana",
    ];

    /// Whether `bit` is on.
    #[must_use]
    pub const fn has(self, bit: u32) -> bool {
        self.0 & bit != 0
    }
}

/// What the adapter asks of the engine's view of one demand.
#[derive(Clone, Debug)]
pub struct DemandSpec {
    /// The effective price now, `{X}` at [`X_GIVEN`].
    pub cost: ManaCost,
    /// The same with `{X}` at zero.
    pub cost_x0: ManaCost,
    /// The walk class of the ability's own permanent.
    pub own: Option<usize>,
    /// What the payment is for, as restricted mana names it.
    pub spend: Option<Spend>,
    /// The prices of the card's other ways to cast it, `{X}` at zero.
    pub alternatives: Vec<ManaCost>,
    /// The printed price alone cannot be paid (a spree card's base cost).
    pub only_alternatives: bool,
}

/// Everything the adapter reads of the seat's offer.
pub struct Facts<'a> {
    /// The seat's view.
    pub view: &'a PlayerView,
    /// What the seat is offered.
    pub legal: &'a LegalActions,
    /// The planner's reading of the unrestricted sources.
    pub sources: &'a [Source],
    /// The planner's reading of the restricted taps.
    pub restricted: &'a [Source],
    /// The walk's classes.
    pub walk: &'a [WalkClass],
    /// Per walk class: the life and permanents one tap of each kind changes,
    /// as the engine's single-tap nodes show.
    pub prices: &'a [BTreeMap<TapKind, (i32, i32)>],
    /// The cost the payment itself pays: the spell being cast.
    pub spell: Option<&'a DemandSpec>,
    /// The seat's life before any tap.
    pub life: i32,
}

/// The plain integers of one situation, before any engine reads them: what
/// [`StaticInput`] hands the reference function and what the runtime hands
/// the fast one (`baylee_mana_net::options_fast`).
pub struct Parts {
    /// The classes: one per walk class, in order, then the mana that floats.
    pub classes: Vec<Class>,
    /// The demands: `specs` in order, then the spell being paid.
    pub demands: Vec<Demand>,
    /// The walk class each static class was made from; `usize::MAX` for mana
    /// floating in the pool.
    pub origin: Vec<usize>,
    /// Walk classes no source said anything about: they supply nothing.
    pub unread: usize,
    /// The demand the payment itself pays, where the price of a tap is read.
    pub payer: Option<usize>,
    /// Whether a tap's mana is read as splittable between colours.
    pub splittable: bool,
    /// The seat's life before any tap.
    pub life: i32,
}

/// The static input of one situation.
pub struct StaticInput {
    prepared: Prepared,
    /// The walk class each static class was made from; `usize::MAX` for mana
    /// floating in the pool.
    origin: Vec<usize>,
    /// Walk classes no source said anything about: they supply nothing.
    pub unread: usize,
}

fn colour_bits(colors: &[ManaColor]) -> u8 {
    colors
        .iter()
        .fold(0, |mask, color| mask | 1 << color.index())
}

/// `mask` widened by what `spending` lets other mana pay.
fn widen(mask: u8, spending: ManaSpending) -> u8 {
    let mut out = mask;
    for actual in ManaColor::ALL {
        if ManaColor::ALL.iter().any(|&required| {
            mask >> required.index() & 1 == 1 && spending.permits(actual, required)
        }) {
            out |= 1 << actual.index();
        }
    }
    out
}

/// The demand a cost makes, its `{X}` asked about at `x`. With `rich`,
/// Phyrexian and `{2/W}` pips are read as what they are; with `spending`,
/// coloured pips take the colours it lets pay them.
#[must_use]
pub fn demand_with(cost: &ManaCost, x: u32, rich: bool, spending: Option<ManaSpending>) -> Demand {
    let widen = |mask: u8| spending.map_or(mask, |spending| widen(mask, spending));
    let mut out = Demand::generic(0);
    for (symbol, count) in cost.runs() {
        match symbol {
            ManaSymbol::Generic(n) => out.generic += n,
            ManaSymbol::Snow | ManaSymbol::HalfGeneric => out.generic += u32::from(count),
            ManaSymbol::Variable(_) => out = out.with_x(x * u32::from(count)),
            ManaSymbol::Infinite => out.generic += 1_000,
            ManaSymbol::Colorless => {
                out = out.pip(widen(1 << ManaColor::Colorless.index()), count);
            }
            // Phyrexian pips may be paid with life: P2 asked no mana for them.
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_) if !rich => {}
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_) => {
                out = out.phyrexian(widen(symbol.colors().bits()), count);
            }
            ManaSymbol::TwoOrColor(_) if rich => {
                out = out.two_generic(widen(symbol.colors().bits()), count);
            }
            other => out = out.pip(widen(other.colors().bits()), count),
        }
    }
    out
}

/// The demand a cost makes, as P2 read it.
#[must_use]
pub fn demand(cost: &ManaCost, x: u32) -> Demand {
    demand_with(cost, x, false, None)
}

impl StaticInput {
    /// Reads the classes of a walk through the sources the planner reads.
    #[allow(clippy::too_many_lines, reason = "One mapping, source by source")]
    pub fn new(facts: &Facts<'_>, specs: &[DemandSpec], features: Features) -> Self {
        Self::new_after(facts, specs, features, None)
    }

    /// [`Self::new`] with each walk class pouring `after` (by class, as
    /// [`super::amounts_after`] reads it) where that is more than nothing:
    /// what an untapped source makes once the spell being paid has resolved.
    #[must_use]
    pub fn new_after(
        facts: &Facts<'_>,
        specs: &[DemandSpec],
        features: Features,
        after: Option<&[u8]>,
    ) -> Self {
        let parts = Parts::new_after(facts, specs, features, after);
        let mut prepared = Prepared::with_life(&parts.classes, &parts.demands, parts.life);
        if let Some(payer) = parts.payer {
            prepared = prepared.paying(payer);
        }
        if parts.splittable {
            prepared = prepared.splittable();
        }
        Self {
            prepared,
            origin: parts.origin,
            unread: parts.unread,
        }
    }

    /// What the payment tapping `used` (per walk class), `priced` of its taps priced, leaves.
    #[must_use]
    pub fn outcome(&self, used: &[u16], priced: u16) -> Outcome {
        let used: Vec<u16> = self
            .origin
            .iter()
            .map(|&at| used.get(at).copied().unwrap_or(0))
            .collect();
        self.prepared.outcome_priced(&used, Some(priced))
    }
}

impl Parts {
    /// Reads the classes of a walk through the sources the planner reads.
    #[must_use]
    pub fn new(facts: &Facts<'_>, specs: &[DemandSpec], features: Features) -> Self {
        Self::new_after(facts, specs, features, None)
    }

    /// [`Self::new`] with the amounts of `after` where given (see [`StaticInput::new_after`]).
    #[must_use]
    #[allow(clippy::too_many_lines, reason = "One mapping, source by source")]
    pub fn new_after(
        facts: &Facts<'_>,
        specs: &[DemandSpec],
        features: Features,
        after: Option<&[u8]>,
    ) -> Self {
        let Facts {
            view,
            legal,
            sources,
            restricted,
            walk,
            prices,
            spell,
            life,
        } = *facts;
        // The spell the payment pays is a demand of its own, last.
        let mut all_specs: Vec<&DemandSpec> = specs.iter().collect();
        all_specs.extend(spell);
        let rich_price = features.has(Features::PRICE);
        let mut classes = Vec::new();
        let mut origin = Vec::new();
        let mut main = vec![usize::MAX; walk.len()];
        let mut unread = 0;
        for (at, class) in walk.iter().enumerate() {
            let left = u16::try_from(class.members.len()).unwrap_or(u16::MAX);
            let first_id = class.members.first().copied();
            let source = first_id.and_then(|id| sources.iter().find(|source| source.id == id));
            let restricted_here: Vec<&Source> = if features.has(Features::RESTRICTED) {
                restricted
                    .iter()
                    .filter(|source| Some(source.id) == first_id)
                    .collect()
            } else {
                Vec::new()
            };
            main[at] = classes.len();
            origin.push(at);
            let mut base = Class::new(left, 0, 0);
            base.creature = class.creature;
            base.power = class.power;
            let price_of = |tap: Tap| {
                prices
                    .get(at)
                    .and_then(|by_tap| by_tap.get(&TapKind::of(tap)))
                    .copied()
                    .unwrap_or((0, 0))
            };
            if rich_price {
                if source.is_none() {
                    // A permanent no planner source reads: what its dearest tap costs.
                    let worst = prices
                        .get(at)
                        .into_iter()
                        .flat_map(BTreeMap::values)
                        .fold((0, 0), |(l, p), &(life, perms)| (l.min(life), p.min(perms)));
                    base.life = worst.0;
                    base.priced = !class.priced.is_empty();
                    base.permanents = worst.1;
                }
            } else if !class.priced.is_empty() && class.priced.len() == class.taps.len() {
                let land = first_id
                    .and_then(|id| view.object(id))
                    .is_some_and(|o| o.types.contains(TypeSet::LAND));
                if land {
                    base.life = -1;
                } else {
                    base.permanents = -1;
                }
            }
            if let Some(source) = source {
                let mut colors = colour_bits(&source.colors);
                let main_amount = after
                    .and_then(|after| after.get(at))
                    .copied()
                    .filter(|&grown| grown > 0)
                    .unwrap_or(source.amount)
                    .max(1);
                let mut amount = main_amount;
                if let Some(dear) = &source.dear {
                    colors |= colour_bits(&dear.colors);
                    amount = amount.max(dear.amount);
                }
                if source.bundle {
                    base.colors = source.colors.first().map_or(0, |c| 1 << c.index());
                    base.amount = 1;
                    for color in source.colors.iter().skip(1) {
                        base.also.push((1 << color.index(), 1));
                    }
                } else {
                    base.colors = colors;
                    base.amount = amount;
                }
                for color in &source.bonus {
                    base.also.push((1 << color.index(), 1));
                }
                if rich_price {
                    let main_price = price_of(source.tap);
                    if let Some(dear) = &source.dear {
                        let dear_price = price_of(dear.tap);
                        base.ways = vec![
                            Way {
                                colors: colour_bits(&source.colors),
                                amount: main_amount,
                                life: main_price.0,
                                priced: class.priced.contains(&TapKind::of(source.tap)),
                                permanents: main_price.1,
                            },
                            Way {
                                colors: colour_bits(&dear.colors),
                                amount: dear.amount,
                                life: dear_price.0,
                                priced: class.priced.contains(&TapKind::of(dear.tap)),
                                permanents: dear_price.1,
                            },
                        ];
                    } else {
                        base.life = main_price.0;
                        base.priced = class.priced.contains(&TapKind::of(source.tap));
                        base.permanents = main_price.1;
                    }
                }
                if let Some(converter) = &source.converter {
                    if features.has(Features::CONVERT) {
                        let mask = colour_bits(&converter.colors);
                        let mut way = Convert {
                            colors: mask,
                            amount: 1,
                            ..Convert::default()
                        };
                        if converter.bundle {
                            way.colors = converter.colors.first().map_or(0, |c| 1 << c.index());
                            for color in converter.colors.iter().skip(1) {
                                way.also.push((1 << color.index(), 1));
                            }
                        } else {
                            for _ in 1..converter.picks {
                                way.also.push((mask, 1));
                            }
                            if converter.picks == 0 {
                                way.amount = 0;
                            }
                        }
                        way.consumes = u8::try_from(converter.cost.len()).unwrap_or(u8::MAX);
                        let coloured = converter
                            .cost
                            .runs()
                            .filter(|(symbol, _)| !matches!(symbol, ManaSymbol::Generic(_)))
                            .fold(0_u8, |mask, (symbol, _)| mask | symbol.colors().bits());
                        way.consumes_colors = if coloured == 0 { 63 } else { coloured };
                        base.convert = Some(way);
                    } else {
                        // P2: its net gain is a source of its own.
                        let spent = u8::try_from(converter.cost.len()).unwrap_or(u8::MAX);
                        let made = u8::try_from(converter.mana()).unwrap_or(u8::MAX);
                        let gain = made.saturating_sub(spent);
                        let mask = colour_bits(&converter.colors);
                        if mask != 0 && gain > 0 {
                            base.also.push((mask, gain));
                        }
                    }
                }
            } else if restricted_here.is_empty() {
                unread += 1;
            }
            for taps in &restricted_here {
                let mut mask = 0_u64;
                for (d, spec) in all_specs.iter().enumerate().take(64) {
                    let admitted = spec.spend.is_some_and(|spend| {
                        legal.restricted_taps_for(spend).iter().any(|&(id, index)| {
                            id == taps.id && matches!(taps.tap, Tap::Ability(i) if i == index)
                        })
                    });
                    if admitted {
                        mask |= 1 << d;
                    }
                }
                if mask != 0 {
                    base.restricted
                        .push((mask, colour_bits(&taps.colors), taps.amount.max(1)));
                }
            }
            classes.push(base);
        }
        // Mana floating in the pool: never tapped, always there.
        if features.has(Features::POOL) {
            let pool = view
                .seat(view.decision_player.unwrap_or(view.seat))
                .map(|seat| seat.mana_pool);
            if let Some(pool) = pool {
                let counts = [
                    pool.white,
                    pool.blue,
                    pool.black,
                    pool.red,
                    pool.green,
                    pool.colorless,
                ];
                for (colour, &count) in counts.iter().enumerate() {
                    if count > 0 {
                        let mut floating =
                            Class::new(1, 1 << colour, u8::try_from(count).unwrap_or(u8::MAX));
                        floating.floating = true;
                        origin.push(usize::MAX);
                        classes.push(floating);
                    }
                }
            }
            // Restricted mana floating that a demand may use.
            for (d, spec) in all_specs.iter().enumerate().take(64) {
                let Some(spend) = spec.spend else { continue };
                for (colour, &count) in legal.restricted_floating_for(spend).iter().enumerate() {
                    if count > 0 {
                        let mut floating = Class::new(1, 0, 0);
                        floating.restricted.push((
                            1 << d,
                            1 << colour,
                            u8::try_from(count).unwrap_or(u8::MAX),
                        ));
                        floating.floating = true;
                        origin.push(usize::MAX);
                        classes.push(floating);
                    }
                }
            }
        }
        let pool_spending = view
            .seat(view.decision_player.unwrap_or(view.seat))
            .map(|seat| seat.mana_pool.spending);
        let rich = features.has(Features::PHYREXIAN);
        let x_zero = features.has(Features::X_ZERO);
        let demands: Vec<Demand> = all_specs
            .iter()
            .map(|spec| {
                let spending = features.has(Features::SPENDING).then(|| {
                    spec.spend
                        .and_then(|spend| legal.spell_spending_for(spend))
                        .or(pool_spending)
                        .unwrap_or_default()
                });
                let cost = if x_zero { &spec.cost_x0 } else { &spec.cost };
                let x = if x_zero { 0 } else { X_GIVEN };
                let mut demand = demand_with(cost, x, rich, spending);
                demand.own = spec.own.map(|class| main[class]);
                if features.has(Features::ALTERNATIVES) {
                    for alternative in &spec.alternatives {
                        demand = demand.or(demand_with(alternative, 0, rich, spending));
                    }
                    if spec.only_alternatives {
                        demand = demand.only_through_alternatives();
                    }
                }
                demand
            })
            .collect();
        Self {
            classes,
            demands,
            origin,
            unread,
            payer: (rich_price && spell.is_some()).then_some(specs.len()),
            splittable: !features.has(Features::INDIVISIBLE),
            life,
        }
    }
}
