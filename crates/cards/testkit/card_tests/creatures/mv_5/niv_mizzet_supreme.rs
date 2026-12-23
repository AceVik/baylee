//! Niv-Mizzet, Supreme: two-colored spells come back once, and one color alone
//! never reaches it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4c3a865a-88b1-43e0-b326-17c45670da54")
}

/// "Each instant and sorcery card in your graveyard that's exactly two colors
/// has jump-start." The Helix is cast from there for its cost and a discarded
/// card, and is exiled; the Bolt has one color and the Watchwolf is no spell
/// of those types.
#[test]
fn a_two_colored_spell_is_cast_again_for_a_card() {
    let (helix, bolt, wolf) = (
        index::LIGHTNING_HELIX,
        index::LIGHTNING_BOLT,
        index::WATCHWOLF,
    );
    let hand = [helix, bolt, wolf, index::FOREST];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let spells = [helix, bolt, wolf].map(|c| kit::into_graveyard(&mut e, P0, c));
    let fodder = in_hand(&e, P0, index::FOREST).unwrap();
    let before = [P0, P1].map(|seat| kit::life(&e, seat));
    let mana = [
        (ManaColor::Red, 1),
        (ManaColor::White, 1),
        (ManaColor::Green, 1),
    ];
    kit::float(&mut e, P0, &mana);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority expected, got {:?}", e.pending())
    };
    let offered = spells.map(|id| legal.castable.contains(&id));
    assert_eq!(offered, [true, false, false]);
    e.apply(P0, PlayerAction::CastSpell { card: spells[0] })
        .unwrap();
    for _ in 0..8 {
        match e.pending().clone() {
            Pending::ChooseCastMode { options, .. } => {
                assert_eq!(
                    options[0].kind,
                    baylee_engine::choice::CastModeKind::JumpStart
                );
                let mode = usize::try_from(options[0].index).unwrap();
                e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
            }
            Pending::ChooseTargets { .. } => kit::aim(&mut e, &[], &[P1]),
            Pending::ChooseCards { .. } => kit::choose(&mut e, &[fodder]),
            _ => break,
        }
    }
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, fodder), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, spells[0]), Zone::Exile);
    let now = [P0, P1].map(|seat| kit::life(&e, seat));
    assert_eq!(now, [before[0] + 3, before[1] - 3]);
}

/// "Hexproof from monocolored": the red Bolt can't aim at it, the red and
/// white Helix can.
#[test]
fn only_a_monocolored_source_is_kept_off() {
    for (spell, reaches) in [
        (index::LIGHTNING_BOLT, false),
        (index::LIGHTNING_HELIX, true),
    ] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[], &[spell]);
        let niv = kit::obj(&e, P0, card());
        kit::pass_once(&mut e);
        let mana = [(ManaColor::Red, 1), (ManaColor::White, 1)];
        kit::float(&mut e, P1, &mana);
        cast_with_floating(&mut e, P1, spell);
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("a target was expected, got {:?}", e.pending())
        };
        assert_eq!(options.contains(&niv), reaches);
    }
}
