//! Guard Dogs: a permanent of the attacker's color keeps its teeth in.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("490af644-2e85-49c7-af63-d5f0a9babff8")
}

/// "Prevent all combat damage target creature would deal this turn if it
/// shares a color with that permanent": the green Bears do nothing beside a
/// green permanent, and hit beside a white one.
#[test]
fn a_shared_color_prevents_the_damage() {
    for (beside, damage) in [(index::LLANOWAR_ELVES, 0), (index::WHITE_KNIGHT, 2)] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[card(), beside, bears], &[], &[], &[]);
        let (attacker, chosen) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, beside));
        kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
        activate(&mut e, P0, card(), 0);
        kit::aim(&mut e, &[attacker], &[]);
        let (chooser, offered) = kit::card_choice(&mut e);
        assert_eq!((chooser, offered.len()), (P0, 3), "a permanent you control");
        kit::choose(&mut e, &[chosen]);
        kit::settle(&mut e);
        let before = kit::life(&e, P1);
        kit::attack(&mut e, &[attacker]);
        kit::block(&mut e, &[]);
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), before - damage, "{beside:?}");
    }
}
