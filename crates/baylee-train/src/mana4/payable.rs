//! The census adapter of `baylee_mana_net::options`: the planner's reading of
//! a seat's mana sources (`manaplan::Source`), the classes of a walk and the
//! costs of the demands become the plain integers the static payability
//! function takes. The runtime adapter (client-core, baylee-ai) makes the
//! same mapping from the same `Source`s.
//!
//! What it cannot say is listed in `baylee_mana_net::options`; where the
//! source carries more than the model (a converter, a dear mode, a bonus) the
//! adapter maps it as follows, and the agreement report measures the cost:
//!
//! * a bundle is one class per colour, the same `left`;
//! * a dear mode widens the colours of the one tap;
//! * a converter adds its net gain (mana made less mana spent) as a class of
//!   its own, although it needs mana first;
//! * a bonus is one more mana of its colour a tap;
//! * life and permanent changes are per tap, read from the permanent: a
//!   land whose every way is priced costs a life, any other permanent
//!   is sacrificed.
use baylee_client_core::manaplan::Source;
use baylee_core::mana::{ManaColor, ManaCost, ManaSymbol};
use baylee_core::types::TypeSet;
use baylee_mana_net::options::{Class, Demand, Outcome, Prepared};
use baylee_view::PlayerView;

use super::explore::Class as WalkClass;

/// The X a variable cost is asked about.
pub const X_GIVEN: u32 = 1;

/// The static input of one situation.
pub struct StaticInput {
    prepared: Prepared,
    /// The walk class each static class was made from.
    origin: Vec<usize>,
    /// Walk classes no source said anything about: they supply nothing.
    pub unread: usize,
}

fn colour_bits(colors: &[ManaColor]) -> u8 {
    colors.iter().fold(0, |mask, color| mask | 1 << color.index())
}

/// The demand a cost makes, its `{X}` asked about at `x`.
#[must_use]
pub fn demand(cost: &ManaCost, x: u32) -> Demand {
    let mut out = Demand::generic(0);
    for (symbol, count) in cost.runs() {
        match symbol {
            ManaSymbol::Generic(n) => out.generic += n,
            ManaSymbol::Snow | ManaSymbol::HalfGeneric => out.generic += u32::from(count),
            ManaSymbol::Variable(_) => out = out.with_x(x * u32::from(count)),
            ManaSymbol::Infinite => out.generic += 1_000,
            ManaSymbol::Colorless => out = out.pip(1 << ManaColor::Colorless.index(), count),
            // Phyrexian pips may be paid with life: the model asks no mana for them.
            ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_) => {}
            other => out = out.pip(other.colors().bits(), count),
        }
    }
    out
}

impl StaticInput {
    /// Reads the classes of a walk through the sources the planner reads.
    #[must_use]
    pub fn new(
        view: &PlayerView,
        sources: &[Source],
        walk: &[WalkClass],
        demands: &[(ManaCost, Option<usize>)],
    ) -> Self {
        let mut classes = Vec::new();
        let mut origin = Vec::new();
        let mut main = vec![usize::MAX; walk.len()];
        let mut unread = 0;
        for (at, class) in walk.iter().enumerate() {
            let left = u16::try_from(class.members.len()).unwrap_or(u16::MAX);
            let Some(source) = class
                .members
                .first()
                .and_then(|&id| sources.iter().find(|source| source.id == id))
            else {
                unread += 1;
                main[at] = classes.len();
                origin.push(at);
                let mut empty = Class::new(left, 0, 0);
                empty.creature = class.creature;
                empty.power = class.power;
                classes.push(empty);
                continue;
            };
            main[at] = classes.len();
            let mut colors = colour_bits(&source.colors);
            let mut amount = source.amount.max(1);
            if let Some(dear) = &source.dear {
                colors |= colour_bits(&dear.colors);
                amount = amount.max(dear.amount);
            }
            let all_priced = !class.priced.is_empty() && class.priced.len() == class.taps.len();
            let land = class
                .members
                .first()
                .and_then(|&id| view.object(id))
                .is_some_and(|o| o.types.contains(TypeSet::LAND));
            let mut first = if source.bundle {
                let mut first = Class::new(left, 0, 1);
                if let Some(&color) = source.colors.first() {
                    first.colors = 1 << color.index();
                }
                first
            } else {
                Class::new(left, colors, amount)
            };
            first.creature = class.creature;
            first.power = class.power;
            if all_priced {
                if land {
                    first.life = -1;
                } else {
                    first.permanents = -1;
                }
            }
            classes.push(first);
            origin.push(at);
            let mut extra = |mask: u8, amount: u8| {
                if mask != 0 && amount > 0 {
                    classes.push(Class::new(left, mask, amount));
                    origin.push(at);
                }
            };
            if source.bundle {
                for color in source.colors.iter().skip(1) {
                    extra(1 << color.index(), 1);
                }
            }
            for color in &source.bonus {
                extra(1 << color.index(), 1);
            }
            if let Some(converter) = &source.converter {
                let spent = u8::try_from(converter.cost.len()).unwrap_or(u8::MAX);
                let made = u8::try_from(converter.mana()).unwrap_or(u8::MAX);
                extra(colour_bits(&converter.colors), made.saturating_sub(spent));
            }
        }
        let demands: Vec<Demand> = demands
            .iter()
            .map(|(cost, own)| {
                let mut demand = demand(cost, X_GIVEN);
                demand.own = own.map(|class| main[class]);
                demand
            })
            .collect();
        Self {
            prepared: Prepared::new(&classes, &demands),
            origin,
            unread,
        }
    }

    /// What the payment tapping `used` (per walk class) leaves.
    #[must_use]
    pub fn outcome(&self, used: &[u16]) -> Outcome {
        let used: Vec<u16> = self.origin.iter().map(|&at| used[at]).collect();
        self.prepared.outcome(&used)
    }
}

