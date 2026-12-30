use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn a_bolt_during_the_attack_is_prevented_too() {
    let card = card_index("86f9897f-84aa-4c8d-8335-cfdb2f565311");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::ELITE_VANGUARD],
            &[],
            &[],
            &[index::LIGHTNING_BOLT],
        );
        let soldier = lk::obj(&e, P0, index::ELITE_VANGUARD);
        assert!(lk::attackers_offered(&mut e).contains(&soldier));
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(soldier, Defender::Player(P1))],
            },
        )
        .unwrap();
        lk::pass_once(&mut e);
        lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        lk::cast_at(&mut e, P1, index::LIGHTNING_BOLT, &[soldier], &[]);
        assert_eq!(
            lk::zone_of(&e, soldier),
            if revision >= 9 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        lk::through_combat(&mut e);
        assert_eq!(lk::life(&e, P1), if revision >= 9 { 18 } else { 20 });
    }
}
