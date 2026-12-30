//! The chances of the player's own library, from the list they play and what
//! they can see of it now.
//!
//! No function here is given a library: [`Library::unseen`] takes the list,
//! the cards that are elsewhere, what is known to lie on top and how many
//! cards the library has. What the host holds in which order cannot reach it.

use baylee_core::ids::CardIndex;

/// The own library as far as its player can know it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    /// The cards that may lie anywhere in it.
    pool: Vec<CardIndex>,
    /// The cards known to lie on top, the uppermost first.
    top: Vec<CardIndex>,
    /// How many cards it has.
    cards: usize,
}

/// How likely it is to draw what is wished for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chance {
    /// None is left.
    Never,
    /// Under one in a hundred.
    Hardly,
    /// So many in a hundred.
    Percent(u8),
    /// Over ninety-nine in a hundred.
    Nearly,
    /// Known, not likely.
    Certain,
}

impl Library {
    /// A list of cards less the ones that are `elsewhere`, in a library of
    /// `cards`. `None` where that does not add up: the library then holds
    /// cards from outside the list, and counting would mislead.
    #[must_use]
    pub fn unseen(
        list: &[CardIndex],
        elsewhere: &[CardIndex],
        top: &[CardIndex],
        cards: usize,
    ) -> Option<Self> {
        let mut pool = list.to_vec();
        for card in elsewhere {
            if let Some(at) = pool.iter().position(|it| it == card) {
                pool.swap_remove(at);
            }
        }
        for card in top {
            // A known card that is not on the list came from outside it.
            let at = pool.iter().position(|it| it == card)?;
            pool.swap_remove(at);
        }
        pool.sort_unstable();
        let library = Self {
            pool,
            top: top.to_vec(),
            cards,
        };
        (library.unknown_places() <= library.pool.len()).then_some(library)
    }

    /// The places nobody can name a card for.
    const fn unknown_places(&self) -> usize {
        self.cards.saturating_sub(self.top.len())
    }

    /// How many cards it has.
    #[must_use]
    pub const fn cards(&self) -> usize {
        self.cards
    }

    /// The cards known to lie on top.
    #[must_use]
    pub fn top(&self) -> &[CardIndex] {
        &self.top
    }

    /// Whether some of the cards counted may lie elsewhere, face down for
    /// one, so that they are "unseen" and not "in the library".
    #[must_use]
    pub const fn some_lie_elsewhere(&self) -> bool {
        self.pool.len() > self.unknown_places()
    }

    /// How many cards the count is over.
    #[must_use]
    pub const fn counted(&self) -> usize {
        self.pool.len() + self.top.len()
    }

    /// How many of the cards counted are `wished` for.
    #[must_use]
    pub fn left(&self, wished: &dyn Fn(CardIndex) -> bool) -> usize {
        self.pool
            .iter()
            .chain(&self.top)
            .filter(|card| wished(**card))
            .count()
    }

    /// The chance that one of the next `next` cards is `wished` for.
    #[must_use]
    pub fn chance(&self, wished: &dyn Fn(CardIndex) -> bool, next: usize) -> Chance {
        let known = next.min(self.top.len());
        if self.top[..known].iter().any(|card| wished(*card)) {
            return Chance::Certain;
        }
        let good = self.pool.iter().filter(|card| wished(**card)).count();
        if good == 0 {
            return Chance::Never;
        }
        let all = self.pool.len();
        let drawn = (next - known).min(self.unknown_places()).min(all);
        if drawn > all - good {
            return Chance::Certain;
        }
        // None of them among the drawn: C(all - good, drawn) / C(all, drawn).
        let none: f64 = (0..drawn)
            .map(|at| (all - good - at) as f64 / (all - at) as f64)
            .product();
        let chance = (1.0 - none) * 100.0;
        if drawn == 0 {
            Chance::Never
        } else if chance < 1.0 {
            Chance::Hardly
        } else if chance > 99.0 {
            Chance::Nearly
        } else {
            Chance::Percent(chance.round() as u8)
        }
    }
}
