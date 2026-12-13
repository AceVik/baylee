//! Local opening-hand experiments, independent of the saved deck.

use super::{DeckBuilder, goldfish::Goldfish};

/// A London mulligan and draw experiment on a shuffled copy of the library.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SampleSimulation {
    /// Currently held pool slots, in draw order.
    pub hand: Vec<usize>,
    library: Vec<usize>,
    signature: Vec<usize>,
    revision: u64,
    commanders: Vec<usize>,
    /// Simulated first four turns, for libraries with ten or more cards.
    pub goldfish: Option<Goldfish>,
    /// Number of mulligans taken.
    pub mulligans: usize,
    /// Hand positions selected for the bottom, in selection order.
    pub bottom: Vec<usize>,
    /// Whether the opening hand has been kept.
    pub kept: bool,
    /// Histogram of land counts in the reproducible experiment.
    pub measured: Option<[u32; 8]>,
}

impl SampleSimulation {
    /// Number of cards remaining in the simulated library.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.library.len()
    }

    /// Whether the experiment still describes this deck's library.
    #[must_use]
    pub fn valid(&self, deck: &DeckBuilder) -> bool {
        !self.signature.is_empty() && self.matches(deck, &deck.sample_slots())
    }

    fn matches(&self, deck: &DeckBuilder, slots: &[usize]) -> bool {
        self.revision == deck.pool_revision()
            && self.commanders == deck.commanders()
            && self.signature == slots
    }

    fn bind(&mut self, deck: &DeckBuilder, slots: Vec<usize>) {
        if !self.matches(deck, &slots) {
            *self = Self {
                signature: slots,
                revision: deck.pool_revision(),
                commanders: deck.commanders().to_vec(),
                ..Self::default()
            };
        }
    }

    /// Start a new experiment with a fresh shuffle.
    pub fn start(&mut self, deck: &DeckBuilder, seed: u64) {
        self.bind(deck, deck.sample_slots());
        self.kept = false;
        self.mulligans = 0;
        self.deal(seed);
    }

    fn deal(&mut self, seed: u64) {
        self.library.clone_from(&self.signature);
        DeckBuilder::shuffle_sample(&mut self.library, seed);
        self.hand = self.library.drain(..self.library.len().min(7)).collect();
        self.bottom.clear();
    }

    /// Shuffle and draw another seven, increasing the number to bottom.
    pub fn mulligan(&mut self, deck: &DeckBuilder, seed: u64) {
        if self.valid(deck) && !self.kept && self.mulligans < self.hand.len() {
            self.mulligans += 1;
            self.deal(seed);
        }
    }

    /// Toggle a hand position for the bottom of the library.
    pub fn toggle_bottom(&mut self, index: usize) {
        if self.kept || index >= self.hand.len() {
            return;
        }
        if let Some(at) = self.bottom.iter().position(|&i| i == index) {
            self.bottom.remove(at);
        } else if self.bottom.len() < self.mulligans {
            self.bottom.push(index);
        }
    }

    /// Keep only after choosing the required number of cards to bottom.
    pub fn keep(&mut self) {
        if self.kept || self.bottom.len() != self.mulligans {
            return;
        }
        let chosen: Vec<_> = self.bottom.iter().map(|&index| self.hand[index]).collect();
        self.bottom.sort_unstable_by(|a, b| b.cmp(a));
        for index in self.bottom.drain(..) {
            self.hand.remove(index);
        }
        self.library.extend(chosen);
        self.kept = true;
    }

    /// Draw the top card after the opening hand is kept.
    pub fn draw(&mut self) {
        if self.kept && !self.library.is_empty() {
            self.hand.push(self.library.remove(0));
        }
    }

    /// Count lands in 1,000 reproducible independent seven-card hands.
    pub fn measure(&mut self, deck: &DeckBuilder) {
        self.bind(deck, deck.sample_slots());
        let signature = &self.signature;
        if self.measured.is_some() || !(7..=1_000).contains(&signature.len()) {
            return;
        }
        // Reuse the pre-mulligan draw in each trial. Short experiments
        // still get a histogram when there are not four turns to model.
        if let Some((study, counts)) = Goldfish::measure(deck, signature) {
            self.goldfish = Some(study);
            self.measured = Some(counts);
            return;
        }
        let mut counts = [0; 8];
        let mut hand = signature.clone();
        for seed in 0..1_000 {
            hand.copy_from_slice(signature);
            DeckBuilder::shuffle_sample(&mut hand, seed);
            let lands = hand[..7]
                .iter()
                .filter(|&&slot| deck.card(slot).is_some_and(|c| c.is("Land")))
                .count();
            counts[lands] += 1;
        }
        self.measured = Some(counts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_bottoms_in_selection_order_and_draws_from_top() {
        let mut sim = SampleSimulation {
            hand: vec![10, 11, 12, 13, 14, 15, 16],
            library: vec![20, 21],
            mulligans: 2,
            ..Default::default()
        };
        sim.toggle_bottom(1);
        sim.keep();
        assert!(!sim.kept);
        sim.toggle_bottom(5);
        sim.keep();
        assert_eq!(sim.hand, vec![10, 12, 13, 14, 16]);
        assert_eq!(sim.library, vec![20, 21, 11, 15]);
        sim.draw();
        assert_eq!(sim.hand.last(), Some(&20));
        assert_eq!(sim.remaining(), 3);
    }

    #[test]
    fn bottom_selection_is_reversible_and_limited() {
        let mut sim = SampleSimulation {
            hand: vec![1, 2, 3],
            mulligans: 1,
            ..Default::default()
        };
        sim.toggle_bottom(0);
        sim.toggle_bottom(1);
        assert_eq!(sim.bottom, vec![0]);
        sim.toggle_bottom(0);
        sim.toggle_bottom(2);
        assert_eq!(sim.bottom, vec![2]);
        sim.draw();
        assert_eq!(sim.hand.len(), 3);
    }
}
