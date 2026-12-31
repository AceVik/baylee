use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn with_nothing_to_reveal_the_draw_loses_the_game() {
    use baylee_engine::{event::Cause, zone::ZonePosition};
    let card = card_index("4eec6838-3565-407f-8941-ce9421402f0b");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        let sphinx = lk::obj(&e, P0, card);
        let state = e.dev_state_mut(P0).unwrap();
        for id in state.zones.list(ZoneLocation::Library(P0)).clone() {
            state
                .move_object(
                    id,
                    ZoneLocation::Graveyard(P0),
                    ZonePosition::Top,
                    Cause::Setup,
                )
                .unwrap();
        }
        e.refresh_offer();
        assert!(lk::attackers_offered(&mut e).contains(&sphinx));
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(sphinx, Defender::Player(P1))],
            },
        )
        .unwrap();
        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::GameOver(_) | Pending::ChooseBlockers { .. }
            )
        });
        assert_eq!(matches!(e.pending(), Pending::GameOver(_)), revision >= 9);
    }
}

#[test]
fn declining_an_odd_spell_and_revealing_an_even_one_both_draw() {
    let card = card_index("4eec6838-3565-407f-8941-ce9421402f0b");
    for revision in [8, RULES_REVISION] {
        for top in [index::LIGHTNING_BOLT, index::GRIZZLY_BEARS] {
            let mut e = lk::game_at(revision, SEED, &[card], &[], &[top], &[]);
            let sphinx = lk::obj(&e, P0, card);
            let drawn = lk::put_on_top(&mut e, P0, top);
            assert!(lk::attackers_offered(&mut e).contains(&sphinx));
            e.apply(
                P0,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(sphinx, Defender::Player(P1))],
                },
            )
            .unwrap();
            if top == index::LIGHTNING_BOLT {
                let (_, options) = lk::card_choice(&mut e);
                assert_eq!(options, vec![drawn]);
                lk::choose(&mut e, &[]);
            }
            lk::through_combat(&mut e);
            assert_eq!(lk::zone_of(&e, drawn), Zone::Hand);
        }
    }
}
