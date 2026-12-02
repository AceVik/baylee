//! Tests for `Mammoth Umbra` (`cd0e6cdb-9b7f-47d6-9478-fb50003165af`).
use super::*;

fn mammoth_umbra() -> CardIndex {
    card_index("cd0e6cdb-9b7f-47d6-9478-fb50003165af")
}

#[test]
fn mammoth_umbra_grants_stats_vigilance_and_umbra_armor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(631, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[swamp(), forest(), forest()])
        .hand(0, &[mammoth_umbra()])
        .hand(1, &[putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, mammoth_umbra(), bears);
    assert_eq!(pt(&engine, bears), (5, 5));
    assert!(keywords(&engine, bears).contains(KeywordSet::VIGILANCE));

    attack_with_all(&mut engine, &[bears], p1);
    assert!(
        !engine
            .state()
            .object(bears)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, putrefy());
    aim_at(&mut engine, p1, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, mammoth_umbra()).is_some());
    assert!(!keywords(&engine, bears).contains(KeywordSet::VIGILANCE));
}
