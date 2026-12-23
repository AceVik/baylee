//! Choice of Damnations: the opponent names a number, and the caster says
//! what it counts.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("506714a8-b9c2-443a-a9e8-ef9130e674ba")
}

/// "You may have that player lose that much life. If you don't, that player
/// sacrifices all but that many permanents of their choice."
#[test]
fn the_number_is_life_lost_or_permanents_kept() {
    let (ogre, bears, lions) = (
        index::GRAY_OGRE,
        index::GRIZZLY_BEARS,
        index::SAVANNAH_LIONS,
    );
    for (mode, number) in [(0, 6), (1, 1), (1, 9)] {
        let mut e = kit::game_now(SEED, &[ogre], &[ogre, bears, lions], &[card()], &[]);
        let theirs = [ogre, bears, lions].map(|c| kit::obj(&e, P1, c));
        let count = |e: &Engine<RegistryLookup>, seat| {
            let field = e.state().zones.list(ZoneLocation::Battlefield).iter();
            field
                .filter(|&&id| e.state().object(id).unwrap().controller == seat)
                .count()
        };
        let before = [count(&e, P0), count(&e, P1)];
        kit::float(&mut e, P0, &[(ManaColor::Black, 6)]);
        cast_with_floating(&mut e, P0, card());
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            kit::aim(&mut e, &[], &[P1]);
        } else {
            kit::aim_player(&mut e, P1);
        }
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseNumber { .. })
        });
        let Pending::ChooseNumber { player, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert_eq!(player, P1);
        e.apply(P1, PlayerAction::ChooseNumber(number)).unwrap();
        let Pending::ChooseCastMode { player, .. } = e.pending().clone() else {
            panic!("the caster decides, got {:?}", e.pending())
        };
        assert_eq!(player, P0);
        e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
        if mode == 1 && number == 1 {
            let (player, options) = kit::card_choice(&mut e);
            assert_eq!((player, options.len()), (P1, before[1]));
            let given: Vec<_> = options.into_iter().filter(|&id| id != theirs[0]).collect();
            kit::choose(&mut e, &given);
        }
        kit::settle(&mut e);
        let (life, kept) = match (mode, number) {
            (0, _) => (14, before[1]),
            (_, 1) => (20, 1),
            _ => (20, before[1]),
        };
        assert_eq!((kit::life(&e, P1), count(&e, P1)), (life, kept));
        assert_eq!(kit::zone_of(&e, theirs[0]), Zone::Battlefield);
        assert_eq!((kit::life(&e, P0), count(&e, P0)), (20, before[0]));
    }
}
