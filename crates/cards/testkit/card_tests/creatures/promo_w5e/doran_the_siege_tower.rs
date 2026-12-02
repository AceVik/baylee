//! `crates/cards/sets/2007/src/lrw/doran_the_siege_tower.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn doran_the_siege_tower() -> CardIndex {
    card_index("a46d96d9-8e59-4777-8208-7730b9e33240")
}

fn oaken_brawler() -> CardIndex {
    card_index("819351c6-b0d6-42dc-9bd9-d1a3851aad7c")
}

#[test]
fn doran_causes_creatures_to_assign_damage_using_toughness() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest()).battlefield(0, &[doran_the_siege_tower(), oaken_brawler()]),
    );
    let doran = on_battlefield(&e, p0, doran_the_siege_tower()).expect("Doran");
    let brawler = on_battlefield(&e, p0, oaken_brawler()).expect("Brawler");

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (doran, Defender::Player(p1)),
                (brawler, Defender::Player(p1)),
            ],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 11);
}
