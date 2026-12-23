//! Leyline of Combustion, played: one spell at you and yours costs its controller two, however much it aims at.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("49a5c149-5067-4840-8385-c2989d7e5a34")
}

#[test]
fn a_spell_with_two_targets_burns_once_and_your_own_never() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre(), grizzly_bears()],
        &[],
        &[index::BATTLEGROWTH],
        &[index::LEAD_ASTRAY, index::BATTLEGROWTH],
    );
    let [ogre, bears] = [gray_ogre(), grizzly_bears()].map(|c| kit::obj(&e, P0, c));
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, index::BATTLEGROWTH, &[ogre], &[]);
    assert_eq!(
        (kit::life(&e, P0), kit::life(&e, P1)),
        (20, 20),
        "your own spell"
    );
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P1, index::BATTLEGROWTH, &[bears], &[]);
    assert_eq!(kit::life(&e, P1), 18, "one permanent of yours");
    kit::float(&mut e, P1, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P1, index::LEAD_ASTRAY, &[ogre, bears], &[]);
    assert_eq!(kit::life(&e, P1), 16, "two of them, one spell");
}
