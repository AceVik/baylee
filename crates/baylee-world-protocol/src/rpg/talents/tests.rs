mod paths;
mod sockets;

use super::*;
use crate::{
    Appearance, Zone,
    rpg::{MAX_XP, Progress},
    wire,
};
use Talent::*;
use TalentEdit::{Learn, Permanent, Toggle, Tradition};
use serde_json::json;
use uuid::Uuid;

fn unlock(set: &mut Talents, nodes: &[Talent]) {
    for &node in nodes {
        assert!(
            set.edit(Learn(node), MAX_LEVEL, People::Human, 0),
            "{node:?}"
        );
    }
}

fn learn_path(set: &mut Talents, node: Talent) {
    if set.rank(node) == 0 {
        for parent in [node.prerequisite(), node.second_parent()]
            .into_iter()
            .flatten()
        {
            learn_path(set, parent);
        }
        unlock(set, &[node]);
    }
}

#[test]
fn each_branch_is_reachable_and_each_rank_has_an_effect() {
    let mut seen = Vec::new();
    for tree in Tree::ALL {
        let mut set = Talents::default();
        for &node in tree.talents() {
            assert_eq!(node.tree(), tree);
            assert!(!seen.contains(&node));
            assert!(node.prerequisite().is_none_or(|parent| {
                parent.tree() == tree && seen.contains(&parent) && parent.level() <= node.level()
            }));
            if let Some(second) = node.second_parent() {
                assert!(second.level() <= node.level());
                learn_path(&mut set, second);
            }
            seen.push(node);
            assert!(node.max_rank() > 0);
            for rank in 1..=node.max_rank() {
                let before = set.effects(People::Human, 0);
                unlock(&mut set, &[node]);
                assert_eq!(set.rank(node), rank);
                if node.focus_cost() == 0 {
                    assert_eq!(before == set.effects(People::Human, 0), node.is_socket());
                    assert!(!set.edit(Toggle(node), MAX_LEVEL, People::Human, 0));
                } else {
                    assert_eq!(before, set.effects(People::Human, 0));
                    let equip = match node {
                        Signature => TalentEdit::Signature(2),
                        Bond => Permanent(3),
                        _ => Toggle(node),
                    };
                    assert!(set.edit(equip, MAX_LEVEL, People::Human, 0));
                    let opening = set.opening(0);
                    assert_ne!(opening, Opening::default());
                    assert!(opening.valid());
                    assert!(set.edit(Toggle(node), MAX_LEVEL, People::Human, 0));
                    assert_eq!(set.opening(0), Opening::default());
                }
            }
            let before = set;
            assert!(!set.edit(Learn(node), MAX_LEVEL, People::Human, 0));
            assert_eq!(set, before);
        }
    }
    assert_eq!(seen.len(), Talent::ALL.len());
    for (key, node) in Talent::ALL.into_iter().enumerate() {
        assert_eq!(node as usize, key);
        assert!(seen.contains(&node));
    }
    assert!(seen.iter().map(|t| t.max_rank()).sum::<u8>() > talent_budget(MAX_LEVEL));
}

#[test]
fn echo_keeps_the_legacy_slots_and_costs_one_talent_point() {
    let previous = [
        Foresight,
        SecondChance,
        Preparation,
        ExpandedMind,
        Signature,
        Hardy,
        Recovery,
        InnerStrength,
        Unyielding,
        Provisions,
        Companion,
        Treasure,
        Bond,
        Lucky,
        GoldFinder,
        CardHunter,
        Scholar,
        Haggling,
        Barter,
        Diplomacy,
        Contacts,
        Tracking,
        LightStep,
        Stealth,
        Portal,
    ];
    assert_eq!(Talent::ALL[..previous.len()], previous);
    assert_eq!(Echo as u8, 25);
    let mut set = Talents::default();
    assert!(!set.edit(Learn(Echo), 10, People::Human, 0));
    assert!(set.edit(Learn(Foresight), 5, People::Human, 0));
    assert!(!set.edit(Learn(Echo), 9, People::Human, 0));
    assert!(set.edit(Learn(Echo), 10, People::Human, 0));
    assert!(!set.edit(Learn(Echo), 10, People::Human, 0));
    assert_eq!(set.spent(), 2);
    for slot in 0..3 {
        assert!(set.active(Echo, slot));
        assert_eq!(set.focused(slot), 0);
        assert_eq!(set.effects(People::Human, slot).extra_duplicates, 1);
    }
}

