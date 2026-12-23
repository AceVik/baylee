//! A drafter only sees its own picks and the pack it is holding.
//! Integer scoring and pack-order ties keep timeouts reproducible.

use super::{BASICS, MIN_MAIN};
use baylee_cards::deckgen::profile::{self, CardProfile};
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes::enchantment::AURA;
use baylee_core::ids::CardIndex;
use baylee_core::mana::ManaSymbol;
use baylee_core::types::TypeSet;
use std::cmp::Reverse;
use std::sync::OnceLock;

const SPELLS: usize = 23;
/// With fewer spells than this a deck takes one more colour.
const FEWEST: usize = 21;
/// Lands of the pool that make both colours, at most.
const FIXERS: usize = 4;

/// What a drafter makes of one nonland card.
struct Spell {
    card: CardIndex,
    /// One bit for each of the 32 sets of colours, set where lands of these
    /// colours cast the card. A hybrid cost needs only one of its colours.
    castable: u32,
    pips: [u8; 6],
    creature: bool,
    cost: usize,
    value: i32,
}

/// The card as every drafter reads it, once per process.
fn spell(card: CardIndex) -> Option<&'static Spell> {
    static READ: OnceLock<Vec<OnceLock<Option<Spell>>>> = OnceLock::new();
    READ.get_or_init(|| {
        let places = baylee_cards::all()
            .last()
            .map_or(0, |def| def.index.get() + 1);
        (0..places).map(|_| OnceLock::new()).collect()
    })
    .get(card.get() as usize)?
    .get_or_init(|| Spell::read(card))
    .as_ref()
}

impl Spell {
    fn read(card: CardIndex) -> Option<Self> {
        let def = baylee_cards::by_index(card)?;
        let face = def.faces.first()?;
        if face.types.contains(TypeSet::LAND) {
            return None;
        }
        let profile = CardProfile::from_def(def);
        let cost = profile.mana_value.min(7) as usize;
        let mut value = [2, 5, 7, 8, 7, 6, 4, 0][cost];
        if profile.creature {
            let power = i32::from(face.power.unwrap_or_default());
            let size = power + i32::from(face.toughness.unwrap_or_default());
            value += (size - cost as i32).clamp(0, 6);
            if face.power == Some(0) {
                value -= 3;
            }
        }
        value += roles(&profile);
        if face.types.contains(TypeSet::PLANESWALKER) {
            value += 10;
        }
        if face.subtypes.contains(&AURA) && profile.roles & profile::ROLE_SPOT_REMOVAL == 0 {
            value -= 4;
        }
        // It asks for a card by name that the drafter most likely lacks.
        if profile.has_external_named_dependency {
            value -= 6;
        }
        // The land station cannot supply explicit colourless mana.
        if profile.pips[5] > 0 {
            value -= 12;
        }
        // No printed cost at all: only an ability can cast it.
        if face.mana_cost.symbols().next().is_none() {
            value -= 15;
        }
        Some(Self {
            card,
            castable: (0..32)
                .filter(|&lands| face.mana_cost.symbols().all(|symbol| pays(lands, symbol)))
                .fold(0, |sets, lands| sets | 1 << lands),
            pips: profile.pips,
            creature: profile.creature,
            cost,
            value,
        })
    }

    const fn castable(&self, colors: ColorSet) -> bool {
        self.castable >> colors.bits() & 1 == 1
    }
}

/// Whether lands of the colours in `lands` ([`ColorSet::bits`]) pay `symbol`.
fn pays(lands: u8, symbol: ManaSymbol) -> bool {
    match symbol {
        ManaSymbol::White
        | ManaSymbol::Blue
        | ManaSymbol::Black
        | ManaSymbol::Red
        | ManaSymbol::Green
        | ManaSymbol::Hybrid(_) => symbol.colors().bits() & lands != 0,
        // No land of the station makes these.
        ManaSymbol::Colorless | ManaSymbol::Snow => false,
        // Two generic mana or two life pay the others too.
        _ => true,
    }
}

fn roles(card: &CardProfile) -> i32 {
    use profile::{
        ROLE_BOARD_WIPE, ROLE_BURN_DRAIN, ROLE_CARD_DRAW, ROLE_COMBAT_TRICK, ROLE_COUNTERMAGIC,
        ROLE_EVASION, ROLE_FINISHER, ROLE_LORD_ANTHEM, ROLE_MANA_PRODUCER, ROLE_SPOT_REMOVAL,
        ROLE_TOKENS, ROLE_TUTOR,
    };
    const WORTH: [(u32, i32); 12] = [
        (ROLE_SPOT_REMOVAL, 8),
        (ROLE_BOARD_WIPE, 5),
        (ROLE_BURN_DRAIN, 3),
        (ROLE_CARD_DRAW, 3),
        (ROLE_TOKENS, 3),
        (ROLE_EVASION, 3),
        (ROLE_LORD_ANTHEM, 2),
        (ROLE_FINISHER, 2),
        (ROLE_MANA_PRODUCER, 2),
        (ROLE_COUNTERMAGIC, 1),
        (ROLE_TUTOR, 1),
        (ROLE_COMBAT_TRICK, 0),
    ];
    let mut worth = None;
    for (role, value) in WORTH {
        if card.roles & role != 0 {
            *worth.get_or_insert(0) += value;
        }
    }
    // A creature without a role is a body. Anything else does nothing a
    // drafter can name.
    worth.unwrap_or(if card.creature { 0 } else { -5 }).min(12)
}

/// Whether lands that make `made` (`WUBRG` letters) cast the card.
#[cfg(test)]
pub(super) fn casts(card: CardIndex, made: &str) -> bool {
    let colors = made
        .chars()
        .filter_map(Color::from_symbol)
        .map(ColorSet::of);
    spell(card).is_some_and(|spell| spell.castable(colors.fold(ColorSet::EMPTY, ColorSet::union)))
}

