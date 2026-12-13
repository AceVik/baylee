use super::*;
use crate::test_support::{ViewBuilder, token};
use baylee_core::{generated::index, ids::CardIndex};
use baylee_view::RulesFace;

fn offer(card: CardIndex) -> (PlayerView, Interaction, Target) {
    let mut view = ViewBuilder::new(2)
        .with_battlefield(1, [token(1, 1, "Cat", 2, 4)])
        .build();
    let mut source = token(2, 0, "source", 1, 1);
    source.rules = Some(RulesFace { card, face: 0 });
    view.targeting = Some(TargetingContext {
        source,
        whole_spell: true,
        text: None,
        second: false,
        batch_count: 1,
        side: None,
    });
    let id = view.battlefield[0].id;
    let i = Interaction::new(
        Pending::ChooseTargets {
            player: view.seat,
            options: vec![id],
            player_options: vec![view.seat],
            min: 1,
            max: 1,
            reason: TargetPrompt::Targets,
        },
        view.seat,
    );
    (view, i, Target::Object(id))
}

#[test]
fn growth_is_measured_from_current_values_and_does_not_make_a_pick() {
    let (view, i, target) = offer(index::GIANT_GROWTH);
    assert_eq!(
        Impact::read(&view, &i, target),
        Some(Impact::Stats {
            before: (2, 4),
            after: (5, 7),
            granted: 0,
            lethal: false,
        })
    );
    assert_eq!(i.pick_count(), 0);
    assert_eq!(view.battlefield[0].power, Some(2));
}

#[test]
fn an_activated_ability_requires_the_right_public_face_and_sentence() {
    let (mut view, i, target) = offer(index::PRODIGAL_SORCERER);
    let context = view.targeting.as_mut().expect("offer");
    context.whole_spell = false;
    context.text = Some(baylee_view::StackText {
        face: 0,
        line: 0,
        of: 1,
    });
    assert_eq!(
        Impact::read(&view, &i, target),
        Some(Impact::Damage {
            amount: 1,
            before: 4,
            after: 3,
            lethal: false,
        })
    );
    for (face, line, of) in [(1, 0, 1), (0, 1, 1), (0, 0, 2)] {
        view.targeting.as_mut().expect("offer").text =
            Some(baylee_view::StackText { face, line, of });
        assert_eq!(Impact::read(&view, &i, target), Some(Impact::Unknown));
    }
}

#[test]
fn a_bolt_accounts_for_existing_damage_and_different_target_kinds() {
    let (mut view, i, target) = offer(index::LIGHTNING_BOLT);
    assert_eq!(
        Impact::read(&view, &i, Target::Player(view.seat)),
        Some(Impact::Damage {
            amount: 3,
            before: 40,
            after: 37,
            lethal: false
        })
    );
    view.battlefield[0].damage = 1;
    assert_eq!(
        Impact::read(&view, &i, target),
        Some(Impact::Damage {
            amount: 3,
            before: 3,
            after: 0,
            lethal: true
        })
    );
    view.battlefield[0].keywords = K::INDESTRUCTIBLE.bits();
    assert!(!Impact::read(&view, &i, target).expect("damage").lethal());
}

#[test]
fn indestructible_does_not_prevent_exile_or_return() {
    let (mut view, i, target) = offer(index::TERROR);
    assert_eq!(Impact::read(&view, &i, target), Some(Impact::Destroy));
    view.battlefield[0].keywords = K::INDESTRUCTIBLE.bits();
    assert_eq!(Impact::read(&view, &i, target), Some(Impact::Protected));
    for (card, impact) in [
        (index::SWORDS_TO_PLOWSHARES, Impact::Exile(Some(2))),
        (index::UNSUMMON, Impact::Return),
    ] {
        view.targeting.as_mut().expect("offer").source.rules = Some(RulesFace { card, face: 0 });
        assert_eq!(Impact::read(&view, &i, target), Some(impact));
    }
}

#[test]
fn hidden_missing_and_unrelated_sources_and_targets_never_supply_predictions() {
    let (mut view, i, target) = offer(index::GIANT_GROWTH);
    let source = view.targeting.as_ref().expect("offer").source.id;
    assert_eq!(Impact::read(&view, &i, Target::Object(source)), None);
    view.targeting.as_mut().expect("offer").second = true;
    assert_eq!(Impact::read(&view, &i, target), Some(Impact::Unknown));
    let context = view.targeting.as_mut().expect("offer");
    context.second = false;
    context.source.rules = None;
    assert_eq!(Impact::read(&view, &i, target), Some(Impact::Unknown));
    view.targeting = None;
    assert_eq!(Impact::read(&view, &i, target), None);
}
