//! Skrelv, Defector Mite, played: one other creature is toxic, and out of reach of one color.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("20053847-6623-493c-8cdb-a69cda3b1577")
}

fn poison(e: &Engine<RegistryLookup>, seat: PlayerId) -> u16 {
    e.state().players[usize::from(seat.get())].counters_of(baylee_cards_dsl::CounterKind::Poison)
}

/// Skrelv aims at the Bears and names `color`.
fn shield(e: &mut Engine<RegistryLookup>, color: ManaColor) -> ObjectId {
    let bears = kit::obj(e, P0, index::GRIZZLY_BEARS);
    kit::float(e, P0, &[(ManaColor::White, 1)]);
    activate(e, P0, card(), 1);
    // {W/P} with the white mana that is there.
    kit::yes_no(e, false);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen, got {:?}", e.pending());
    };
    assert_eq!(options, [bears], "another creature you control");
    kit::aim(e, &[bears], &[]);
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseColor { .. }));
    e.apply(P0, PlayerAction::ChooseColor(color)).unwrap();
    kit::settle(e);
    bears
}

/// "It can't be blocked by creatures of that color this turn", and "gains
/// toxic 1": the red Ogre may not block, the green Bears may.
#[test]
fn creatures_of_the_color_cannot_block_it_and_it_poisons() {
    let theirs = [gray_ogre(), index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &[card(), index::GRIZZLY_BEARS], &theirs, &[], &[]);
    let [ogre, green] = theirs.map(|c| kit::obj(&e, P1, c));
    let bears = shield(&mut e, ManaColor::Red);
    let blocks = kit::attack(&mut e, &[bears]);
    assert!(!kit::may_block(&blocks, ogre, bears));
    assert!(kit::may_block(&blocks, green, bears));
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18, "toxic changes no damage");
    assert_eq!(poison(&e, P1), 1);
    // Both are over with the turn.
    kit::next_main(&mut e, P0);
    let blocks = kit::attack(&mut e, &[bears]);
    assert!(kit::may_block(&blocks, ogre, bears));
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(poison(&e, P1), 1);
}

/// "Hexproof from that color": the opponent's red spell can't aim at it, and
/// another color named leaves it in reach.
#[test]
fn a_spell_of_the_color_cannot_target_it() {
    for (color, reached) in [(ManaColor::Red, false), (ManaColor::Blue, true)] {
        let mut e = kit::game_now(
            SEED,
            &[card(), index::GRIZZLY_BEARS],
            &[],
            &[],
            &[lightning_bolt()],
        );
        let bears = shield(&mut e, color);
        kit::pass_once(&mut e);
        kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P1, lightning_bolt());
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            panic!("a target is chosen, got {:?}", e.pending());
        };
        assert_eq!(options.contains(&bears), reached);
        assert!(options.contains(&kit::obj(&e, P0, card())), "Skrelv itself");
    }
}

/// "Toxic 1" of its own, "Skrelv can't block", and {W/P} paid with life.
#[test]
fn skrelv_is_toxic_cannot_block_and_takes_life_for_its_mana() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::GRIZZLY_BEARS],
        &[gray_ogre()],
        &[],
        &[],
    );
    let skrelv = kit::obj(&e, P0, card());
    kit::attack(&mut e, &[skrelv]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!((kit::life(&e, P1), poison(&e, P1)), (19, 1));
    let ogre = kit::obj(&e, P1, gray_ogre());
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    let blocks = kit::declare(&mut e, &[ogre]);
    assert!(!kit::may_block(&blocks, skrelv, ogre));
    kit::block(&mut e, &[]);
    kit::next_main(&mut e, P0);
    let life = kit::life(&e, P0);
    assert!(kit::offered(&e, card(), P0, 1), "two life pay for it");
    activate(&mut e, P0, card(), 1);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::aim(&mut e, &[bears], &[]);
    assert_eq!(kit::life(&e, P0), life - 2);
}
