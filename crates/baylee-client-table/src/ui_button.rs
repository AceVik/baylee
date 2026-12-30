//! Bevy's headless button with the client's UI and picking defaults.
//!
//! `ButtonPlugin` supplies native button behavior; we reconcile transient
//! `Pressed` ownership after its dispatch for cancellation and multiple pointers. Its `Activate` events
//! deliberately do not dispatch domain actions: the client's pointer and
//! keyboard paths already enforce modifiers, modal ownership and rebuilds.

use bevy::ecs::system::SystemParam;
use bevy::picking::events::{PointerClick, PointerPress, PointerState, pointer_events};
use bevy::picking::hover::{HoverMap, Hovered, PickingInteraction, PreviousHoverMap};
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId, PointerInput};
use bevy::prelude::*;
use bevy::ui::{FocusPolicy, InteractionDisabled, Pressed};
use bevy::ui_widgets::Button;

mod help;
mod reach;
mod redrawn;
pub(crate) use help::let_go;
pub use help::{OwnTouch, TOUCH_HOLD, TOUCH_SLOP, TapReads, TouchHelp, held_long};
pub use reach::{REACH, Reachable, Reaches};
pub use redrawn::{Clicked, Deed, forget, know};

/// A UI button, initially released. `Hovered` includes its descendants;
/// `Pressed` is transient native input state, reconciled per pointer and
/// never a required component.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
#[require(Button, Node, FocusPolicy::Block, Hovered)]
pub struct UiButton;

/// A button that floats over others without being in their way: a button under
/// it has the press, and has it alone. Of two buttons that are both hit the
/// last one told would have it, in whatever order Bevy tells them.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct GivesWay;

/// Whether another button than `button` lies under one of `hits` too.
fn another_lies_there(
    button: Entity,
    hits: impl IntoIterator<Item = Entity>,
    parent: impl Fn(Entity) -> Option<Entity>,
    is_button: impl Fn(Entity) -> bool,
) -> bool {
    hits.into_iter().any(|hit| {
        std::iter::successors(Some(hit), |at| parent(*at))
            .find(|at| is_button(*at))
            .is_some_and(|other| other != button)
    })
}

/// Completes native pointer ownership for cancellation, disabling and touch.
pub struct UiButtonPlugin;

impl Plugin for UiButtonPlugin {
    fn build(&self, app: &mut App) {
        help::install(app);
        reach::install(app);
        app.add_message::<ButtonClick>()
            .add_message::<PointerInput>()
            .add_message::<PointerPress>()
            .add_message::<PointerClick>()
            .init_resource::<Holds>()
            .init_resource::<redrawn::Presses>()
            .init_resource::<PointerState>()
            .add_observer(pointer_press)
            .add_observer(pointer_click)
            .add_systems(
                PreUpdate,
                (
                    click_within_a_frame,
                    redrawn::follow,
                    settle_holds,
                    put_out_the_light,
                )
                    .chain()
                    .after(pointer_events)
                    .after(bevy::picking::PickingSystems::Last),
            )
            .add_observer(
                |event: On<Add<InteractionDisabled>>,
                 buttons: Query<Has<Pressed>, With<UiButton>>,
                 mut holds: ResMut<Holds>,
                 mut commands: Commands| {
                    let Ok(pressed) = buttons.get(event.entity) else {
                        return;
                    };
                    holds.0.retain(|hold| hold.button != event.entity);
                    if pressed {
                        commands.entity(event.entity).try_remove::<Pressed>();
                    }
                },
            )
            // Also cover a queued press arriving after the disable in the same
            // dispatch. Settling below only writes markers whose state differs.
            .add_observer(
                |event: On<Add<Pressed>>,
                 disabled: Query<(), (With<UiButton>, With<InteractionDisabled>)>,
                 mut commands: Commands| {
                    if disabled.contains(event.entity) {
                        commands.entity(event.entity).try_remove::<Pressed>();
                    }
                },
            );
    }
}

/// A primary pointer click accepted for the pointer that held this button.
/// This is not Bevy's source-less `Activate`: keyboard actions stay with
/// the existing keymap and focus handlers.
#[derive(Message)]
pub(crate) struct ButtonClick {
    button: Entity,
    pointer: PointerId,
}

