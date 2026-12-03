use super::*;
use baylee_engine::event::GameEvent;
use baylee_engine::turn::Step;

#[test]
fn prophecy_reveals_the_opponents_top_card_before_shuffling_and_only_lands_gain_life() {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let card = card_index("8dcf15fd-f000-4424-b74c-22fc2642b8c3");

    for (filler, expected_life) in [(plains(), 21), (grizzly_bears(), 20)] {
        let mut engine = Duel::new(SEED, filler)
            .hand(0, &[card])
            .battlefield(0, &[plains()])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, caster);
        let top = *engine
            .state()
            .zones
            .list(ZoneLocation::Library(opponent))
            .last()
            .unwrap();
        let before = engine.state().journal.last_seq();
        let starting_hand = engine.state().zones.list(ZoneLocation::Hand(caster)).len();

        cast_from_hand(&mut engine, caster, card);
        engine
            .apply(caster, PlayerAction::ChoosePlayer(opponent))
            .unwrap();
        pass_until(&mut engine, |e| at_rest(e, caster));

        let events: Vec<_> = engine
            .state()
            .journal
            .entries()
            .iter()
            .filter(|entry| entry.seq > before)
            .filter_map(|entry| match &entry.event {
                GameEvent::Revealed { player, cards } => Some((*player, cards.as_slice())),
                GameEvent::Shuffled {
                    player,
                    zone: Zone::Library,
                } => Some((*player, &[][..])),
                _ => None,
            })
            .collect();
        assert_eq!(events, [(opponent, &[top][..]), (opponent, &[])]);
        assert_eq!(engine.state().players[0].life, expected_life);
        assert_eq!(engine.state().players[1].life, 20);
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Hand(caster)).len(),
            starting_hand - 1
        );

        pass_until(&mut engine, |e| {
            e.state().turn.active == opponent
                && e.state().turn.step == Step::Upkeep
                && at_rest(e, opponent)
        });
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Hand(caster)).len(),
            starting_hand
        );
    }
}
