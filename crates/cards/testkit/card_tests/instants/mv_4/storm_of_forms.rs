//! Storm of Forms, played: a copy for each kind of counter among its caster's permanents.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e9a08492-3d2c-4c7a-8198-ef4193f5758a")
}

#[test]
fn each_kind_is_a_copy_with_a_target_of_its_own() {
    let mut e = kit::game_now(
        SEED,
        &[index::SOL_RING],
        &[
            gray_ogre(),
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            serra_angel(),
        ],
        &[card()],
        &[],
    );
    let ring = kit::obj(&e, P0, index::SOL_RING);
    let theirs = [
        gray_ogre(),
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        serra_angel(),
    ]
    .map(|c| kit::obj(&e, P1, c));
    kit::set_counters(&mut e, ring, CounterKind::Charge, 5);
    kit::set_counters(&mut e, ring, CounterKind::Stun, 1);
    kit::set_counters(&mut e, theirs[3], CounterKind::Flying, 1);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[theirs[0]], &[]);
    // Two kinds: two copies, each asked for a target of its own.
    let mut next = theirs[1..].iter().copied();
    for _ in 0..40 {
        match e.pending().clone() {
            Pending::ChooseTargets { player, .. } => {
                assert_eq!(player, P0);
                let target = next.next().expect("two copies, not three");
                kit::aim(&mut e, &[target], &[]);
            }
            Pending::Priority { .. } if stack_is_empty(&e) => break,
            Pending::Priority { .. } => kit::pass_once(&mut e),
            Pending::YesNo { .. } => kit::yes_no(&mut e, true),
            other => panic!("unexpected question {other:?}"),
        }
    }
    let gone: Vec<bool> = theirs
        .iter()
        .map(|&id| kit::zone_of(&e, id) == Zone::Hand)
        .collect();
    assert_eq!(gone, [true, true, true, false]);
}

#[test]
fn without_a_counter_it_is_one_spell() {
    let mut e = kit::game_now(SEED, &[], &[gray_ogre()], &[card()], &[]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::cast_at(&mut e, P0, card(), &[ogre], &[]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Hand);
}
