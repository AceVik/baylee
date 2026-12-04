use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::ISAMARU_HOUND_OF_KONDA;
use baylee_engine::event::{Cause, GameEvent};
use baylee_engine::zone::ZonePosition;

#[test]
fn commander_draw_casting_of_bones_offers_only_cards_actually_drawn() {
    let owner = lk::P0;
    let aura = card_index("5a747256-4215-4334-98ab-0c2e4ed92e47");
    let bolt = lightning_bolt();
    for redirect in [true, false] {
        let mut engine = Duel::new(SEED, forest())
            .commander(0, &[ISAMARU_HOUND_OF_KONDA])
            .battlefield(0, &[grizzly_bears()])
            .hand(0, &[aura, bolt, forest()])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, owner);
        let commander = engine.state().zones.list(ZoneLocation::Command(owner))[0];
        let old_hand_card = in_hand(&engine, owner, forest()).unwrap();
        let bear = on_battlefield(&engine, owner, grizzly_bears()).unwrap();
        lk::float(
            &mut engine,
            owner,
            &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
        );
        cast_with_floating(&mut engine, owner, aura);
        engine
            .apply(
                owner,
                PlayerAction::ChooseObjects {
                    objects: vec![bear],
                },
            )
            .unwrap();
        pass_until(&mut engine, |e| at_rest(e, owner));

        let location = ZoneLocation::Library(owner);
        let library = engine.state().zones.list(location);
        let &[third, first] = &library[library.len() - 2..] else {
            unreachable!();
        };
        let state = engine.dev_state_mut(owner).unwrap();
        for id in [commander, first] {
            state
                .move_object(id, location, ZonePosition::Top, Cause::Effect)
                .unwrap();
        }
        let drawn_before = engine.state().per_turn.draws[0];
        let journal_before = engine.state().journal.len();
        lk::float(&mut engine, owner, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut engine, owner, bolt);
        aim_at(&mut engine, owner, bear);
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo {
            player,
            prompt: YesNoPrompt::CommanderReplace { card, to_library: false },
            ..
        } if *player == owner && *card == commander)
        });
        assert_eq!(lk::zone_of(&engine, bear), Zone::Graveyard);
        assert_eq!(lk::zone_of(&engine, first), Zone::Hand);
        assert_eq!(lk::zone_of(&engine, third), Zone::Library);
        assert_eq!(engine.state().per_turn.draws[0], drawn_before + 1);
        engine.apply(owner, PlayerAction::YesNo(redirect)).unwrap();

        let Pending::ChooseCards {
            player,
            options,
            min: 1,
            max: 1,
            ..
        } = engine.pending()
        else {
            panic!("Casting of Bones asks to discard one card drawn by its trigger");
        };
        assert_eq!(*player, owner);
        assert_eq!(options.len(), 3 - usize::from(redirect));
        assert!(options.contains(&first) && options.contains(&third));
        assert_eq!(options.contains(&commander), !redirect);
        assert_eq!(
            engine.state().per_turn.draws[0],
            drawn_before + 3 - u32::from(redirect)
        );
        let drawn_in_events: u32 = engine.state().journal.entries()[journal_before..]
            .iter()
            .filter_map(|entry| match &entry.event {
                GameEvent::CardsDrawn { player, count, .. } if *player == owner => {
                    Some(u32::from(*count))
                }
                _ => None,
            })
            .sum();
        assert_eq!(drawn_in_events, 3 - u32::from(redirect));
        let discard = |id| PlayerAction::ChooseObjects { objects: vec![id] };
        assert!(engine.apply(owner, discard(old_hand_card)).is_err());
        engine.apply(owner, discard(third)).unwrap();
        pass_until(&mut engine, |e| at_rest(e, owner));
        assert_eq!(lk::zone_of(&engine, old_hand_card), Zone::Hand);
        assert_eq!(lk::zone_of(&engine, first), Zone::Hand);
        assert_eq!(lk::zone_of(&engine, third), Zone::Graveyard);
        assert_eq!(
            lk::zone_of(&engine, commander),
            if redirect { Zone::Command } else { Zone::Hand }
        );
    }
}
