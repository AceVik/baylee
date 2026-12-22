//! MTGJSON `AllSetFiles` (MIT, see NOTICE), reduced to registry identities
//! by `xtask/examples/draft_catalog.rs`. A historical sheet has 121 positions.
//! Keep their multiplicities independently of today's rarity labels.

use super::{Pack, Pool, SIZE, draw, playable, shuffle};
use crate::deckgen::Rng;
use baylee_core::ids::CardIndex;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Default)]
struct Catalog {
    sets: BTreeMap<&'static str, [Pack; 4]>,
    editions: BTreeMap<&'static str, [Pack; 2]>,
}

fn catalog() -> &'static Catalog {
    static DATA: OnceLock<Catalog> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut data = Catalog::default();
        for row in include_str!("catalog.tsv")
            .lines()
            .filter(|s| !s.starts_with('#'))
        {
            let mut fields = row.split('\t');
            let code = fields.next().expect("set code");
            let mut sheets = fields.map(|sheet| {
                sheet
                    .split_ascii_whitespace()
                    .filter(|&s| s != "-")
                    .map(|s| CardIndex::new(s.parse().expect("draft catalog index")))
                    .collect()
            });
            if let Some(set) = code.strip_prefix('@') {
                data.editions.insert(
                    set,
                    std::array::from_fn(|_| sheets.next().expect("edition sheet")),
                );
            } else {
                data.sets.insert(
                    code,
                    std::array::from_fn(|_| sheets.next().expect("rarity")),
                );
            }
        }
        data
    })
}

pub(super) fn baylee_sets() -> impl Iterator<Item = &'static str> {
    static CODES: OnceLock<Vec<&str>> = OnceLock::new();
    CODES
        .get_or_init(|| {
            catalog()
                .sets
                .keys()
                .copied()
                .filter(|code| pool(Some(code), &playable).is_ok())
                .collect()
        })
        .iter()
        .copied()
}

pub(super) fn pool(
    set: Option<&str>,
    eligible: &impl Fn(CardIndex) -> bool,
) -> Result<Pool, String> {
    let include = |&id: &CardIndex| eligible(id) && !crate::formats::is_basic_land(id);
    if let Some(code) = set {
        let cards = catalog()
            .sets
            .get(code.to_ascii_uppercase().as_str())
            .ok_or("Unknown Baylee draft set.")?;
        let rows: [Pack; 4] = cards
            .each_ref()
            .map(|row| row.iter().copied().filter(include).collect());
        if rows[0].len() < 11 || rows[1].len() < 3 || rows[2].is_empty() && rows[3].is_empty() {
            return Err("Not enough supported cards at each rarity in this set.".into());
        }
        Ok(Pool::new(rows))
    } else {
        let cards: Pack = crate::all().map(|def| def.index).filter(include).collect();
        if cards.len() < SIZE {
            return Err("Not enough supported cards for Baylee packs.".into());
        }
        Ok(Pool::new([cards, vec![], vec![], vec![]]))
    }
}

pub(super) fn edition(
    set: &str,
    seats: usize,
    eligible: &impl Fn(CardIndex) -> bool,
    rng: &mut Rng,
) -> Result<Vec<Pack>, String> {
    let code = set.to_ascii_uppercase();
    let codes: &[&str] = if code == "CHAOS" {
        &["DRK", "FEM"]
    } else {
        &[&code]
    };
    let mut products = Vec::new();
    for &name in codes {
        let sheets = catalog()
            .editions
            .get(name)
            .ok_or("Unavailable edition. Choose DRK, FEM, CHAOS or a Baylee draft.")?;
        if sheets.iter().flatten().copied().any(|id| !eligible(id)) {
            return Err(format!("A {name} sheet includes an unavailable card."));
        }
        products.push(sheets.clone());
    }
    let turns: Vec<_> = (0..seats)
        .map(|_| {
            let mut order = [0, 0, 0, 0, 0, 0];
            if products.len() == 2 {
                order[3..].fill(1);
                shuffle(&mut order, rng);
            }
            order
        })
        .collect();
    let mut packs = Vec::with_capacity(seats * 6);
    for round in 0..6 {
        for order in &turns {
            let [common, uncommon] = &mut products[order[round]];
            let mut pack = Pack::with_capacity(8);
            draw(&mut pack, common, 6, rng);
            draw(&mut pack, uncommon, 8, rng);
            shuffle(&mut pack, rng);
            packs.push(pack);
        }
    }
    Ok(packs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index::{DELIF_S_CONE, HIGH_TIDE, MAZE_OF_ITH};

    #[test]
    fn historical_sheets_keep_multiplicities_and_one_off_commons() {
        let sheets = &catalog().editions;
        for sheet in sheets.values().flatten() {
            assert_eq!(sheet.len(), 121);
            assert!(sheet.iter().copied().all(playable));
        }
        let count = |set: &str, card| sheets[set][0].iter().filter(|&&id| id == card).count();
        assert_eq!(count("DRK", MAZE_OF_ITH), 1);
        assert_eq!(count("FEM", DELIF_S_CONE), 1);
        assert_eq!(count("FEM", HIGH_TIDE), 3);
    }

    #[test]
    fn chaos_deals_three_six_plus_two_packs_of_each_edition_to_each_seat() {
        let packs = edition("CHAOS", 8, &playable, &mut Rng::new(0)).unwrap();
        for seat in 0..8 {
            let mut dark = 0;
            for pack in packs.iter().skip(seat).step_by(8) {
                let code = if catalog().editions["DRK"]
                    .iter()
                    .any(|s| s.contains(&pack[0]))
                {
                    dark += 1;
                    "DRK"
                } else {
                    "FEM"
                };
                let count = |sheet: &Pack| pack.iter().filter(|id| sheet.contains(id)).count();
                let sheets = &catalog().editions[code];
                assert_eq!(count(&sheets[0]), 6);
                assert_eq!(count(&sheets[1]), 2);
            }
            assert_eq!(dark, 3);
        }
    }
}
