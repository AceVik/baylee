//! Tests for `Auramancer's Guise` (`b761f6d9-1063-40f8-a3f1-25b1f9b46963`).
use super::*;

fn auramancer_s_guise() -> CardIndex {
    card_index("b761f6d9-1063-40f8-a3f1-25b1f9b46963")
}

#[test]
fn auramancer_s_guise_scales_with_attached_auras_and_grants_vigilance() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(506, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                sol_ring(),
                sol_ring(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[auramancer_s_guise(), auramancer_s_guise()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w5_cast_aura(&mut engine, p0, auramancer_s_guise(), bears);
    assert_eq!(pt(&engine, bears), (4, 4));
    assert!(keywords(&engine, bears).contains(KeywordSet::VIGILANCE));

    w5_cast_aura(&mut engine, p0, auramancer_s_guise(), bears);
    assert_eq!(pt(&engine, bears), (10, 10));

    attack_with_all(&mut engine, &[bears], p1);
    assert!(
        !engine
            .state()
            .object(bears)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
}
