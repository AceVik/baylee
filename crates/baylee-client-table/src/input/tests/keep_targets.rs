//! "Keep all remaining" on a copy's new-target questions (report 10): the press on the shelf's button, and the driver that answers for it.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::hud::PromptButton;
use baylee_client_core::ledge::PromptAction;
use baylee_core::ids::{DamageSourceRef, TargetRef};
use baylee_engine::choice::{PlayerAction, TargetPrompt};

/// Seat 0 asked about target `index` of `of` of a copy, `min` as the engine
/// sets it.
fn asked(min: u32, index: u32, of: u32) -> crate::Duel {
    let view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    let me = view.seat;
    let pending = Pending::ChooseTargets {
        player: me,
        options: vec![obj(9)],
        player_options: vec![],
        min,
        max: 1,
        reason: TargetPrompt::Retarget {
            current: TargetRef::Object(DamageSourceRef {
                object: obj(9),
                version: 1,
            }),
            index,
            of,
        },
    };
    crate::Duel {
        view: Some(view),
        interaction: Some(Interaction::new(pending, me)),
        ..crate::Duel::default()
    }
}

/// The pointer, then the autopilot that submits a standing instruction's
/// answer, with a "keep all remaining" button to press.
fn app_with_the_button(duel: crate::Duel) -> (bevy::app::App, bevy::prelude::Entity) {
    use bevy::prelude::*;
    let mut app = pointer_app(duel);
    app.add_systems(Update, crate::run_autopilot.after(crate::input::pointer));
    let button = app
        .world_mut()
        .spawn(PromptButton {
            decision_id: None,
            action: PromptAction::KeepTargets,
        })
        .id();
    (app, button)
}

fn keep() -> PlayerAction {
    PlayerAction::ChooseTargets {
        objects: Vec::new(),
        players: Vec::new(),
    }
}

/// The press only approves the run; the driver then sends the empty answer
/// the engine's question offers, once, and the approval stays for the
/// questions after it.
#[test]
fn pressing_keep_all_answers_this_question_empty_and_holds_the_run() {
    let (mut app, button) = app_with_the_button(asked(0, 0, 3));
    click(&mut app, button);
    let duel = app.world().resource::<crate::Duel>();
    assert_eq!(
        duel.outbox(),
        [keep()],
        "the press sent no empty ChooseTargets answer"
    );
    assert!(
        duel.keep_targets.is_some(),
        "the run was dropped after its first answer"
    );
    app.world_mut().resource_mut::<crate::Duel>().take_outbox();
    app.update();
    assert!(
        app.world().resource::<crate::Duel>().outbox().is_empty(),
        "the same question was answered a second time"
    );
}

/// The next question of the run is answered with no press at all, and a
/// question that must be changed is left for the player.
#[test]
fn the_run_answers_the_next_question_and_leaves_a_must_change_one() {
    let (mut app, button) = app_with_the_button(asked(0, 0, 3));
    click(&mut app, button);
    let next = |app: &mut bevy::app::App, duel: crate::Duel| {
        let mut world_duel = app.world_mut().resource_mut::<crate::Duel>();
        let view = duel.view.clone().expect("a view");
        let pending = duel
            .interaction
            .as_ref()
            .expect("a question")
            .pending()
            .clone();
        world_duel.take_outbox();
        world_duel.receive_view(view);
        world_duel.receive_choice(pending);
        app.update();
        app.world_mut().resource_mut::<crate::Duel>().take_outbox()
    };
    let mut second = asked(0, 1, 3);
    second.view.as_mut().expect("a view").seq = 2;
    assert_eq!(next(&mut app, second), [keep()], "target 2 of 3 kept");
    let mut third = asked(1, 2, 3);
    third.view.as_mut().expect("a view").seq = 3;
    assert!(
        next(&mut app, third).is_empty(),
        "a question that must be changed was answered for the player"
    );
}

/// On the last target there is nothing to keep ahead; a press (a stale
/// button) approves nothing and sends nothing.
#[test]
fn pressing_keep_all_on_the_last_target_approves_nothing() {
    let (mut app, button) = app_with_the_button(asked(0, 2, 3));
    click(&mut app, button);
    let duel = app.world().resource::<crate::Duel>();
    assert!(
        duel.keep_targets.is_none(),
        "a run began on the last target"
    );
    assert!(duel.outbox().is_empty(), "sent: {:?}", duel.outbox());
}

/// Seat 0 asked about the only target of the `n`th copy (from 1) of a
/// storm: Brain Freeze #10, its storm trigger #11, the copies #12 on, at
/// view `seq`.
fn storm_asked(n: u32, seq: u64) -> crate::Duel {
    use baylee_client_core::test_support::token;
    use baylee_view::StackItem;
    let freeze = |slot| {
        let mut spell = token(slot, 0, "Brain Freeze", 0, 0);
        spell.rules = Some(baylee_view::RulesFace {
            card: baylee_core::ids::CardIndex::new(77),
            face: 0,
        });
        spell.stack_item = Some(StackItem::Spell);
        spell
    };
    let mut trigger = token(11, 0, "Brain Freeze", 0, 0);
    trigger.stack_item = Some(StackItem::Ability {
        source: obj(10),
        ability: None,
        text: None,
        rules: None,
        token: None,
    });
    let mut duel = asked(0, 0, 1);
    let view = duel.view.as_mut().expect("a view");
    view.seq = seq;
    view.stack = vec![freeze(10), trigger];
    view.stack.extend((0..n).map(|k| freeze(12 + k)));
    view.targeting = Some(baylee_view::TargetingContext {
        source: freeze(10),
        text: None,
        whole_spell: true,
        second: false,
        batch_count: 0,
        side: None,
    });
    duel
}

