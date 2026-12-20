use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

#[test]
fn two_hits_on_one_opponent_buy_only_one_card_and_payment_is_optional() {
    let card = card_index("d15642e4-e61c-4d29-af48-de837991245e");
    for pay in [false, true] {
        let mut e = kit::game_now(SEED, &[card, llanowar_elves()], &[], &[], &[]);
        let life = kit::life(&e, P0);
        let attackers = [card, llanowar_elves()].map(|c| kit::obj(&e, P0, c));
        kit::attack(&mut e, &attackers);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::YesNo { .. }) || e.state().turn.active == P1
        });
        assert_eq!(kit::life(&e, P0), life + 2);
        kit::yes_no(&mut e, pay);
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P0), life + 2 - i32::from(pay));
        assert_eq!(draw_kit::hand(&e, P0).len(), usize::from(pay));
    }
}

#[test]
fn damage_to_two_opponents_buys_two_cards_in_one_payment() {
    let card = card_index("d15642e4-e61c-4d29-af48-de837991245e");
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[card, llanowar_elves()])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..Default::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let life = kit::life(&e, P0);
    let hand = draw_kit::hand(&e, P0).len();
    kit::attackers_offered(&mut e);
    let attackers = vec![
        (kit::obj(&e, P0, card), Defender::Player(P1)),
        (
            kit::obj(&e, P0, llanowar_elves()),
            Defender::Player(PlayerId::new(2)),
        ),
    ];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || e.state().turn.active != P0
    });
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), life);
    assert_eq!(draw_kit::hand(&e, P0).len(), hand + 2);
}
