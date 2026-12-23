//! Tadeas: hexproof while it stays home, attackers with reach that untap and
//! that no stronger creature blocks, and a card for damage to a player.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// 2/4 with reach, 3/3 without.
const SPIDER: CardIndex = index::GIANT_SPIDER;
const GIANT: CardIndex = index::HILL_GIANT;
/// Defenders of power 1, 2 and 6.
const ELVES: CardIndex = index::LLANOWAR_ELVES;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const WURM: CardIndex = index::CRAW_WURM;

fn card() -> CardIndex {
    card_index("b4b5b928-8b98-4f65-9f15-212859874fe4")
}

fn hexproof(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    let object = e.state().object(id).expect("it is there");
    object
        .characteristics()
        .keywords
        .contains(KeywordSet::HEXPROOF)
}

/// Attacks with everybody seat 0 has; returns the attackers and the blocks
/// seat 1 is offered, once the triggers have resolved.
#[track_caller]
fn charge(e: &mut Engine<RegistryLookup>) -> Vec<baylee_engine::choice::BlockOption> {
    let attackers = [card(), SPIDER, GIANT].map(|c| (kit::obj(e, P0, c), Defender::Player(P1)));
    kit::attackers_offered(e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: attackers.to_vec(),
        },
    )
    .expect("they attack");
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseBlockers { .. }));
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        unreachable!()
    };
    blockers
}

/// "Whenever a creature you control with reach attacks, untap it and it can't
/// be blocked by creatures with greater power this combat."
#[test]
fn attackers_with_reach_untap_and_no_stronger_creature_blocks_them() {
    let mut e = kit::game_now(
        SEED,
        &[card(), SPIDER, GIANT],
        &[ELVES, BEARS, WURM],
        &[],
        &[],
    );
    let blocks = charge(&mut e);
    let blockers_of = |attacker| {
        let attacker = kit::obj(&e, P0, attacker);
        [ELVES, BEARS, WURM]
            .into_iter()
            .filter(|c| kit::may_block(&blocks, kit::obj(&e, P1, *c), attacker))
            .collect::<Vec<_>>()
    };
    assert_eq!(blockers_of(card()), [ELVES], "power 1");
    assert_eq!(blockers_of(SPIDER), [ELVES, BEARS], "power 2");
    assert_eq!(blockers_of(GIANT), [ELVES, BEARS, WURM], "no reach");
    for (attacker, tapped) in [(card(), false), (SPIDER, false), (GIANT, true)] {
        let attacker = kit::obj(&e, P0, attacker);
        assert_eq!(kit::tapped(&e, attacker), tapped, "{attacker:?}");
    }
}

/// "Tadeas has hexproof unless it's attacking."
#[test]
fn it_has_hexproof_unless_it_attacks() {
    let mut e = kit::game_now(SEED, &[card(), SPIDER, GIANT], &[ELVES], &[], &[]);
    let tadeas = kit::obj(&e, P0, card());
    assert!(hexproof(&e, tadeas));
    charge(&mut e);
    assert!(!hexproof(&e, tadeas));
    assert!(!hexproof(&e, kit::obj(&e, P0, SPIDER)));
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert!(hexproof(&e, tadeas), "the combat is over");
}

/// "Whenever one or more creatures you control deal combat damage to a
/// player, draw a card": one card for three of them, none for a blocked one.
#[test]
fn damage_to_a_player_draws_one_card() {
    let mut e = kit::game_now(SEED, &[card(), SPIDER, GIANT], &[ELVES], &[], &[]);
    let hand = |e: &Engine<RegistryLookup>| e.state().zones.list(ZoneLocation::Hand(P0)).len();
    charge(&mut e);
    let before = hand(&e);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 1 - 2 - 3);
    assert_eq!(hand(&e), before + 1);

    let mut e = kit::game_now(SEED, &[card()], &[ELVES], &[], &[]);
    let (tadeas, elves) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, ELVES));
    kit::attack(&mut e, &[tadeas]);
    let before = hand(&e);
    kit::block(&mut e, &[(elves, tadeas)]);
    kit::through_combat(&mut e);
    assert_eq!((kit::life(&e, P1), hand(&e)), (20, before));
}
