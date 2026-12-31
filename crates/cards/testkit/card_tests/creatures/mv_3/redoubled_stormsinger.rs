use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn choose_a_defender_for_each_creature_after_creating_the_whole_group() {
    let card = card_index("792c4d38-41e6-49eb-bd4e-de0a5ac8330f");
    let other = PlayerId::new(2);
    for (spell, color, defenders) in [
        (
            index::CHATTER_OF_THE_SQUIRREL,
            ManaColor::Green,
            &[other][..],
        ),
        (index::RAISE_THE_ALARM, ManaColor::White, &[other, P1][..]),
    ] {
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(RULES_REVISION)
            .battlefield(0, &[card, index::PEREGRIN_TOOK])
            .hand(0, &[spell])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let singer = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(color, 2)]);
        lk::cast_at(&mut e, P0, spell, &[], &[]);
        assert!(lk::attackers_offered(&mut e).contains(&singer));
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(singer, Defender::Player(P1))],
            },
        )
        .unwrap();
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChoosePlayer { .. })
        });
        assert_eq!(tokens_of(&e, P0).len(), 2 * (1 + defenders.len()));
        for &player in defenders {
            lk::aim_player(&mut e, player);
        }
        let attacking: Vec<_> = e
            .state()
            .combat
            .attackers()
            .iter()
            .filter(|a| a.creature != singer)
            .map(|a| a.defending)
            .collect();
        assert_eq!(
            attacking,
            defenders
                .iter()
                .copied()
                .map(Defender::Player)
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn copy_both_soldiers_together_then_sacrifice_at_the_next_end_step() {
    let card = card_index("792c4d38-41e6-49eb-bd4e-de0a5ac8330f");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::PEREGRIN_TOOK],
            &[],
            &[index::RAISE_THE_ALARM],
            &[],
        );
        let singer = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
        lk::cast_at(&mut e, P0, index::RAISE_THE_ALARM, &[], &[]);
        let originals = tokens_of(&e, P0);
        lk::attack(&mut e, &[singer]);
        assert_eq!(lk::foods(&e, P0), 1 + food);
        assert_eq!(tokens_of(&e, P0).len(), 5 + food);
        if revision >= 9 {
            assert_eq!(e.state().combat.attackers().len(), 3);
            for a in e.state().combat.attackers() {
                assert!(!originals.contains(&a.creature));
                assert!(lk::tapped(&e, a.creature));
            }
        }
        lk::through_combat(&mut e);
        assert_eq!(tokens_of(&e, P0).len(), 5 + food);
        lk::next_main(&mut e, P1);
        assert_eq!(tokens_of(&e, P0), originals);
    }
}
