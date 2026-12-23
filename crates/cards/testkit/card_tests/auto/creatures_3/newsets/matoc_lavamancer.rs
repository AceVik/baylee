//! Matoc, Lavamancer (MBC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn matoc() -> CardIndex {
    card_index("bbe79ca2-8f05-4f1b-b5d3-84724d3eff3a")
}

fn playable(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { player, legal }
        if *player == lk::P0 && legal.lands.contains(&card))
}

/// "Whenever a source you control deals damage, if at least one permanent or
/// player was dealt exactly 2 of that damage, exile the top card of your
/// library. You may play it until the end of your next turn": his own ability
/// deals two and a Lightning Bolt three.
#[test]
fn matoc_exiles_a_card_for_exactly_two_damage_and_not_for_three() {
    let mut e = lk::game_now(
        SEED,
        &[matoc(), index::GRIZZLY_BEARS],
        &[],
        &[index::OPT, index::GIANT_GROWTH, index::LIGHTNING_BOLT],
        &[],
    );
    let (matoc_id, bears) = (
        lk::obj(&e, lk::P0, matoc()),
        lk::obj(&e, lk::P0, index::GRIZZLY_BEARS),
    );
    let top = lk::top_of(&e, lk::P0, 2);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(lk::top_of(&e, lk::P0, 1), top[..1], "three is not two");

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    assert!(
        !lk::offered(&e, matoc(), lk::P0, 1),
        "one card in the graveyard does not pay for two"
    );
    lk::into_graveyard(&mut e, lk::P0, index::OPT);
    e.refresh_offer();
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: matoc_id,
            ability_index: 1,
        },
    )
    .expect("two cards to exile");
    let mut aimed = false;
    loop {
        match e.pending().clone() {
            Pending::ChooseTargets { options, .. } => {
                assert_eq!(options, [bears], "any other target");
                lk::aim(&mut e, &[], &[lk::P1]);
                aimed = true;
            }
            Pending::ChooseCards { options, .. } => lk::choose(&mut e, &options[..1]),
            _ => break,
        }
    }
    assert!(aimed, "a target, got {:?}", e.pending());
    lk::settle(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 15);
    assert!(lk::tapped(&e, matoc_id));
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        0
    );
    assert_eq!(lk::zone_of(&e, top[0]), Zone::Exile);
    assert_eq!(lk::top_of(&e, lk::P0, 1), top[1..], "one card");
    assert!(playable(&e, top[0]), "a Forest, this turn");

    let turn = e.state().turn.number;
    lk::to_step(&mut e, lk::P0, baylee_engine::turn::Step::Upkeep);
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::FirstMain && e.state().turn.active == lk::P0
    });
    assert_eq!(e.state().turn.number, turn + 2, "your next turn");
    assert!(playable(&e, top[0]));
    pass_until(&mut e, |e| {
        e.state().turn.number == turn + 4 && e.state().turn.phase == Phase::FirstMain
    });
    assert!(!playable(&e, top[0]), "no longer");
}
