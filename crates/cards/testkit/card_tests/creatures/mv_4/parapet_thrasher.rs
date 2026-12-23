//! Parapet Thrasher: one choice for each opponent my Dragons hit together.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("722e23d5-4f2a-43cd-bbd5-baf56b76e68d")
}

const P2: PlayerId = PlayerId::new(2);
/// Of the Thrasher and the Shivan together.
const POWER: i32 = 4 + 5;

const DRAGONS: [fn() -> CardIndex; 2] = [card, || index::SHIVAN_DRAGON];

/// The Thrasher and Shivan Dragon at a table of three, a Sol Ring with each
/// of the others and Lightning Bolt on top of my library.
fn table() -> Engine<RegistryLookup> {
    let dragons = DRAGONS.map(|dragon| dragon());
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &dragons)
        .battlefield(1, &[index::SOL_RING])
        .battlefield(2, &[index::SOL_RING])
        .hand(0, &[index::LIGHTNING_BOLT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    kit::put_on_top(&mut e, P0, index::LIGHTNING_BOLT);
    e
}

/// The Thrasher attacks the first of `whom` and the Shivan the second, and
/// the first trigger asks for its mode.
fn declare(e: &mut Engine<RegistryLookup>, whom: [PlayerId; 2]) {
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let attackers = DRAGONS
        .iter()
        .zip(whom)
        .map(|(dragon, player)| (kit::obj(e, P0, dragon()), Defender::Player(player)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .expect("both may attack");
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
}

/// Both hit the second player.
fn two_dragons_hit() -> Engine<RegistryLookup> {
    let mut e = table();
    declare(&mut e, [P1, P1]);
    assert_eq!(kit::life(&e, P1), 20 - POWER);
    e
}

fn choose_mode(e: &mut Engine<RegistryLookup>, mode: usize) {
    let slot = choose_cast_kind(e, CastModeKind::Mode(mode));
    e.apply(P0, PlayerAction::ChooseMode(slot)).unwrap();
}

/// "Destroy target artifact that opponent controls", and one trigger for the
/// two Dragons.
#[test]
fn that_opponents_artifact_is_destroyed() {
    let mut e = two_dragons_hit();
    choose_mode(&mut e, 0);
    let ring = kit::obj(&e, P1, index::SOL_RING);
    assert_eq!(aim_at(&mut e, P0, ring), [ring]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    kit::through_combat(&mut e);
    assert!(on_battlefield(&e, P2, index::SOL_RING).is_some());
}

/// "Choose one that hasn't been chosen this turn": one Dragon hits each of
/// them, and the second trigger offers what the first left.
#[test]
fn the_second_opponent_hit_meets_another_choice() {
    let mut e = table();
    declare(&mut e, [P1, P2]);
    choose_mode(&mut e, 1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode { options, .. } = e.pending() else {
        unreachable!()
    };
    let kinds: Vec<_> = options.iter().map(|option| option.kind).collect();
    assert_eq!(kinds, [CastModeKind::Mode(0), CastModeKind::Mode(2)]);
}

/// "This creature deals 4 damage to each other opponent."
#[test]
fn the_other_opponent_is_dealt_four() {
    let mut e = two_dragons_hit();
    choose_mode(&mut e, 1);
    kit::through_combat(&mut e);
    assert_eq!([P0, P1, P2].map(|p| kit::life(&e, p)), [20, 20 - POWER, 16]);
}

/// "Exile the top card of your library. You may play it this turn."
#[test]
fn the_top_card_may_be_played_this_turn() {
    let mut e = two_dragons_hit();
    let bolt = kit::top_of(&e, P0, 1)[0];
    choose_mode(&mut e, 2);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, bolt), Zone::Exile);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(priority_offer(&e).castable.contains(&bolt));
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(!priority_offer(&e).castable.contains(&bolt));
}
