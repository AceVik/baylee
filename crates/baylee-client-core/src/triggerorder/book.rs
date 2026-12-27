//! What this device keeps about sorting triggers: the rules of a game that
//! is still being played, and small counts of what was sorted how.
//!
//! One document beside the client's settings, never sent anywhere. It has an
//! end everywhere: so many games, so many combinations, so many orders of
//! each, the least recent first to go. A rule for one game is in it under the
//! game's own id, so it holds over a lost connection and a restart, and it
//! leaves with the game.

use super::TriggerKey;
use super::rule::{self, Rule, Rules};
use serde::{Deserialize, Serialize};

/// Games whose rules and counts are kept: more than one only while several
/// are unfinished.
pub const MAX_GAMES: usize = 8;
/// Combinations counted.
pub const MAX_COMBINATIONS: usize = 160;
/// Orders told apart for each.
pub const MAX_ORDERS: usize = 6;
/// The longest game id taken.
const MAX_ID: usize = 96;
/// The longest file read.
const MAX_TEXT: usize = 256 * 1024;
const VERSION: u8 = 1;

/// An order and how often it was chosen.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct Chosen {
    /// The abilities, the first to resolve first (`rule::write_keys`).
    o: String,
    /// How often.
    n: u32,
}

/// One combination of abilities.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct Combination {
    /// Its abilities, sorted.
    k: String,
    /// How often it was sorted.
    n: u32,
    /// The orders, the last one used at the end.
    o: Vec<Chosen>,
}

/// What a set of triggers brought, as far as it was certain.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Brought {
    /// Life the player gained, less what they lost.
    pub life: i64,
    /// Life the opponents lost, less what they gained.
    pub taken: i64,
    /// Cards the player drew.
    pub cards: i64,
}

impl Brought {
    fn add(&mut self, more: Self) {
        self.life = self.life.saturating_add(more.life);
        self.taken = self.taken.saturating_add(more.taken);
        self.cards = self.cards.saturating_add(more.cards);
    }

    /// Whether there is anything to say.
    #[must_use]
    pub const fn is_nothing(&self) -> bool {
        self.life == 0 && self.taken == 0 && self.cards == 0
    }
}

/// One game.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Game {
    /// The game's id and the seat.
    id: String,
    /// Its rules.
    r: Rules,
    /// How often each combination came up in it.
    c: Vec<(String, u32)>,
    /// The orders the player confirmed by hand in it, and how often each.
    h: Vec<(String, u32)>,
    /// Questions sorted.
    q: u32,
    /// Of those, answered by a rule.
    a: u32,
    /// What the sorted triggers brought.
    b: Brought,
}

/// The document.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Book {
    v: u8,
    /// Questions sorted in all.
    #[serde(default)]
    q: u64,
    /// Of those, answered by a rule.
    #[serde(default)]
    a: u64,
    /// The latest at the end.
    #[serde(default)]
    games: Vec<Game>,
    /// The latest used at the end.
    #[serde(default)]
    sets: Vec<Combination>,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            v: VERSION,
            q: 0,
            a: 0,
            games: Vec::new(),
            sets: Vec::new(),
        }
    }
}

/// What the sheet's little statistics say, read once as the question opens.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Counted {
    /// How often this combination came up in this game, this time not
    /// counted.
    pub in_game: u32,
    /// And in all.
    pub in_all: u32,
    /// The orders it was sorted in, the most often first.
    pub orders: Vec<(Vec<TriggerKey>, u32)>,
    /// The last of them.
    pub last: Option<Vec<TriggerKey>>,
    /// Questions a rule answered in this game, and in all.
    pub answered: (u32, u64),
    /// What sorted triggers brought in this game.
    pub brought: Brought,
    /// How often the player confirmed one order of this combination by hand
    /// in this game: the order they confirmed the most.
    pub by_hand: u32,
}

fn name(keys: &[TriggerKey]) -> Option<String> {
    let mut keys = keys.to_vec();
    keys.sort_unstable();
    keys.dedup();
    (!keys.is_empty() && keys.len() <= rule::MAX_KEYS).then(|| rule::write_keys(&keys))
}

