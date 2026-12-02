#[allow(clippy::wildcard_imports)]
use super::*;

fn stonebrow_krosan_hero() -> CardIndex {
    card_index("5f7f553d-ec94-49e5-ba17-68126a94cdbd")
}

#[test]
fn stonebrow_pumps_only_attacking_tramplers_you_control() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[stonebrow_krosan_hero(), aurochs(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hero = on_battlefield(&engine, p0, stonebrow_krosan_hero()).expect("Stonebrow out");
    let trample_cow = on_battlefield(&engine, p0, aurochs()).expect("Aurochs out");
    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    assert!(keywords(&engine, hero).contains(KeywordSet::TRAMPLE));

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (hero, Defender::Player(p1)),
                    (trample_cow, Defender::Player(p1)),
                    (bear, Defender::Player(p1)),
                ],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert_eq!(pt(&engine, hero), (6, 6));
    assert_eq!(pt(&engine, trample_cow), (4, 5));
    assert_eq!(pt(&engine, bear), (2, 2));

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, hero), (4, 4));
    assert_eq!(pt(&engine, trample_cow), (2, 3));
}
