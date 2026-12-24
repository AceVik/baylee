//! Diagnostic list edits. Each slot represents a separate physical copy.
use super::super::super::lord::bonus;
use super::{BTreeMap, CardIndex, card, lord_type, printed_creature};
use crate::List;
use anyhow::{Context as _, Result, ensure};
use baylee_cards::deckgen::strategy::compute_multiset;
use baylee_core::generated::index::{
    ELVISH_ARCHDRUID, ELVISH_VANGUARD, ELVISH_WARRIOR, FOREST, GENERAL_KUDRO_OF_DRANNITH,
    NORWOOD_RANGER, TRAINED_JACKAL, WOODLAND_DRUID,
};

pub(super) mod census;
pub(super) mod coverage;

fn interaction(source: CardIndex, recipient: CardIndex) -> Option<bool> {
    printed_creature(source)?;
    let (_, incoming) = printed_creature(recipient)?;
    bonus(card(source)?.abilities_for_face(0), incoming)
}

/// Signed changes for pairs leaving and entering the edited slot, respectively.
fn swap_delta(list: &[CardIndex], slot: usize, add: CardIndex) -> [i64; 2] {
    let mut remaining = list.to_vec();
    let cut = remaining.remove(slot);
    let incident = |id| {
        let mut outgoing = 0;
        let mut incoming = 0;
        for &other in &remaining {
            outgoing += i64::from(interaction(id, other) == Some(true));
            incoming += i64::from(interaction(other, id) == Some(true));
        }
        [outgoing, incoming]
    };
    let [lost_from, lost_to] = incident(cut);
    let [gained_from, gained_to] = incident(add);
    [gained_from - lost_from, gained_to - lost_to]
}

// Independent recount by name. Two copies of a lord can support each other,
// so the diagonal contributes n * (n - 1) directed pairs when it matches.
fn recount(list: &[CardIndex]) -> i64 {
    let mut copies = BTreeMap::<_, i64>::new();
    for &id in list {
        *copies.entry(id).or_default() += 1;
    }
    let mut pairs = 0;
    for (&source, &count) in &copies {
        if printed_creature(source).is_none() {
            continue;
        }
        let Some(kind) = lord_type(card(source).unwrap().abilities_for_face(0)) else {
            continue;
        };
        for (&recipient, &available) in &copies {
            if printed_creature(recipient).is_some_and(|(_, types)| types.contains(kind)) {
                pairs += count * (available - i64::from(source == recipient));
            }
        }
    }
    pairs
}

pub(super) struct Measurement {
    pub cut: CardIndex,
    pub add: CardIndex,
    pub before: i64,
    pub after: i64,
    pub outgoing: i64,
    pub incoming: i64,
}

fn checked_edit(
    base: &[CardIndex],
    slot: usize,
    before: i64,
    changed: &[CardIndex],
    add: CardIndex,
) -> Result<Measurement> {
    let cut = base[slot];
    let [outgoing, incoming] = swap_delta(base, slot, add);
    let after = recount(changed);
    ensure!(outgoing + incoming == after - before, "recount differs");
    let reverse = changed.iter().position(|&id| id == add).context("add")?;
    ensure!(
        swap_delta(changed, reverse, cut) == [-outgoing, -incoming],
        "reverse edit differs"
    );
    Ok(Measurement {
        cut,
        add,
        before,
        after,
        outgoing,
        incoming,
    })
}

fn one_extra(a: &BTreeMap<CardIndex, u32>, b: &BTreeMap<CardIndex, u32>) -> Result<CardIndex> {
    let mut extra = None;
    for (&id, &n) in a {
        let difference = n.saturating_sub(b.get(&id).copied().unwrap_or_default());
        if difference != 0 {
            ensure!(
                difference == 1 && extra.is_none(),
                "multiple changed copies"
            );
            extra = Some(id);
        }
    }
    extra.context("missing changed copy")
}

/// File order is immaterial. Identify the shared cut and the two distinct
/// additions before using a representative slot for each interchangeable copy.
pub(super) fn measure([base, proposal, control]: &[List; 3]) -> Result<[Measurement; 2]> {
    let main = compute_multiset(&base.main, &[]);
    let leaders = compute_multiset(&base.leaders, &[]);
    let change = |list: &List| -> Result<_> {
        ensure!(
            compute_multiset(&list.leaders, &[]) == leaders,
            "commander changed"
        );
        let other = compute_multiset(&list.main, &[]);
        Ok((one_extra(&main, &other)?, one_extra(&other, &main)?))
    };
    let (cut, proposed) = change(proposal)?;
    let (second_cut, alternative) = change(control)?;
    ensure!(cut == second_cut, "different cuts");
    ensure!(proposed != alternative, "same addition");
    let slot = base.main.iter().position(|&id| id == cut).context("cut")?;
    let before = recount(&base.main);
    Ok([
        checked_edit(&base.main, slot, before, &proposal.main, proposed)?,
        checked_edit(&base.main, slot, before, &control.main, alternative)?,
    ])
}

