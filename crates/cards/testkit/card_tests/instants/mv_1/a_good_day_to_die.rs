//! `cards/instants/mv_1/a_good_day_to_die.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn good_day() -> CardIndex {
    card_index("4c4559a5-a7a4-4a40-8a8f-e7375c741748")
}

/// A Good Day to Die of player 0 at `revision`, asking for its target: the
/// game, player 0's Grizzly Bears, player 1's Hill Giant and what is offered.
/// Player 0 holds a Lightning Bolt beside it.
#[track_caller]
fn aiming(revision: u16) -> (Engine<RegistryLookup>, [ObjectId; 2], Vec<ObjectId>) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[grizzly_bears()],
        &[index::HILL_GIANT],
        &[good_day(), lightning_bolt()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut e, lk::P0, good_day());
    let Pending::ChooseTargets { ref options, .. } = *e.pending() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    let options = options.clone();
    (e, [bears, giant], options)
}

/// Player 0's Lightning Bolt at `target`, resolved.
#[track_caller]
fn bolt(e: &mut Engine<RegistryLookup>, target: ObjectId) {
    lk::float(e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(e, lk::P0, lightning_bolt(), &[target], &[]);
}

/// "Target creature gets +2/+0 until end of turn. When that creature dies this
/// turn, you draw a card": anybody's creature, and the caster draws.
#[test]
fn a_good_day_to_die_draws_for_the_death_of_anybodys_creature() {
    for (which, grown) in [(0, (4, 2)), (1, (5, 3))] {
        let (mut e, creatures, offered) = aiming(RULES_REVISION);
        assert_eq!(offered.len(), 2, "{offered:?}");
        assert!(creatures.iter().all(|id| offered.contains(id)));
        lk::aim(&mut e, &[creatures[which]], &[]);
        lk::settle(&mut e);
        assert_eq!(pt(&e, creatures[which]), grown);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), 1, "nothing died yet");
        let theirs = lk::cards_in_hand(&e, lk::P1);

        bolt(&mut e, creatures[which]);
        assert_eq!(lk::zone_of(&e, creatures[which]), Zone::Graveyard);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), 1, "a card for the Bolt");
        assert_eq!(lk::cards_in_hand(&e, lk::P1), theirs);
    }
}

/// "That creature": the death of the other one draws nothing.
#[test]
fn a_good_day_to_die_draws_nothing_for_another_creature() {
    let (mut e, [bears, giant], _) = aiming(RULES_REVISION);
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);
    bolt(&mut e, bears);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::cards_in_hand(&e, lk::P0), 0);
}

/// "Until end of turn" and "this turn" are over in the next one.
#[test]
fn a_good_day_to_die_is_over_with_the_turn() {
    let (mut e, [_, giant], _) = aiming(RULES_REVISION);
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);
    pass_until(&mut e, |e| {
        e.state().turn.active == lk::P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    assert_eq!(pt(&e, giant), (3, 3));
    let held = lk::cards_in_hand(&e, lk::P0);
    bolt(&mut e, giant);
    assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(lk::cards_in_hand(&e, lk::P0), held - 1, "no card for it");
}

/// `COMPAT(rules_revision 8)`: below it only the caster's own creature was
/// offered.
#[test]
fn below_revision_8_a_good_day_to_die_takes_only_an_own_creature() {
    let (mut e, [bears, giant], offered) = aiming(7);
    assert_eq!(offered, [bears]);
    let refused = PlayerAction::ChooseTargets {
        objects: vec![giant],
        players: vec![],
    };
    assert!(e.apply(lk::P0, refused).is_err());
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, bears), (4, 2));
}
