//! `crates/cards/sets/2005/src/rav/autochthon_wurm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn autochthon_wurm() -> CardIndex {
    card_index("18379907-ddba-479e-8953-3adc1ed40458")
}

/// Autochthon Wurm ({10}{G}{G}{G}{W}{W} 9/14 Wurm):
/// "Convoke. Trample."
#[test]
fn autochthon_wurm_convokes_colored_mana_and_tramples() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::LEATHERBACK_BALOTH],
        &[autochthon_wurm()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);

    // Float {10}{G}{G}{W} — short by {G}{W}, paid by convoking Bears (G) and Lions (W).
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Green, 2),
            (ManaColor::White, 1),
            (ManaColor::Colorless, 10),
        ],
    );
    cast_with_floating(&mut e, lk::P0, autochthon_wurm());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected convoke creature choice, got {:?}", e.pending());
    };
    assert!(options.contains(&bears) && options.contains(&lions));
    lk::aim(&mut e, &[bears, lions], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, bears) && lk::tapped(&e, lions));
    let wurm = lk::obj(&e, lk::P0, autochthon_wurm());
    assert_eq!(pt(&e, wurm), (9, 14));

    // Next turn, 9/14 Trample blocked by 4/5 Baloth deals 4 excess damage to P1.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[wurm]);
    assert!(lk::may_block(&offer, baloth, wurm));
    lk::block(&mut e, &[(baloth, wurm)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, baloth), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 16);
}
