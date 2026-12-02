#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn gaea_s_balance_searches_all_five_basic_types_simultaneously_with_single_shuffle() {
    let mut e = prepared(
        &[
            index::GAEA_S_BALANCE,
            index::PLAINS,
            index::ISLAND,
            index::SWAMP,
            index::MOUNTAIN,
            index::FOREST,
        ],
        &[
            index::FOREST,
            index::FOREST,
            index::FOREST,
            index::FOREST,
            index::FOREST,
        ],
        &[],
    );
    let targets = kit1::replace_library(
        &mut e,
        P0,
        &[
            index::PLAINS,
            index::ISLAND,
            index::MOUNTAIN,
            index::SWAMP,
            index::FOREST,
        ],
    );
    e.refresh_offer();
    let sac_lands = kit2::objects_of(&e, P0, index::FOREST);
    assert_eq!(sac_lands.len(), 5);
    cast_from_hand(&mut e, P0, index::GAEA_S_BALANCE);
    // Pay additional sacrifice cost (5 lands, one prompt per CostPart).
    for &sac in &sac_lands {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        choose(&mut e, vec![sac]);
    }
    let seq_before = e.state().journal.last_seq();
    for &t in &targets {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        choose(&mut e, vec![t]);
    }
    pass_until(&mut e, stack_is_empty);
    for &sac in &sac_lands {
        assert_eq!(kit2::zone_of(&e, sac), Zone::Graveyard);
    }
    for &t in &targets {
        assert_eq!(kit2::zone_of(&e, t), Zone::Battlefield);
    }
    let slice = &e.state().journal.entries()[seq_before as usize..];
    let searches = slice
        .iter()
        .filter(|en| matches!(en.event, GameEvent::LibrarySearched { player, .. } if player == P0))
        .count();
    let shuffles = slice
        .iter()
        .filter(|en| matches!(en.event, GameEvent::Shuffled { player, .. } if player == P0))
        .count();
    assert_eq!(searches, 1, "one search event");
    assert_eq!(shuffles, 1, "one shuffle event");
}
