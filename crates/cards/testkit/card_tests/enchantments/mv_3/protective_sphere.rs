//! Protective Sphere: the color of the mana names the sources it holds off.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2037c4bf-bf0d-46ab-8b4b-61d9a50c431e")
}

/// "By a source of your choice that shares a color with the mana spent on this
/// activation cost": red mana stops the Bolt, white mana finds no source, and
/// colorless mana prevents nothing.
#[test]
fn red_mana_stops_a_red_source() {
    for (mana, stopped) in [
        (ManaColor::Red, true),
        (ManaColor::White, false),
        (ManaColor::Colorless, false),
    ] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[], &[index::LIGHTNING_BOLT]);
        let bolt = in_hand(&e, P1, index::LIGHTNING_BOLT).expect("in hand");
        kit::pass_once(&mut e);
        cast_with_floating(&mut e, P1, index::LIGHTNING_BOLT);
        kit::aim(&mut e, &[], &[P0]);
        pass_until(
            &mut e,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
        );
        kit::float(&mut e, P0, &[(mana, 1)]);
        activate(&mut e, P0, card(), 0);
        while e.state().zones.list(ZoneLocation::Stack).len() > 1 {
            kit::pass_once(&mut e);
            if let Pending::ChooseDamageSource {
                options, choice, ..
            } = e.pending().clone()
            {
                assert!(stopped, "nothing of that color: {options:?}");
                assert_eq!(options.len(), 1);
                let source = options[0];
                assert_eq!(source.object, bolt);
                e.apply(P0, PlayerAction::ChooseDamageSource { choice, source })
                    .expect("off the list");
            }
        }
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P0), if stopped { 19 } else { 16 }, "{mana:?}");
    }
}
