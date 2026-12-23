//! Laquatus's Champion, played: six life on loan, and a shield for a black mana.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("693ddb18-00d2-4784-90a0-701a64195034")
}

#[test]
fn the_six_life_return_only_when_it_leaves() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), lightning_bolt(), swords_to_plowshares()],
        &[],
    );
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Black, 7),
            (ManaColor::Red, 1),
            (ManaColor::White, 1),
        ],
    );
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 14);
    let champion = kit::obj(&e, P0, card());
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    kit::cast_at(&mut e, P0, lightning_bolt(), &[champion], &[]);
    assert_eq!(kit::zone_of(&e, champion), Zone::Battlefield, "regenerated");
    assert_eq!(kit::life(&e, P1), 14);
    kit::cast_at(&mut e, P0, swords_to_plowshares(), &[champion], &[]);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (26, 20));
}
