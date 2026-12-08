//! What a seat is shown while a storm trigger makes its copies, one new-target
//! question after another (owner's QA 06.12.2026, #25).
//!
//! The client's "keep for all copies" answers the rest of one batch of copy
//! questions by itself, and it may answer nothing else. What tells it that a
//! question belongs to the batch is the view, so the view's half of that is
//! held here, on a real storm: each copy asks about its targets while the
//! trigger is still resolving, with the original spell as the question's
//! source, and each new copy goes on the stack directly above the one before.

use super::*;

fn entry(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("{name} is in the pool")),
        print: PrintRef::new(0),
    }
}

/// One copy question as seat 0 was asked it: the question, the view's
/// targeting source, and the stack's handles bottom first.
struct Asked {
    pending: Pending,
    source: Option<ObjectId>,
    /// The card the question's source names.
    source_rules: Option<RulesFace>,
    stack: Vec<ObjectId>,
    /// What the stack showed, bottom first.
    objects: Vec<baylee_view::PublicObject>,
}

/// Seat 0 casts three Ornithopters and then Brain Freeze at seat 1, and keeps
/// every copy's target. Returns the original Brain Freeze, every question
/// seat 0 was asked from the storm trigger's resolution on, and the question
/// after the last copy's.
fn brain_freeze_after_three_spells() -> (ObjectId, Vec<Asked>, Pending) {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_hand = Some(vec![
        entry("Ornithopter"),
        entry("Ornithopter"),
        entry("Ornithopter"),
        entry("Brain Freeze"),
    ]);
    let mut engine = Engine::new(&preset, Registry).expect("game starts");
    let mut view = settle(&mut engine, None);
    for _ in 0..3 {
        let thopter = view
            .hand
            .iter()
            .find(|c| c.name == "Ornithopter")
            .expect("an Ornithopter in hand")
            .id;
        engine
            .apply(me, PlayerAction::CastSpell { card: thopter })
            .expect("Ornithopter costs nothing");
        view = settle(&mut engine, None);
    }
    let freeze = view
        .hand
        .iter()
        .find(|c| c.name == "Brain Freeze")
        .expect("Brain Freeze in hand")
        .id;
    for source in view
        .battlefield_of(me)
        .filter(|o| o.name == "Island")
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        engine
            .apply(me, PlayerAction::ActivateManaAbility { source })
            .expect("an Island taps for blue");
    }
    engine
        .apply(me, PlayerAction::CastSpell { card: freeze })
        .expect("Brain Freeze's mana is floating");
    // "Target player": asked as a player to choose, or as targets.
    let aim = match engine.pending() {
        Pending::ChoosePlayer { .. } => PlayerAction::ChoosePlayer(them),
        _ => PlayerAction::ChooseTargets {
            objects: Vec::new(),
            players: vec![them],
        },
    };
    engine
        .apply(me, aim)
        .unwrap_or_else(|e| panic!("seat 1 is a legal target: {e:?} at {:?}", engine.pending()));

    let mut asked = Vec::new();
    for _ in 0..40 {
        let pending = engine.pending().clone();
        match &pending {
            Pending::Priority { player, .. } if asked.is_empty() => {
                engine.apply(*player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseTargets {
                player,
                reason: baylee_engine::choice::TargetPrompt::Retarget { .. },
                ..
            } => {
                // As the session sends it (`session::frames`): the view,
                // and the targeting context set on it.
                let view = seen_by(&engine, *player);
                asked.push(Asked {
                    pending: pending.clone(),
                    source: targeting_context(&engine, *player).map(|t| t.source.id),
                    source_rules: targeting_context(&engine, *player).and_then(|t| t.source.rules),
                    stack: view.stack.iter().map(|o| o.id).collect(),
                    objects: view.stack.clone(),
                });
                engine
                    .apply(
                        *player,
                        PlayerAction::ChooseTargets {
                            objects: Vec::new(),
                            players: Vec::new(),
                        },
                    )
                    .expect("keeping the target is an answer");
            }
            _ => return (freeze, asked, pending),
        }
    }
    panic!("the storm never finished: {asked:?}", asked = asked.len());
}

/// Three spells before it, three copies: each asks seat 0 about its one
/// target, every question names the original Brain Freeze as its source,
/// the stack below the copies stays as it was, and each copy lies directly
/// on the one before. After the third the next question is something else
/// (priority), which is where a batch ends.
#[test]
fn a_storm_asks_once_per_copy_from_one_source_with_each_copy_on_the_last() {
    let (freeze, asked, after) = brain_freeze_after_three_spells();
    assert_eq!(asked.len(), 3, "three spells before it: three copies");
    let base = &asked[0].stack[..asked[0].stack.len() - 1];
    for (n, question) in asked.iter().enumerate() {
        assert!(
            matches!(
                question.pending,
                Pending::ChooseTargets {
                    player,
                    min: 0,
                    reason: baylee_engine::choice::TargetPrompt::Retarget { index: 0, of: 1, .. },
                    ..
                } if player == PlayerId::new(0)
            ),
            "copy {n}: {:?}",
            question.pending
        );
        assert_eq!(
            question.source,
            Some(freeze),
            "copy {n}: the question's source is the original spell"
        );
        assert_eq!(
            &question.stack[..base.len()],
            base,
            "copy {n}: nothing below the copies moved"
        );
        assert_eq!(
            question.stack.len(),
            base.len() + n + 1,
            "copy {n}: one more copy on the stack"
        );
        if n > 0 {
            assert_eq!(
                &question.stack[..question.stack.len() - 1],
                asked[n - 1].stack.as_slice(),
                "copy {n} lies directly on copy {}",
                n - 1
            );
        }
    }
    // What the client reads a batch off (`keep_targets::copy_of_its_own_trigger`):
    // every copy a spell on the stack with the original's rules, and under
    // the first of them an ability of the original, its storm trigger.
    let last = &asked[2].objects;
    let original = last
        .iter()
        .find(|o| o.id == freeze)
        .expect("the original is on the stack");
    assert!(original.rules.is_some(), "the original names its card");
    assert_eq!(
        asked[2].source_rules, original.rules,
        "the question's source names the card the copies share"
    );
    for copy in &last[base.len()..] {
        assert_eq!(
            copy.stack_item,
            Some(baylee_view::StackItem::Spell),
            "a copy is a spell"
        );
        assert_eq!(
            copy.rules, original.rules,
            "a copy has the original's rules"
        );
    }
    assert!(
        matches!(
            last[base.len() - 1].stack_item,
            Some(baylee_view::StackItem::Ability { source, .. }) if source == freeze
        ),
        "under the copies, the original's own trigger: {:?}",
        last[base.len() - 1].stack_item
    );
    assert!(
        !matches!(
            after,
            Pending::ChooseTargets {
                reason: baylee_engine::choice::TargetPrompt::Retarget { .. },
                ..
            }
        ),
        "the batch ends: {after:?}"
    );
}
