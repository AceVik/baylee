//! "You have shroud": the player is no target for anyone (CR 702.18a). Below
//! rules revision 6 the permanents were stubs.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

/// Whether player 1, holding priority, may aim a Lightning Bolt at player 0.
#[track_caller]
fn may_be_bolted(e: &mut Engine<RegistryLookup>) -> bool {
    lk::float(e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, P1, index::LIGHTNING_BOLT);
    let Pending::ChooseTargets { player_options, .. } = e.pending() else {
        panic!("a target for the Bolt, got {:?}", e.pending());
    };
    assert!(player_options.contains(&P1), "the caster has no shroud");
    player_options.contains(&P0)
}

/// Ivory Mask (MMQ #26): "You have shroud." True Believer (ONS #60): the same
/// on a creature.
#[test]
fn ivory_mask_and_true_believer_keep_their_player_from_being_a_target() {
    for card in [index::IVORY_MASK, index::TRUE_BELIEVER] {
        for revision in [5, baylee_core::preset::RULES_REVISION] {
            let bolt = [index::LIGHTNING_BOLT];
            let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &bolt);
            lk::pass_once(&mut e);
            assert_eq!(may_be_bolted(&mut e), revision == 5);
        }
    }
}

/// Gilded Light (SCG #15): "You gain shroud until end of turn. Cycling {2}."
#[test]
fn gilded_light_gives_shroud_for_the_turn_or_cycles() {
    let light = index::GILDED_LIGHT;
    for turn_later in [false, true] {
        let bolt = [index::LIGHTNING_BOLT];
        let mut e = lk::game_now(SEED, &[], &[], &[light], &bolt);
        lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
        cast_with_floating(&mut e, P0, light);
        lk::settle(&mut e);
        if turn_later {
            pass_until(&mut e, |e| lk::in_own_main(e, P1));
        } else {
            lk::pass_once(&mut e);
        }
        assert_eq!(may_be_bolted(&mut e), turn_later);
    }
    let mut e = lk::game_now(SEED, &[], &[], &[light], &[]);
    let card = in_hand(&e, P0, light).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    let cycle = PlayerAction::ActivateAbility {
        source: card,
        ability_index: 0,
    };
    e.apply(P0, cycle).expect("cycling is offered");
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    assert_eq!(lk::cards_in_hand(&e, P0), 1);
}

/// Solitary Confinement (JUD #24): "At the beginning of your upkeep, sacrifice
/// this enchantment unless you discard a card. Skip your draw step. You have
/// shroud. Prevent all damage that would be dealt to you."
#[test]
fn solitary_confinement_lasts_as_long_as_the_hand() {
    let card = index::SOLITARY_CONFINEMENT;
    let bolt = index::LIGHTNING_BOLT;
    let mut e = lk::game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[card],
        &[gray_ogre()],
        &[gray_ogre(), gray_ogre()],
        &[bolt],
        |e| {
            lk::walk_paying(e, |e| lk::in_own_main(e, P0));
        },
    );
    let confinement = lk::obj(&e, P0, card);
    assert_eq!(lk::cards_in_hand(&e, P0), 1, "one was discarded for it");
    pass_until(&mut e, |e| lk::in_own_main(e, P1));
    let ogre = lk::obj(&e, P1, gray_ogre());
    lk::attack(&mut e, &[ogre]);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(
        lk::life(&e, P0),
        20,
        "all damage to its player is prevented"
    );
    assert!(!may_be_bolted(&mut e));
    e.apply(P1, PlayerAction::CancelCast).unwrap();
    lk::walk_paying(&mut e, |e| lk::in_own_main(e, P0));
    assert_eq!(lk::cards_in_hand(&e, P0), 0, "discarded, and none drawn");
    assert_eq!(lk::zone_of(&e, confinement), Zone::Battlefield);
    lk::walk_paying(&mut e, |e| lk::in_own_main(e, P1));
    lk::walk_paying(&mut e, |e| lk::in_own_main(e, P0));
    assert_eq!(lk::zone_of(&e, confinement), Zone::Graveyard);
}