/// An order of triggers as an order of abilities: each where its first
/// trigger stands. Nothing where one of them has no ability of its own.
#[must_use]
pub fn abilities(order: &[Option<TriggerKey>]) -> Option<Vec<TriggerKey>> {
    let mut keys = Vec::new();
    for key in order {
        let key = (*key)?;
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    Some(keys)
}

impl Book {
    /// Reads the device's file. `None` where it is not one: the caller puts
    /// it aside and begins anew.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        if text.len() > MAX_TEXT {
            return None;
        }
        let mut book: Self = serde_json::from_str(text).ok()?;
        if book.v != VERSION {
            return None;
        }
        book.games
            .retain(|game| !game.id.is_empty() && game.id.len() <= MAX_ID);
        book.sets
            .retain(|set| rule::read_keys(&set.k).is_some() && !set.o.is_empty());
        for set in &mut book.sets {
            set.o.retain(|one| rule::read_keys(&one.o).is_some());
        }
        book.trim();
        Some(book)
    }

    /// The file.
    #[must_use]
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    fn trim(&mut self) {
        let over = |len: usize, most: usize| ..len.saturating_sub(most);
        self.games.drain(over(self.games.len(), MAX_GAMES));
        self.sets.drain(over(self.sets.len(), MAX_COMBINATIONS));
        for set in &mut self.sets {
            set.o.drain(over(set.o.len(), MAX_ORDERS));
        }
        for game in &mut self.games {
            game.c.drain(over(game.c.len(), MAX_COMBINATIONS));
            game.h.drain(over(game.h.len(), MAX_COMBINATIONS));
        }
    }

    fn game(&self, id: &str) -> Option<&Game> {
        self.games.iter().find(|game| game.id == id)
    }

    /// The game, opened where it is new and moved to the end.
    fn game_mut(&mut self, id: &str) -> Option<&mut Game> {
        if id.is_empty() || id.len() > MAX_ID {
            return None;
        }
        let game = match self.games.iter().position(|game| game.id == id) {
            Some(at) => self.games.remove(at),
            None => Game {
                id: id.to_owned(),
                ..Game::default()
            },
        };
        self.games.push(game);
        self.trim();
        self.games.last_mut()
    }

    /// The rules of this game.
    #[must_use]
    pub fn rules(&self, id: &str) -> Option<&Rules> {
        self.game(id).map(|game| &game.r)
    }

    /// Lays a rule down for this game. Answers whether it could.
    pub fn lay(&mut self, id: &str, rule: Rule) -> bool {
        self.game_mut(id).is_some_and(|game| {
            game.r.lay(rule);
            true
        })
    }

    /// Changes this game's rules. Answers what `edit` does.
    pub fn change(&mut self, id: &str, edit: impl FnOnce(&mut Rules) -> bool) -> bool {
        self.games
            .iter_mut()
            .find(|game| game.id == id)
            .is_some_and(|game| edit(&mut game.r))
    }

    /// The game is over: its rules and its own counts go. Answers whether
    /// there was anything.
    pub fn end(&mut self, id: &str) -> bool {
        let before = self.games.len();
        self.games.retain(|game| game.id != id);
        self.games.len() < before
    }

    /// Counts one sorted question.
    pub fn count(
        &mut self,
        id: &str,
        order: &[Option<TriggerKey>],
        by_rule: bool,
        brought: Brought,
    ) {
        self.q = self.q.saturating_add(1);
        self.a = self.a.saturating_add(u64::from(by_rule));
        let order = abilities(order);
        let set = order.as_deref().and_then(name);
        let written = order.as_deref().map(rule::write_keys);
        if let Some(game) = self.game_mut(id) {
            game.q = game.q.saturating_add(1);
            game.a = game.a.saturating_add(u32::from(by_rule));
            game.b.add(brought);
            if let Some(set) = &set {
                match game.c.iter_mut().find(|(known, _)| known == set) {
                    Some((_, times)) => *times = times.saturating_add(1),
                    None => game.c.push((set.clone(), 1)),
                }
            }
            if let Some(order) = written.filter(|_| !by_rule && set.is_some()) {
                match game.h.iter_mut().find(|(known, _)| *known == order) {
                    Some((_, times)) => *times = times.saturating_add(1),
                    None => game.h.push((order, 1)),
                }
            }
        }
        if let (Some(set), Some(order)) = (set, order) {
            let mut one = match self.sets.iter().position(|known| known.k == set) {
                Some(at) => self.sets.remove(at),
                None => Combination {
                    k: set,
                    n: 0,
                    o: Vec::new(),
                },
            };
            one.n = one.n.saturating_add(1);
            let order = rule::write_keys(&order);
            let mut chosen = match one.o.iter().position(|known| known.o == order) {
                Some(at) => one.o.remove(at),
                None => Chosen { o: order, n: 0 },
            };
            chosen.n = chosen.n.saturating_add(1);
            one.o.push(chosen);
            self.sets.push(one);
        }
        self.trim();
    }

    /// What is known about this combination.
    #[must_use]
    pub fn counted(&self, id: &str, keys: &[Option<TriggerKey>]) -> Counted {
        let set = abilities(keys).as_deref().and_then(name);
        let game = self.game(id);
        let known = set
            .as_ref()
            .and_then(|set| self.sets.iter().find(|known| known.k == *set));
        let mut orders: Vec<(Vec<TriggerKey>, u32)> = known
            .into_iter()
            .flat_map(|known| known.o.iter().rev())
            .filter_map(|one| Some((rule::read_keys(&one.o)?, one.n)))
            .collect();
        let last = orders.first().map(|(order, _)| order.clone());
        orders.sort_by_key(|(_, times)| std::cmp::Reverse(*times));
        let orders_in_game = game
            .filter(|_| set.is_some())
            .into_iter()
            .flat_map(|game| &game.h);
        Counted {
            in_game: game
                .zip(set.as_ref())
                .and_then(|(game, set)| game.c.iter().find(|(known, _)| known == set))
                .map_or(0, |(_, times)| *times),
            in_all: known.map_or(0, |known| known.n),
            orders,
            last,
            answered: (game.map_or(0, |game| game.a), self.a),
            brought: game.map_or_else(Brought::default, |game| game.b),
            by_hand: orders_in_game
                .filter(|(known, _)| {
                    rule::read_keys(known).as_deref().and_then(name).as_ref() == set.as_ref()
                })
                .map(|(_, times)| *times)
                .max()
                .unwrap_or_default(),
        }
    }

    /// Forgets every count. The rules of a game in play stay: they are no
    /// statistics.
    pub fn forget_counts(&mut self) {
        self.q = 0;
        self.a = 0;
        self.sets.clear();
        self.games.retain(|game| !game.r.is_empty());
        for game in &mut self.games {
            *game = Game {
                id: std::mem::take(&mut game.id),
                r: std::mem::take(&mut game.r),
                ..Game::default()
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Waiting;
    use super::super::facts::Facts;
    use super::*;
    use baylee_core::ids::{AbilityRef, CardIndex};

    fn key(card: u32) -> TriggerKey {
        TriggerKey::Card(AbilityRef::new(CardIndex::new(card), 0))
    }

    fn keys(cards: &[u32]) -> Vec<Option<TriggerKey>> {
        cards
            .iter()
            .map(|card| (*card != 0).then(|| key(*card)))
            .collect()
    }

    fn rule(cards: &[u32]) -> Rule {
        let waiting: Vec<Waiting> = cards
            .iter()
            .map(|card| Waiting {
                key: Some(key(*card)),
                source: None,
                twin: *card,
                facts: Facts::default(),
            })
            .collect();
        let order: Vec<usize> = (0..cards.len()).collect();
        Rule::of(&waiting, &order, &order).expect("a rule")
    }

    #[test]
    fn a_rule_of_a_game_outlives_a_restart_and_not_the_game() {
        let mut book = Book::default();
        assert!(book.lay("one/0", rule(&[1, 2])));
        assert!(book.lay("two/0", rule(&[2, 1])));
        let mut read = Book::read(&book.text()).expect("our own file");
        assert_eq!(read, book);
        assert_eq!(read.rules("one/0").map(Rules::len), Some(1));
        assert!(read.end("one/0"));
        assert_eq!(read.rules("one/0"), None);
        assert_eq!(read.rules("two/0").map(Rules::len), Some(1));
        assert!(!read.end("one/0"));
    }

    #[test]
    fn a_combination_is_counted_whatever_the_number_of_copies() {
        let mut book = Book::default();
        let brought = Brought {
            life: 2,
            taken: 1,
            cards: 0,
        };
        book.count("g/0", &keys(&[1, 1, 2]), false, brought);
        book.count("g/0", &keys(&[2, 1]), true, brought);
        book.count("h/0", &keys(&[1, 2, 2]), false, brought);
        book.count("g/0", &keys(&[1, 0]), false, Brought::default());
        let counted = book.counted("g/0", &keys(&[2, 2, 1]));
        assert_eq!((counted.in_game, counted.in_all), (2, 3));
        assert_eq!(
            counted.orders,
            [(vec![key(1), key(2)], 2), (vec![key(2), key(1)], 1)]
        );
        assert_eq!(counted.last, Some(vec![key(1), key(2)]));
        assert_eq!(counted.answered, (1, 1));
        assert_eq!(counted.brought.life, 4);
        assert_eq!(book.counted("g/0", &keys(&[1, 0])).in_all, 0);
    }

    #[test]
    fn it_has_an_end_and_forgets_without_lifting_rules() {
        let mut book = Book::default();
        for n in 1..400 {
            let game = format!("game {n}/0");
            for order in [[n, n + 1, n + 2], [n + 1, n, n + 2], [n + 2, n, n + 1]] {
                book.count(&game, &keys(&order), false, Brought::default());
            }
        }
        assert_eq!(book.games.len(), MAX_GAMES);
        assert_eq!(book.sets.len(), MAX_COMBINATIONS);
        assert!(book.text().len() < 64 * 1024, "{}", book.text().len());
        book.lay("game 399/0", rule(&[1, 2]));
        book.forget_counts();
        assert_eq!(book.rules("game 399/0").map(Rules::len), Some(1));
        assert_eq!(
            book.counted("game 399/0", &keys(&[399, 400, 401])).in_all,
            0
        );
    }

    #[test]
    fn a_broken_file_is_none_of_ours() {
        assert!(Book::read("nonsense").is_none());
        assert!(Book::read(r#"{"v":2}"#).is_none());
        let half = r#"{"v":1,"sets":[{"k":"nonsense","n":3,"o":[]}],"games":[{"id":"g/0","r":["c1.0>c2.0",4]}]}"#;
        let read = Book::read(half).expect("what can be read");
        assert!(read.sets.is_empty());
        assert_eq!(read.rules("g/0").map(Rules::len), Some(1));
    }
}
