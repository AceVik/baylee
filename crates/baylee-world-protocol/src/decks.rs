//! Adventure owns three deck slots and one shared collection. A slot stores
//! counts in a fixed order so edits never carry names, printing IDs or rules.
//! Unedited slots keep their exact starter order and accept the quest upgrade.

pub mod expedition;

use crate::Character;
use std::sync::LazyLock;

/// House list opposite a particular traveller. The gateway seats one foe
/// per player. The realm uses that same list to offer cards after victory.
pub fn enemy_starter(tier: u8, starter: u8) -> Option<u8> {
    const OPPONENTS: [[u8; 3]; 3] = [[0, 2, 1], [1, 0, 2], [2, 1, 0]];
    OPPONENTS
        .get(usize::from(tier))?
        .get(usize::from(starter))
        .copied()
}

/// Name, embedded house list and extra copy awarded by the quest.
pub const STARTERS: [(&str, &str, &str); 3] = [
    (
        "Green Stompy",
        include_str!("../../../data/decks/eval/green-stompy.txt"),
        "Thrun, the Last Troll",
    ),
    (
        "White Weenie",
        include_str!("../../../data/decks/eval/white-weenie.txt"),
        "Serra Angel",
    ),
    (
        "Blue Fliers Tempo",
        include_str!("../../../data/decks/eval/blue-fliers.txt"),
        "Vendilion Clique",
    ),
];

/// One extra collection copy per confirmed victory in this order.
pub const VICTORY_CARDS: [&str; 3] = ["Garruk's Uprising", "Loran of the Third Path", "Subtlety"];

/// Persistent count-vector keys. Never reorder. Changing the catalogue
/// requires a migration of saved decks and a world protocol update.
pub const CARDS: [&str; 35] = [
    "Forest",
    "Treetop Village",
    "Llanowar Elves",
    "Elvish Mystic",
    "Strangleroot Geist",
    "Rancor",
    "Giant Growth",
    "Questing Beast",
    "Thrun, the Last Troll",
    "Garruk's Uprising",
    "Heroic Intervention",
    "Ravenous Baloth",
    "Hexdrinker",
    "Plains",
    "Savannah Lions",
    "Esper Sentinel",
    "White Knight",
    "Leonin Skyhunter",
    "Swords to Plowshares",
    "Raise the Alarm",
    "Glorious Anthem",
    "Loran of the Third Path",
    "Serra Angel",
    "Bonesplitter",
    "Island",
    "Faerie Conclave",
    "Flying Men",
    "Serendib Efreet",
    "Vendilion Clique",
    "Subtlety",
    "Counterspell",
    "Mana Leak",
    "Unsummon",
    "Opt",
    "Serum Visions",
];

/// Adventure supports constructed decks with a bounded main list.
pub const SIZE: std::ops::RangeInclusive<usize> = 60..=80;

/// One count for each card in the collection.
pub type Counts = [u8; CARDS.len()];

fn index(name: &str) -> usize {
    CARDS
        .iter()
        .position(|&n| n == name)
        .expect("known Adventure card")
}

// Only the embedded starter files pass through this parser. A deliberate
// key list ensures reordering a file cannot silently change any saved deck.
static LISTS: LazyLock<[Counts; 3]> = LazyLock::new(|| {
    STARTERS.map(|(_, list, _)| {
        let mut counts = [0; CARDS.len()];
        for line in list.lines().skip(1) {
            let row = baylee_core::deckrow::parse(line).expect("embedded Adventure card row");
            let copies = &mut counts[index(&row.name)];
            *copies += u8::try_from(row.count).expect("embedded Adventure copy count");
        }
        counts
    })
});

/// Base deck of this slot, including its earned copy when unlocked.
pub fn starter(slot: u8, earned: bool) -> Option<Counts> {
    let slot = usize::from(slot);
    let mut list = *LISTS.get(slot)?;
    if earned {
        list[index(STARTERS[slot].2)] += 1;
    }
    Some(list)
}

/// Starter lists share the same copies of a card. Multiple slots can
/// reuse them because a character can take only one deck into a duel.
pub fn collection(earned: bool, victories: u32) -> Counts {
    let mut pool = std::array::from_fn(|i| LISTS[0][i].max(LISTS[1][i]).max(LISTS[2][i]));
    if earned {
        for (_, _, name) in STARTERS {
            pool[index(name)] += 1;
        }
    }
    for name in VICTORY_CARDS.into_iter().take(victories as usize) {
        pool[index(name)] += 1;
    }
    pool
}

