//! A lobby drag remembers a subject, not a row entity. A list can unmount
//! the row while the pointer scrolls it. Only a release on a live target
//! reaches the same guarded presses as the keyboard and the buttons.
mod action;
mod paint;

use super::{LobbyState, Press, decks::organizer, focusing::TileOf, press};
use crate::{buildui::DeckTab, grasp, hud::UiFonts};
use action::Grip;
use baylee_client_kit::scroll::{self, DragHandle, ListScrolled, WheelScrolls};
use bevy::{
    picking::{
        events::PointerPress,
        pointer::{PointerAction, PointerButton, PointerInput},
    },
    prelude::*,
    ui::{CalculatedClip, UiGlobalTransform},
    window::WindowFocused,
};
use std::time::Duration;

/// A recent addition opens the same reader as a search result, but a drag
/// takes one of the copies counted on the compact rail.
#[derive(Component)]
pub(crate) struct Recent;

#[derive(Clone, Copy, Component, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Body,
    Tab(DeckTab),
    Leader,
    Pool,
    Pick,
    Seat(u8),
    Folder(usize),
}

#[derive(Resource, Default)]
pub(super) struct Hand {
    pub active: bool,
    pub cancelled: bool,
    pub spent: bool,
    release: Option<(Grip, Target)>,
}

