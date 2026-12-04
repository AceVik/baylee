//! The combat-mana contract (`ProbabilityContract::CombatMana`) on real
//! priority menus, as the collector encodes them
//! (`encode_candidates7_grouped`): a land's intrinsic mana
//! (`ActivateManaAbility`) beside its own printed tap ability
//! (`ActivateAbility`, index 0) is two indices of one effect. Each index
//! decodes to its own action, the engine records exactly that action, and
//! the recorded action re-encodes to the drawn index, so the drawn index's
//! probability is exact. The older contracts leave such menus out whole.
use super::*;
use crate::housedeck::HouseDeck;
use baylee_core::ids::PrintRef;
use baylee_core::preset::{AIProfile, DeckEntry, FormatId, GamePreset};
use baylee_gamehost::Session;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

const CONTRACTS: [ProbabilityContract; 3] = [
    ProbabilityContract::Categorical,
    ProbabilityContract::Combat,
    ProbabilityContract::CombatMana,
];

fn entry(name: &str) -> DeckEntry {
    DeckEntry {
        card: baylee_cards::all()
            .find(|card| card.name() == name)
            .expect("registered card")
            .index,
        print: PrintRef::new(0),
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
    }
}

/// A recorded game whose first seat holds `hand` with `board` in play, both
/// seats driven by the test, at that seat's first main phase.
fn first_main(hand: &[&str], board: &[&str]) -> Session {
    let deck = HouseDeck::named("victory").unwrap();
    let mut preset: GamePreset =
        crate::selfplay::table_for(12, &[&deck, &deck], &[AIProfile::STEADY; 2], &[]);
    preset.format = FormatId::Freeform;
    preset.modifiers.clear();
    for (index, seat) in preset.seats.iter_mut().enumerate() {
        seat.deck = vec![entry("Forest"); 32];
        seat.commanders.clear();
        seat.sideboard.clear();
        let (hand, board): (&[&str], &[&str]) = if index == 0 {
            (hand, board)
        } else {
            (&[], &[])
        };
        seat.starting_hand = Some(hand.iter().map(|name| entry(name)).collect());
        seat.starting_battlefield = board.iter().map(|name| entry(name)).collect();
        seat.starting_life = Some(20);
    }
    let mut session = Session::recorded_with_detection(&preset, "mana-alias-test").unwrap();
    assert!(session.take_over(P0));
    assert!(session.take_over(P1));
    for _ in 0..64 {
        let view = session.observe_view(P0);
        if view.active == P0
            && view.phase == Phase::FirstMain
            && matches!(session.pending(), Pending::Priority { player, .. } if *player == P0)
        {
            drop(session.take_record());
            return session;
        }
        let player = session.pending().asked().expect("a question");
        let answer = match session.pending() {
            Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
            Pending::Priority { .. } => PlayerAction::PassPriority,
            other => panic!("unexpected opening question {other:?}"),
        };
        session.act(player, answer).unwrap();
    }
    panic!("first main phase not reached");
}

/// The first seat's question, its view and the collector's menu for it.
fn menu(session: &Session) -> (Pending, PlayerView, EncodedCandidates4) {
    let (pending, view) = session.view_for(P0).expect("the first seat's question");
    let state = crate::features7::encode_state7(&view, Some(&pending), None, &[]);
    let cands = crate::features7::encode_candidates7_grouped(&state, &view, &pending);
    (pending, view, cands)
}

/// The menu's intrinsic mana entries, each with the indexed activation of
/// the same land beside it: `(mana index, indexed index)`.
fn alias_pairs(cands: &EncodedCandidates4) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for (mana, candidate) in cands.candidates.iter().enumerate() {
        let Some(PlayerAction::ActivateManaAbility { source }) = candidate.action else {
            continue;
        };
        for (indexed, other) in cands.candidates.iter().enumerate() {
            if matches!(other.action, Some(PlayerAction::ActivateAbility { source: land, .. }) if land == source)
            {
                pairs.push((mana, indexed));
            }
        }
    }
    pairs
}

/// The last input the record holds since it was last taken.
fn last_recorded_action(session: &mut Session) -> PlayerAction {
    let record = session.take_record();
    let line = record
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice::<serde_json::Value>(line).unwrap())
        .filter(|line| line["kind"] == "input")
        .last()
        .expect("an input line");
    serde_json::from_value(line["action"].clone()).unwrap()
}

/// Two Forests (one grouped entry) and a Mountain untapped at the first main
/// phase, a creature to cast: the priority menu offers each land's intrinsic
/// mana beside its own tap ability. Only the combat-mana contract keeps the
/// menu, and there every entry decodes to its own action and re-encodes to
/// its own index.
#[test]
fn the_combat_mana_contract_keeps_a_priority_menu_aliased_by_intrinsic_mana_alone() {
    let session = first_main(&["Grizzly Bears"], &["Forest", "Forest", "Mountain"]);
    let (pending, view, cands) = menu(&session);
    assert!(matches!(pending, Pending::Priority { .. }));
    assert_eq!(cands.head, HeadKind4::SingleChoice);
    let pairs = alias_pairs(&cands);
    assert!(
        pairs.len() >= 2,
        "Forest and Mountain both aliased: {pairs:?}"
    );
    let grouped = pairs
        .iter()
        .any(|&(mana, _)| cands.candidates[mana].group_object_ids.len() == 2);
    assert!(grouped, "the two Forests are one entry");
    for &(mana, indexed) in &pairs {
        assert_eq!(
            cands.candidates[mana].group_object_ids, cands.candidates[indexed].group_object_ids,
            "one land, or one group of lands, two ways"
        );
    }
    for contract in CONTRACTS {
        let kept = contract.certifies_mana_aliases();
        assert_eq!(
            certifies_behavior_probability4(contract, &cands, &view, &pending),
            kept,
            "{contract:?}"
        );
        assert_eq!(
            single_choice_exclusion_under4(contract, &cands, &view, &pending),
            (!kept).then_some(SingleExclusion4::Alias)
        );
    }
    assert_eq!(
        single_menu_alias4(&cands, &pending).map(|(_, alias)| alias),
        Some(MenuAlias4::ManaShortcut)
    );
    assert_eq!(
        single_menu_alias_under4(ProbabilityContract::CombatMana, &cands, &pending),
        None
    );
    for (index, candidate) in cands.candidates.iter().enumerate() {
        let target = TeacherTarget4 {
            single_idx: u16::try_from(index).unwrap(),
            ..TeacherTarget4::default()
        };
        let decoded = decode_action4(&cands, &view, &pending, &target).unwrap();
        assert_eq!(Some(&decoded), candidate.action.as_ref());
        let again = encode_executed_action4(&cands, &pending, &decoded).unwrap();
        assert_eq!(usize::from(again.single_idx), index);
    }
}

