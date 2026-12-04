use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn simoon_hits_only_creatures_the_targeted_opponent_controls() {
    let simoon = card_index("128e201a-f520-4917-a1a4-2f3836f1f92d");
    let (caster, target, owner) = (kit::P0, kit::P1, kit::P2);
    let mut engine = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[mountain(), forest(), llanowar_elves()])
        .battlefield(
            1,
            &[island(), island(), island(), island(), grizzly_bears()],
        )
        .battlefield(2, &[wild_elephant(), grizzly_bears()])
        .hand(0, &[simoon])
        .hand(1, &[index::CONTROL_MAGIC])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, target);
    let borrowed = lk::obj(&engine, owner, wild_elephant());
    let target_bears = lk::obj(&engine, target, grizzly_bears());
    let owner_bears = lk::obj(&engine, owner, grizzly_bears());
    let own_elves = lk::obj(&engine, caster, llanowar_elves());
    cast_from_hand(&mut engine, target, index::CONTROL_MAGIC);
    aim_at(&mut engine, target, borrowed);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(
        on_battlefield(&engine, target, wild_elephant()),
        Some(borrowed)
    );

    pass_until(&mut engine, |e| at_rest(e, caster));
    cast_from_hand(&mut engine, caster, simoon);
    let Pending::ChoosePlayer { options, .. } = engine.pending() else {
        panic!("expected to choose a target opponent");
    };
    assert_eq!(options.len(), 2);
    assert!(options.contains(&target) && options.contains(&owner));
    engine
        .apply(caster, PlayerAction::ChoosePlayer(target))
        .unwrap();
    kit::resolve_the_stack(&mut engine, |_, _| None);

    assert_eq!(lk::damage_on(&engine, target_bears), 1);
    assert_eq!(lk::damage_on(&engine, borrowed), 1);
    assert_eq!(lk::damage_on(&engine, owner_bears), 0);
    assert_eq!(lk::damage_on(&engine, own_elves), 0);
    assert_eq!(lk::life(&engine, target), 20);
}
