//! Iizuka the Ruthless — {3}{R}{R} — Legendary Creature — Human Samurai (3/3)
//! "Bushido 2; {2}{R}, Sacrifice a Samurai: Samurai creatures you control gain double
//!  strike until end of turn."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn iizuka_the_ruthless() -> CardIndex {
    card_index("4f40d66a-1fd8-4b06-b6cb-9cbcf33bc041")
}

fn araba_mothrider() -> CardIndex {
    card_index("d6b54f58-7775-4180-b2e5-1b57da65a409")
}

#[test]
fn iizuka_sacrifices_samurai_to_grant_samurai_double_strike_plus_bushido_2() {
    let mut e = lk::game(
        28,
        &[iizuka_the_ruthless(), araba_mothrider(), grizzly_bears()],
        &[],
        &[],
        &[],
    );
    let iizuka = lk::obj(&e, lk::P0, iizuka_the_ruthless());
    let moth = lk::obj(&e, lk::P0, araba_mothrider());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, iizuka_the_ruthless(), 1);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected Samurai sacrifice prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&moth));
    assert!(!options.contains(&bears));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![moth],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, araba_mothrider()).is_some());
    assert!(keywords(&e, iizuka).contains(KeywordSet::DOUBLE_STRIKE));
    assert!(!keywords(&e, bears).contains(KeywordSet::DOUBLE_STRIKE));

    let _ = lk::attack(&mut e, &[iizuka]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 14);

    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, iizuka).contains(KeywordSet::DOUBLE_STRIKE));
}
