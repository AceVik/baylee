//! The packs a set was really sold in. A layout is drawn by its weight, then
//! each of its slots takes cards from one print sheet, again by weight and
//! never the same place of the sheet twice.

use super::sheets::{self, Product, Sheet};
use super::{Pack, each_round, shuffle};
use baylee_cards::deckgen::Rng;
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::CardIndex;

/// Draws until every colour shows. A sheet that cannot show one in this many
/// draws deals the last of them.
const BALANCING: usize = 200;

/// Check every sheet before asking for the first pack seed.
pub(super) fn limited(
    codes: &[&str],
    seats: usize,
    eligible: &impl Fn(CardIndex) -> bool,
    seeds: &mut impl FnMut() -> u64,
) -> Result<Vec<Pack>, String> {
    let products = codes
        .iter()
        .map(|code| {
            if code.len() > 5 || !code.bytes().all(|c| c.is_ascii_alphanumeric()) {
                return Err("Invalid draft set code.".into());
            }
            let product = complete(code, eligible)?;
            if product.kind == "foreign" || product.rounds() != 3 {
                return Err("Choose a full-size booster in the list of sets.".into());
            }
            Ok(product)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let rounds = if products.len() == 1 { 6 } else { 3 };
    each_round(rounds, seats, seeds, |round, _, rng| {
        pack(products[round % products.len()], rng)
    })
}

/// Three or six packs for every chair, in round order, then seat order.
pub(super) fn boosters(
    set: &str,
    seats: usize,
    eligible: &impl Fn(CardIndex) -> bool,
    seeds: &mut impl FnMut() -> u64,
) -> Result<Vec<Pack>, String> {
    let product = complete(set, eligible)?;
    each_round(product.rounds(), seats, seeds, |_, _, rng| {
        pack(product, rng)
    })
}

/// The eight-card editions of 1994, alone or mixed three and three.
pub(super) fn edition(
    set: &str,
    seats: usize,
    eligible: &impl Fn(CardIndex) -> bool,
    seeds: &mut impl FnMut() -> u64,
) -> Result<Vec<Pack>, String> {
    let code = set.to_ascii_uppercase();
    let codes: &[&str] = match &*code {
        "CHAOS" => &["DRK", "FEM"],
        "DRK" => &["DRK"],
        "FEM" => &["FEM"],
        _ => {
            return Err("Unavailable edition. Choose DRK, FEM, CHAOS or a Baylee draft.".into());
        }
    };
    let products = codes
        .iter()
        .map(|code| complete(code, eligible))
        .collect::<Result<Vec<_>, _>>()?;
    let mut rng = Rng::new(seeds());
    let turns: Vec<_> = (0..seats)
        .map(|_| {
            let mut order = [0; 6];
            if products.len() == 2 {
                order[3..].fill(1);
                shuffle(&mut order, &mut rng);
            }
            order
        })
        .collect();
    each_round(6, seats, seeds, |round, seat, rng| {
        pack(products[turns[seat][round]], rng)
    })
}

fn complete(set: &str, eligible: &impl Fn(CardIndex) -> bool) -> Result<&'static Product, String> {
    let product = sheets::product(set).ok_or("Unknown draft set.")?;
    if !product.unknown.is_empty() || !product.cards().into_iter().all(eligible) {
        return Err(format!(
            "A {} booster can hold a card this gateway cannot play yet.",
            product.name
        ));
    }
    Ok(product)
}

fn pack(product: &Product, rng: &mut Rng) -> Result<Pack, String> {
    let total = product.layouts.iter().map(|layout| layout.weight).sum();
    let at = below(rng, total);
    let mut passed = 0;
    let layout = product
        .layouts
        .iter()
        .find(|layout| {
            passed += layout.weight;
            at < passed
        })
        .ok_or("This set has no booster.")?;
    let mut pack = Pack::with_capacity(product.size());
    for &(sheet, cards) in &layout.slots {
        pack.extend(slot(&product.sheets[sheet], cards, rng)?);
    }
    shuffle(&mut pack, rng);
    Ok(pack)
}

fn slot(sheet: &Sheet, cards: usize, rng: &mut Rng) -> Result<Pack, String> {
    if sheet.fixed {
        return Ok(sheet
            .groups
            .iter()
            .flat_map(|group| {
                let copies = group.weight as usize;
                group
                    .cards
                    .iter()
                    .flat_map(move |&id| std::iter::repeat_n(id, copies))
            })
            .collect());
    }
    let mut drawn = draw(sheet, cards, rng)?;
    if sheet.balanced && cards >= Color::ALL.len() {
        for _ in 0..BALANCING {
            if shows_every_color(&drawn) {
                break;
            }
            drawn = draw(sheet, cards, rng)?;
        }
    }
    Ok(drawn)
}

fn shows_every_color(cards: &[CardIndex]) -> bool {
    Color::ALL.into_iter().all(|color| {
        cards
            .iter()
            .any(|&id| baylee_cards::formats::identity(id) == Some(ColorSet::of(color)))
    })
}

/// Weighted, without putting a card back.
fn draw(sheet: &Sheet, cards: usize, rng: &mut Rng) -> Result<Pack, String> {
    let mut left: Vec<(u64, Pack)> = sheet
        .groups
        .iter()
        .map(|group| {
            let cards = group
                .cards
                .iter()
                .copied()
                .filter(|&id| !Sheet::is_replaced(id))
                .collect();
            (group.weight, cards)
        })
        .collect();
    let mut drawn = Pack::with_capacity(cards);
    for _ in 0..cards {
        let total = left
            .iter()
            .map(|(weight, ids)| weight * ids.len() as u64)
            .sum();
        let mut at = below(rng, total);
        let card = left.iter_mut().find_map(|(weight, ids)| {
            let size = *weight * ids.len() as u64;
            if at < size {
                return Some(ids.swap_remove((at / *weight) as usize));
            }
            at -= size;
            None
        });
        drawn.push(card.ok_or("This print sheet is too small.")?);
    }
    Ok(drawn)
}

/// A number in `0..n`, or 0. The weights of a wildcard slot pass 2³², so this
/// never goes through `usize`, which is that small in a browser.
fn below(rng: &mut Rng, n: u64) -> u64 {
    rng.next().checked_rem(n).unwrap_or(0)
}

#[cfg(test)]
mod tests;
