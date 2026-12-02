//! Pain Kami — {2}{R} — Creature — Spirit (2/2)
//! "{X}{R}, Sacrifice this creature: It deals X damage to target creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn pain_kami() -> CardIndex {
    card_index("7d972a9b-86c4-4538-868b-4c64f0c80b1a")
}

#[test]
fn pain_kami_sacrifices_itself_and_deals_x_damage_to_target_creature() {
    let mut e = lk::game(
        27,
        &[pain_kami()],
        &[dragon_engine(), grizzly_bears()],
        &[],
        &[],
    );
    let engine = lk::obj(&e, lk::P1, dragon_engine());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    activate(&mut e, lk::P0, pain_kami(), 0);
    let Pending::ChooseNumber { player, .. } = e.pending().clone() else {
        panic!("expected ChooseNumber for X, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    e.apply(lk::P0, PlayerAction::ChooseNumber(3)).unwrap();

    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        panic!("expected ChooseTargets for creature, got {:?}", e.pending());
    };
    assert!(options.contains(&engine));
    assert!(player_options.is_empty());
    lk::aim(&mut e, &[engine], &[]);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, pain_kami()).is_some());
    assert!(in_graveyard(&e, lk::P1, dragon_engine()).is_some());
}
