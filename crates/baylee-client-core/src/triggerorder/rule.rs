//! Sorting a combination of abilities without asking: a rule the player
//! laid down for exactly these abilities, for one game or for always.
//!
//! A rule names abilities ([`TriggerKey`]) and never single triggers, so how
//! many copies wait does not matter to it. What it cannot tell apart, two
//! triggers of one ability about different events, it leaves in the order of
//! the suggestion. It can only be laid down where that comes to the very
//! order the player chose ([`Rule::of`]), so it never does anything else
//! than what was seen when it was made.
//!
//! The rules for always travel with the account beside the taught pairs
//! ([`super::memory::TriggerMemory`]); the rules of a game stay on the device
//! ([`super::book`]) until the game is over.

use super::{TriggerKey, Waiting, instances};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How many different abilities one rule may name.
pub const MAX_KEYS: usize = 32;

/// How many abilities all rules of one list may name together, the oldest
/// rule given up first: about ten bytes each of what an account may hold.
pub const MAX_NAMED: usize = 256;

/// How far the player's answer reaches.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Reach {
    /// This question and nothing else.
    Once,
    /// Suggested the next time, which is what the client always did.
    #[default]
    Suggest,
    /// Without asking until this game is over.
    Game,
    /// Without asking from now on.
    Always,
}

impl Reach {
    /// Every reach, the shortest first.
    pub const ALL: [Self; 4] = [Self::Once, Self::Suggest, Self::Game, Self::Always];

    /// Whether it lays down a [`Rule`].
    #[must_use]
    pub const fn rules(self) -> bool {
        matches!(self, Self::Game | Self::Always)
    }

    const fn word(self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Suggest => "suggest",
            Self::Game => "game",
            Self::Always => "always",
        }
    }
}

impl Serialize for Reach {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.word())
    }
}

/// A word this client does not know is the default and no error: it sits in
/// the account's preferences, which a sign-in refuses whole.
impl<'de> Deserialize<'de> for Reach {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let written = serde_json::Value::deserialize(deserializer)?;
        Ok(Self::ALL
            .into_iter()
            .find(|reach| written.as_str() == Some(reach.word()))
            .unwrap_or_default())
    }
}

/// Why no rule can be laid down for an order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoRule {
    /// One of the triggers has no ability a rule could recognise it by; its
    /// place in the question.
    Nameless(usize),
    /// Triggers of one ability stand in an order a rule cannot repeat.
    Apart(usize),
    /// More different abilities than a rule holds.
    TooMany,
}

/// One combination of abilities and their order, the first to resolve first.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Rule(Vec<TriggerKey>);

impl Rule {
    /// The rule that gives `order` again for these triggers. `suggested` is
    /// the order it falls back on within one ability. Both are places in the
    /// question, the first to resolve first.
    ///
    /// # Errors
    /// Where no rule would come to this order.
    pub fn of(waiting: &[Waiting], order: &[usize], suggested: &[usize]) -> Result<Self, NoRule> {
        let mut keys: Vec<TriggerKey> = Vec::new();
        for &at in order {
            let Some(key) = waiting[at].key else {
                return Err(NoRule::Nameless(at));
            };
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        if keys.len() > MAX_KEYS {
            return Err(NoRule::TooMany);
        }
        let rule = Self(keys);
        let again = rule.order(waiting, suggested);
        // Where the two part, the rule still has a copy of the ability whose
        // others came before: that one is torn apart, not what lies between.
        match again
            .iter()
            .zip(order)
            .find(|(a, b)| !waiting[**a].same_as(&waiting[**b]))
        {
            Some((at, _)) => Err(NoRule::Apart(*at)),
            None => Ok(rule),
        }
    }

    /// The abilities, the first to resolve first.
    #[must_use]
    pub fn keys(&self) -> &[TriggerKey] {
        &self.0
    }

    /// Whether this rule is for exactly these triggers.
    #[must_use]
    pub fn covers(&self, waiting: &[Waiting]) -> bool {
        !waiting.is_empty()
            && waiting
                .iter()
                .all(|one| one.key.is_some_and(|key| self.0.contains(&key)))
            && self
                .0
                .iter()
                .all(|key| instances(waiting, *key).next().is_some())
    }

    /// The order it gives, within one ability as `suggested` has it.
    #[must_use]
    pub fn order(&self, waiting: &[Waiting], suggested: &[usize]) -> Vec<usize> {
        self.0
            .iter()
            .flat_map(|key| {
                suggested
                    .iter()
                    .copied()
                    .filter(move |at| waiting[*at].key == Some(*key))
            })
            .collect()
    }

    /// Whether both are for one combination, whatever their order.
    fn same_combination(&self, other: &Self) -> bool {
        self.0.len() == other.0.len() && self.0.iter().all(|key| other.0.contains(key))
    }
}

/// A list of rules, at most one for a combination, the oldest first.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Rules(Vec<Rule>);

impl Rules {
    /// How many there are.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether there is none.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The newest first.
    pub fn newest_first(&self) -> impl Iterator<Item = &Rule> {
        self.0.iter().rev()
    }

