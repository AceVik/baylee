//! `crates/cards/sets/2001/src/apc/whirlpool_drake.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn whirlpool_drake() -> CardIndex {
    card_index("aef9fcf0-b755-40f6-821d-836ae1b5497a")
}

fn hand_to_library_moves(e: &Engine<RegistryLookup>, owner: PlayerId) -> usize {
    e.state()
        .journal
        .entries()
        .iter()
        .filter(|entry| {
            matches!(
                entry.event,
                GameEvent::ZoneChanged {
                    object,
                    from: Zone::Hand,
                    to: Zone::Library,
                    ..
                } if e.state().object(object).is_some_and(|o| o.owner == owner)
            )
        })
        .count()
}

/// Whirlpool Drake ({3}{U} 2/2 Drake, Flying):
/// ETB shuffles your hand into your library and draws that many cards;
/// dying repeats the same shuffle-and-draw.
#[test]
fn whirlpool_drake_shuffles_hand_and_redraws_on_etb_and_death() {
    let mut e = Duel::new(SEED, island())
        .battlefield(1, &[mountain()])
        .hand(0, &[whirlpool_drake(), swamp(), plains(), mountain()])
        .hand(1, &[index::LIGHTNING_BOLT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, whirlpool_drake());
    lk::settle(&mut e);

    let drake = lk::obj(&e, lk::P0, whirlpool_drake());
    assert!(keywords(&e, drake).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, drake), (2, 2));
    assert_eq!(hand_to_library_moves(&e, lk::P0), 3, "ETB shuffled 3 cards");
    assert_eq!(hand_size(&e, lk::P0), 3, "ETB drew back 3 cards");
    assert_eq!(library_size(&e, lk::P0), 60);
    assert_eq!(hand_to_library_moves(&e, lk::P1), 0, "opponent unaffected");

    // Opponent bolts Whirlpool Drake; its dies trigger shuffles and redraws 3 more.
    lk::pass_once(&mut e);
    tap_all_mana(&mut e, lk::P1);
    lk::cast_at(&mut e, lk::P1, index::LIGHTNING_BOLT, &[drake], &[]);

    assert!(in_graveyard(&e, lk::P0, whirlpool_drake()).is_some());
    assert_eq!(
        hand_to_library_moves(&e, lk::P0),
        6,
        "dies trigger shuffled the 3-card hand again"
    );
    assert_eq!(hand_size(&e, lk::P0), 3, "dies trigger redrew 3 cards");
    assert_eq!(library_size(&e, lk::P0), 60);

    // Empty hand boundary: casting as the last card in hand draws 0.
    let mut e_empty = lk::game(SEED, &[], &[], &[whirlpool_drake()], &[]);
    lk::float(
        &mut e_empty,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e_empty, lk::P0, whirlpool_drake());
    lk::settle(&mut e_empty);
    assert_eq!(hand_to_library_moves(&e_empty, lk::P0), 0);
    assert_eq!(hand_size(&e_empty, lk::P0), 0);
}