/// The next question arrives, as the host would send it, and the driver
/// runs: what it sent.
fn arrives(app: &mut bevy::app::App, duel: crate::Duel) -> Vec<PlayerAction> {
    let mut world_duel = app.world_mut().resource_mut::<crate::Duel>();
    let view = duel.view.clone().expect("a view");
    let pending = duel
        .interaction
        .as_ref()
        .expect("a question")
        .pending()
        .clone();
    world_duel.take_outbox();
    world_duel.receive_view(view);
    world_duel.receive_choice(pending);
    app.update();
    app.world_mut().resource_mut::<crate::Duel>().take_outbox()
}

/// #25: "keep for all copies" on a storm's first copy keeps it, then keeps
/// every copy after it with no press at all, once each; the priority round
/// after the last copy ends the batch.
#[test]
fn keep_for_all_copies_keeps_every_copy_of_the_storm_and_ends_with_it() {
    use bevy::prelude::*;
    let mut app = pointer_app(storm_asked(1, 1));
    app.add_systems(Update, crate::run_autopilot.after(crate::input::pointer));
    let button = app
        .world_mut()
        .spawn(PromptButton {
            decision_id: None,
            action: PromptAction::KeepCopies,
        })
        .id();
    click(&mut app, button);
    {
        let duel = app.world().resource::<crate::Duel>();
        assert_eq!(duel.outbox(), [keep()], "the first copy is kept");
        assert!(
            duel.keep_targets
                .as_ref()
                .is_some_and(baylee_client_core::keep_targets::KeepTargets::is_batch),
            "the batch is held for the copies after it"
        );
    }
    assert_eq!(arrives(&mut app, storm_asked(2, 2)), [keep()], "copy 2");
    assert_eq!(arrives(&mut app, storm_asked(3, 3)), [keep()], "copy 3");
    let mut priority = storm_asked(3, 4);
    let me = priority.view.as_ref().expect("a view").seat;
    priority.interaction = Some(baylee_client_core::interaction::Interaction::new(
        Pending::Priority {
            player: me,
            legal: Box::default(),
        },
        me,
    ));
    let sent = arrives(&mut app, priority);
    assert!(
        !sent.contains(&keep()),
        "a priority round is not a copy's question: {sent:?}"
    );
    assert!(
        app.world().resource::<crate::Duel>().keep_targets.is_none(),
        "the batch ended with the storm"
    );
}

/// The player choosing a target themselves undoes the batch: the copy
/// after it is asked again.
#[test]
fn choosing_a_target_undoes_keep_for_all_copies() {
    use bevy::prelude::*;
    let mut app = pointer_app(storm_asked(1, 1));
    app.add_systems(Update, crate::run_autopilot.after(crate::input::pointer));
    let button = app
        .world_mut()
        .spawn(PromptButton {
            decision_id: None,
            action: PromptAction::KeepCopies,
        })
        .id();
    click(&mut app, button);
    app.world_mut().resource_mut::<crate::Duel>().take_outbox();
    // The second copy must change (min 1): it waits, and the player picks.
    let mut must = storm_asked(2, 2);
    must.interaction = Some(baylee_client_core::interaction::Interaction::new(
        Pending::ChooseTargets {
            player: must.view.as_ref().expect("a view").seat,
            options: vec![obj(9)],
            player_options: vec![],
            min: 1,
            max: 1,
            reason: TargetPrompt::Retarget {
                current: TargetRef::Object(DamageSourceRef {
                    object: obj(9),
                    version: 1,
                }),
                index: 0,
                of: 1,
            },
        },
        must.view.as_ref().expect("a view").seat,
    ));
    assert!(
        arrives(&mut app, must).is_empty(),
        "a copy that must change is the player's"
    );
    {
        let mut duel = app.world_mut().resource_mut::<crate::Duel>();
        let picked = duel
            .interaction
            .as_mut()
            .expect("the question")
            .toggle(obj(9));
        assert_eq!(
            picked,
            baylee_client_core::interaction::SelectionOutcome::Added
        );
    }
    app.update();
    assert!(
        app.world().resource::<crate::Duel>().keep_targets.is_none(),
        "the player chose a target: the batch is undone"
    );
    assert!(
        arrives(&mut app, storm_asked(3, 3)).is_empty(),
        "the next copy is asked of the player again"
    );
}

/// A copy another spell makes (no trigger of the copied spell under it)
/// offers no batch, and a press approves nothing.
#[test]
fn keep_for_all_copies_on_a_copy_with_no_batch_approves_nothing() {
    use bevy::prelude::*;
    let mut app = pointer_app(asked(0, 0, 1));
    app.add_systems(Update, crate::run_autopilot.after(crate::input::pointer));
    let button = app
        .world_mut()
        .spawn(PromptButton {
            decision_id: None,
            action: PromptAction::KeepCopies,
        })
        .id();
    click(&mut app, button);
    let duel = app.world().resource::<crate::Duel>();
    assert!(duel.keep_targets.is_none(), "a batch began with no copies");
    assert!(duel.outbox().is_empty(), "sent: {:?}", duel.outbox());
}
