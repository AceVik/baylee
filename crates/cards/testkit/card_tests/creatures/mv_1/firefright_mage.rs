//! `cards/creatures/mv_1/firefright_mage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn firefright_mage() -> CardIndex {
    card_index("9a0bb238-f832-4b37-97ae-520899798e7a")
}

/// Who may block: neither red nor an artifact, a red creature, an artifact one.
fn blockers() -> [CardIndex; 3] {
    [
        grizzly_bears(),
        index::MONS_S_GOBLIN_RAIDERS,
        index::ORNITHOPTER,
    ]
}

/// Player 0's Firefright Mage asks for its target: with the mana for it and the
/// Island to discard. Returns what is offered.
#[track_caller]
fn aiming(e: &mut Engine<RegistryLookup>) -> Vec<ObjectId> {
    let mana = [(ManaColor::Red, 1), (ManaColor::Colorless, 1)];
    lk::float(e, lk::P0, &mana);
    activate(e, lk::P0, firefright_mage(), 0);
    let Pending::ChooseTargets { ref options, .. } = *e.pending() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    options.clone()
}

/// Aims the ability at `target`, pays "{1}{R}, {T}, Discard a card" and lets it
/// resolve.
#[track_caller]
fn paid(e: &mut Engine<RegistryLookup>, target: ObjectId) {
    let discarded = in_hand(e, lk::P0, island()).expect("a card to discard");
    lk::aim(e, &[target], &[]);
    lk::choose(e, &[discarded]);
    assert_eq!(lk::pool_total(e, lk::P0), 0);
    assert_eq!(lk::zone_of(e, discarded), Zone::Graveyard);
    assert!(lk::tapped(e, lk::obj(e, lk::P0, firefright_mage())));
    lk::settle(e);
}

/// Which of the three may block `attacker`.
fn may(
    offer: &[baylee_engine::choice::BlockOption],
    ids: [ObjectId; 3],
    attacker: ObjectId,
) -> [bool; 3] {
    ids.map(|id| lk::may_block(offer, id, attacker))
}

/// An own attacker: green Grizzly Bears cannot block it, red Raiders and an
/// artifact creature can, and what the ability did not target is blocked by all.
#[test]
fn firefright_mage_scares_the_blockers_of_an_own_creature() {
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[firefright_mage(), index::HILL_GIANT, index::GRAY_OGRE],
        &blockers(),
        &[island()],
        &[],
    );
    let [giant, ogre] = [index::HILL_GIANT, index::GRAY_OGRE].map(|c| lk::obj(&e, lk::P0, c));
    let theirs = blockers().map(|card| lk::obj(&e, lk::P1, card));
    let menu = aiming(&mut e);
    assert!(menu.contains(&giant) && menu.contains(&theirs[0]));
    paid(&mut e, giant);
    let offer = lk::attack(&mut e, &[giant, ogre]);
    assert_eq!(may(&offer, theirs, giant), [false, true, true]);
    assert_eq!(may(&offer, theirs, ogre), [true, true, true]);
}

/// "Target creature": an opponent's too, in their turn. Then this player's own
/// Bears cannot block it. The turn after, they can again.
#[test]
fn firefright_mage_reaches_an_opponents_creature_for_one_turn() {
    let mut board = blockers().to_vec();
    board.push(firefright_mage());
    let hand = [island()];
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &board,
        &[index::HILL_GIANT],
        &hand,
        &[],
    );
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let ours = blockers().map(|card| lk::obj(&e, lk::P0, card));
    let in_their_turn = |e: &Engine<RegistryLookup>| {
        e.state().turn.active == lk::P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    };
    pass_until(&mut e, in_their_turn);
    let menu = aiming(&mut e);
    assert!(menu.contains(&giant) && ours.iter().all(|id| menu.contains(id)));
    paid(&mut e, giant);
    let offer = lk::attack(&mut e, &[giant]);
    assert_eq!(may(&offer, ours, giant), [false, true, true]);

    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| e.state().turn.active == lk::P0);
    pass_until(&mut e, in_their_turn);
    let offer = lk::attack(&mut e, &[giant]);
    assert_eq!(may(&offer, ours, giant), [true, true, true]);
}

/// `COMPAT(rules_revision 8)`: below it only its controller's creatures were
/// offered.
#[test]
fn below_revision_8_firefright_mage_takes_only_an_own_creature() {
    let mut e = lk::game_at(
        7,
        SEED,
        &[firefright_mage(), grizzly_bears()],
        &[index::HILL_GIANT],
        &[island()],
        &[],
    );
    let own = [firefright_mage(), grizzly_bears()].map(|card| lk::obj(&e, lk::P0, card));
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let menu = aiming(&mut e);
    assert_eq!(menu.len(), 2, "{menu:?}");
    assert!(own.iter().all(|id| menu.contains(id)));
    let refused = PlayerAction::ChooseTargets {
        objects: vec![giant],
        players: vec![],
    };
    assert!(e.apply(lk::P0, refused).is_err());
    paid(&mut e, own[1]);
}
