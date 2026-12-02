//! `Reversal of Fortune` (`5DN`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn reversal_of_fortune() -> CardIndex {
    card_index("938ba053-35f6-4424-a978-bf915709572c")
}

/// `Reversal of Fortune` reveals target opponent's hand and lets the caster
/// optionally copy and cast an instant or sorcery card from it without paying
/// its mana cost, ignoring creature cards and leaving the original card in the
/// opponent's hand.
#[test]
fn reversal_of_fortune_optionally_casts_free_copy_from_opponents_hand() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    for cast_copy in [false, true] {
        let mut engine = Duel::new(SEED, mountain())
            .battlefield(0, &[mountain(); 6])
            .hand(0, &[reversal_of_fortune()])
            .hand(1, &[counsel_of_the_soratami(), index::GRIZZLY_BEARS])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, p0);

        let counsel = in_hand(&engine, p1, counsel_of_the_soratami()).unwrap();
        let bear = in_hand(&engine, p1, index::GRIZZLY_BEARS).unwrap();
        let lib_before = library_size(&engine, p0);
        let log_start = engine.state().journal.entries().len();

        tap_all_mana(&mut engine, p0);
        cast_with_floating(&mut engine, p0, reversal_of_fortune());
        engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

        pass_until(&mut engine, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCards {
                    prompt: ChoicePrompt::PlayFromExile,
                    ..
                }
            )
        });
        let revealed = engine.state().journal.entries()[log_start..]
            .iter()
            .any(|entry| matches!(entry.event, GameEvent::Revealed { player, .. } if player == p1));
        assert!(revealed, "target opponent's hand was revealed");

        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } = engine.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!((player, min, max), (p0, 0, 1));
        assert_eq!(options, vec![counsel], "only instant/sorcery offered");
        assert!(!options.contains(&bear), "creature card excluded");
        assert_eq!(
            engine.state().players[0].mana_pool.total(),
            0,
            "copy must be cast without paying mana cost"
        );

        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: if cast_copy { vec![counsel] } else { vec![] },
                },
            )
            .unwrap();
        pass_until(&mut engine, |e| at_rest(e, p0));

        assert_eq!(
            library_size(&engine, p0),
            lib_before - usize::from(cast_copy) * 2,
            "free copy of Counsel of the Soratami draws 2 for caster"
        );
        assert_eq!(
            engine.state().object(counsel).unwrap().zone,
            Zone::Hand,
            "original card remains in opponent's hand"
        );
        assert!(
            engine
                .state()
                .zones
                .list(ZoneLocation::Hand(p1))
                .contains(&counsel)
        );
    }
}
