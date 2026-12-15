//! `cards/artifacts/equipment/mv_3/sword_of_war_and_peace.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn sword_of_war_and_peace() -> CardIndex {
    card_index("b10ad415-0aae-4d70-82e6-a4055a40cbe4")
}

/// "Equipped creature gets +2/+2 and has protection from red and from
/// white." "Whenever equipped creature deals combat damage to a player,
/// this Equipment deals damage to that player equal to the number of cards
/// in their hand and you gain 1 life for each card in your hand." "Equip
/// {2}"
#[test]
fn sword_of_war_and_peace_protects_and_punishes_by_both_hands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut r = rig_vs(
        sword_of_war_and_peace(),
        jasmine_boreal(),
        2,
        // Two cards in our hand, three in theirs: the two counts differ.
        &[index::GRIZZLY_BEARS, index::GRIZZLY_BEARS],
        &[goblin_piker(), index::SAVANNAH_LIONS, index::MOUNTAIN],
        &[
            index::LIGHTNING_BOLT,
            index::GRIZZLY_BEARS,
            index::GRIZZLY_BEARS,
        ],
    );
    let red = on_battlefield(&r.engine, p1, goblin_piker()).unwrap();
    let white = on_battlefield(&r.engine, p1, index::SAVANNAH_LIONS).unwrap();

    r.equip(2);
    assert_eq!(pt(&r.engine, r.host), (6, 7), "+2/+2");
    assert_eq!(
        pt(&r.engine, r.bystander),
        (2, 1),
        "only the equipped creature"
    );

    // Protection from red and from white: neither may block it.
    let Pending::ChooseBlockers { blockers, .. } = r.attack_to_the_blocks() else {
        unreachable!("attack_to_the_blocks returns ChooseBlockers")
    };
    for blocker in [red, white] {
        assert!(
            !blockers
                .iter()
                .any(|b| b.blocker == blocker && b.attackers.contains(&r.host)),
            "a red or white creature cannot block it: {blockers:?}"
        );
    }
    r.engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // 6 combat damage, then 3 more for the three cards in their hand, and 2
    // life for the two in ours.
    pass_until(&mut r.engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(life_of(&r.engine, p1), 20 - 6 - 3, "their hand's damage");
    assert_eq!(life_of(&r.engine, p0), 20 + 2, "our hand's life");

    // A red Lightning Bolt cannot target the equipped creature.
    reach_their_main_phase(&mut r.engine, p1);
    let mountain = on_battlefield(&r.engine, p1, index::MOUNTAIN).unwrap();
    tap_mana_where(&mut r.engine, p1, |id| id == mountain);
    cast_with_floating(&mut r.engine, p1, index::LIGHTNING_BOLT);
    let Pending::ChooseTargets { options, .. } = r.engine.pending().clone() else {
        panic!("expected the Bolt's targets, got {:?}", r.engine.pending())
    };
    assert!(!options.contains(&r.host), "protection from red");
    assert!(
        options.contains(&r.bystander),
        "the unequipped creature is a target"
    );
}