#[derive(Default)]
struct Plan {
    demand: [usize; 5],
    curve: [usize; 8],
    creatures: usize,
    count: usize,
}

impl Plan {
    fn add(&mut self, spell: &Spell) {
        for (total, pips) in self.demand.iter_mut().zip(spell.pips) {
            *total += usize::from(pips);
        }
        self.curve[spell.cost] += 1;
        self.creatures += usize::from(spell.creature);
        self.count += 1;
    }

    /// The card's worth beside the ones already here.
    fn score(&self, spell: &Spell) -> i32 {
        let mut value = spell.value;
        // Fifteen creatures in a deck, and the further behind, the sooner.
        let due = self.count * 15 / SPELLS;
        if spell.creature && self.creatures <= due {
            value += 6 + 2 * (due - self.creatures).min(5) as i32;
        }
        if self.curve[spell.cost] >= [1, 3, 6, 5, 4, 3, 2, 1][spell.cost] {
            value -= 5;
        }
        value
    }

    /// Take the best of `from` until the deck has its spells.
    fn fill(&mut self, main: &mut Vec<CardIndex>, mut from: Vec<&Spell>) {
        while main.len() < SPELLS && !from.is_empty() {
            // Rescored after every copy, for the curve and the creatures.
            let at = from
                .iter()
                .enumerate()
                .max_by_key(|(_, spell)| self.score(spell))
                .map_or(0, |(at, _)| at);
            let spell = from.remove(at);
            main.push(spell.card);
            self.add(spell);
        }
    }
}

/// How good a deck these colours give: the worth of its best spells.
fn strength(spells: &[&Spell], colors: ColorSet) -> i32 {
    let mut worth: Vec<_> = spells
        .iter()
        .filter(|spell| spell.castable(colors))
        .map(|spell| spell.value.max(0))
        .collect();
    worth.sort_unstable_by_key(|&value| Reverse(value));
    worth.iter().take(SPELLS).sum()
}

/// The two colours the pool is strongest in. The first of equals in WUBRG
/// order stands.
fn pair(spells: &[&Spell]) -> ColorSet {
    let mut best = (-1, ColorSet::EMPTY);
    for (i, a) in Color::ALL.into_iter().enumerate() {
        for b in Color::ALL.into_iter().skip(i + 1) {
            let colors = ColorSet::of(a).union(ColorSet::of(b));
            let strength = strength(spells, colors);
            if strength > best.0 {
                best = (strength, colors);
            }
        }
    }
    best.1
}

pub(super) fn pick(pool: &[CardIndex], pack: &[CardIndex]) -> usize {
    let spells: Vec<_> = pool.iter().copied().filter_map(spell).collect();
    let mut plan = Plan::default();
    for spell in &spells {
        plan.add(spell);
    }
    let colors = pair(&spells);
    // Free at first, then more and more bound to the colours of the pool.
    let picks = pool.len() as i32;
    pack.iter()
        .enumerate()
        .max_by_key(|&(_, &card)| {
            if let Some(spell) = spell(card) {
                let bound = if spell.castable(colors) {
                    (picks / 3).min(6)
                } else {
                    -picks.min(20)
                };
                plan.score(spell) + bound
            } else if fixes(card, colors) {
                7
            } else if baylee_cards::formats::is_basic_land(card) {
                -100
            } else {
                -50
            }
        })
        .map_or(0, |(at, _)| at)
}

fn fixes(card: CardIndex, colors: ColorSet) -> bool {
    let Some(def) = baylee_cards::by_index(card) else {
        return false;
    };
    if colors.is_empty() || !def.faces[0].types.contains(TypeSet::LAND) {
        return false;
    }
    let made = baylee_cards::produces::produces(def);
    colors.iter().all(|color| made.contains(color.symbol()))
}

pub(super) fn build(pool: &[CardIndex]) -> Vec<CardIndex> {
    let spells: Vec<_> = pool.iter().copied().filter_map(spell).collect();
    let two = pair(&spells);
    let mut colors = two;
    let mut chosen = Plan::default();
    let mut main = Vec::with_capacity(MIN_MAIN);
    let (mine, mut rest): (Vec<_>, Vec<_>) = spells.into_iter().partition(|s| s.castable(colors));
    chosen.fill(&mut main, mine);
    // Too few in two colours, so another one helps out. In a set of gold
    // cards even three may not be enough.
    while main.len() < FEWEST && !rest.is_empty() {
        let Some(wider) = Color::ALL
            .into_iter()
            .filter(|&color| !colors.contains(color))
            .map(|color| colors.union(ColorSet::of(color)))
            .max_by_key(|&colors| strength(&rest, colors))
        else {
            break;
        };
        colors = wider;
        let helps;
        (helps, rest) = rest.into_iter().partition(|s| s.castable(colors));
        chosen.fill(&mut main, helps);
    }
    main.extend(
        pool.iter()
            .copied()
            .filter(|&card| fixes(card, two))
            .take(FIXERS),
    );
    // Give a splash a few sources even when there is only one pip.
    let mut weights = [0; 5];
    for (at, color) in Color::ALL.into_iter().enumerate() {
        if colors.contains(color) && chosen.demand[at] > 0 {
            weights[at] = chosen.demand[at] + 4;
        }
    }
    let mut lands = [0; 5];
    while main.len() < MIN_MAIN {
        // Highest averages, comparing fractions by cross multiplication.
        let mut best = 0;
        for c in 1..5 {
            if weights[c] * (lands[best] + 1) > weights[best] * (lands[c] + 1) {
                best = c;
            }
        }
        lands[best] += 1;
        main.push(BASICS[best]);
    }
    main
}
