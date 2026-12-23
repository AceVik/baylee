//! `cards/instants/mv_5/broken_visage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn broken_visage() -> CardIndex {
    card_index("8e1d750e-44a7-47b1-8e0a-5f8b15d48b41")
}

/// The Spirit tokens on the battlefield.
fn spirits(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    e.state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| e.state().object(*id).is_some_and(|o| o.card.is_none()))
        .collect()
}

/// "Destroy target nonartifact attacking creature. It can't be regenerated.
/// Create a black Spirit creature token. Its power is equal to that creature's
/// power and its toughness is equal to that creature's toughness. Sacrifice
/// the token at the beginning of the next end step." The Sedge Troll attacks
/// as a 3/3 with a regeneration shield: it dies, and the Spirit is the 3/3 it
/// was, not the 2/2 on its card. Below revision 6 no token was made.
#[test]
fn broken_visage_leaves_a_spirit_of_the_size_the_creature_had() {
    for revision in [5, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[
                index::SEDGE_TROLL,
                index::ORNITHOPTER,
                gray_ogre(),
                index::SWAMP,
            ],
            &[],
            &[],
            &[broken_visage()],
        );
        let troll = lk::obj(&e, lk::P0, index::SEDGE_TROLL);
        let thopter = lk::obj(&e, lk::P0, index::ORNITHOPTER);
        assert_eq!(pt(&e, troll), (3, 3), "its controller has a Swamp");
        lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
        lk::use_ability(&mut e, lk::P0, index::SEDGE_TROLL, 1, &[], &[]);
        lk::attackers_offered(&mut e);
        e.apply(
            lk::P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (troll, Defender::Player(lk::P1)),
                    (thopter, Defender::Player(lk::P1)),
                ],
            },
        )
        .unwrap();
        lk::pass_once(&mut e);
        lk::float(&mut e, lk::P1, &[(ManaColor::Black, 5)]);
        cast_with_floating(&mut e, lk::P1, broken_visage());
        assert_eq!(aim_at(&mut e, lk::P1, troll), vec![troll]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, troll), Zone::Graveyard);

        let made = spirits(&e);
        if revision == 5 {
            assert!(made.is_empty());
            continue;
        }
        assert_eq!(made.len(), 1);
        let spirit = e.state().object(made[0]).unwrap();
        assert_eq!(spirit.controller, lk::P1);
        assert_eq!(pt(&e, made[0]), (3, 3));
        assert_eq!(
            spirit.characteristics().colors,
            baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::Black])
        );
        lk::through_combat(&mut e);
        assert_eq!(spirits(&e).len(), 1, "until the end step");
        reach_their_main_phase(&mut e, lk::P1);
        assert!(spirits(&e).is_empty(), "sacrificed");
    }
}
