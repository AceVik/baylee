//! Bruna, Light of Alabaster: Auras from the battlefield, the hand and the
//! graveyard gather on her.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e8f213eb-58db-4fab-bd0b-2acfd0a86ac3")
}

/// "Whenever Bruna attacks or blocks, you may attach to it any number of Auras
/// on the battlefield and you may put onto the battlefield attached to it any
/// number of Aura cards that could enchant it from your graveyard and/or hand."
#[test]
fn attacking_she_gathers_auras_from_three_zones() {
    let (holy, unholy, bears) = (
        index::HOLY_STRENGTH,
        index::UNHOLY_STRENGTH,
        index::GRIZZLY_BEARS,
    );
    let land = index::WILD_GROWTH;
    let mut e = kit::game_now(
        SEED,
        &[card(), bears],
        &[],
        &[holy, holy, unholy, land],
        &[],
    );
    let (bruna, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, holy, &[mine], &[]);
    let worn = all_on_battlefield(&e, P0, holy)[0];
    let dead = kit::into_graveyard(&mut e, P0, unholy);
    let held = in_hand(&e, P0, holy).unwrap();
    let growth = in_hand(&e, P0, land).unwrap();
    let able = kit::attackers_offered(&mut e);
    assert!(able.contains(&bruna));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(bruna, Defender::Player(P1))],
        },
    )
    .unwrap();
    let (_, offered) = kit::card_choice(&mut e);
    assert_eq!(offered, [worn], "Auras on the battlefield");
    kit::choose(&mut e, &[worn]);
    let (_, offered) = kit::card_choice(&mut e);
    assert!(
        [dead, held, growth]
            .iter()
            .all(|aura| offered.contains(aura))
    );
    kit::choose(&mut e, &[dead, held, growth]);
    kit::settle(&mut e);
    for aura in [worn, dead, held] {
        assert_eq!(e.state().object(aura).unwrap().attached_to, Some(bruna));
    }
    assert_eq!(kit::zone_of(&e, growth), Zone::Hand, "it enchants a land");
    assert_eq!(pt(&e, bruna), (5 + 1 + 1 + 2, 5 + 2 + 2 + 1));
    assert_eq!(pt(&e, mine), (2, 2));
}
