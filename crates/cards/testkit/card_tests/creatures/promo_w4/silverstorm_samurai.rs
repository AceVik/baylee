//! `cards/creatures/promo_w4/silverstorm_samurai.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn silverstorm_samurai() -> CardIndex {
    card_index("3df0a392-bcc1-4456-bd6e-d044bcc83a16")
}

/// Silverstorm Samurai ({4}{W}{W} 3/3 Flash Fox Samurai):
/// "Flash"
/// "Bushido 1"
#[test]
fn silverstorm_samurai_flashes_in_during_combat_and_triggers_bushido_1_on_block() {
    let mut e = lk::game(SEED, &[], &[craw_wurm()], &[silverstorm_samurai()], &[]);
    let opp_wurm = lk::obj(&e, lk::P1, craw_wurm());

    // Opponent attacks with 6/4 Craw Wurm; flash in Silverstorm Samurai before blockers.
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(opp_wurm, Defender::Player(lk::P0))],
        },
    )
    .unwrap();
    lk::pass_once(&mut e);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 4), (ManaColor::White, 2)],
    );
    assert!(lk::castable(&e, lk::P0, silverstorm_samurai()));
    cast_with_floating(&mut e, lk::P0, silverstorm_samurai());
    lk::settle(&mut e);
    let samurai = lk::obj(&e, lk::P0, silverstorm_samurai());
    assert_eq!(pt(&e, samurai), (3, 3));
    assert!(keywords(&e, samurai).contains(KeywordSet::FLASH));

    // Block 6/4 Craw Wurm: Bushido 1 makes Samurai 4/4, dealing lethal 4 damage to Craw Wurm!
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e, &[(samurai, opp_wurm)]);
    lk::through_combat(&mut e);

    assert_eq!(
        lk::zone_of(&e, opp_wurm),
        Zone::Graveyard,
        "Bushido 1 pumped Samurai to 4/4, killing the 6/4 Craw Wurm"
    );
    assert_eq!(lk::life(&e, lk::P0), 20);
}