#[test]
fn malformed_ranks_unknown_bits_and_invalid_origins_are_rejected() {
    let mut set = Talents::default();
    assert!(!set.valid(1, People::Stoneborn));
    assert!(!set.valid(0, People::Human));
    assert!(!set.valid(MAX_LEVEL + 1, People::Human));
    set.ranks[31] = 1;
    assert!(!set.valid(MAX_LEVEL, People::Human));
    set.ranks.fill(u8::MAX);
    assert!(!set.valid(MAX_LEVEL, People::Human));
    set = Talents::default();
    for bit in 0..SLOTS {
        set.decks[2].equipped = 1 << bit;
        assert!(!set.valid(MAX_LEVEL, People::Human));
    }
    set = Talents::default();
    assert!(!set.edit(Learn(Recovery), 20, People::Human, 0));
    assert!(!set.edit(Learn(Foresight), 4, People::Human, 0));
    assert!(!set.edit(Learn(Hardy), 2, People::Human, 3));
    assert!(set.edit(Learn(Hardy), 2, People::Human, 0));
    assert!(!set.edit(Learn(Hardy), 2, People::Human, 0));
    assert!(!set.edit(Toggle(Hardy), 2, People::Human, 0));
    assert_eq!(set.spent(), 1);
}

#[test]
fn focus_is_local_to_a_deck_but_learning_checks_all_three() {
    for (level, cap) in [
        (1, 0u8),
        (5, 1),
        (10, 2),
        (20, 3),
        (30, 4),
        (40, 5),
        (50, 6),
    ] {
        assert_eq!(focus_capacity(level), cap);
        assert_eq!(focus_capacity(level - 1), cap.saturating_sub(1));
    }
    let mut set = Talents::default();
    assert!(set.edit(Learn(Foresight), 5, People::Elf, 0));
    assert_eq!(set.next_level(Foresight), 10);
    assert!(!set.edit(Learn(Foresight), 9, People::Elf, 0));
    assert!(set.edit(Toggle(Foresight), 5, People::Elf, 2));
    assert!(!set.edit(Learn(Foresight), 5, People::Elf, 0));
    assert!(set.edit(Learn(Foresight), 10, People::Elf, 0));
    assert_eq!(set.opening(2).scry, 2);
    assert_eq!(set.next_level(Foresight), 20);
    assert!(set.edit(Learn(SecondChance), 10, People::Elf, 0));
    assert!(set.edit(Toggle(SecondChance), 10, People::Elf, 0));
    assert!(set.opening(0).free_mulligan);
    assert!(!set.edit(Toggle(SecondChance), 10, People::Elf, 2));
    assert_eq!(set.opening(1), Opening::default());
    assert_eq!(set.focused(0), 2);
    assert_eq!(set.focused(2), 2);
    assert!(set.valid(10, People::Elf));
    let bytes = wire::encode(&set).unwrap();
    assert_eq!(wire::decode::<Talents>(&bytes).unwrap(), set);
}

#[test]
fn raising_the_rank_cannot_silently_disarm_another_slot() {
    let mut set = Talents::default();
    unlock(&mut set, &[Foresight, SecondChance]);
    assert!(set.edit(Toggle(Foresight), 20, People::Human, 1));
    assert!(set.edit(Toggle(SecondChance), 20, People::Human, 1));
    let before = set;
    assert_eq!(set.focused(1), focus_capacity(20));
    assert!(!set.edit(Learn(Foresight), 20, People::Human, 0));
    assert_eq!(set, before);
    assert!(set.edit(Learn(Foresight), 30, People::Human, 0));
    assert_eq!(set.opening(1).scry, 2);
    assert!(set.opening(1).free_mulligan);
}

#[test]
fn opening_loadouts_are_independent_under_every_activation_combination() {
    let active = Talent::ALL
        .into_iter()
        .filter(|node| node.focus_cost() != 0)
        .collect::<Vec<_>>();
    let mut trained = Talents::default();
    unlock(&mut trained, &active);
    for mask in 0..1_u32 << active.len() {
        let mut set = trained;
        let mut total = 0;
        for (index, &node) in active.iter().enumerate() {
            if mask & (1 << index) != 0 {
                total += node.focus_cost();
                match node {
                    Signature => set.decks[2].signature = Some(26),
                    Bond => set.decks[2].permanent = Some(26),
                    _ => set.decks[2].equipped |= node.bit(),
                }
            }
        }
        let opening = set.opening(2);
        assert_eq!(set.opening(0), Opening::default());
        assert_eq!(set.opening(1), Opening::default());
        assert_eq!(set.focused(2), total);
        let legal = total <= focus_capacity(MAX_LEVEL) && opening.valid();
        assert_eq!(set.valid(MAX_LEVEL, People::Human), legal);
    }
}