/// Empty means restore the stock list. A custom list must name every
/// catalogue key once, including zero counts, and fit the owner's pool.
pub fn valid_counts(counts: &[u8], earned: bool, victories: u32) -> bool {
    valid_with_cards(counts, earned, victories, &[])
}

const EXTRA_LIMIT: u8 = 99;

fn valid_extras(cards: &[u8]) -> bool {
    cards.is_empty() || (cards.len() == CARDS.len() && cards.iter().all(|&n| n <= EXTRA_LIMIT))
}

fn pool(earned: bool, victories: u32, cards: &[u8]) -> Counts {
    let mut pool = collection(earned, victories);
    for (count, &extra) in pool.iter_mut().zip(cards) {
        *count = count.saturating_add(extra);
    }
    pool
}

/// All copies, including those reserved by one or more deck slots.
pub fn owned(c: &Character) -> Counts {
    pool(c.earned, c.victories, &c.cards)
}

fn constructed(mut pool: Counts) -> Counts {
    for (n, name) in pool.iter_mut().zip(CARDS) {
        if !matches!(name, "Forest" | "Plains" | "Island") {
            *n = (*n).min(4);
        }
    }
    pool
}

/// Show the editor exactly the copies that may enter one main deck.
pub fn playable(c: &Character) -> Counts {
    constructed(owned(c))
}

/// Tradable duplicates need not fit in a single constructed deck.
pub fn can_grant(c: &Character, index: u16) -> bool {
    let i = usize::from(index);
    i < CARDS.len() && (c.cards.is_empty() || c.cards.get(i).is_some_and(|&n| n < EXTRA_LIMIT))
}

/// Copies available to a merchant or the Auction House. Stock and quest
/// unlocks stay with the hero. The three deck slots share their copies.
pub fn sellable(c: &Character, index: u16) -> u8 {
    let i = usize::from(index);
    let extras = c.cards.get(i).copied().unwrap_or_default();
    if extras == 0 || i >= CARDS.len() {
        return 0;
    }
    let reserved = c
        .decks
        .iter()
        // Expedition supplies on-colour basics independently of the bag.
        // A saved constructed list still needs its own real copies.
        .filter(|deck| {
            deck.len() != expedition::CARDS.len()
                || !matches!(CARDS[i], "Forest" | "Plains" | "Island")
        })
        .chain(&c.archived_decks)
        .filter_map(|deck| deck.get(i))
        .copied()
        .max()
        .unwrap_or_default();
    extras.min(owned(c)[i].saturating_sub(reserved))
}

/// Whether one unreserved copy can change hands.
pub fn can_sell(c: &Character, index: u16) -> bool {
    sellable(c, index) > 0
}

/// Gold received for a spare card at an ordinary merchant.
pub fn sale_price(index: u16) -> u16 {
    match CARDS.get(usize::from(index)) {
        None => 0,
        Some(&("Forest" | "Plains" | "Island")) => 1,
        Some(
            &("Thrun, the Last Troll" | "Serra Angel" | "Vendilion Clique" | "Heroic Intervention"),
        ) => 5,
        Some(_) => 2,
    }
}

impl Character {
    /// Add one purchased, traded or recovered copy.
    pub fn grant_card(&mut self, index: u16) -> bool {
        if !can_grant(self, index) {
            return false;
        }
        if self.cards.is_empty() {
            self.cards.resize(CARDS.len(), 0);
        }
        self.cards[usize::from(index)] += 1;
        true
    }

    /// Remove one spare copy without changing any saved deck.
    pub fn sell_card(&mut self, index: u16) -> bool {
        if !can_sell(self, index) {
            return false;
        }
        self.cards[usize::from(index)] -= 1;
        if self.cards.iter().all(|&n| n == 0) {
            self.cards.clear();
        }
        true
    }
}

/// Same limits for the editor, character store and frozen encounter.
pub fn valid_with_cards(counts: &[u8], earned: bool, victories: u32, cards: &[u8]) -> bool {
    valid_extras(cards)
        && (counts.is_empty()
            || (counts.len() == CARDS.len()
                && SIZE.contains(&counts.iter().map(|&n| usize::from(n)).sum())
                && counts
                    .iter()
                    .zip(constructed(pool(earned, victories, cards)))
                    .all(|(&n, owned)| n <= owned)))
}