impl Hand {
    /// The mailbox or the keyboard can have changed the page between the
    /// pointer pass and the click pass. Recheck even within one frame.
    pub fn take(&mut self, state: &LobbyState, prefs: &crate::prefs::Prefs) -> Vec<Press> {
        let Some((grip, target)) = self.release.take() else {
            return Vec::new();
        };
        if grip.current(state, prefs) {
            return grip.actions(state, target).unwrap_or_default();
        }
        Vec::new()
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
enum Phase {
    #[default]
    Down,
    Lifted,
    Carrying,
    Scrolling,
    Cancelled,
}

struct Motion {
    press: grasp::Press,
    phase: Phase,
}

impl Motion {
    fn step(&mut self, at: Vec2, now: Duration) {
        self.press.goes(at);
        if matches!(self.phase, Phase::Down | Phase::Lifted) {
            self.phase = match self.press.turns(now, grasp::HOLD) {
                grasp::Turn::Waits => Phase::Down,
                grasp::Turn::Rests => Phase::Lifted,
                grasp::Turn::Carries => Phase::Carrying,
                grasp::Turn::Scrolls => Phase::Scrolling,
            };
        }
    }

    fn lifted(&self) -> bool {
        matches!(self.phase, Phase::Lifted | Phase::Carrying)
    }
}

struct Held {
    grip: Grip,
    motion: Motion,
    origin: Entity,
    picture: paint::Picture,
    offset: f32,
}

#[derive(bevy::ecs::system::SystemParam)]
struct Page<'w, 's> {
    state: Res<'w, LobbyState>,
    prefs: Res<'w, crate::prefs::Prefs>,
    parents: Query<'w, 's, &'static ChildOf>,
    presses: Query<'w, 's, &'static Press>,
    tiles: Query<'w, 's, &'static TileOf>,
    recent: Query<'w, 's, (), With<Recent>>,
    disabled: Query<'w, 's, (), With<crate::shellkit::controls::Disabled>>,
    written: Query<'w, 's, &'static press::subject::Subject>,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
    ui: Option<Res<'w, UiScale>>,
    fonts: Option<Res<'w, UiFonts>>,
    targets: Query<
        'w,
        's,
        (
            &'static Target,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            Option<&'static CalculatedClip>,
        ),
    >,
    lists: Query<
        'w,
        's,
        (
            Entity,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static mut ScrollPosition,
        ),
        With<WheelScrolls>,
    >,
    moved: MessageWriter<'w, ListScrolled>,
}

impl Page<'_, '_> {
    fn start(&self, down: &PointerPress, now: Duration) -> Option<Held> {
        if down.button != PointerButton::Primary {
            return None;
        }
        let entity = down.entity;
        let press = if let Some(tile) = std::iter::once(entity)
            .chain(self.parents.iter_ancestors(entity))
            .find_map(|e| self.tiles.get(e).ok())
        {
            organizer::Action::File(tile.0).press()
        } else {
            let button = press::in_lineage_entity(entity, &self.presses, &self.parents)?;
            if self.disabled.contains(button) {
                return None;
            }
            let press = *self.presses.get(button).ok()?;
            if let Ok(subject) = self.written.get(button)
                && press::subject::Subject::of(
                    &self.state,
                    &self.prefs,
                    self.state.as_meant(press)?,
                )
                .as_ref()
                    != Some(subject)
            {
                return None;
            }
            if self.recent.contains(button)
                && let Press::Build(super::BuildPress::Inspect(slot)) = press
            {
                let deck = self.state.lobby.builder();
                let zone = deck.zone();
                let at = deck
                    .entries(zone)
                    .iter()
                    .enumerate()
                    .find(|(i, e)| e.slot == slot && deck.listed(*i, zone) > 0)?
                    .0;
                Press::Build(super::BuildPress::InspectRow(at))
            } else {
                press
            }
        };
        let grip = Grip::new(&self.state, &self.prefs, press)?;
        let press = grasp::Press::new(down.pointer.id, down.pointer.position, false, now);
        Some(Held {
            origin: entity,
            grip,
            motion: Motion {
                press,
                phase: Phase::Down,
            },
            picture: default(),
            offset: 0.,
        })
    }

    fn underneath(&self, grip: &Grip, at: Vec2) -> Option<(Target, Rect)> {
        self.targets
            .iter()
            .filter_map(|(&target, node, transform, clip)| {
                let place = grip.resolve(&self.state, target)?;
                let mut rect = Rect::from_center_size(transform.translation, node.size());
                if let Some(bounds) = clip.and_then(crate::shellkit::clip_bounds) {
                    rect = rect.intersect(bounds);
                }
                let scale = node.inverse_scale_factor();
                let rect = Rect::from_corners(rect.min * scale, rect.max * scale);
                (rect.width() > 0. && rect.height() > 0. && rect.contains(at))
                    .then_some((place, rect))
            })
            .min_by(|(_, a), (_, b)| a.width().total_cmp(&b.width()))
    }

    fn scroll(&mut self, at: Vec2, dt: f32) {
        for (list, node, transform, mut pos) in &mut self.lists {
            let rect = super::preview::drawn(node, transform);
            if !rect.contains(at) {
                continue;
            }
            let by = grasp::edge_scroll(at.y - rect.min.y, rect.height(), dt);
            let y = scroll::scrolled(
                pos.y,
                by,
                node.size().y,
                node.content_size().y,
                node.inverse_scale_factor(),
            );
            if (y - pos.y).abs() > f32::EPSILON {
                pos.y = y;
                self.moved.write(ListScrolled { list, y });
                break;
            }
        }
    }
}

impl Held {
    fn finish(mut self, commands: &mut Commands) {
        commands.entity(self.origin).try_remove::<DragHandle>();
        self.picture.clear(commands);
    }

    fn show(
        &mut self,
        page: &mut Page,
        commands: &mut Commands,
        dt: f32,
        up: bool,
    ) -> Option<Target> {
        let scale = page.ui.as_deref().map_or(1., |s| s.0);
        let Ok(window) = page.windows.single() else {
            return None;
        };
        let size = window.resolution.size() / scale;
        let at = self.motion.press.at / scale;
        let from = self.motion.press.from / scale;
        let strip = paint::strip(
            &self.grip,
            size,
            from,
            at,
            if up { 0. } else { dt },
            &mut self.offset,
        );
        let over = strip.iter().copied().find(|(_, rect)| rect.contains(at));
        let target = over.or_else(|| page.underneath(&self.grip, at));
        if up {
            return target.map(|(place, _)| place);
        }
        if over.is_none() {
            page.scroll(at, dt);
        }
        if let Some(fonts) = page.fonts.as_deref() {
            let reason = target.and_then(|(place, _)| self.grip.actions(&page.state, place).err());
            self.picture.show(
                commands,
                fonts,
                &self.grip,
                page.state.lobby.lang(),
                size,
                at,
                strip,
                target,
                reason,
            );
        }
        None
    }
}

#[allow(clippy::too_many_arguments)]
fn carry(
    mut commands: Commands,
    mut downs: MessageReader<PointerPress>,
    mut inputs: MessageReader<PointerInput>,
    mut focus: MessageReader<WindowFocused>,
    pointers: grasp::Pointers,
    mut keys: Option<ResMut<ButtonInput<KeyCode>>>,
    time: Res<Time<Real>>,
    mut page: Page,
    mut held: Local<Option<Held>>,
    mut hand: ResMut<Hand>,
) {
    hand.active = false;
    hand.cancelled = false;
    hand.spent = false;
    hand.release = None;
    let now = time.elapsed();
    let left = focus.read().any(|change| !change.focused);
    for down in downs.read() {
        if let Some(old) = held.as_mut() {
            if old.motion.press.pointer != down.pointer.id {
                old.motion.phase = Phase::Cancelled;
                continue;
            }
            if let Some(old) = held.take() {
                old.finish(&mut commands);
            }
        }
        *held = page.start(down, now);
    }
    let Some(mut item) = held.take() else {
        inputs.clear();
        return;
    };
    let motion = &mut item.motion;
    let pointer = motion.press.pointer;
    let mut up = false;
    for input in inputs.read().filter(|i| i.pointer_id == pointer) {
        match input.action {
            PointerAction::Cancel => {
                motion.phase = Phase::Cancelled;
                up = true;
            }
            PointerAction::Move { .. } | PointerAction::Release(PointerButton::Primary) => {
                motion.step(input.location.position, now);
                up = matches!(input.action, PointerAction::Release(_));
            }
            _ => {}
        }
        if up {
            break;
        }
    }
    motion.step(motion.press.at, now);
    let cancel = keys
        .as_mut()
        .is_some_and(|k| k.clear_just_pressed(KeyCode::Escape));
    if cancel
        || left
        || pointers.disturbs(pointer)
        || ((up || page.state.is_changed() || page.prefs.is_changed())
            && !item.grip.current(&page.state, &page.prefs))
    {
        motion.phase = Phase::Cancelled;
    }
    hand.cancelled = motion.phase == Phase::Cancelled;
    hand.spent = matches!(
        motion.phase,
        Phase::Carrying | Phase::Scrolling | Phase::Cancelled
    );
    if motion.lifted() && (!up || motion.phase == Phase::Carrying) {
        hand.active = true;
        commands.entity(item.origin).try_insert(DragHandle);
        if let Some(target) = item.show(&mut page, &mut commands, time.delta_secs(), up) {
            commands.entity(item.origin).try_remove::<DragHandle>();
            item.picture.clear(&mut commands);
            hand.release = Some((item.grip, target));
            return;
        }
    } else {
        item.picture.clear(&mut commands);
    }
    if up || left {
        item.finish(&mut commands);
    } else {
        *held = Some(item);
    }
}

#[derive(Debug, Clone, Copy, SystemSet, PartialEq, Eq, Hash)]
pub(super) struct Carried;

/// The carried label already explains the destination. A seat map's own
/// hover help would cover the players while the host is choosing a place.
fn quiet_tips(
    hand: Res<Hand>,
    mut tips: Query<&mut Visibility, With<crate::shellkit::controls::FloatingTooltip>>,
) {
    if hand.active {
        for mut tip in &mut tips {
            tip.set_if_neq(Visibility::Hidden);
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Hand>()
        .add_message::<WindowFocused>()
        .add_systems(
            Update,
            quiet_tips
                .after(Carried)
                .after(crate::shellkit::controls::show_tooltips),
        )
        .add_systems(
            Update,
            carry
                .in_set(Carried)
                .before(super::keyboard::keyboard)
                .before(super::home::Measured)
                .before(super::clicks::clicks)
                .before(super::preview::hovers)
                .before(scroll::scroll_lists),
        );
}
