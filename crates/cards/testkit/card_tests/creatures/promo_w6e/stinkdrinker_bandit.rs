//! `crates/cards/sets/2008/src/mor/stinkdrinker_bandit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stinkdrinker_bandit() -> CardIndex {
    card_index("dadae60e-b91e-435f-85e0-518dfa419530")
}

fn frogtosser_banneret() -> CardIndex {
    card_index("91ebedb5-cb5f-4c58-ad30-6c6b0a106aa0")
}

#[test]
fn stinkdrinker_bandit_prowls_and_pumps_unblocked_rogues() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[frogtosser_banneret()])
            .hand(0, &[stinkdrinker_bandit()]),
    );
    let banneret = on_battlefield(&e, p0, frogtosser_banneret()).expect("Banneret");
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(banneret, Defender::Player(p1))],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 19);

    {
        let pool = &mut e.dev_state_mut(p0).unwrap().players[0].mana_pool;
        pool.add(ManaColor::Black, 1);
        pool.add(ManaColor::Colorless, 1);
    }
    e.refresh_offer();
    cast_with_floating(&mut e, p0, stinkdrinker_bandit());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let prowl = choose_cast_kind(&e, CastModeKind::Alternative(0));
        e.apply(p0, PlayerAction::ChooseMode(prowl)).unwrap();
    }
    pass_until(&mut e, stack_is_empty);

    let bandit = on_battlefield(&e, p0, stinkdrinker_bandit()).expect("Bandit");
    cross_turn(&mut e, p0, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (banneret, Defender::Player(p1)),
                (bandit, Defender::Player(p1)),
            ],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 12);
}
