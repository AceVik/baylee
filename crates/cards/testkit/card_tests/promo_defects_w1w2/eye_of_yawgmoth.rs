#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn eye_of_yawgmoth_reveals_top_x_cards_puts_one_in_hand_and_exiles_rest() {
    let mut e = prepared(
        &[index::PLAINS, index::ISLAND, index::GRIZZLY_BEARS],
        &[index::EYE_OF_YAWGMOTH, index::HILL_GIANT],
        &[],
    );
    let giant = on_battlefield(&e, P0, index::HILL_GIANT).unwrap();
    let top3 = kit1::replace_library(
        &mut e,
        P0,
        &[index::PLAINS, index::ISLAND, index::GRIZZLY_BEARS],
    );
    e.refresh_offer();
    let seq_before = e.state().journal.last_seq();
    let eye = on_battlefield(&e, P0, index::EYE_OF_YAWGMOTH).unwrap();
    let idx = kit1::offered(&e, eye)[0];
    kit1::activate_object(&mut e, P0, eye, idx);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    // Pay sacrifice cost (Hill Giant, power = 3).
    choose(&mut e, vec![giant]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    choose(&mut e, vec![top3[2]]);
    pass_until(&mut e, stack_is_empty);
    let revealed: Vec<ObjectId> = e.state().journal.entries()[seq_before as usize..]
        .iter()
        .filter_map(|en| match &en.event {
            GameEvent::Revealed { cards, .. } => Some(cards.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(revealed.len(), 3, "must reveal all 3 cards: {revealed:?}");
    assert_eq!(kit2::zone_of(&e, top3[2]), Zone::Hand);
    assert_eq!(kit2::zone_of(&e, top3[0]), Zone::Exile);
    assert_eq!(kit2::zone_of(&e, top3[1]), Zone::Exile);
}