/// One native button can be held by more than one pointer. Bevy's single
/// `Pressed` marker does not record ownership, so a different pointer's
/// release must not consume the first one's click.
#[derive(Resource, Default)]
struct Holds(Vec<Hold>);

struct Hold {
    pointer: PointerId,
    source: PointerButton,
    button: Entity,
    hit: Entity,
}

type EnabledButton = (With<UiButton>, Without<InteractionDisabled>);

fn pointer_press(
    event: On<PointerPress>,
    buttons: Query<(), EnabledButton>,
    floating: Query<(), With<GivesWay>>,
    parents: Query<&ChildOf>,
    over: Option<Res<HoverMap>>,
    mut holds: ResMut<Holds>,
) {
    if !buttons.contains(event.entity) {
        return;
    }
    if floating.contains(event.entity)
        && let Some(hits) = over.as_deref().and_then(|map| map.get(&event.pointer.id))
        && another_lies_there(
            event.entity,
            hits.keys().copied(),
            |at| parents.get(at).ok().map(ChildOf::parent),
            |at| buttons.contains(at),
        )
    {
        return;
    }
    // Keep capacity between gestures; the idle path allocates nothing.
    holds
        .0
        .retain(|hold| hold.pointer != event.pointer.id || hold.source != event.button);
    holds.0.push(Hold {
        pointer: event.pointer.id,
        source: event.button,
        button: event.entity,
        hit: event.original_event_target(),
    });
}

fn pointer_click(
    event: On<PointerClick>,
    buttons: Query<(), EnabledButton>,
    holds: Res<Holds>,
    mut clicks: MessageWriter<ButtonClick>,
) {
    if event.button == PointerButton::Primary
        && buttons.contains(event.entity)
        && holds.0.iter().any(|hold| {
            hold.pointer == event.pointer.id
                && hold.source == event.button
                && hold.button == event.entity
        })
    {
        clicks.write(ButtonClick {
            button: event.entity,
            pointer: event.pointer.id,
        });
        // The accepted owner gets one tick. Neither virtual mouse clicks nor
        // cancelled touch drags should make a phone vibrate.
        // PLATFORM(mobile): each system has its own call for it.
        #[cfg(any(target_os = "android", target_os = "ios"))]
        if event.pointer.id.is_touch() {
            // PLATFORM(android, ios): as above.
            #[cfg(target_os = "android")]
            crate::hud::scale::android::selection_feedback();
            #[cfg(target_os = "ios")]
            if let Some(main) = objc2::MainThreadMarker::new() {
                objc2_ui_kit::UISelectionFeedbackGenerator::new(main).selectionChanged();
            }
        }
    }
}

/// Bevy sends a release, and the click it makes, to what the pointer was over
/// the frame before. A pointer that came, went down and came up within one
/// frame was over nothing then, or over a control that has been drawn anew
/// since, and its click was lost: seen on a page drawing slower than the hand
/// is. The control that took the press gets its click here.
fn click_within_a_frame(
    mut inputs: MessageReader<PointerInput>,
    mut presses: MessageReader<PointerPress>,
    followed: Res<redrawn::Presses>,
    mut clicks: ParamSet<(Res<Messages<PointerClick>>, MessageWriter<PointerClick>)>,
    mut commands: Commands,
) {
    // Where each button went down this frame, and those that came up there.
    let mut downs: Vec<(PointerId, PointerButton, Vec2)> = Vec::new();
    let mut whole = Vec::new();
    for input in inputs.read() {
        let (pointer, at) = (input.pointer_id, input.location.position);
        match input.action {
            PointerAction::Press(button) => downs.push((pointer, button, at)),
            PointerAction::Release(button) => {
                let mine = |(id, source, _): &(PointerId, PointerButton, Vec2)| {
                    *id == pointer && *source == button
                };
                if let Some(down) = downs.iter().rposition(mine)
                    && downs.swap_remove(down).2.distance(at) <= TOUCH_SLOP
                {
                    whole.push((pointer, button));
                }
            }
            PointerAction::Cancel => downs.retain(|(id, ..)| *id != pointer),
            _ => {}
        }
    }
    if whole.is_empty() {
        presses.clear();
        return;
    }
    let mut heard = followed.unread(&clicks.p0());
    for press in presses.read() {
        let key = (press.pointer.id, press.button, press.entity);
        if !whole.contains(&(key.0, key.1)) || heard.contains(&key) {
            continue;
        }
        heard.push(key);
        let click = PointerClick {
            entity: press.entity,
            pointer: press.pointer.clone(),
            button: press.button,
            hit: press.hit.clone(),
            duration: std::time::Duration::ZERO,
            count: press.count,
        };
        commands.trigger(click.clone());
        clicks.p1().write(click);
    }
}

