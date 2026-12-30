//! A press on the dialog is a press, wherever in it the dialog is drawn
//! anew: real pointer dispatch, then the systems a click reaches.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::super::*;
use crate::ui_button::testing;
use baylee_client_core::test_support::{ViewBuilder, printed};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::Pending;
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId};

const DOWN: PointerAction = PointerAction::Press(PointerButton::Primary);
const UP: PointerAction = PointerAction::Release(PointerButton::Primary);

fn card(slot: u32) -> ObjectId {
    ObjectId::new(slot, 0)
}

/// Which of two cards of the graveyard, asked in the dialog.
fn asked() -> crate::Duel {
    let mut duel = crate::Duel::default();
    let pile = [1, 2].map(|slot| printed(slot, 0, "Forest", 3)).to_vec();
    duel.receive_view(ViewBuilder::new(2).with_graveyard(0, pile).build());
    ask(&mut duel, 1);
    duel
}

fn ask(duel: &mut crate::Duel, max: u8) {
    duel.receive_question(
        Pending::ChooseCards {
            player: PlayerId::new(0),
            options: vec![card(1), card(2)],
            min: 1,
            max,
            prompt: baylee_engine::choice::ChoicePrompt::SearchLibrary,
            total: None,
        },
        None,
    );
}

/// The dialog with a row of its list, as the redraw makes it.
fn draw(app: &mut App) -> (Entity, Entity) {
    let world = app.world_mut();
    let old: Vec<_> = world
        .query_filtered::<Entity, With<TrayPanel>>()
        .iter(world)
        .collect();
    for panel in old {
        world.entity_mut(panel).despawn();
    }
    let row = world.spawn((UiButton, TrayCard { object: card(1) })).id();
    let panel = world.spawn(TrayPanel).add_child(row).id();
    (panel, row)
}

fn app() -> App {
    let mut app = crate::input::tests::pointer_app(asked());
    testing::install(&mut app);
    presses::install(&mut app);
    app
}

fn chosen(app: &App) -> usize {
    let asked = app.world().resource::<crate::Duel>().interaction.as_ref();
    asked.expect("a question stands").selected().count()
}

fn aside(app: &App) -> bool {
    app.world().resource::<crate::Duel>().question_is_aside()
}

/// The search box gives the keyboard up on the first press, which draws the
/// dialog anew under the button that is still down.
#[test]
fn the_first_press_takes_a_card_though_the_dialog_was_drawn_anew() {
    for id in [PointerId::Mouse, PointerId::Touch(1)] {
        let mut app = app();
        let (_, row) = draw(&mut app);
        testing::frame(&mut app, id, Some(row), &[DOWN]);
        let (_, row) = draw(&mut app);
        testing::frame(&mut app, id, Some(row), &[]);
        testing::frame(&mut app, id, Some(row), &[UP]);
        assert_eq!(chosen(&app), 1, "{id:?}");
        assert!(!aside(&app), "{id:?}");
        testing::frame(&mut app, id, Some(row), &[]);
        assert_eq!(chosen(&app), 1, "{id:?}: once");
    }
}

/// Bevy's own click of a press and a release one frame apart arrives on the
/// row that is gone. It is no click beside the dialog.
#[test]
fn a_click_on_a_row_that_is_gone_does_not_put_the_dialog_aside() {
    let mut app = app();
    let (_, row) = draw(&mut app);
    testing::frame(&mut app, PointerId::Mouse, Some(row), &[DOWN]);
    let (_, new) = draw(&mut app);
    testing::frame(&mut app, PointerId::Mouse, Some(new), &[UP]);
    assert!(!aside(&app));
    assert_eq!(chosen(&app), 1);
}

/// A press beside it still does.
#[test]
fn a_press_beside_the_dialog_puts_it_aside() {
    let mut app = app();
    draw(&mut app);
    let felt = app.world_mut().spawn_empty().id();
    testing::frame(&mut app, PointerId::Mouse, Some(felt), &[DOWN]);
    testing::frame(&mut app, PointerId::Mouse, Some(felt), &[UP]);
    assert!(aside(&app));
}

/// The next question may offer the same card. A press that began on the last
/// one says nothing to it.
#[test]
fn a_press_held_into_the_next_question_answers_nothing() {
    let mut app = app();
    let (panel, row) = draw(&mut app);
    testing::frame(&mut app, PointerId::Mouse, Some(row), &[DOWN]);
    let before = app.world().resource::<crate::Duel>().aside.question;
    ask(&mut app.world_mut().resource_mut::<crate::Duel>(), 2);
    let after = app.world().resource::<crate::Duel>().aside.question;
    assert_ne!(before, after, "another question has another number");
    presses::forget(&mut app.world_mut().commands(), [panel].into_iter());
    app.world_mut().flush();
    let (_, row) = draw(&mut app);
    testing::frame(&mut app, PointerId::Mouse, Some(row), &[]);
    testing::frame(&mut app, PointerId::Mouse, Some(row), &[UP]);
    assert_eq!(chosen(&app), 0);
    assert!(!aside(&app));
}