/// The store and client check every slot, even ones that are inactive.
pub fn valid(c: &Character) -> bool {
    let legacy = |d: &Vec<u8>| valid_with_cards(d, c.earned, c.victories, &c.cards);
    if !is_expedition(c) {
        return stock(&c.archived_decks) && c.decks.iter().all(legacy);
    }
    c.archived_decks.iter().all(legacy)
        && c.decks.iter().enumerate().all(|(slot, d)| {
            let permit = if slot == usize::from(c.starter) {
                expedition::Permit::for_hero(c)
            } else {
                // Inactive decks can wait for an item or a talent to be re-equipped.
                expedition::Permit::strongest(c.level())
            };
            expedition::valid(d, slot as u8, permit, c.earned, c.victories, &c.cards)
        })
}

/// All slots are converted together on admission. Keep the legacy shape
/// readable until the reserved character is released by its final receipt.
pub fn is_expedition(c: &Character) -> bool {
    c.decks[0].len() == expedition::CARDS.len()
}

/// Check the active hero's permissions before switching decks or equipment.
pub fn usable(c: &Character, slot: u8) -> bool {
    c.decks.get(usize::from(slot)).is_some_and(|deck| {
        if is_expedition(c) {
            expedition::valid(
                deck,
                slot,
                expedition::Permit::for_hero(c),
                c.earned,
                c.victories,
                &c.cards,
            )
        } else {
            valid_with_cards(deck, c.earned, c.victories, &c.cards)
        }
    })
}

/// Keep unedited character serializations byte-identical to old receipts.
pub fn stock(decks: &[Vec<u8>; 3]) -> bool {
    decks.iter().all(Vec::is_empty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unedited_legacy_character_keeps_the_exact_settlement_bytes() {
        let legacy = concat!(
            r#"{"id":"019d0000-0000-7000-8000-000000000001","revision":2,"#,
            r#""appearance":{"people":"Elf","skin":1,"hair":2,"eyes":3,"cloak":4,"style":0},"#,
            r#""starter":0,"zone":"Town","at":{"x":0,"z":0},"gold":12,"inventory":["Band"],"#,
            r#""equipped":[],"completed":[],"active":null,"won":false,"earned":false,"victories":0}"#,
        );
        let mut hero: Character = serde_json::from_str(legacy).unwrap();
        assert!(hero.valid() && stock(&hero.decks));
        assert_eq!(serde_json::to_string(&hero).unwrap(), legacy);
        hero.decks[2] = starter(1, false).unwrap().to_vec();
        assert!(hero.valid());
        let bytes = serde_json::to_vec(&hero).unwrap();
        assert_eq!(serde_json::from_slice::<Character>(&bytes).unwrap(), hero);
        // Validate even an inactive slot. Clearing it restores the old receipt.
        hero.decks[2].push(0);
        assert!(!hero.valid());
        hero.decks[2].clear();
        assert_eq!(serde_json::to_string(&hero).unwrap(), legacy);
    }

    #[test]
    fn catalogue_covers_the_starters_and_honours_the_constructed_limit() {
        let pool = collection(true, u32::MAX);
        for (i, &name) in CARDS.iter().enumerate() {
            assert_eq!(index(name), i);
            assert!(LISTS.iter().any(|deck| deck[i] > 0));
            if !matches!(name, "Island" | "Plains" | "Forest") {
                assert!(pool[i] <= 4, "{name}");
            }
        }
        assert_eq!(pool[index("Bonesplitter")], 4);
        for slot in 0..3 {
            for earned in [false, true] {
                let counts = starter(slot, earned).unwrap();
                assert!(valid_counts(&counts, earned, 0));
                assert_eq!(counts.iter().sum::<u8>(), 60 + u8::from(earned));
            }
        }
        assert!(starter(3, false).is_none());
    }

    #[test]
    fn progression_limits_apply_to_mixed_lists_and_every_count() {
        let mut counts = starter(1, false).unwrap();
        counts[index("Plains")] -= 1;
        assert!(!valid_counts(&counts, false, 0));
        counts[index("Forest")] += 1;
        assert!(valid_counts(&counts, false, 0));
        counts[index("Serra Angel")] += 1;
        assert!(!valid_counts(&counts, false, 0));
        assert!(valid_counts(&counts, true, 0));
        for (wins, name) in (0..).zip(VICTORY_CARDS) {
            let at = index(name);
            counts[at] = collection(true, wins)[at] + 1;
            assert!(!valid_counts(&counts, true, wins));
            assert!(valid_counts(&counts, true, wins + 1));
        }
        assert!(!valid_counts(&counts[1..], true, u32::MAX));
        assert!(!valid_counts(&[u8::MAX; CARDS.len()], true, u32::MAX));
        assert!(!valid_counts(&collection(true, 3), true, 3));
    }
}
