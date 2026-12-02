//! `Erratic Explosion` (`ONS`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn erratic_explosion() -> CardIndex {
    card_index("8e560a3a-c81b-43b3-b622-5c66ef655647")
}

/// `Erratic Explosion` reveals cards from the top of your library until a
/// nonland card is revealed, deals damage equal to that card's mana value to
/// any target, and puts the revealed cards on the bottom in any order (dealing
/// 0 damage when the library contains only lands).
#[test]
fn erratic_explosion_deals_revealed_nonland_mv_and_bottoms_in_order() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Top of library: Forest (land), then Fangren Hunter (MV 5).
    let mut hit = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 3])
        .hand(0, &[erratic_explosion(), forest(), fangren_hunter()])
        .start();
    keep_mulligans(&mut hit);
    reach_main_phase(&mut hit, p0);

    let hunter = hand_to_library_top(&mut hit, p0, fangren_hunter());
    let land = hand_to_library_top(&mut hit, p0, forest());

    cast_from_hand(&mut hit, p0, erratic_explosion());
    hit.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p1],
        },
    )
    .unwrap();

    pass_until(&mut hit, |e| matches!(e.pending(), Pending::Arrange { .. }));
    let Pending::Arrange {
        player,
        cards,
        piles,
        prompt,
    } = hit.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, prompt, cards.len()), (p0, ArrangePrompt::Order, 2));
    assert_eq!(piles[0].place, ArrangePlace::LibraryBottom);
    assert!(cards.contains(&land) && cards.contains(&hunter));

    // Last element listed goes to index 0 (very bottom).
    hit.apply(
        p0,
        PlayerAction::Arrange {
            piles: vec![vec![land, hunter]],
        },
    )
    .unwrap();
    pass_until(&mut hit, |e| at_rest(e, p0));

    assert_eq!(life_of(&hit, p1), 15, "Fangren Hunter has MV 5");
    let lib = hit.state().zones.list(ZoneLocation::Library(p0));
    assert_eq!(lib[0], hunter, "hunter placed on very bottom");
    assert_eq!(lib[1], land, "land placed directly above hunter");

    // Library with only lands -> reveals entire library, deals 0 damage.
    let mut miss = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(); 3])
        .hand(0, &[erratic_explosion()])
        .start();
    keep_mulligans(&mut miss);
    reach_main_phase(&mut miss, p0);

    cast_from_hand(&mut miss, p0, erratic_explosion());
    miss.apply(
        p0,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![p1],
        },
    )
    .unwrap();
    pass_until(&mut miss, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { cards, .. } = miss.pending().clone() else {
        unreachable!()
    };
    miss.apply(p0, PlayerAction::Arrange { piles: vec![cards] })
        .unwrap();
    pass_until(&mut miss, |e| at_rest(e, p0));

    assert_eq!(life_of(&miss, p1), 20, "no nonland revealed deals 0 damage");
}
