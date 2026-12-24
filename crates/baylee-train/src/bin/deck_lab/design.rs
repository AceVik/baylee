//! A learned association is evidence of co-occurrence, not a win probability.
//! Treat the ranked checker as authoritative even after a constrained edit.

use crate::synergy::Model;
use anyhow::{Result, bail, ensure};
use baylee_account::ranked::Format;
use baylee_cards::deckgen::{
    self, Archetype, CardProfile, Pool, Rng,
    profile::{
        MASK_CARD_ADVANTAGE, MASK_INTERACTION, MASK_RAMP, ROLE_DEATH_PAYOFF, ROLE_GY_FILLER,
        ROLE_GY_PAYOFF, ROLE_SAC_OUTLET, ROLE_TOKENS,
    },
    strategy,
    synergy::pair_synergy,
};
use baylee_core::ids::CardIndex;
use baylee_seat::deckbuild::{
    check::{Checker, Rows},
    lend,
};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) mod plan;
#[cfg(test)]
mod sacrifice;
#[cfg(test)]
pub(crate) use sacrifice::{report as report_sacrifice_coverage, sacrifice_contrasts};
mod swaps;

#[derive(Clone)]
pub(super) struct List {
    pub name: String,
    pub main: Vec<CardIndex>,
    pub leaders: Vec<CardIndex>,
}

fn name(id: CardIndex) -> String {
    baylee_cards::decks::whole_name(id)
        .map_or_else(|| baylee_seat::deckbuild::check::name_of(id), str::to_owned)
}

impl List {
    pub fn rows(&self) -> Rows {
        Rows {
            name: self.name.clone(),
            main: strategy::compute_multiset(&self.main, &[])
                .into_iter()
                .map(|(id, n)| format!("{n} {}", name(id)))
                .collect(),
            commanders: self.leaders.iter().copied().map(name).collect(),
            sideboard: Vec::new(),
        }
    }

    pub fn hash(&self) -> String {
        strategy::compute_deck_hash(
            &strategy::compute_multiset(&self.main, &self.leaders),
            &self.leaders,
        )
    }
}

#[derive(Serialize)]
pub(super) struct Edit {
    remove: String,
    add: String,
    learned_delta: f64,
    role_delta: f64,
    mechanical_delta: f64,
    package_delta: f64,
    early_answer_delta: f64,
    strongest_partner: Option<String>,
    pair_affinity: f64,
}

pub(super) struct Designer<'a> {
    pub checker: &'a Checker<'a>,
    pub format: Format,
    pub now: &'a str,
    pub model: &'a Model,
    pub pool: &'a Pool,
    pub cards: BTreeMap<CardIndex, &'a CardProfile>,
}

#[derive(Default, Clone, Copy)]
struct Roles {
    tokens: i32,
    outlet: i32,
    death: i32,
    fill: i32,
    payoff: i32,
    draw: i32,
    interaction: i32,
    ramp: i32,
    early: i32,
}

impl Roles {
    fn add(&mut self, c: &CardProfile, n: i32) {
        let has = |mask| i32::from(c.roles & mask != 0) * n;
        self.tokens += has(ROLE_TOKENS);
        self.outlet += has(ROLE_SAC_OUTLET);
        self.death += has(ROLE_DEATH_PAYOFF);
        self.fill += has(ROLE_GY_FILLER);
        self.payoff += has(ROLE_GY_PAYOFF);
        self.draw += has(MASK_CARD_ADVANTAGE);
        self.interaction += has(MASK_INTERACTION);
        self.ramp += has(MASK_RAMP);
        if c.mana_value <= 2 {
            self.early += has(MASK_INTERACTION);
        }
    }

    // Reward completing bottlenecks, not piling up more payoffs alone.
    fn sacrifice(self) -> i32 {
        self.tokens.min(self.outlet).min(self.death).min(3)
    }

    fn graveyard(self) -> i32 {
        self.fill.min(self.payoff).min(3)
    }

    fn packages(self) -> f64 {
        f64::from(self.sacrifice() * 2 + self.graveyard())
    }

    fn preserves(self, before: Self) -> bool {
        self.draw >= before.draw.min(5)
            && self.sacrifice() >= before.sacrifice()
            && self.graveyard() >= before.graveyard()
            && self.interaction >= before.interaction.min(6)
            && self.ramp >= before.ramp.min(4)
            && self.early >= before.early.min(3)
    }
}

#[derive(Clone, Copy, Default)]
struct Links {
    mechanical: f64,
    learned: f64,
    roles: f64,
}
impl Links {
    fn value(self) -> f64 {
        self.mechanical + self.learned + self.roles
    }
}

