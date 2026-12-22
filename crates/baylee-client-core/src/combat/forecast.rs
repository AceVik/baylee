//! A what-if for the declaration drawer, using only public battlefield
//! characteristics and the displayed lines. No hidden zones, card scripts,
//! inference of legal blocks or look-ahead into another player's choices.
//! The UI always labels this as an estimate without further blocks, effects
//! or responses. A split is just one possible assignment (CR 510.1).

use super::{Combat, LineEnd, LineKind};
use baylee_cards_dsl::KeywordSet as K;
use baylee_core::ids::ObjectId;
use baylee_view::{CounterKind, PlayerView, PublicObject};
use std::collections::BTreeMap;

mod cache;
pub use cache::ForecastCache;

/// One defender or a seat gaining life. Damage and life loss differ for
/// infect, and a planeswalker's controller does not lose its loyalty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Balance {
    /// Player (first affected head for a shared balance), planeswalker or battle.
    pub at: LineEnd,
    /// Life, loyalty or defense.
    pub before: i64,
    /// Estimated new total, including lifelink.
    pub after: i64,
    /// Gross damage to this defender.
    pub damage: i64,
    /// Additional poison counters on a player.
    pub poison: i64,
    /// Life gained from damage dealt by that player's creatures.
    pub gain: i64,
}

/// One possible outcome using current visible values.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Forecast {
    /// Defenders and players gaining life.
    pub balances: Vec<Balance>,
    /// Creatures expected to die, in stable order.
    pub deaths: Vec<ObjectId>,
    /// At least one combatant could distribute damage differently.
    pub split: bool,
}

struct Fighter<'a> {
    card: &'a PublicObject,
    power: i64,
    toughness: i64,
    marked: i64,
    dead: bool,
    defender: Option<LineEnd>,
    opponents: Vec<ObjectId>,
}

impl<'a> Fighter<'a> {
    fn new(card: &'a PublicObject) -> Option<Self> {
        // A shield, band or protection can change who assigns damage and
        // whether it is dealt at all. Never replace an unknown with zero.
        if card.counter_count(CounterKind::Shield) > 0
            || card.keywords & K::BANDING.union(K::PROTECTION_BLACK).bits() != 0
        {
            return None;
        }
        Some(Self {
            card,
            power: i64::from(card.power?),
            toughness: i64::from(card.toughness?),
            marked: i64::from(card.damage),
            dead: false,
            defender: None,
            opponents: Vec::new(),
        })
    }

    fn has(&self, key: K) -> bool {
        self.card.keywords & key.bits() != 0
    }

    fn strikes(&self, first: bool) -> bool {
        !self.dead
            && self.power > 0
            && (self.has(K::DOUBLE_STRIKE) || self.has(K::FIRST_STRIKE) == first)
    }

    fn hit(&mut self, hit: Hit) {
        if hit.keywords & K::WITHER.union(K::INFECT).bits() != 0 {
            self.power -= hit.amount;
            self.toughness -= hit.amount;
        } else {
            self.marked += hit.amount;
        }
        self.dead |= self.toughness <= 0
            || (!self.has(K::INDESTRUCTIBLE)
                && (self.marked >= self.toughness || hit.keywords & K::DEATHTOUCH.bits() != 0));
    }
}

#[derive(Clone, Copy)]
struct Hit {
    target: ObjectId,
    amount: i64,
    keywords: u128,
}

type Field<'a> = BTreeMap<ObjectId, Fighter<'a>>;

