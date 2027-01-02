use super::*;
use baylee_client_core::test_support::{ViewBuilder, target_snapshot, token};
use baylee_core::ids::{DamageSourceRef, PlayerId};
use baylee_engine::choice::{Pending, TargetPrompt};

#[test]
fn historical_target_label_and_confirm_never_use_the_returned_incarnation() {
    let original = token(9, 0, "Original Bears", 2, 2);
    let mut historical = target_snapshot(&original, baylee_view::LogZone::Battlefield);
    historical.is_current = false;
    let source = historical.source;
    let mut view = ViewBuilder::new(2)
        .with_battlefield(0, vec![token(9, 0, "Returned card", 4, 4)])
        .build();
    view.target_objects = vec![historical];
    let label = target_label(
        Lang::De,
        baylee_view::TargetRef::Object(source),
        FaceNames {
            view: Some(&view),
            texts: None,
        },
        None,
    );
    assert!(label.contains("Original Bears") && label.contains("vor dem Zonenwechsel"));
    assert!(!label.contains("Returned"));
    let question = |version| Pending::ChooseTargets {
        player: PlayerId::new(0),
        options: vec![source.object],
        player_options: vec![],
        min: 0,
        max: 1,
        reason: TargetPrompt::Retarget {
            current: baylee_view::TargetRef::Object(DamageSourceRef { version, ..source }),
            index: 0,
            of: 1,
        },
    };
    let old = Interaction::new(question(1), view.seat);
    let fresh = Interaction::new(question(3), view.seat);
    let button = crate::hud::PromptButton {
        action: baylee_client_core::ledge::PromptAction::Confirm,
        decision_id: old.decision_id(),
    };
    assert!(!button.matches_decision_id(fresh.decision_id()));
    view.target_objects.clear();
    assert_eq!(
        target_label(
            Lang::De,
            baylee_view::TargetRef::Object(source),
            FaceNames {
                view: Some(&view),
                texts: None
            },
            None
        ),
        Phrase::PreviousTarget.text(Lang::De)
    );
}

/// Tuktuk Scrapper's "you may destroy target artifact" wants a target
/// before it asks whether to (CR 603.5), and the question says so. Where
/// no target need be named the sentence would be wrong.
#[test]
fn a_may_ability_says_that_it_is_decided_as_it_resolves() {
    use baylee_core::generated::index::TUKTUK_SCRAPPER;
    let artifact = token(30, 1, "Relic", 0, 0);
    let line = baylee_cards::lines::ability_line(TUKTUK_SCRAPPER, 0, 0).expect("printed");
    let mut source = baylee_client_core::test_support::printed(9, 0, "Tuktuk Scrapper", 1);
    source.rules = Some(baylee_view::RulesFace {
        card: TUKTUK_SCRAPPER,
        face: 0,
    });
    let mut view = ViewBuilder::new(2)
        .with_battlefield(1, vec![artifact.clone()])
        .build();
    view.targeting = Some(baylee_view::TargetingContext {
        source,
        text: Some(baylee_view::StackText {
            face: 0,
            line: line.line,
            of: line.of,
        }),
        whole_spell: false,
        second: false,
        batch_count: 1,
        side: None,
    });
    let lines = |min| {
        let question = Pending::ChooseTargets {
            player: PlayerId::new(0),
            options: vec![artifact.id],
            player_options: vec![],
            min,
            max: 1,
            reason: TargetPrompt::Targets,
        };
        target_question(
            &Interaction::new(question, view.seat),
            &view,
            Lang::En,
            &crate::cardtext::CardTexts::default(),
            None,
        )
    };
    let says = |lines: &[String]| {
        lines
            .iter()
            .any(|line| line == Phrase::TargetingDecideLater.text(Lang::En))
    };
    assert!(says(&lines(1)), "{:?}", lines(1));
    assert!(!says(&lines(0)), "{:?}", lines(0));
}