#[test]
fn swap_delta_checks_a_shared_cut_by_multiplicity_and_keeps_commanders_separate() -> Result<()> {
    let list = |main| List {
        name: String::new(),
        main,
        leaders: vec![GENERAL_KUDRO_OF_DRANNITH],
    };
    let base = list(vec![ELVISH_ARCHDRUID, NORWOOD_RANGER, NORWOOD_RANGER]);
    let proposal = list(vec![WOODLAND_DRUID, NORWOOD_RANGER, ELVISH_ARCHDRUID]);
    let control = list(vec![NORWOOD_RANGER, ELVISH_ARCHDRUID, ELVISH_ARCHDRUID]);
    let mut lists = [base, proposal, control];
    let [a, b] = measure(&lists)?;
    assert_eq!((a.before, a.after, b.after), (2, 1, 4));
    assert_eq!((a.outgoing, a.incoming), (0, -1));
    assert_eq!((b.outgoing, b.incoming), (2, 0));
    lists[2].leaders.clear();
    assert!(measure(&lists).is_err());
    for invalid in [
        vec![NORWOOD_RANGER, ELVISH_ARCHDRUID, NORWOOD_RANGER], // reordered only
        vec![ELVISH_ARCHDRUID, TRAINED_JACKAL, TRAINED_JACKAL], // two copies
        vec![ELVISH_ARCHDRUID, TRAINED_JACKAL, FOREST],         // two additions
        vec![NORWOOD_RANGER, NORWOOD_RANGER, FOREST],           // different cut
        vec![ELVISH_ARCHDRUID, NORWOOD_RANGER],                 // no addition
        vec![ELVISH_ARCHDRUID, NORWOOD_RANGER, WOODLAND_DRUID], // same addition
    ] {
        lists[2] = list(invalid);
        assert!(measure(&lists).is_err());
    }
    Ok(())
}

#[test]
fn swap_delta_removes_only_the_displaced_copy_before_counting_both_directions() {
    assert_eq!(recount(&[ELVISH_ARCHDRUID]), 0);
    let pair = [ELVISH_ARCHDRUID, ELVISH_ARCHDRUID];
    assert_eq!(recount(&pair), 2);
    assert_eq!(swap_delta(&pair, 0, TRAINED_JACKAL), [-1, -1]);
    let elves = [ELVISH_ARCHDRUID, NORWOOD_RANGER, NORWOOD_RANGER];
    assert_eq!(swap_delta(&elves, 0, TRAINED_JACKAL), [-2, 0]);
    assert_eq!(swap_delta(&elves, 1, TRAINED_JACKAL), [0, -1]);
    assert_eq!(swap_delta(&elves, 2, ELVISH_ARCHDRUID), [2, 0]);
    // Neither addition can benefit from the card that just left.
    let single = [ELVISH_ARCHDRUID, TRAINED_JACKAL];
    assert_eq!(swap_delta(&single, 0, NORWOOD_RANGER), [0, 0]);
    let lone_elf = [NORWOOD_RANGER, TRAINED_JACKAL];
    assert_eq!(swap_delta(&lone_elf, 0, ELVISH_ARCHDRUID), [0, 0]);
}

#[test]
fn swap_delta_distinguishes_shared_types_and_unknown_effects_from_bonuses() {
    let (_, source) = printed_creature(ELVISH_ARCHDRUID).unwrap();
    let (_, shared) = printed_creature(WOODLAND_DRUID).unwrap();
    assert!(source.intersects(shared));
    assert_eq!(interaction(ELVISH_ARCHDRUID, WOODLAND_DRUID), Some(false));
    assert_eq!(interaction(ELVISH_WARRIOR, NORWOOD_RANGER), Some(false));
    assert_eq!(interaction(ELVISH_VANGUARD, NORWOOD_RANGER), None);
    let list = [ELVISH_ARCHDRUID, WOODLAND_DRUID, TRAINED_JACKAL];
    assert_eq!(swap_delta(&list, 0, GENERAL_KUDRO_OF_DRANNITH), [1, 0]);
    assert_eq!(swap_delta(&list, 2, NORWOOD_RANGER), [0, 1]);
    // Equal totals can hide a change from receiving to granting a bonus.
    let mixed = [ELVISH_ARCHDRUID, NORWOOD_RANGER, WOODLAND_DRUID];
    assert_eq!(swap_delta(&mixed, 1, GENERAL_KUDRO_OF_DRANNITH), [1, -1]);
    let paired = [ELVISH_ARCHDRUID, NORWOOD_RANGER];
    assert_eq!(swap_delta(&paired, 0, ELVISH_VANGUARD), [-1, 0]);
    assert_eq!(swap_delta(&paired, 0, ELVISH_WARRIOR), [-1, 0]);
}

#[test]
fn swap_delta_matches_a_full_recount_for_every_slot_and_replacement() {
    let pool = [
        ELVISH_ARCHDRUID,
        GENERAL_KUDRO_OF_DRANNITH,
        NORWOOD_RANGER,
        WOODLAND_DRUID,
        TRAINED_JACKAL,
        ELVISH_WARRIOR,
        ELVISH_VANGUARD,
        FOREST,
    ];
    let mut list = pool.to_vec();
    list.extend([NORWOOD_RANGER, ELVISH_ARCHDRUID]);
    let before = recount(&list);
    for (slot, &cut) in list.iter().enumerate() {
        for add in pool {
            let [from, to] = swap_delta(&list, slot, add);
            let mut after = list.clone();
            after[slot] = add;
            assert_eq!(
                from + to,
                recount(&after) - before,
                "slot={slot} add={add:?}"
            );
            assert_eq!(swap_delta(&after, slot, cut), [-from, -to]);
        }
    }
}
