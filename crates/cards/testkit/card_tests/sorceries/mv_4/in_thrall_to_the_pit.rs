//! In Thrall to the Pit — {3}{R} — Sorcery
//! A creature for a turn; kicked, nobody gets it back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5bf1c26b-12eb-4be7-b9d6-f8ad75a778aa")
}

/// "Gain control of target creature until end of turn. Untap that creature. It
/// gains haste until end of turn. If this spell was kicked, sacrifice that
/// creature at the beginning of the next end step."
#[test]
fn a_kicked_one_is_sacrificed_after_its_attack() {
    let bears = index::GRIZZLY_BEARS;
    for kicked in [false, true] {
        let mut e = kit::game_now(SEED, &[], &[bears], &[card()], &[]);
        let (theirs, before) = (kit::obj(&e, P1, bears), kit::life(&e, P1));
        let mana = [
            (ManaColor::Red, 1),
            (ManaColor::Black, u32::from(kicked)),
            (ManaColor::Colorless, if kicked { 5 } else { 3 }),
        ];
        kit::float(&mut e, P0, &mana);
        cast_with_floating(&mut e, P0, card());
        if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
            let wanted = if kicked {
                baylee_engine::choice::CastModeKind::Kicked
            } else {
                baylee_engine::choice::CastModeKind::Normal
            };
            let way = options.iter().find(|o| o.kind == wanted).unwrap();
            let mode = usize::try_from(way.index).unwrap();
            e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
        }
        kit::aim(&mut e, &[theirs], &[]);
        kit::settle(&mut e);
        assert_eq!(kit::pool_total(&e, P0), 0);
        assert_eq!(e.state().object(theirs).unwrap().controller, P0);
        kit::attack(&mut e, &[theirs]);
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), before - 2);
        assert_eq!(kit::zone_of(&e, theirs), Zone::Battlefield);
        kit::next_main(&mut e, P1);
        let ends = if kicked {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(kit::zone_of(&e, theirs), ends);
        assert_eq!(on_battlefield(&e, P1, bears).is_some(), !kicked);
    }
}
