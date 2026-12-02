//! `crates/cards/sets/2006/src/gpt/abyssal_nocturnus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn abyssal_nocturnus() -> CardIndex {
    card_index("b79c4066-66a9-4a53-8716-23f7a340a85f")
}

/// Abyssal Nocturnus ({1}{B}{B} 2/2 Horror):
/// "Whenever an opponent discards a card, this creature gets +2/+2 and gains
/// fear until end of turn."
#[test]
fn abyssal_nocturnus_pumps_and_gains_fear_for_each_opponent_discard() {
    let mut e = lk::game(
        SEED,
        &[abyssal_nocturnus()],
        &[index::GRIZZLY_BEARS, index::SCATHE_ZOMBIES],
        &[index::MIND_ROT],
        &[plains(), island(), swamp()],
    );
    let nocturnus = lk::obj(&e, lk::P0, abyssal_nocturnus());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let zombies = lk::obj(&e, lk::P1, index::SCATHE_ZOMBIES);

    assert_eq!(pt(&e, nocturnus), (2, 2));
    assert!(!keywords(&e, nocturnus).contains(KeywordSet::FEAR));

    // Mind Rot forces P1 to discard 2 cards -> triggers twice (+4/+4 -> 6/6 with Fear).
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
    );
    lk::announce(&mut e, lk::P0, index::MIND_ROT, 0, 0, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P1);
    let pick: Vec<ObjectId> = options.into_iter().take(2).collect();
    e.apply(lk::P1, PlayerAction::ChooseObjects { objects: pick })
        .unwrap();
    if let Pending::Arrange { player, cards, .. } = e.pending().clone() {
        e.apply(player, PlayerAction::Arrange { piles: vec![cards] })
            .unwrap();
    }
    lk::settle(&mut e);

    assert_eq!(pt(&e, nocturnus), (6, 6));
    assert!(keywords(&e, nocturnus).contains(KeywordSet::FEAR));

    // Fear stops green Bears from blocking while allowing black Scathe Zombies.
    let offer = lk::attack(&mut e, &[nocturnus]);
    assert!(!lk::may_block(&offer, bears, nocturnus));
    assert!(lk::may_block(&offer, zombies, nocturnus));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 14);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, nocturnus), (2, 2));
    assert!(!keywords(&e, nocturnus).contains(KeywordSet::FEAR));
}