#[test]
fn switching_traditions_never_stacks_or_changes_learned_ranks() {
    let mut set = Talents::default();
    unlock(&mut set, &[Lucky, GoldFinder]);
    assert_eq!(set.effects(People::Dwarf, 0).fight_gold_percent, 13);
    assert!(!set.edit(
        Tradition(People::Elf),
        TRADITION_LEVEL - 1,
        People::Dwarf,
        0
    ));
    assert!(!set.edit(Tradition(People::Stoneborn), MAX_LEVEL, People::Dwarf, 0));
    assert!(set.edit(Tradition(People::Human), TRADITION_LEVEL, People::Dwarf, 0));
    let fx = set.effects(People::Dwarf, 0);
    assert_eq!((fx.fight_gold_percent, fx.xp_percent), (5, 10));
    assert!(set.edit(Tradition(People::Dwarf), TRADITION_LEVEL, People::Dwarf, 0));
    assert_eq!(set.effects(People::Dwarf, 0).xp_percent, 0);
    for origin in People::PLAYABLE {
        assert_ne!(origin.tradition_effects(), TalentEffects::default());
    }
}

fn hero_with_card_talents() -> Character {
    let mut hero: Character = serde_json::from_value(json!({
        "id": Uuid::now_v7(), "revision": 1, "appearance": Appearance::default(),
        "starter": 0, "zone": "Town", "at": { "x": 0, "z": 0 },
        "gold": 12, "inventory": [], "equipped": [],
        "completed": [], "active": null, "won": false, "earned": false, "victories": 0
    }))
    .unwrap();
    hero.rpg.xp = MAX_XP;
    unlock(
        &mut hero.rpg.talents,
        &[
            Foresight,
            SecondChance,
            Signature,
            Provisions,
            Companion,
            Bond,
        ],
    );
    hero
}

#[test]
fn expedition_card_selection_uses_the_library_and_excludes_the_commander() {
    let mut hero = hero_with_card_talents();
    for (slot, card) in [(0u8, 2u8), (1, 14), (2, 26)] {
        let leader = ex::commander(slot).unwrap();
        let mut counts = vec![0; ex::CARDS.len()];
        counts[usize::from(leader)] = 1;
        hero.decks[usize::from(slot)] = counts;
        assert!(!Talents::can_select_card(&hero, slot, leader));
        assert!(!Talents::can_select_card(&hero, slot, card));
        for edit in [TalentEdit::Signature(card), Permanent(card)] {
            let mut talents = hero.rpg.talents;
            assert!(talents.edit(edit, MAX_LEVEL, People::Human, slot));
            assert!(!talents.valid_decks(&hero));
            hero.decks[usize::from(slot)][usize::from(card)] = 1;
            assert!(talents.valid_decks(&hero));
            hero.decks[usize::from(slot)][usize::from(card)] = 0;
            talents.prune_decks(&hero);
            assert_eq!(talents.opening(slot), Opening::default());
        }
    }
    assert!(!Talents::can_select_card(&hero, 3, 0));
    assert!(!Talents::can_select_card(&hero, 0, u8::MAX));
}

#[test]
fn card_choices_must_be_allowed_and_present_in_that_slot() {
    let mut hero = hero_with_card_talents();
    assert!(Progress::Talent(TalentEdit::Signature(2)).apply(&mut hero));
    assert!(Progress::Talent(Toggle(Foresight)).apply(&mut hero));
    let saved = hero.rpg;
    for invalid in [0, 14, u8::MAX] {
        assert!(!Progress::Talent(TalentEdit::Signature(invalid)).apply(&mut hero));
        assert_eq!(hero.rpg, saved);
    }
    assert!(!Progress::Talent(Permanent(2)).apply(&mut hero));
    hero.starter = 2;
    assert!(!Progress::Talent(Permanent(33)).apply(&mut hero));
    assert!(Progress::Talent(Permanent(26)).apply(&mut hero));
    assert_eq!(hero.rpg.talents.opening(2).permanent, Some(26));
    assert!(hero.valid());
    hero.decks[0] = decks::starter(1, false).unwrap().to_vec();
    assert!(!hero.valid());
    let mut talents = hero.rpg.talents;
    talents.prune_decks(&hero);
    hero.rpg.talents = talents;
    assert!(hero.valid());
    assert_eq!(talents.opening(0).signature, None);
    assert_eq!(talents.opening(0).scry, 1);
    assert_eq!(talents.opening(2).permanent, Some(26));
    hero.zone = Zone::Forest;
    assert!(!Progress::Talent(TalentEdit::Reset).apply(&mut hero));
    hero.zone = Zone::Town;
    assert!(Progress::Talent(TalentEdit::Reset).apply(&mut hero));
    assert_eq!(hero.rpg.talents, Talents::default());
}
