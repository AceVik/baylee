use super::*;
use TalentEdit::Refund;

#[test]
fn each_rank_unlocks_with_just_its_path_and_one_unspent_point() {
    for node in Talent::ALL {
        let mut set = Talents::default();
        if let Some(parent) = node.prerequisite() {
            assert!(!set.prerequisites_met(node));
            let mut forged = set;
            forged.set_rank(node, 1);
            assert!(!forged.valid(MAX_LEVEL, People::Human));
            learn_path(&mut set, parent);
        }
        if let Some(parent) = node.second_parent() {
            learn_path(&mut set, parent);
        }
        assert!(set.prerequisites_met(node));
        for rank in 1..=node.max_rank() {
            let level = set.spent() + 2;
            let before = set;
            assert!(!set.edit(Learn(node), level - 1, People::Human, 0));
            assert_eq!(set, before);
            assert!(set.edit(Learn(node), level, People::Human, 0), "{node:?}");
            assert_eq!(set.rank(node), rank);
            assert_eq!(set.spent_in(node.tree()), before.spent_in(node.tree()) + 1);
            assert_eq!(
                Tree::ALL
                    .into_iter()
                    .map(|tree| set.spent_in(tree))
                    .sum::<u8>(),
                set.spent()
            );
            assert_eq!(set.spent(), talent_budget(level));
            if node.focus_cost() != 0 {
                let activate = match node {
                    Signature => TalentEdit::Signature(2),
                    Bond => Permanent(2),
                    other => Toggle(other),
                };
                let mut deck = set;
                assert!(deck.edit(activate, level, People::Human, 0), "{node:?}");
                assert_eq!(deck.focused(0), set.cost(node));
            }
        }
    }
}

#[test]
fn packed_nodes_spend_the_same_points_as_legacy_ranks() {
    let mut set = Talents::default();
    unlock(
        &mut set,
        &[Hardy, Recovery, Lucky, Haggling, Tracking, Foresight],
    );
    assert!(set.edit(Learn(SurvivalSocket), 8, People::Human, 1));
    assert_eq!(set.spent(), talent_budget(8));
    let before = set;
    assert!(!set.edit(Learn(ExplorationSocket), 8, People::Human, 1));
    assert_eq!(set, before);
    assert!(set.edit(Learn(ExplorationSocket), 9, People::Human, 1));
    assert!(!set.valid(8, People::Human));
    assert_eq!(set.spent(), talent_budget(9));
}

#[test]
fn bridges_and_masteries_require_both_paths_and_protect_them_from_refunds() {
    let mut bridges = 0;
    for node in Talent::ALL {
        let Some(right) = node.second_parent() else {
            continue;
        };
        let left = node.prerequisite().unwrap();
        if node.discounts().is_some() {
            assert_eq!(node.tree().mastery(), node);
            assert_eq!(node.tree(), right.tree());
        } else {
            assert_ne!(node.tree(), right.tree());
            bridges += 1;
        }
        let mut set = Talents::default();
        for (one, other) in [(left, right), (right, left)] {
            learn_path(&mut set, one);
            assert_eq!(set.rank(other), 0);
            assert!(!set.prerequisites_met(node));
            let one_path = set;
            assert!(!set.edit(Learn(node), MAX_LEVEL, People::Human, 0));
            assert_eq!(set, one_path);
            learn_path(&mut set, other);
            assert!(set.prerequisites_met(node));
            let level = set.spent() + 2;
            assert!(!set.edit(Learn(node), level - 1, People::Human, 0));
            assert!(set.edit(Learn(node), level, People::Human, 0));
            let both = set;
            assert!(!set.edit(Refund(one), MAX_LEVEL, People::Human, 0));
            assert_eq!(set, both);
            assert!(set.edit(Refund(node), MAX_LEVEL, People::Human, 0));
            assert!(set.edit(Refund(one), MAX_LEVEL, People::Human, 0));
        }
    }
    assert_eq!(bridges, Tree::ALL.len());
}

