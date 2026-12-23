//! Colour or 2 life: how each Phyrexian symbol of a cost is paid (CR 107.4f).
//!
//! The choice is the player's and is made in the payment's draft, one switch
//! per symbol, before anything is sent. Life is never the client's answer: a
//! switch the player did not throw is the symbol's mana, and where no mana
//! pays it the draft stays short until they throw it.
//!
//! The engine asks its own yes/no per symbol, but only where both ways are
//! open; where one is, it takes that one without a word. So the client has
//! two things to work out before it sends the deed ([`answers`]): that each
//! symbol's chosen way is open at all, and which symbols will be asked.

use baylee_core::mana::{ManaCost, ManaSymbol};

/// What one symbol costs in life.
pub const LIFE: i32 = 2;

/// From this life total down the interface warns (the seat plate's own).
pub const LOW: i32 = 5;

/// Bit `n` for the `n`-th Phyrexian symbol of a cost, in the cost's own
/// order, as [`ManaCost::with_phyrexian_settled`] counts them.
#[must_use]
pub const fn bit(symbol: u32) -> u32 {
    if symbol < 32 { 1 << symbol } else { 0 }
}

/// The life `by_life` costs.
#[must_use]
pub fn life_of(by_life: u32) -> i32 {
    LIFE * i32::try_from(by_life.count_ones()).unwrap_or(i32::MAX / LIFE)
}

/// The switches after one press of the key: one more symbol by life, from the
/// left, and all of them back to mana once no more can be.
#[must_use]
pub fn stepped(by_life: u32, symbols: u32, life: i32) -> u32 {
    (0..symbols)
        .map(bit)
        .find(|&bit| by_life & bit == 0)
        .map(|bit| by_life | bit)
        .filter(|&next| life_of(next) <= life)
        .unwrap_or(0)
}

/// What a life payment does to a total, for the pay row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Readout {
    /// The life total now.
    pub before: i32,
    /// The total once the switched symbols are paid.
    pub after: i32,
}

/// How much a [`Readout`] should worry the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Nothing is paid, or plenty is left.
    Calm,
    /// It leaves [`LOW`] life or less.
    Low,
    /// It leaves none: paying it loses the game (CR 704.5a).
    Last,
}

impl Readout {
    /// The total `life` with `by_life` paid from it.
    #[must_use]
    pub fn of(life: i32, by_life: u32) -> Self {
        Self {
            before: life,
            after: life - life_of(by_life),
        }
    }

    /// Whether any life is paid.
    #[must_use]
    pub const fn pays(self) -> bool {
        self.after != self.before
    }

    /// How it is drawn.
    #[must_use]
    pub const fn tone(self) -> Tone {
        if !self.pays() || self.after > LOW {
            Tone::Calm
        } else if self.after > 0 {
            Tone::Low
        } else {
            Tone::Last
        }
    }
}

/// The mana a Phyrexian symbol is paid with when it is not paid with life;
/// `None` for any other symbol.
#[must_use]
pub fn as_mana(symbol: ManaSymbol) -> Option<ManaSymbol> {
    match symbol {
        ManaSymbol::Phyrexian(color) => Some(ManaSymbol::of_color(color)),
        ManaSymbol::HybridPhyrexian(pair) => Some(ManaSymbol::Hybrid(pair)),
        _ => None,
    }
}

/// Every way to settle `symbols` symbols that keeps `by_life`'s, fewest
/// further life payments first.
pub fn with_more_life(by_life: u32, symbols: u32) -> impl Iterator<Item = u32> {
    // The engine asks nothing past eight symbols and no card has five.
    let symbols = symbols.min(8);
    let mut ways: Vec<u32> = (0..1_u32 << symbols)
        .filter(|way| way & by_life == by_life)
        .collect();
    ways.sort_by_key(|way| way.count_ones());
    ways.into_iter()
}

/// Whether the symbols from the `settled`-th on can still be paid some way,
/// with the ones before it as `by_life` has them.
fn open(
    cost: &ManaCost,
    by_life: u32,
    settled: u32,
    symbols: u32,
    life: i32,
    pays: &impl Fn(&ManaCost) -> bool,
) -> bool {
    let decided = bit(settled).wrapping_sub(1);
    (0..1_u32 << symbols)
        .filter(|way| way & decided == by_life & decided)
        .any(|way| life_of(way) <= life && pays(&cost.with_phyrexian_settled(way)))
}

/// Whether some way to settle `cost`'s symbols is open, with `life` life and
/// the mana `pays` speaks for.
#[must_use]
pub fn payable(cost: &ManaCost, life: i32, pays: impl Fn(&ManaCost) -> bool) -> bool {
    open(cost, 0, 0, cost.phyrexian_count().min(8), life, &pays)
}

/// The answers to the yes/no questions the engine asks about `cost`'s
/// Phyrexian symbols, in order (yes is 2 life), so that they come to exactly
/// `by_life`. `pays` says whether the mana at hand pays a settled price: the
/// pool's for a deed paid from it, always yes for a cast paid in its own
/// window.
///
/// `None` where they cannot: some symbol's chosen way is not open, and the
/// engine would take the other without asking. That deed must not be sent.
#[must_use]
pub fn answers(
    cost: &ManaCost,
    by_life: u32,
    life: i32,
    pays: impl Fn(&ManaCost) -> bool,
) -> Option<Vec<bool>> {
    let symbols = cost.phyrexian_count().min(8);
    let mut asked = Vec::new();
    for symbol in 0..symbols {
        let chosen = by_life & bit(symbol) != 0;
        let way = |yes: bool| {
            let answered = by_life & bit(symbol).wrapping_sub(1);
            let answered = if yes {
                answered | bit(symbol)
            } else {
                answered
            };
            open(cost, answered, symbol + 1, symbols, life, &pays)
        };
        if !way(chosen) {
            return None;
        }
        if way(!chosen) {
            asked.push(chosen);
        }
    }
    Some(asked)
}

