//! War Historian: indestructible once it has attacked a battle, not a player.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2676d0c3-0a24-4e93-ae80-8f3fe03da483")
}

/// "This creature has indestructible as long as it attacked a battle this
/// turn."
#[test]
fn only_an_attack_on_a_battle_counts() {
    let siege = index::INVASION_OF_BELENON;
    for at_the_battle in [true, false] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[siege], &[]);
        kit::cast_at(&mut e, P0, siege, &[], &[]);
        let battle = kit::obj(&e, P0, siege);
        let historian = kit::obj(&e, P0, card());
        assert!(!keywords(&e, historian).contains(KeywordSet::INDESTRUCTIBLE));
        kit::attackers_offered(&mut e);
        let defender = if at_the_battle {
            Defender::Battle(battle)
        } else {
            Defender::Player(P1)
        };
        let attackers = vec![(historian, defender)];
        e.apply(P0, PlayerAction::DeclareAttackers { attackers })
            .unwrap();
        let now = |e: &Engine<RegistryLookup>| {
            keywords(e, historian).contains(KeywordSet::INDESTRUCTIBLE)
        };
        assert_eq!(now(&e), at_the_battle);
        kit::through_combat(&mut e);
        assert_eq!(now(&e), at_the_battle, "for the rest of the turn");
        pass_until(&mut e, |e| e.state().turn.active == P1);
        assert!(!now(&e), "that turn is over");
    }
}