#[test]
fn mastery_limit_applies_to_the_hero_and_discounts_to_each_deck() {
    for tree in Tree::ALL {
        let mut set = Talents::default();
        let mastery = tree.mastery();
        let target = mastery.discounts().unwrap();
        learn_path(&mut set, target);
        let base = set.cost(target);
        assert!(base >= 2);
        learn_path(&mut set, mastery);
        assert_eq!(set.mastery_count(), 1);
        assert_eq!(set.cost(target), base - 1);
        assert_eq!(set.next_cost(target), base - 1);
        for slot in 0..3 {
            let activate = match target {
                Signature => TalentEdit::Signature(2),
                Bond => Permanent(2),
                other => Toggle(other),
            };
            assert!(set.edit(activate, MAX_LEVEL, People::Human, slot));
            assert_eq!(set.focused(slot), base - 1);
        }
        assert!(set.edit(Refund(mastery), MAX_LEVEL, People::Human, 0));
        assert_eq!(set.focused(2), base);
    }
    let mut set = Talents::default();
    learn_path(&mut set, Archmage);
    learn_path(&mut set, Immortal);
    learn_path(&mut set, Wildcall);
    learn_path(&mut set, Hoard);
    assert_eq!(set.mastery_count(), MASTERY_LIMIT);
    let before = set;
    assert!(!set.edit(Learn(Beastlord), MAX_LEVEL, People::Human, 2));
    assert_eq!(set, before);
    assert!(set.edit(Refund(Archmage), MAX_LEVEL, People::Human, 0));
    assert!(set.edit(Learn(Beastlord), MAX_LEVEL, People::Human, 0));
}

#[test]
fn losing_a_mastery_cannot_break_an_inactive_deck() {
    let mut set = Talents::default();
    learn_path(&mut set, Beastlord);
    assert!(set.edit(Learn(Bond), set.spent() + 2, People::Human, 2));
    assert!(set.edit(Permanent(2), MAX_LEVEL, People::Human, 2));
    assert!(set.edit(Toggle(Provisions), MAX_LEVEL, People::Human, 2));
    assert_eq!(set.focused(2), FOCUS_LIMIT);
    let before = set;
    for node in [Beastlord, Bond, Provisions] {
        assert!(!set.edit(Refund(node), MAX_LEVEL, People::Human, 0));
        assert_eq!(set, before);
    }
    assert!(set.edit(Toggle(Provisions), MAX_LEVEL, People::Human, 2));
    assert!(set.edit(Refund(Beastlord), MAX_LEVEL, People::Human, 0));
    assert_eq!(set.focused(2), FOCUS_LIMIT);
}

#[test]
fn town_refunds_one_rank_without_granting_life() {
    let mut hero = hero_with_card_talents();
    let life = hero.current_life();
    let learn = Progress::Talent(Learn(Hardy));
    let refund = Progress::Talent(Refund(Hardy));
    assert!(!refund.apply(&mut hero));
    assert!(learn.apply(&mut hero));
    assert!(learn.apply(&mut hero));
    assert_eq!(hero.current_life(), life);
    hero.zone = Zone::Forest;
    let before = hero.rpg;
    assert!(!refund.apply(&mut hero));
    assert_eq!(hero.rpg, before);
    hero.zone = Zone::Town;
    assert!(refund.apply(&mut hero));
    assert_eq!(hero.rpg.talents.spent(), before.talents.spent() - 1);
    assert_eq!(hero.rpg.talents.rank(Hardy), 1);
    assert_eq!(hero.current_life(), life);
    assert!(hero.valid());
}

#[test]
fn duplicate_allowance_is_rechecked_after_a_refund() {
    let mut hero = hero_with_card_talents();
    hero.decks = std::array::from_fn(|slot| ex::starter(slot as u8, 60).unwrap().to_vec());
    unlock(&mut hero.rpg.talents, &[Echo]);
    hero.decks[0][0] -= 1;
    hero.decks[0][2] += 1;
    assert!(hero.valid());
    let mut preview = hero.clone();
    assert!(Progress::Talent(Refund(Echo)).apply(&mut preview));
    // The realm uses this check on the pending copy to return DeckConflict.
    assert!(!decks::usable(&preview, preview.starter));
    assert!(!preview.valid());
    preview.starter = 1;
    assert!(preview.valid());
    assert!(!decks::usable(&preview, 0));
}
