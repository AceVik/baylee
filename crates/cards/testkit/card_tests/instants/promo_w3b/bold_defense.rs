//! `Bold Defense` — `{2}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn bold_defense() -> CardIndex {
    card_index("d21994f2-75e1-456c-a25a-729c3269df1a")
}

fn answer_kicker(engine: &mut Engine<RegistryLookup>, seat: PlayerId, kick: bool) {
    match engine.pending().clone() {
        Pending::YesNo {
            prompt: YesNoPrompt::Kicker,
            ..
        } => {
            engine.apply(seat, PlayerAction::YesNo(kick)).unwrap();
        }
        Pending::ChooseCastMode { options, .. } => {
            let kind = if kick {
                CastModeKind::Kicked
            } else {
                CastModeKind::Normal
            };
            let idx = options.iter().position(|o| o.kind == kind).unwrap();
            engine.apply(seat, PlayerAction::ChooseMode(idx)).unwrap();
        }
        _ => assert!(!kick, "expected kicker prompt when kickable"),
    }
}

/// Oracle: "Kicker {3}{W}
/// Creatures you control get +1/+1 until end of turn. If this spell was kicked,
/// instead creatures you control get +2/+2 and gain first strike until end of turn."
#[test]
fn bold_defense_unkicked_grants_plus_one_without_first_strike_and_kicked_upgrades_both() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[bold_defense()])
        .battlefield(0, &[plains(), plains(), plains(), index::GRIZZLY_BEARS])
        .battlefield(1, &[index::SAVANNAH_LIONS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let lions = on_battlefield(&engine, p1, index::SAVANNAH_LIONS).unwrap();

    cast_from_hand(&mut engine, p0, bold_defense());
    answer_kicker(&mut engine, p0, false);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (3, 3));
    assert!(!keywords(&engine, bears).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(pt(&engine, lions), (2, 1), "opponent's creature unaffected");

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, bears), (2, 2));

    // Kicked game: 7 mana pays {2}{W} + {3}{W} -> +2/+2 and first strike until EOT.
    let mut engine2 = Duel::new(SEED, plains())
        .hand(0, &[bold_defense()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::SAVANNAH_LIONS])
        .start();
    keep_mulligans(&mut engine2);
    reach_main_phase(&mut engine2, p0);

    let bears2 = on_battlefield(&engine2, p0, index::GRIZZLY_BEARS).unwrap();
    let lions2 = on_battlefield(&engine2, p1, index::SAVANNAH_LIONS).unwrap();

    cast_from_hand(&mut engine2, p0, bold_defense());
    answer_kicker(&mut engine2, p0, true);
    pass_until(&mut engine2, stack_is_empty);

    assert_eq!(
        pt(&engine2, bears2),
        (4, 4),
        "instead +2/+2, not +1/+1 stacked"
    );
    assert!(keywords(&engine2, bears2).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(pt(&engine2, lions2), (2, 1));
    assert!(!keywords(&engine2, lions2).contains(KeywordSet::FIRST_STRIKE));

    reach_their_main_phase(&mut engine2, p1);
    assert_eq!(pt(&engine2, bears2), (2, 2));
    assert!(!keywords(&engine2, bears2).contains(KeywordSet::FIRST_STRIKE));
}