/// Runs after the whole native picking dispatch, including its deferred
/// observers. A cancelled pointer has already left the hover map and need
/// not emit `PointerCancel` at all; its authoritative press state still
/// clears. Reconcile only transient markers, never dispatch an action here.
fn settle_holds(
    state: Res<PointerState>,
    mut holds: ResMut<Holds>,
    enabled: Query<(), EnabledButton>,
    entities: Query<()>,
    pressed: Query<Entity, (With<UiButton>, With<Pressed>)>,
    mut commands: Commands,
) {
    if holds.0.is_empty() && pressed.is_empty() {
        return;
    }
    let valid = |hold: &Hold| {
        enabled.contains(hold.button)
            && entities.contains(hold.hit)
            && state
                .get(hold.pointer, hold.source)
                .is_some_and(|state| state.pressing.contains_key(&hold.hit))
    };
    if holds.0.iter().any(|hold| !valid(hold)) {
        holds.0.retain(valid);
    }
    for entity in &pressed {
        if !holds.0.iter().any(|hold| hold.button == entity) {
            commands.entity(entity).try_remove::<Pressed>();
        }
    }
    for (at, hold) in holds.0.iter().enumerate() {
        if !pressed.contains(hold.button)
            && !holds.0[..at]
                .iter()
                .any(|earlier| earlier.button == hold.button)
        {
            commands.entity(hold.button).try_insert(Pressed);
        }
    }
}

/// Puts out what a finger lit that is gone. Bevy takes a touch's pointer away
/// in the frame it lifts, and clears the light only under pointers that are
/// still there, so a button stayed lit until it was drawn anew: plainly seen
/// after a hold, which explains the button and changes nothing on the page.
fn put_out_the_light(
    before: Option<Res<PreviousHoverMap>>,
    now: Option<Res<HoverMap>>,
    mut lit: Query<&mut PickingInteraction>,
) {
    let (Some(before), Some(now)) = (before, now) else {
        return;
    };
    for left in before.values().flat_map(|hits| hits.keys()) {
        if !now.values().any(|hits| hits.contains_key(left))
            && let Ok(mut light) = lit.get_mut(*left)
        {
            light.set_if_neq(PickingInteraction::None);
        }
    }
}

/// Adds the button plugin, once.
pub fn install(app: &mut App) {
    if !app.is_plugin_added::<UiButtonPlugin>() {
        app.add_plugins(UiButtonPlugin);
    }
}

/// Completed primary clicks for one kind of UI action, consumed in Update.
/// Closing a panel here leaves it standing for the entire picking dispatch,
/// so its release cannot also hit a control underneath it.
#[derive(SystemParam)]
pub struct Clicks<'w, 's, T: Deed> {
    events: MessageReader<'w, 's, ButtonClick>,
    actions: Query<'w, 's, &'static T, (With<UiButton>, Without<InteractionDisabled>)>,
    clicked: Clicked<'w, 's>,
    _known: Local<'s, redrawn::Known<T>>,
}

impl<T: Deed> Clicks<'_, '_, T> {
    /// Returns each action once per click. Bevy stops pointer propagation at
    /// the innermost button even when it has a different action type. Touch
    /// uses the same primary-click path without requiring mouse hover. A
    /// panel drawn anew during the press, up to this very frame, takes
    /// nothing from it ([`redrawn`]).
    pub fn read(&mut self) -> Vec<T> {
        self.read_from().into_iter().map(|(_, deed)| deed).collect()
    }

    /// The same, each with the pointer that made it.
    pub fn read_from(&mut self) -> Vec<(PointerId, T)> {
        self.events
            .read()
            .filter_map(|event| {
                let standing = self.actions.get(event.button).ok().cloned();
                let deed = standing.or_else(|| self.clicked.gone(event.button))?;
                Some((event.pointer, deed))
            })
            .collect()
    }
}

#[cfg(any(test, feature = "test-support"))]
pub mod testing;
#[cfg(test)]
mod tests;