/// `cost` as the engine must be charging it, for a deed it offers against
/// the pool as it stands: with as much less generic as it takes for some way
/// of paying to be open. A printed price is what this side reads for an
/// ability, and a reduction on the board (CR 601.2f) is only visible in the
/// offer itself.
#[must_use]
pub fn price_on_offer(cost: &ManaCost, life: i32, pays: impl Fn(&ManaCost) -> bool) -> ManaCost {
    let mut price = *cost;
    loop {
        if payable(&price, life, &pays) {
            return price;
        }
        let less = price.with_less_generic(1);
        if less == price {
            return *cost;
        }
        price = less;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manaplan;
    use baylee_view::ManaPoolView;

    /// Whether `pool` (of `{B}`, `{W}` and `{C}`) pays a price.
    fn pool(black: u32, white: u32, colorless: u32) -> impl Fn(&ManaCost) -> bool {
        let pool = ManaPoolView {
            black,
            white,
            colorless,
            ..Default::default()
        };
        move |cost: &ManaCost| manaplan::plan(cost, &pool, &[]).is_some()
    }

    #[test]
    fn a_key_press_pays_one_more_symbol_and_then_none() {
        assert_eq!(stepped(0, 2, 20), 0b01);
        assert_eq!(stepped(0b01, 2, 20), 0b11);
        assert_eq!(stepped(0b10, 2, 20), 0b11);
        assert_eq!(stepped(0b11, 2, 20), 0);
        assert_eq!(stepped(0b01, 2, 3), 0, "the second 2 life are not there");
        assert_eq!(stepped(0, 1, 1), 0);
    }

    #[test]
    fn the_readout_warns_when_little_or_nothing_is_left() {
        assert_eq!(Readout::of(20, 0b1).after, 18);
        assert_eq!(Readout::of(20, 0b1).tone(), Tone::Calm);
        assert_eq!(Readout::of(3, 0).tone(), Tone::Calm, "nothing is paid");
        assert_eq!(Readout::of(7, 0b1).tone(), Tone::Low);
        assert_eq!(Readout::of(4, 0b11).tone(), Tone::Last);
    }

    #[test]
    fn a_cast_paid_in_its_window_is_asked_about_every_symbol() {
        let dismember = ManaCost::parse("{1}{B/P}{B/P}");
        let any = |_: &ManaCost| true;
        assert_eq!(answers(&dismember, 0b01, 20, any), Some(vec![true, false]));
        assert_eq!(answers(&dismember, 0b10, 20, any), Some(vec![false, true]));
        assert_eq!(
            answers(&dismember, 0b01, 2, any),
            Some(vec![true]),
            "with 2 life the second is not a question any more"
        );
    }

    /// The engine takes the only open way in silence, so a symbol meant to
    /// be paid with mana that is not there would cost life.
    #[test]
    fn a_symbol_whose_mana_does_not_float_is_not_sent() {
        let shot = ManaCost::parse("{B/P}");
        assert_eq!(answers(&shot, 0, 20, pool(0, 0, 0)), None);
        assert_eq!(answers(&shot, 0, 20, pool(1, 0, 0)), Some(vec![false]));
        assert_eq!(
            answers(&shot, 0b1, 20, pool(0, 0, 0)),
            Some(vec![]),
            "life alone is open: taken as chosen, unasked"
        );
        assert_eq!(answers(&shot, 0b1, 1, pool(1, 0, 0)), None);
    }

    /// Only the symbol both ways are open for is asked about, wherever it
    /// stands.
    #[test]
    fn a_pool_paid_deed_is_asked_only_where_both_ways_are_open() {
        let cost = ManaCost::parse("{W/P}{B/P}");
        let symbols: Vec<ManaSymbol> = cost.symbols().filter_map(as_mana).collect();
        let black = symbols
            .iter()
            .position(|symbol| *symbol == ManaSymbol::Black)
            .and_then(|at| u32::try_from(at).ok())
            .expect("a black symbol");
        let white = 1 - black;
        assert_eq!(
            answers(&cost, bit(white), 20, pool(1, 0, 0)),
            Some(vec![false]),
            "white is life without a question, black is asked"
        );
        assert_eq!(answers(&cost, 0, 20, pool(1, 0, 0)), None);
    }

    #[test]
    fn an_offer_shows_a_reduction_its_printed_price_does_not() {
        let pod = ManaCost::parse("{1}{B/P}");
        assert_eq!(price_on_offer(&pod, 20, pool(0, 0, 1)), pod);
        assert_eq!(
            price_on_offer(&pod, 20, pool(0, 0, 0)),
            ManaCost::parse("{B/P}")
        );
        assert_eq!(
            price_on_offer(&pod, 1, pool(0, 0, 0)),
            pod,
            "nothing explains the offer: the printed price stands"
        );
    }

    #[test]
    fn more_life_is_tried_a_symbol_at_a_time() {
        let ways: Vec<u32> = with_more_life(0b01, 2).collect();
        assert_eq!(ways, vec![0b01, 0b11]);
        assert_eq!(with_more_life(0, 2).count(), 4);
        assert_eq!(with_more_life(0, 0).count(), 1);
    }
}
