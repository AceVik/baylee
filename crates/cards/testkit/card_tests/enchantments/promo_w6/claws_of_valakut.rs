//! Tests for `Claws of Valakut` (`94b86278-bfa6-4be4-8114-09b6c6c85724`).
use super::*;

fn claws_of_valakut() -> CardIndex {
    card_index("94b86278-bfa6-4be4-8114-09b6c6c85724")
}

#[test]
fn claws_of_valakut_counts_your_mountains_and_grants_first_strike() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(607, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain(), grizzly_bears()])
        .battlefield(1, &[mountain(), mountain()])
        .hand(0, &[claws_of_valakut(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, claws_of_valakut(), bears);
    assert_eq!(pt(&engine, bears), (5, 2));
    assert!(keywords(&engine, bears).contains(KeywordSet::FIRST_STRIKE));

    let extra_mtn = in_hand(&engine, p0, mountain()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: extra_mtn })
        .unwrap();
    assert_eq!(pt(&engine, bears), (6, 2));
}
