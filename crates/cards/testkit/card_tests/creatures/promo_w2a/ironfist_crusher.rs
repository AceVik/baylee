//! `cards/creatures/promo_w2a/ironfist_crusher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ironfist_crusher() -> CardIndex {
    card_index("ba4c9337-4cdf-44d8-849b-ffd808e5407d")
}

/// Ironfist Crusher ({4}{W} 2/4 Human Soldier):
/// "This creature can block any number of creatures."
/// "Morph {3}{W}"
#[test]
fn ironfist_crusher_blocks_three_attackers_at_once() {
    let mut e = lk::game(
        SEED,
        &[ironfist_crusher()],
        &[mons_s_goblin_raiders(); 3],
        &[],
        &[],
    );
    let crusher = lk::obj(&e, lk::P0, ironfist_crusher());
    let raiders = all_on_battlefield(&e, lk::P1, mons_s_goblin_raiders());
    assert_eq!(raiders.len(), 3);

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &raiders);
    lk::block(
        &mut e,
        &[
            (crusher, raiders[0]),
            (crusher, raiders[1]),
            (crusher, raiders[2]),
        ],
    );
    loop {
        pass_until(&mut e, |e| {
            e.state().turn.phase == Phase::SecondMain
                || matches!(e.pending(), Pending::ChooseNumber { .. })
        });
        if let Pending::ChooseNumber { player, max, .. } = e.pending().clone() {
            e.apply(player, PlayerAction::ChooseNumber(1.min(max)))
                .unwrap();
        } else {
            break;
        }
    }

    assert_eq!(
        lk::life(&e, lk::P0),
        20,
        "all three 1/1 attackers were blocked by Ironfist Crusher"
    );
    assert_eq!(lk::zone_of(&e, crusher), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, crusher), 3);
    assert_eq!(
        raiders
            .iter()
            .filter(|&&r| lk::zone_of(&e, r) == Zone::Graveyard)
            .count(),
        2,
        "2 power kills two of the three 1/1 blockers"
    );
}

#[test]
fn ironfist_crusher_morph_casts_face_down_and_turns_face_up_for_3w() {
    let mut e = lk::game(SEED, &[], &[], &[ironfist_crusher()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, lk::P0, ironfist_crusher());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let crusher = lk::obj(&e, lk::P0, ironfist_crusher());
    assert!(
        e.state()
            .object(crusher)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, crusher), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 4)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: crusher,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {3}{W} turns Ironfist Crusher face up");
    assert!(
        !e.state()
            .object(crusher)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, crusher), (2, 4));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}
