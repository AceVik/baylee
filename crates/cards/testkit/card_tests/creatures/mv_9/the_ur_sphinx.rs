//! The Ur-Sphinx — {6}{W}{U}{B} — Legendary Creature — Sphinx Avatar (10/10)
//! Every Sphinx in the attack turns a card, and one of each player's is free.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4a3fdb8e-4699-4bd9-84e6-3cc7fea0e1ef")
}

/// "Eminence — As long as The Ur-Sphinx is in the command zone or on the
/// battlefield, other Sphinx spells you cast cost {1} less to cast."
#[test]
fn a_sphinx_is_cheaper_by_one_and_a_drake_is_not() {
    let (sphinx, drake) = (index::SPHINX_OF_MAGOSI, index::WIND_DRAKE);
    let mut e = kit::game_now(SEED, &[card()], &[], &[sphinx, drake], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    assert!(!kit::castable(&e, P0, drake), "three mana is one too many");
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    assert!(kit::castable(&e, P0, sphinx), "five instead of six");
}

/// "Whenever one or more Sphinxes you control attack, each player mills that
/// many cards. For each player, you may cast a card that player milled this way
/// without paying its mana cost." Two attack, so two cards of each library; the
/// land is not offered, and the other player's creature comes to your side.
#[test]
fn each_library_gives_one_spell() {
    let (sphinx, bolt, swamp) = (index::SPHINX_OF_MAGOSI, index::LIGHTNING_BOLT, index::SWAMP);
    let (bears, study) = (index::GRIZZLY_BEARS, index::DIVINATION);
    let mut e = kit::game_now(
        SEED,
        &[card(), sphinx],
        &[],
        &[bolt, swamp],
        &[bears, study],
    );
    let mine = [bolt, swamp].map(|c| kit::put_on_top(&mut e, P0, c));
    let theirs = [bears, study].map(|c| kit::put_on_top(&mut e, P1, c));
    let before = [P0, P1].map(|seat| library_size(&e, seat));
    let flock = [card(), sphinx].map(|c| kit::obj(&e, P0, c));
    let able = kit::attackers_offered(&mut e);
    assert!(flock.iter().all(|id| able.contains(id)));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: flock.iter().map(|a| (*a, Defender::Player(P1))).collect(),
        },
    )
    .unwrap();
    let mut offers = Vec::new();
    drive(
        &mut e,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::ChooseCards {
                player, options, ..
            } => {
                assert_eq!(*player, P0);
                offers.push(options.clone());
                let pick = [mine[0], theirs[0]]
                    .into_iter()
                    .find(|id| options.contains(id))
                    .unwrap();
                Some(PlayerAction::ChooseObjects {
                    objects: vec![pick],
                })
            }
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![P1],
            }),
            _ => None,
        },
    );
    let after = [P0, P1].map(|seat| library_size(&e, seat));
    assert_eq!(after, before.map(|n| n - 2));
    assert_eq!(offers.len(), 2, "one card of each player");
    assert_eq!(offers[0], vec![mine[0]], "the land is no spell");
    assert_eq!(offers[1].len(), 2);
    assert_eq!(kit::zone_of(&e, mine[1]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs[1]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs[0]), Zone::Battlefield);
    assert_eq!(e.state().object(theirs[0]).unwrap().controller, P0);
}
