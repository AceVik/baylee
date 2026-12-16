//! Deck edits are applied to a private copy before committing the hero.
//! Conversion waits for any old encounter reservation to finish.
use baylee_world_protocol::{
    Character, Notice,
    decks::{self, expedition as ex},
};

pub(crate) fn convert_decks(c: &mut Character) -> bool {
    if decks::is_expedition(c) {
        return false;
    }
    let starters = std::array::from_fn(|i| {
        ex::starter(i as u8, ex::SIZES[0])
            .expect("all three compiled Expedition starters have a leader")
            .to_vec()
    });
    c.archived_decks = std::mem::replace(&mut c.decks, starters);
    prune(c);
    true
}

fn prune(c: &mut Character) {
    let mut talents = c.rpg.talents;
    talents.prune_decks(c);
    c.rpg.talents = talents;
}

pub(super) fn expand_deck(c: &mut Character, slot: u8, size: u8) -> Result<(), Notice> {
    if slot != c.starter {
        return Err(Notice::Unavailable);
    }
    let grown = ex::expand(c, slot, size).ok_or(Notice::DeckConflict)?;
    c.decks[usize::from(slot)] = grown.to_vec();
    Ok(())
}

pub(super) fn select_deck(
    c: &mut Character,
    slot: u8,
    replacement: Option<&[u8]>,
) -> Result<(), Notice> {
    let previous = c.decks.get(usize::from(slot)).ok_or(Notice::Unavailable)?;
    if let Some(counts) = replacement {
        if decks::is_expedition(c) {
            // A stale editor cannot revert an expansion, edit another slot
            // or replace a commander by submitting a legacy count vector.
            if slot != c.starter
                || ex::size(previous) != ex::size(counts)
                || !ex::valid(
                    counts,
                    slot,
                    ex::Permit::for_hero(c),
                    c.earned,
                    c.victories,
                    &c.cards,
                )
            {
                return Err(Notice::DeckConflict);
            }
        } else if !decks::valid_with_cards(counts, c.earned, c.victories, &c.cards) {
            return Err(Notice::Unavailable);
        }
        counts.clone_into(&mut c.decks[usize::from(slot)]);
        prune(c);
    } else if !decks::usable(c, slot) {
        return Err(Notice::DeckConflict);
    }
    c.starter = slot;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progression;
    use baylee_world_protocol::{Appearance, Point, rpg::xp_for};

    #[test]
    fn legacy_conversion_preserves_lists_and_cannot_revert_an_expansion() {
        let mut c = progression::create(Appearance::default(), 1, Point::default()).unwrap();
        c.decks[0] = decks::starter(1, false).unwrap().to_vec();
        let original = c.decks.clone();
        assert!(convert_decks(&mut c));
        assert!(!convert_decks(&mut c));
        assert_eq!(c.archived_decks, original);
        assert!(c.valid());
        let first = c.decks[1].clone();
        assert_eq!(ex::size(&first), Some(40));
        assert!(expand_deck(&mut c, 1, 60).is_err());
        c.rpg.xp = xp_for(10);
        assert!(expand_deck(&mut c, 0, 60).is_err());
        expand_deck(&mut c, 1, 60).unwrap();
        let after = c.clone();
        assert!(select_deck(&mut c, 1, Some(&first)).is_err());
        assert!(select_deck(&mut c, 1, Some(&[])).is_err());
        assert_eq!(c, after);
        select_deck(&mut c, 0, None).unwrap();
        assert_eq!(ex::size(&c.decks[0]), Some(40));
        assert_eq!(ex::size(&c.decks[1]), Some(60));
        assert!(c.valid());
    }

    #[test]
    fn a_stored_plan_can_wait_for_a_ring_but_cannot_be_activated_without_it() {
        use baylee_world_protocol::Item;
        let mut c = progression::create(Appearance::default(), 0, Point::default()).unwrap();
        c.rpg.xp = xp_for(40);
        assert!(convert_decks(&mut c));
        expand_deck(&mut c, 0, 100).unwrap();
        assert!(c.grant_card(0));
        assert_eq!(
            decks::sellable(&c, 0),
            1,
            "Expedition supplies its own basics"
        );
        assert!(c.grant(Item::SunSeal));
        progression::equip(&mut c, Item::SunSeal, true).unwrap();
        let mut doubled = c.decks[0].clone();
        doubled[0] -= 1;
        doubled[2] += 1;
        select_deck(&mut c, 0, Some(&doubled)).unwrap();
        assert!(c.valid());
        let mut without = c.clone();
        progression::equip(&mut without, Item::SunSeal, false).unwrap();
        assert!(!decks::usable(&without, 0));
        assert!(!without.valid());
        select_deck(&mut without, 1, None).unwrap();
        assert!(without.valid());
        assert_eq!(
            select_deck(&mut without, 0, None),
            Err(Notice::DeckConflict)
        );
        assert_eq!(without.starter, 1);
        assert_eq!(without.decks[0], doubled);
        progression::equip(&mut without, Item::SunSeal, true).unwrap();
        select_deck(&mut without, 0, None).unwrap();
        assert!(without.valid());
    }
}
