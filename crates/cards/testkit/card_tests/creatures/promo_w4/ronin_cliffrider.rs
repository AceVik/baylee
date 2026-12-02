//! `cards/creatures/promo_w4/ronin_cliffrider.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ronin_cliffrider() -> CardIndex {
    card_index("ce8fc1bb-5dd0-41b1-909a-bbfe6b165158")
}

/// Ronin Cliffrider ({3}{R}{R} 2/2 Human Samurai):
/// "Bushido 1"
/// "Whenever this creature attacks, you may have it deal 1 damage to each
/// creature defending player controls."
#[test]
fn ronin_cliffrider_pings_defending_players_creatures_and_triggers_bushido_1() {
    let mut e = lk::game(
        SEED,
        &[ronin_cliffrider(), llanowar_elves()],
        &[llanowar_elves(), grizzly_bears()],
        &[],
        &[],
    );
    let ronin = lk::obj(&e, lk::P0, ronin_cliffrider());
    let my_elf = lk::obj(&e, lk::P0, llanowar_elves());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, ronin), (2, 2));

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ronin, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    // Attack trigger dealt 1 damage to P1's creatures only (killed 1/1 Elf, damaged Bear).
    assert_eq!(lk::zone_of(&e, opp_elf), Zone::Graveyard);
    assert_eq!(lk::damage_on(&e, opp_bear), 1);
    assert_eq!(lk::zone_of(&e, my_elf), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, my_elf), 0);

    // Bear blocks Ronin -> Bushido 1 makes Ronin 3/3, surviving Bear's 2 damage and killing Bear.
    lk::block(&mut e, &[(opp_bear, ronin)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, ronin), Zone::Battlefield);
    assert_eq!(pt(&e, ronin), (3, 3));
}
