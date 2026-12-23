//! MTGJSON `AllSetFiles` (MIT, see NOTICE), reduced to registry identities
//! by `xtask/examples/draft_catalog.rs`: per set the weighted pack layouts and
//! the weighted print sheets they draw from.

use super::{Pack, Pool, SIZE, playable};
use baylee_core::ids::CardIndex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

pub(in crate::draft) struct Catalog {
    pub sets: BTreeMap<&'static str, Product>,
    /// Cards no table can play as printed, with their names.
    replaced: BTreeMap<CardIndex, &'static str>,
    /// Names of cards the registry had no file for.
    names: BTreeMap<CardIndex, &'static str>,
}

/// The booster people draft one set with.
#[derive(Default)]
pub(in crate::draft) struct Product {
    pub name: &'static str,
    pub released: &'static str,
    /// `play`, `draft`, `default` or `foreign`.
    pub kind: &'static str,
    /// Cards on its sheets that the ledger does not even know.
    pub unknown: Vec<&'static str>,
    pub sheets: Vec<Sheet>,
    pub layouts: Vec<Layout>,
}

pub(in crate::draft) struct Sheet {
    /// What a player finds in the slot (`super::super::sets::SlotKind`).
    pub slot: char,
    /// The pack holds the whole sheet.
    pub fixed: bool,
    /// Several cards from this sheet always show every colour.
    pub balanced: bool,
    pub groups: Vec<Group>,
}

/// Cards of one rarity and one weight. A basic land printed in several
/// pictures is listed once for each of them on the sheets of old sets.
pub(in crate::draft) struct Group {
    /// `c`, `u`, `r` or `m` in this set, `x` for a card of another set.
    pub rarity: char,
    pub weight: u64,
    pub cards: Pack,
}

pub(in crate::draft) struct Layout {
    pub weight: u64,
    /// A sheet and how many of its cards the pack holds.
    pub slots: Vec<(usize, usize)>,
}

impl Product {
    /// Every card the packs can hold that this product still names, once.
    pub fn cards(&self) -> BTreeSet<CardIndex> {
        self.sheets
            .iter()
            .flat_map(|sheet| &sheet.groups)
            .flat_map(|group| &group.cards)
            .copied()
            .filter(|id| !catalog().replaced.contains_key(id))
            .collect()
    }

    /// Names of the cards the packs leave out for another of their sheet.
    pub fn replaced(&self) -> Vec<&'static str> {
        let names: BTreeSet<_> = self
            .sheets
            .iter()
            .flat_map(|sheet| &sheet.groups)
            .flat_map(|group| &group.cards)
            .filter_map(|id| catalog().replaced.get(id).copied())
            .collect();
        names.into_iter().collect()
    }

    /// Cards in one pack. Every layout of a product deals the same number.
    pub fn size(&self) -> usize {
        self.layouts
            .first()
            .map_or(0, |layout| layout.slots.iter().map(|slot| slot.1).sum())
    }

    /// Boosters each player opens: three, and six of the small ones of eight
    /// cards that 1993 and 1994 sold.
    pub fn rounds(&self) -> usize {
        if self.size() >= 12 { 3 } else { 6 }
    }
}

impl Sheet {
    pub fn is_replaced(id: CardIndex) -> bool {
        catalog().replaced.contains_key(&id)
    }
}

pub(in crate::draft) fn name(id: CardIndex) -> &'static str {
    crate::by_index(id).map_or_else(
        || catalog().names.get(&id).copied().unwrap_or("?"),
        baylee_cards_dsl::CardDef::name,
    )
}

pub(in crate::draft) fn product(set: &str) -> Option<&'static Product> {
    if set.len() > 5 || !set.bytes().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    catalog().sets.get(set.to_ascii_uppercase().as_str())
}

pub(in crate::draft) fn catalog() -> &'static Catalog {
    static DATA: OnceLock<Catalog> = OnceLock::new();
    DATA.get_or_init(|| read(include_str!("catalog.tsv")))
}

fn read(text: &'static str) -> Catalog {
    let mut data = Catalog {
        sets: BTreeMap::new(),
        replaced: BTreeMap::new(),
        names: BTreeMap::new(),
    };
    let mut code = "";
    for row in text.lines() {
        let mut fields = row.split('\t');
        let kind = fields.next().expect("row kind");
        let mut next = || fields.next().expect("draft catalog field");
        match kind {
            "!" => {
                data.replaced.insert(index(next()), next());
            }
            "?" => {
                data.names.insert(index(next()), next());
            }
            "=" => {
                code = next();
                let product = Product {
                    name: next(),
                    released: next(),
                    kind: next(),
                    unknown: next().split('|').filter(|s| !s.is_empty()).collect(),
                    ..Product::default()
                };
                data.sets.insert(code, product);
            }
            "s" => {
                let marks = next().as_bytes();
                let sheet = Sheet {
                    slot: char::from(marks[0]),
                    fixed: marks[1] == b'f',
                    balanced: marks[1] == b'b',
                    groups: fields.map(group).collect(),
                };
                let product = data.sets.get_mut(code).expect("set above the sheet");
                product.sheets.push(sheet);
            }
            "l" => {
                let layout = Layout {
                    weight: next().parse().expect("layout weight"),
                    slots: next()
                        .split(' ')
                        .filter_map(|slot| slot.split_once('x'))
                        .map(|(sheet, cards)| {
                            (
                                sheet.parse().expect("sheet number"),
                                cards.parse().expect("card count"),
                            )
                        })
                        .collect(),
                };
                let product = data.sets.get_mut(code).expect("set above the layout");
                product.layouts.push(layout);
            }
            _ => {}
        }
    }
    data
}

fn index(field: &str) -> CardIndex {
    CardIndex::new(field.parse().expect("draft catalog index"))
}

fn group(field: &str) -> Group {
    let (head, ids) = field.split_once(':').expect("group");
    let mut last = 0;
    Group {
        rarity: char::from(head.as_bytes()[0]),
        weight: head[1..].parse().expect("group weight"),
        cards: ids
            .split(' ')
            .map(|step| {
                last += step.parse::<u32>().expect("draft catalog step");
                CardIndex::new(last)
            })
            .collect(),
    }
}

pub(super) fn baylee_sets() -> impl Iterator<Item = &'static str> {
    static CODES: OnceLock<Vec<&str>> = OnceLock::new();
    CODES
        .get_or_init(|| {
            catalog()
                .sets
                .keys()
                .copied()
                .filter(|code| fills_baylee_packs(code, &playable))
                .collect()
        })
        .iter()
        .copied()
}

/// Whether the set has enough eligible cards for Baylee packs.
pub(in crate::draft) fn fills_baylee_packs(
    set: &str,
    eligible: &impl Fn(CardIndex) -> bool,
) -> bool {
    pool(Some(set), eligible).is_ok()
}

pub(super) fn pool(
    set: Option<&str>,
    eligible: &impl Fn(CardIndex) -> bool,
) -> Result<Pool, String> {
    let include = |&id: &CardIndex| eligible(id) && !crate::formats::is_basic_land(id);
    if let Some(code) = set {
        let product = product(code).ok_or("Unknown Baylee draft set.")?;
        let rows = ['c', 'u', 'r', 'm'].map(|rarity| {
            let cards: BTreeSet<_> = product
                .sheets
                .iter()
                .flat_map(|sheet| &sheet.groups)
                .filter(|group| group.rarity == rarity)
                .flat_map(|group| &group.cards)
                .copied()
                .filter(include)
                .collect();
            cards.into_iter().collect::<Pack>()
        });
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
