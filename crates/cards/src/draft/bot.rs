//! A drafter only sees its own picks and the pack it is holding.
//! Integer scoring and pack-order ties keep timeouts reproducible.

use super::{BASICS, MIN_MAIN};
use crate::deckgen::profile::count_mana_pips;
use baylee_core::ids::CardIndex;
use baylee_core::types::TypeSet;
use std::cmp::Reverse;

const SPELLS: usize = 23;

struct Spell {
    card: CardIndex,
    pips: [u8; 6],
    creature: bool,
    cost: usize,
    value: i32,
}

impl Spell {
    fn read(card: CardIndex) -> Option<Self> {
        let face = crate::by_index(card)?.faces.first()?;
        if face.types.contains(TypeSet::LAND) {
            return None;
        }
        let pips = count_mana_pips(&face.mana_cost);
        let cost = face.mana_cost.cmc().min(7) as usize;
        let creature = face.types.contains(TypeSet::CREATURE);
        let mut value = [0, 5, 8, 8, 6, 4, 2, -3][cost];
        if creature {
            let size = i32::from(face.power.unwrap_or_default())
                + i32::from(face.toughness.unwrap_or_default());
            value += (size - cost as i32).clamp(0, 6);
        }
        if face.types.contains(TypeSet::PLANESWALKER) {
            value += 10;
        }
        // The land station cannot supply explicit colourless mana.
        if pips[5] > 0 {
            value -= 12;
        }
        Some(Self {
            card,
            pips,
            creature,
            cost,
            value,
        })
    }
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

    fn colors(&self) -> [usize; 2] {
        let mut colors = [0, 1, 2, 3, 4];
        colors.sort_by_key(|&c| Reverse(self.demand[c]));
        [colors[0], colors[1]]
    }

    fn score(&self, spell: &Spell, colors: [usize; 2], demand: &[usize; 5]) -> i32 {
        let mut value = spell.value;
        if spell.creature && self.creatures * SPELLS <= self.count * 15 {
            value += 6;
        }
        if self.curve[spell.cost] >= [1, 3, 6, 5, 4, 3, 2, 1][spell.cost] {
            value -= 5;
        }
        for (c, &pips) in demand.iter().enumerate() {
            if spell.pips[c] > 0 {
                if colors.contains(&c) {
                    value += pips.min(4) as i32;
                } else {
                    value -= (demand[colors[1]] * 3).min(18) as i32;
                }
            }
        }
        value
    }
}

pub(super) fn pick(pool: &[CardIndex], pack: &[CardIndex]) -> usize {
    let mut plan = Plan::default();
    for spell in pool.iter().copied().filter_map(Spell::read) {
        plan.add(&spell);
    }
    let colors = plan.colors();
    pack.iter()
        .enumerate()
        .max_by_key(|&(_, &card)| {
            if let Some(spell) = Spell::read(card) {
                plan.score(&spell, colors, &plan.demand)
            } else if fixes(card, colors) {
                7
            } else {
                -50
            }
        })
        .map_or(0, |(at, _)| at)
}

fn fixes(card: CardIndex, colors: [usize; 2]) -> bool {
    let Some(def) = crate::by_index(card) else {
        return false;
    };
    if !def.faces[0].types.contains(TypeSet::LAND) {
        return false;
    }
    let made = crate::produces::produces(def);
    colors
        .into_iter()
        .all(|c| made.contains(char::from(b"WUBRG"[c])))
}

pub(super) fn build(pool: &[CardIndex]) -> Vec<CardIndex> {
    let mut spells: Vec<_> = pool.iter().copied().filter_map(Spell::read).collect();
    let mut available = Plan::default();
    for spell in &spells {
        available.add(spell);
    }
    let colors = available.colors();
    let mut chosen = Plan::default();
    let mut main = Vec::with_capacity(MIN_MAIN);
    // Keep colours fixed from the full pool while rescoring curve slots
    // and creature density after each selected copy.
    while main.len() < SPELLS && !spells.is_empty() {
        let at = spells
            .iter()
            .enumerate()
            .max_by_key(|(_, spell)| chosen.score(spell, colors, &available.demand))
            .map_or(0, |(i, _)| i);
        let spell = spells.remove(at);
        main.push(spell.card);
        chosen.add(&spell);
    }
    // Give a splash a few sources even when there is only one pip.
    let weights = chosen
        .demand
        .map(|pips| if pips > 0 { pips + 4 } else { 0 });
    main.extend(
        pool.iter()
            .copied()
            .filter(|&card| fixes(card, colors))
            .take(4),
    );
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
