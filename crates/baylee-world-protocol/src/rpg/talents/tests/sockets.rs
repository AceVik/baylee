use super::*;
use TalentEdit::{Refund, Socket};

#[test]
fn legacy_saves_keep_their_rank_bytes_and_focus_bits() {
    #[derive(Serialize, Default)]
    struct OldDeck {
        equipped: u32,
        signature: Option<u8>,
        permanent: Option<u8>,
    }
    #[derive(Serialize)]
    struct OldTalents {
        ranks: [u8; 32],
        decks: [OldDeck; 3],
        tradition: Option<People>,
    }
    let mut ranks = [0; 32];
    ranks[0] = 2;
    ranks[9] = 1;
    ranks[25] = 1;
    let bytes = wire::encode(&OldTalents {
        ranks,
        decks: [
            OldDeck {
                equipped: 513,
                ..OldDeck::default()
            },
            OldDeck::default(),
            OldDeck::default(),
        ],
        tradition: Some(People::Dwarf),
    })
    .unwrap();
    let mut set = wire::decode::<Talents>(&bytes).unwrap();
    assert!(set.valid(20, People::Human));
    assert_eq!(set.spent(), 4);
    assert_eq!(set.opening(0).scry, 2);
    assert!(set.opening(0).food);
    assert!(set.active(Echo, 0));
    assert_eq!(set.rune_count(0), 0);
    assert_eq!(wire::encode(&set).unwrap(), bytes);
    unlock(&mut set, &[MysticSocket]);
    assert!(set.edit(
        Socket(Tree::Mysticism, Some(Rune::ALL[0])),
        20,
        People::Human,
        0
    ));
    assert!(set.edit(Socket(Tree::Mysticism, None), 20, People::Human, 0));
    assert!(set.edit(Refund(MysticSocket), 20, People::Human, 0));
    assert_eq!(wire::encode(&set).unwrap(), bytes);
}

#[test]
fn every_rune_is_local_to_the_deck_and_preserves_focus_and_life() {
    for (index, tree) in Tree::ALL.into_iter().enumerate() {
        assert_eq!(tree as usize, index);
        let mut set = Talents::default();
        learn_path(&mut set, tree.socket());
        assert_eq!(set.spent(), 2);
        assert!(!set.active(tree.socket(), 0));
        let before = set;
        for (number, rune) in Rune::ALL.into_iter().enumerate() {
            assert_eq!(rune as usize, number);
            let equip = Socket(tree, Some(rune));
            assert!(set.edit(equip, 8, People::Human, 2));
            assert!(set.active(tree.socket(), 2));
            assert_eq!(set.rune(tree, 2), Some(rune));
            assert_eq!(set.rune_count(2), 1);
            assert_eq!(set.spent(), before.spent());
            assert_eq!(set.focused(2), 0);
            assert_eq!(set.opening(2), Opening::default());
            assert_eq!(set.rune(tree, 0), None);
            assert_eq!(set.rune(tree, u8::MAX), None);
            assert_eq!(
                set.effects(People::Human, 0),
                before.effects(People::Human, 0)
            );
            assert_ne!(
                set.effects(People::Human, 2),
                before.effects(People::Human, 2)
            );
            let gain = rune.effects(tree);
            assert_eq!(gain.max_life, 0);
            assert_eq!(gain.attributes[crate::rpg::Attribute::Vitality.index()], 0);
            assert_eq!(gain.extra_duplicates, 0);
            let saved = set;
            assert!(!set.edit(equip, 8, People::Human, 2));
            assert!(!set.edit(equip, 8, People::Human, 3));
            assert!(!set.edit(Refund(tree.socket()), 8, People::Human, 0));
            assert_eq!(set, saved);
            assert_eq!(
                wire::decode::<Talents>(&wire::encode(&set).unwrap()).unwrap(),
                set
            );
        }
        assert!(set.edit(Socket(tree, None), 8, People::Human, 2));
        assert_eq!(set, before);
    }
}

#[test]
fn matching_runes_strengthen_the_active_deck_and_can_be_swapped_in_the_wild() {
    let mut hero = hero_with_card_talents();
    hero.zone = Zone::Forest;
    hero.set_life(2, 4);
    unlock(
        &mut hero.rpg.talents,
        &[MysticSocket, Hardy, SurvivalSocket],
    );
    let life = hero.current_life();
    let cap = hero.max_life();
    let recovery = hero.regen_tenths();
    for (tree, bonus) in [(Tree::Mysticism, 2), (Tree::Survival, 4)] {
        let set = Progress::Talent(Socket(tree, Some(Rune::Heart)));
        assert!(set.apply(&mut hero));
        assert_eq!(hero.regen_tenths(), recovery + bonus);
        assert_eq!(hero.current_life(), life);
        assert_eq!(hero.max_life(), cap);
        assert_eq!(hero.rpg.recovery, 4);
        assert!(Progress::Talent(Socket(tree, None)).apply(&mut hero));
        assert_eq!(hero.regen_tenths(), recovery);
    }
}

#[test]
fn capacity_unlocks_and_duplicate_checks_cover_inactive_decks() {
    let mut set = Talents::default();
    let [a, b, c, d, ..] = Tree::ALL;
    let [one, two, three, four, ..] = Rune::ALL;
    assert!(!set.edit(Socket(a, Some(one)), MAX_LEVEL, People::Human, 0));
    for tree in [a, b, c] {
        learn_path(&mut set, tree.socket());
    }
    for (level, tree, rune) in [(8, a, one), (20, b, two), (35, c, three)] {
        let start = set;
        assert_eq!(rune_capacity(level - 1), set.rune_count(2));
        assert!(!set.edit(Socket(tree, Some(rune)), level - 1, People::Human, 2));
        assert_eq!(set, start);
        assert!(set.edit(Socket(tree, Some(rune)), level, People::Human, 2));
        assert_eq!(rune_capacity(level), set.rune_count(2));
        assert!(!set.valid(level - 1, People::Human));
        assert!(set.valid(level, People::Human));
    }
    learn_path(&mut set, d.socket());
    let saved = set;
    assert!(!set.edit(Socket(d, Some(four)), MAX_LEVEL, People::Human, 2));
    assert!(!set.edit(Socket(a, Some(three)), MAX_LEVEL, People::Human, 2));
    assert_eq!(set, saved);
    assert!(set.edit(Socket(a, Some(four)), MAX_LEVEL, People::Human, 2));
    assert!(set.edit(Socket(a, Some(four)), MAX_LEVEL, People::Human, 1));
    assert_eq!(set.rune_count(2), 3);
    assert_eq!(set.rune_count(1), 1);
    assert!(set.edit(TalentEdit::Reset, MAX_LEVEL, People::Human, 0));
    assert_eq!(set, Talents::default());
}

#[test]
fn passive_toggles_cannot_target_runes_or_corrupt_other_ranks() {
    let mut set = Talents::default();
    for tree in Tree::ALL {
        learn_path(&mut set, tree.socket());
    }
    let before = set;
    for node in Talent::ALL {
        if node.focus_cost() == 0 {
            assert!(!set.edit(Toggle(node), MAX_LEVEL, People::Human, 0));
            assert_eq!(set, before);
        }
    }
    set.decks[2].equipped = u32::MAX << RUNE_SHIFT;
    assert!(!set.valid(MAX_LEVEL, People::Human));
}