    /// The rule for exactly these triggers.
    #[must_use]
    pub fn covering(&self, waiting: &[Waiting]) -> Option<&Rule> {
        self.0.iter().rev().find(|rule| rule.covers(waiting))
    }

    /// Lays a rule down, in the place of an older one for the combination.
    pub fn lay(&mut self, rule: Rule) {
        self.0.retain(|old| !old.same_combination(&rule));
        self.0.push(rule);
        let mut named: usize = self.0.iter().map(|rule| rule.0.len()).sum();
        while named > MAX_NAMED && self.0.len() > 1 {
            named -= self.0.remove(0).0.len();
        }
    }

    /// Lifts the rule for this combination. Answers whether there was one.
    pub fn lift(&mut self, rule: &Rule) -> bool {
        let before = self.0.len();
        self.0.retain(|old| !old.same_combination(rule));
        self.0.len() < before
    }

    /// Turns a rule of two abilities around. Answers whether there was one
    /// like it. Of three or more it would make an order nobody has seen: the
    /// sheet is where those are sorted.
    pub fn reverse(&mut self, rule: &Rule) -> bool {
        if rule.0.len() != 2 {
            return false;
        }
        let Some(old) = self.0.iter_mut().find(|old| *old == rule) else {
            return false;
        };
        old.0.reverse();
        true
    }

    /// Lifts every rule.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

pub(super) fn write_keys(keys: &[TriggerKey]) -> String {
    let words: Vec<String> = keys.iter().map(ToString::to_string).collect();
    words.join(">")
}

/// The abilities one entry names, each once, or nothing where it is no entry
/// of ours.
pub(super) fn read_keys(text: &str) -> Option<Vec<TriggerKey>> {
    let keys: Vec<TriggerKey> = text
        .split('>')
        .take(MAX_KEYS + 1)
        .map(|key| key.parse().ok())
        .collect::<Option<_>>()?;
    let twice = |(at, key): (usize, &TriggerKey)| keys[..at].contains(key);
    (keys.len() <= MAX_KEYS && !keys.iter().enumerate().any(twice)).then_some(keys)
}

impl Serialize for Rules {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(|rule| write_keys(&rule.0)))
    }
}

/// Every rule it can read, and nothing for the others: this sits inside the
/// account's preferences, where one bad entry must not cost the sign-in.
impl<'de> Deserialize<'de> for Rules {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let written = serde_json::Value::deserialize(deserializer)?;
        let mut rules = Self::default();
        for entry in written.as_array().into_iter().flatten() {
            if let Some(keys) = entry.as_str().and_then(read_keys) {
                rules.lay(Rule(keys));
            }
        }
        Ok(rules)
    }
}

#[cfg(test)]
mod tests {
    use super::super::facts::Facts;
    use super::*;
    use baylee_core::ids::{AbilityRef, CardIndex};

    fn key(card: u32) -> TriggerKey {
        TriggerKey::Card(AbilityRef::new(CardIndex::new(card), 0))
    }

    /// Triggers of these cards, each with its own twin number unless `twin`
    /// says otherwise.
    fn waiting(cards: &[(u32, u32)]) -> Vec<Waiting> {
        cards
            .iter()
            .map(|(card, twin)| Waiting {
                key: (*card != 0).then(|| key(*card)),
                source: None,
                twin: *twin,
                facts: Facts::default(),
            })
            .collect()
    }