/// The coverage tally (`convert4 --probability-coverage`) counts the menu as
/// a priority decision offering an intrinsic mana ability, certified under
/// the combat-mana contract alone.
#[test]
fn the_coverage_counts_a_priority_menu_with_a_mana_ability() {
    let session = first_main(&["Grizzly Bears"], &["Forest", "Forest", "Mountain"]);
    let (pending, view, cands) = menu(&session);
    let mut tally = super::probability_coverage::ProbabilityCoverage4::default();
    tally.record(&cands, &view, &pending);
    let report = tally.report();
    let one = serde_json::json!({"decisions": 1, "with_mana_ability": 1});
    assert_eq!(report["priority"], one);
    let certified = &report["certified_priority_by_contract"];
    assert_eq!(certified[ProbabilityContract::CombatMana.name()], one);
    assert!(certified[ProbabilityContract::Combat.name()].is_null());
    assert!(certified[ProbabilityContract::Categorical.name()].is_null());
}

/// Either index of an aliased land, drawn and sent, is what the engine
/// records, and the recorded action re-encodes to that index and no other:
/// the replay binds the probability to the index the sampler drew.
#[test]
fn the_record_keeps_the_drawn_index_of_either_alias() {
    let hand: &[&str] = &["Grizzly Bears"];
    let board: &[&str] = &["Forest", "Forest", "Mountain"];
    let (_, _, cands) = menu(&first_main(hand, board));
    for (mana, indexed) in alias_pairs(&cands) {
        for drawn in [mana, indexed] {
            let mut session = first_main(hand, board);
            let (pending, view, cands) = menu(&session);
            let target = TeacherTarget4 {
                single_idx: u16::try_from(drawn).unwrap(),
                ..TeacherTarget4::default()
            };
            let decoded = decode_action4(&cands, &view, &pending, &target).unwrap();
            session.act(P0, decoded.clone()).unwrap();
            let recorded = last_recorded_action(&mut session);
            assert_eq!(recorded, decoded);
            let replayed = encode_executed_action4(&cands, &pending, &recorded).unwrap();
            assert_eq!(usize::from(replayed.single_idx), drawn);
        }
    }
}

/// The same lands while a cost is owed (a payment window, CR 605.3a) stay
/// out under every contract: the payment decoder may move a grouped
/// activation to another copy (`netplay4::policy`), so no index's
/// probability is the recorded answer's. The window is the view's `owed`
/// alone; a cast pays out of the pool, so the menu is the real one with the
/// creature's cost owed.
#[test]
fn a_menu_while_a_cost_is_owed_stays_out_under_every_contract() {
    let session = first_main(&["Grizzly Bears"], &["Forest", "Forest", "Mountain"]);
    let (pending, mut view, cands) = menu(&session);
    assert!(!alias_pairs(&cands).is_empty());
    assert!(certifies_behavior_probability4(
        ProbabilityContract::CombatMana,
        &cands,
        &view,
        &pending
    ));
    view.owed = Some(baylee_core::mana::ManaPayment::Fixed(baylee_core::mana!(
        "{1}{G}"
    )));
    for contract in CONTRACTS {
        assert!(!certifies_behavior_probability4(
            contract, &cands, &view, &pending
        ));
        assert_eq!(
            single_choice_exclusion_under4(contract, &cands, &view, &pending),
            Some(SingleExclusion4::Payment)
        );
    }
}

/// An intrinsic mana entry and an indexed activation that stand for
/// different copies of a land stay out under every contract: only one land,
/// or one group of lands, two ways is kept.
#[test]
fn an_alias_across_different_copies_stays_out() {
    let session = first_main(&["Grizzly Bears"], &["Forest", "Forest", "Mountain"]);
    let (pending, view, mut cands) = menu(&session);
    let (mana, indexed) = alias_pairs(&cands)
        .into_iter()
        .find(|&(mana, _)| cands.candidates[mana].group_object_ids.len() == 2)
        .expect("the Forests' entries");
    let members = cands.candidates[mana].group_object_ids.clone();
    // The indexed entry headed by the other Forest of the group.
    cands.candidates[indexed].action = Some(PlayerAction::ActivateAbility {
        source: members[1],
        ability_index: 0,
    });
    cands.candidates[indexed].group_object_ids = vec![members[1], members[0]];
    assert_eq!(
        single_menu_alias_under4(ProbabilityContract::CombatMana, &cands, &pending)
            .map(|(_, alias)| alias),
        Some(MenuAlias4::ManaShortcut)
    );
    for contract in CONTRACTS {
        assert!(!certifies_behavior_probability4(
            contract, &cands, &view, &pending
        ));
    }
}
