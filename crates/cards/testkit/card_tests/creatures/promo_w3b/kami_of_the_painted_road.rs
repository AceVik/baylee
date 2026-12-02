//! `crates/cards/sets/2004/src/chk/kami_of_the_painted_road.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kami_of_the_painted_road() -> CardIndex {
    card_index("1335c655-35f5-4561-8e12-d79124e52ce6")
}

/// Kami of the Painted Road ({4}{W} 3/3 Spirit):
/// "Whenever you cast a Spirit or Arcane spell, this creature gains protection
/// from the color of your choice until end of turn."
#[test]
fn kami_of_the_painted_road_gains_protection_from_chosen_color_until_eot() {
    let mut e = lk::game(
        SEED,
        &[kami_of_the_painted_road(), index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[
            index::LANTERN_KAMI,
            index::REACH_THROUGH_MISTS,
            index::LIGHTNING_BOLT,
        ],
        &[index::LIGHTNING_BOLT],
    );
    let kami = lk::obj(&e, lk::P0, kami_of_the_painted_road());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    // Cast a Spirit spell -> choose Red for protection until EOT.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P0, index::LANTERN_KAMI);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    let Pending::ChooseColor { player, options } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options.len(), 5);
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut e);

    // Red Hill Giant cannot block Kami of the Painted Road while it has protection from red.
    let offer = lk::attack(&mut e, &[kami]);
    assert!(
        !lk::may_block(&offer, giant, kami),
        "protection from red stops red blockers"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    // Red Lightning Bolt cannot target Kami of the Painted Road this turn.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, index::LIGHTNING_BOLT);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears));
    assert!(
        !options.contains(&kami),
        "protection from red stops red targeting"
    );
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    // Arcane spell also triggers color choice.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, index::REACH_THROUGH_MISTS);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    lk::settle(&mut e);

    // Protection wears off at end of turn: on P1's turn, red Lightning Bolt can kill Kami.
    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, index::LIGHTNING_BOLT, &[kami], &[]);
    assert_eq!(lk::zone_of(&e, kami), Zone::Graveyard);
}