    fn rule(cards: &[u32]) -> Rule {
        Rule(cards.iter().map(|card| key(*card)).collect())
    }

    #[test]
    fn a_rule_is_for_a_combination_and_not_for_a_count() {
        let made = waiting(&[(1, 0), (2, 1), (1, 0)]);
        let rule = Rule::of(&made, &[1, 0, 2], &[0, 2, 1]).expect("a rule");
        assert_eq!(rule, self::rule(&[2, 1]));
        assert!(rule.covers(&waiting(&[(2, 0), (1, 1), (1, 1), (1, 1)])));
        assert!(!rule.covers(&waiting(&[(1, 0)])), "one is missing");
        assert!(
            !rule.covers(&waiting(&[(1, 0), (2, 1), (3, 2)])),
            "another came along"
        );
        assert_eq!(
            rule.order(&waiting(&[(1, 0), (2, 1), (1, 0)]), &[0, 1, 2]),
            [1, 0, 2]
        );
    }

    #[test]
    fn what_a_rule_could_not_repeat_makes_none() {
        assert_eq!(
            Rule::of(&waiting(&[(1, 0), (0, 1)]), &[0, 1], &[0, 1]),
            Err(NoRule::Nameless(1))
        );
        let split = waiting(&[(1, 0), (2, 1), (1, 0)]);
        assert_eq!(
            Rule::of(&split, &[0, 1, 2], &[0, 1, 2]),
            Err(NoRule::Apart(2)),
            "one ability on both sides of another, and it is that one"
        );
        let events = waiting(&[(1, 0), (1, 1)]);
        assert!(Rule::of(&events, &[1, 0], &[1, 0]).is_ok());
        assert_eq!(
            Rule::of(&events, &[0, 1], &[1, 0]),
            Err(NoRule::Apart(1)),
            "one ability about two events, against the suggestion"
        );
        let many: Vec<(u32, u32)> = (1..=33).map(|n| (n, n)).collect();
        let order: Vec<usize> = (0..33).collect();
        assert_eq!(
            Rule::of(&waiting(&many), &order, &order),
            Err(NoRule::TooMany)
        );
    }

    #[test]
    fn one_combination_has_one_rule_and_the_list_has_an_end() {
        let mut rules = Rules::default();
        rules.lay(rule(&[1, 2]));
        rules.lay(rule(&[2, 1]));
        assert_eq!(rules.newest_first().collect::<Vec<_>>(), [&rule(&[2, 1])]);
        assert!(rules.reverse(&rule(&[2, 1])));
        assert!(!rules.reverse(&rule(&[2, 1])), "a stale press");
        rules.lay(rule(&[7, 8, 9]));
        assert!(!rules.reverse(&rule(&[7, 8, 9])), "nobody saw that order");
        assert_eq!(rules.newest_first().next(), Some(&rule(&[7, 8, 9])));
        assert!(rules.lift(&rule(&[2, 1])), "whatever its order is now");
        for n in 0..200 {
            rules.lay(rule(&[1000 + 2 * n, 1001 + 2 * n]));
        }
        assert_eq!(rules.len(), MAX_NAMED / 2);
        assert_eq!(rules.newest_first().next(), Some(&rule(&[1398, 1399])));
        let bytes = serde_json::to_string(&rules).unwrap().len();
        assert!(bytes < 4 * 1024, "{bytes} bytes");
    }

    #[test]
    fn a_bad_entry_costs_that_entry() {
        let read: Rules = serde_json::from_str(
            r#"["c1.0>c2.0", 7, "nonsense", "c3.0>c3.0", {"a":1}, "c4.0>t5.1"]"#,
        )
        .unwrap();
        assert_eq!(read.len(), 2);
        assert_eq!(
            serde_json::to_string(&read).unwrap(),
            r#"["c1.0>c2.0","c4.0>t5.1"]"#
        );
        assert!(serde_json::from_str::<Rules>("{}").unwrap().is_empty());
        for (text, reach) in [
            (r#""always""#, Reach::Always),
            (r#""for a week""#, Reach::Suggest),
            ("3", Reach::Suggest),
        ] {
            assert_eq!(serde_json::from_str::<Reach>(text).unwrap(), reach);
        }
    }
}