impl Forecast {
    /// Estimate the displayed declaration without changing it. None means
    /// incomplete or unsupported public data. A blank draft has no losses.
    #[must_use]
    pub fn read(view: &PlayerView, combat: &Combat) -> Option<Self> {
        if !view.combat.bands.is_empty() {
            return None;
        }
        let board: BTreeMap<_, _> = view.battlefield.iter().map(|o| (o.id, o)).collect();
        let mut out = Self::default();
        let mut field = Field::new();
        for line in &combat.lines {
            if !matches!(line.kind, LineKind::Attack | LineKind::Block) {
                continue;
            }
            if let std::collections::btree_map::Entry::Vacant(slot) = field.entry(line.from) {
                slot.insert(Fighter::new(board.get(&line.from)?)?);
            }
            if line.kind == LineKind::Attack {
                let attacker = field.get_mut(&line.from)?;
                if attacker.defender.replace(line.to).is_some() {
                    return None;
                }
                out.balance(view, line.to)?;
            }
        }
        for line in combat.lines.iter().filter(|l| l.kind == LineKind::Block) {
            let id = line.to.object()?;
            field.get_mut(&id)?.opponents.push(line.from);
            field.get_mut(&line.from)?.opponents.push(id);
        }
        if out.balances.is_empty()
            && let Some(at @ LineEnd::Seat(_)) = combat.focus
        {
            out.balance(view, at)?;
        }
        out.split = field.values().any(|f| f.opponents.len() > 1);
        // Collect the whole step before applying any hits. A creature dying
        // now still deals its damage, but cannot strike again (CR 510.4).
        let mut hits = Vec::new();
        for first in [true, false] {
            for f in field.values().filter(|f| f.strikes(first)) {
                out.strike(view, &field, f, &mut hits)?;
            }
            for hit in hits.drain(..) {
                field.get_mut(&hit.target)?.hit(hit);
            }
        }
        out.deaths = field
            .into_iter()
            .filter_map(|(id, f)| f.dead.then_some(id))
            .collect();
        Some(out)
    }

    fn balance(&mut self, view: &PlayerView, at: LineEnd) -> Option<&mut Balance> {
        if let Some(i) = self.balances.iter().position(|b| match (b.at, at) {
            (LineEnd::Seat(a), LineEnd::Seat(b)) => crate::decision::shares_turn(view, a, b),
            _ => b.at == at,
        }) {
            return self.balances.get_mut(i);
        }
        let before = match at {
            LineEnd::Seat(p) => i64::from(view.seat(p)?.life),
            LineEnd::Object(id) => {
                let o = view.battlefield.iter().find(|o| o.id == id)?;
                if o.counter_count(CounterKind::Shield) > 0 {
                    return None;
                }
                i64::from(o.loyalty.or_else(|| {
                    o.battle_protector
                        .map(|_| o.counter_count(CounterKind::Defense))
                })?)
            }
        };
        self.balances.push(Balance {
            at,
            before,
            after: before,
            damage: 0,
            poison: 0,
            gain: 0,
        });
        self.balances.last_mut()
    }

    fn strike(
        &mut self,
        view: &PlayerView,
        field: &Field<'_>,
        f: &Fighter<'_>,
        hits: &mut Vec<Hit>,
    ) -> Option<()> {
        // A creature can block multiple attackers, but has only one pool of
        // damage. Assign lethal in displayed order, then any excess to the
        // last creature unless the attacker has trample (CR 702.19).
        let mut left = f.power;
        let trample = f.defender.is_some() && f.has(K::TRAMPLE);
        let mut live = f
            .opponents
            .iter()
            .filter_map(|id| field.get(id))
            .filter(|other| !other.dead)
            .peekable();
        while let Some(other) = live.next() {
            let lethal = (other.toughness - other.marked).max(0);
            let amount = if !trample && live.peek().is_none() {
                left
            } else if f.has(K::DEATHTOUCH) {
                left.min(lethal).min(1)
            } else {
                left.min(lethal)
            };
            if amount > 0 {
                hits.push(Hit {
                    target: other.card.id,
                    amount,
                    keywords: f.card.keywords,
                });
                left -= amount;
            }
            if left == 0 {
                break;
            }
        }
        if left > 0
            && let Some(at) = f.defender
            && (trample || (f.opponents.is_empty() && view.combat.is_unblocked(f.card.id)))
        {
            let balance = self.balance(view, at)?;
            balance.damage += left;
            match at {
                LineEnd::Seat(_) if f.has(K::INFECT) => balance.poison += left,
                LineEnd::Seat(_) => balance.after -= left,
                LineEnd::Object(_) => balance.after = (balance.after - left).max(0),
            }
            left = 0;
        }
        if f.has(K::LIFELINK) && f.power > left {
            let balance = self.balance(view, LineEnd::Seat(f.card.controller))?;
            balance.gain += f.power - left;
            balance.after += f.power - left;
        }
        Some(())
    }
}

#[cfg(test)]
mod tests;