impl Designer<'_> {
    pub fn checked(&self, rows: &Rows) -> Result<List> {
        ensure!(
            rows.sideboard.is_empty(),
            "the offline builder only handles decks without sideboards"
        );
        let verdict = self.checker.check(self.format, rows, self.now);
        let Some(frozen) = verdict.frozen else {
            bail!("deck refused: {}", verdict.complaints.join(", "))
        };
        let ids = |cards: &[baylee_cards::decks::DeckCard]| {
            cards.iter().map(|c| c.index).collect::<Vec<_>>()
        };
        let main = ids(&frozen.loaded.main);
        let leaders = ids(&frozen.loaded.commanders);
        ensure!(
            main.iter()
                .chain(&leaders)
                .all(|c| self.cards.contains_key(c)),
            "deck includes cards outside the design pool or with unsupported deck choices"
        );
        Ok(List {
            name: rows.name.clone(),
            main,
            leaders,
        })
    }

    fn spells(&self, list: &List) -> Vec<CardIndex> {
        list.main
            .iter()
            .chain(&list.leaders)
            .copied()
            .filter(|id| !self.cards[id].land)
            .collect()
    }

    fn roles(&self, spells: &[CardIndex]) -> Roles {
        let mut roles = Roles::default();
        for id in spells {
            roles.add(self.cards[id], 1);
        }
        roles
    }

    fn pair(&self, a: CardIndex, b: CardIndex) -> Links {
        if a == b {
            return Links::default();
        }
        Links {
            mechanical: pair_synergy(self.cards[&a], self.cards[&b]).min(6.0) / 16.0,
            learned: self.model.affinity(a, b),
            // A card absent from the corpus can still share roles with cards
            // we saw. This is a separate, weaker prior than identity links.
            roles: self
                .model
                .role_affinity(self.cards[&a].roles, self.cards[&b].roles)
                * 0.5,
        }
    }

    fn links(&self, a: CardIndex, spells: &[CardIndex]) -> Links {
        let mut total = Links::default();
        for &b in spells {
            let pair = self.pair(a, b);
            total.learned += pair.learned;
            total.mechanical += pair.mechanical;
            total.roles += pair.roles;
        }
        total
    }

    pub fn describe(&self, list: &List) -> Value {
        let (archetype, tags, colors) = strategy::classify_deck_strategy(&list.main, &list.leaders);
        let spells = self.spells(list);
        let r = self.roles(&spells);
        let mut curve = [0; 8];
        for id in &spells {
            curve[self.cards[id].mana_value.min(7) as usize] += 1;
        }
        json!({"name":list.name,"deck_hash":list.hash(),"archetype":archetype,"tags":tags,
            "colors":strategy::color_string(colors),"commanders":list.rows().commanders,
            "lands":list.main.len()+list.leaders.len()-spells.len(),"spell_curve_0_to_7_plus":curve,
            "draw_or_selection":r.draw,"interaction":r.interaction,"early_interaction":r.early,"ramp":r.ramp,
            "tokens":r.tokens,"sacrifice_outlets":r.outlet,"death_payoffs":r.death,
            "graveyard_fill":r.fill,"graveyard_payoffs":r.payoff})
    }

    // Compare scaffolds on mean pair score to avoid favouring lower land counts.
    fn score(&self, list: &List) -> f64 {
        let spells = self.spells(list);
        let n = f64::from(u32::try_from(spells.len()).unwrap_or_default().max(2));
        let links: f64 = spells
            .iter()
            .map(|&id| self.links(id, &spells).value())
            .sum();
        links / (n * (n - 1.0)) + self.roles(&spells).packages() / n
    }

    pub fn build(&self, seed: u64, drafts: u32) -> Result<(List, Vec<Value>)> {
        self.draft(seed, drafts, Rng::new(seed).below(Archetype::ALL.len()))
    }

    pub fn draft(&self, seed: u64, drafts: u32, start: usize) -> Result<(List, Vec<Value>)> {
        let mut rng = Rng::new(seed);
        let mut best: Option<(f64, List)> = None;
        let mut trials = Vec::new();
        // Rotate successful archetypes. A rejected long Standard list should
        // not silently replace a planned control matchup with another aggro deck.
        for _ in 0..drafts * 16 {
            let sample = rng.next();
            let style = Archetype::ALL[(start + trials.len()) % Archetype::ALL.len()];
            let Ok(deck) = deckgen::generate(self.pool, lend::shape(self.format), style, sample)
            else {
                continue;
            };
            if self.format == Format::Standard && deck.main.len() != 60 {
                continue;
            }
            let list = List {
                name: deck.name,
                main: deck.main,
                leaders: deck.leaders,
            };
            if !self
                .checker
                .check(self.format, &list.rows(), self.now)
                .passed()
            {
                continue;
            }
            let score = self.score(&list);
            trials.push(json!({"seed":sample,"hash":list.hash(),"plan":list.name,"score":score}));
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, list));
            }
            if trials.len() == drafts as usize {
                break;
            }
        }
        ensure!(
            trials.len() == drafts as usize,
            "only {} of {drafts} requested decks passed the legality check",
            trials.len()
        );
        let Some((_, list)) = best else {
            bail!(
                "could not construct a legal {} deck from this pool",
                self.format.as_str()
            )
        };
        Ok((list, trials))
    }
}
