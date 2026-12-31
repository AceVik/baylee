//! The pictures of an open pack: they are read for this pack alone, they
//! give way to the next one, and the card that was taken goes to its place.
use super::desk::{Slot, Spot};
use crate::lobby::LobbyState;
use baylee_core::ids::CardIndex;
use bevy::{
    picking::events::{
        PointerDrag, PointerDragEnd, PointerMove, PointerPress, PointerRelease, PointerScroll,
    },
    prelude::*,
    ui::UiSystems,
};
use std::collections::BTreeMap;

/// A card of the open pack.
#[derive(Component, Clone, Copy)]
pub(super) struct PackCard {
    pub slot: Slot,
    pub card: CardIndex,
}

/// A card of a list that a tap or the keyboard shows large.
#[derive(Component, Clone, Copy)]
pub(super) struct Shown(pub Spot);

/// A row whose large view stands beside it, not where the pointer came in,
/// and leaves the page's foot free.
#[derive(Component)]
pub(crate) struct Beside;

/// The room the pack stands in.
#[derive(Component)]
pub(crate) struct Area;

/// Where the card that was taken goes.
#[derive(Component)]
pub(super) struct LastSlot;

/// A print over a card's text, once it is there.
#[derive(Component)]
pub(super) struct Print(pub String);

/// A row that moves sideways under a finger, a wheel or the arrow keys, and
/// comes to rest on a card. `count` 0 is a table, which rests anywhere.
#[derive(Component)]
pub(super) struct Sideways {
    pub step: f32,
    pub count: usize,
}

/// The card shown large without a pointer over it, and where.
#[derive(Resource, Default)]
pub(crate) struct Pinned(pub Option<(Entity, Vec2)>);

/// The pictures of the pack on the screen. They are the client's largest
/// textures, so none outlives its pack.
#[derive(Resource, Default)]
struct Prints(BTreeMap<String, Handle<Image>>);

/// A taken card on its way to the pool.
#[derive(Component)]
struct Glide {
    from: Rect,
    to: Rect,
    age: f32,
}

/// Seconds the taken card is on its way, and that its place stays marked
/// where nothing may move.
const GLIDE: f32 = 0.3;
const MARKED: f32 = 1.2;
/// How long a finger rests on a card before it is shown large.
const LONG_PRESS: f32 = 0.35;
/// How far that finger may stray meanwhile.
const STRAY: f32 = 10.;

/// Puts a picture that is already here over its text in the frame the card
/// is drawn in: a page redrawn for a choice must not flicker.
pub(super) fn at_once(c: &mut Commands, print: Entity) {
    c.queue(move |world: &mut World| {
        let Some(url) = world.get::<Print>(print).map(|print| print.0.clone()) else {
            return;
        };
        let handle = world
            .get_resource::<Prints>()
            .and_then(|prints| prints.0.get(&url).cloned());
        let here = handle.filter(|handle| {
            world
                .get_resource::<AssetServer>()
                .is_some_and(|assets| assets.is_loaded(handle))
        });
        if let Some(handle) = here
            && let Ok(mut entity) = world.get_entity_mut(print)
        {
            entity.insert(ImageNode::new(handle));
        }
    });
}

fn load(
    mut commands: Commands,
    assets: Option<Res<AssetServer>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    mut prints: ResMut<Prints>,
    shown: Query<(Entity, &Print, Has<ImageNode>)>,
) {
    if shown.is_empty() {
        if !prints.0.is_empty() {
            prints.0.clear();
        }
        return;
    }
    let Some(assets) = assets else { return };
    if settings.is_some_and(|settings| settings.prefer_text_view) {
        return;
    }
    if prints
        .0
        .keys()
        .any(|url| !shown.iter().any(|(_, print, _)| print.0 == *url))
    {
        prints
            .0
            .retain(|url, _| shown.iter().any(|(_, print, _)| print.0 == *url));
    }
    for (entity, print, drawn) in &shown {
        if drawn {
            continue;
        }
        let handle = prints
            .0
            .entry(print.0.clone())
            .or_insert_with(|| assets.load(print.0.clone()));
        if assets.is_loaded(&*handle) {
            commands
                .entity(entity)
                .try_insert(ImageNode::new(handle.clone()));
        }
    }
}

/// Reads how much room the pack has, and has it drawn again where that
/// changed.
fn measure(
    areas: Query<&ComputedNode, With<Area>>,
    places: Query<&super::page::Place>,
    mut state: ResMut<LobbyState>,
) {
    if let Some(place) = places.iter().next() {
        state.bypass_change_detection().draft.single = place.single;
    }
    let Some(node) = areas.iter().next() else {
        return;
    };
    let size = node.size() * node.inverse_scale_factor();
    if size.min_element() <= 1. {
        return;
    }
    let same = state
        .draft
        .area
        .is_some_and(|area| (area - size).abs().max_element() < 1.);
    if !same {
        state.draft.area = Some(size);
    }
}

/// Makes the list of sets longer once its end comes into view.
fn lengthen(
    lists: Query<(&ScrollPosition, &ComputedNode), With<super::keys::Columns>>,
    mut state: ResMut<LobbyState>,
) {
    let Some((at, node)) = lists.iter().next() else {
        return;
    };
    let scale = node.inverse_scale_factor();
    let left = (node.content_size().y - node.size().y) * scale - at.y;
    if node.size().y > 1. && left < node.size().y * scale {
        let total = state.draft.sets(&state).len();
        if total > super::desk::TILES * (state.draft.door.more + 1) {
            state.draft.door.more += 1;
        }
    }
}

fn rect_of(node: &ComputedNode, place: &UiGlobalTransform) -> Rect {
    let scale = node.inverse_scale_factor();
    Rect::from_center_size(place.translation * scale, node.size() * scale)
}

/// The finger that rests on a card.
#[derive(Default)]
struct Resting {
    card: Option<Entity>,
    slot: Option<Slot>,
    age: f32,
    shown: bool,
}

type Spots<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Shown,
        &'static ComputedNode,
        &'static UiGlobalTransform,
    ),
>;

/// Puts a card that was read large down again: a press beside the lists
/// does, and so does a mouse that moves on to another of their cards.
fn put_down(
    mut presses: MessageReader<PointerPress>,
    mut moves: MessageReader<PointerMove>,
    parents: Query<&ChildOf>,
    spots: Query<&Shown>,
    mut state: ResMut<LobbyState>,
) {
    let on = |entity: Entity| {
        std::iter::successors(Some(entity), |e| parents.get(*e).ok().map(ChildOf::parent))
            .find_map(|e| spots.get(e).ok())
            .map(|shown| shown.0)
    };
    let Some(reading) = state.draft.reading else {
        presses.clear();
        moves.clear();
        return;
    };
    let beside = presses.read().any(|press| on(press.entity).is_none());
    let moved_on = moves
        .read()
        .filter(|to| !to.pointer.id.is_touch())
        .any(|to| on(to.entity).is_some_and(|spot| spot != reading));
    if beside || moved_on {
        state.bypass_change_detection().draft.reading = None;
    }
}

/// Shows the card the keyboard or a resting finger asked for.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn pin(
    time: Res<Time>,
    mut presses: MessageReader<PointerPress>,
    mut releases: MessageReader<PointerRelease>,
    mut drags: MessageReader<PointerDrag>,
    parents: Query<&ChildOf>,
    cards: Query<(Entity, &PackCard, &ComputedNode, &UiGlobalTransform)>,
    spots: Spots,
    mut finger: Local<Resting>,
    mut pinned: ResMut<Pinned>,
    mut state: ResMut<LobbyState>,
) {
    for press in presses.read() {
        state.bypass_change_detection().draft.held = false;
        *finger = Resting::default();
        if !press.pointer.id.is_touch() {
            continue;
        }
        let card = std::iter::successors(Some(press.entity), |e| {
            parents.get(*e).ok().map(ChildOf::parent)
        })
        .find_map(|e| cards.get(e).ok());
        if let Some((entity, card, ..)) = card {
            *finger = Resting {
                card: Some(entity),
                slot: Some(card.slot),
                ..default()
            };
        }
    }
    for drag in drags.read() {
        if drag.distance.length() > STRAY && !finger.shown {
            finger.card = None;
            finger.slot = None;
        }
    }
    if releases.read().any(|release| release.pointer.id.is_touch()) {
        *finger = Resting::default();
    }
    if finger.slot.is_some() {
        finger.age += time.delta_secs();
        if finger.age >= LONG_PRESS && !finger.shown {
            finger.shown = true;
            state.bypass_change_detection().draft.held = true;
        }
    }
    let wanted = if finger.shown {
        finger.slot
    } else if state.draft.look {
        state.draft.picking().and_then(|view| {
            Some(Slot {
                round: view.round,
                pick: view.pick,
                index: state.draft.card?,
            })
        })
    } else {
        None
    };
    // The page may have been drawn again since: the card is found by its
    // place in the pack.
    let next = wanted
        .and_then(|slot| cards.iter().find(|(_, card, ..)| card.slot == slot))
        .map(|(entity, _, node, place)| (entity, rect_of(node, place).center()));
    let listed = state.draft.reading.and_then(|spot| {
        let (entity, _, node, place) = spots.iter().find(|(_, shown, ..)| shown.0 == spot)?;
        Some((entity, rect_of(node, place).center()))
    });
    let next = next.or(listed);
    if pinned.0 != next {
        pinned.0 = next;
    }
}

/// Moves a sideways row.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn slide(
    time: Res<Time>,
    hand: Option<Res<crate::lobby::carry::Hand>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    ui: Option<Res<UiScale>>,
    mut drags: MessageReader<PointerDrag>,
    mut ends: MessageReader<PointerDragEnd>,
    mut wheels: MessageReader<PointerScroll>,
    parents: Query<&ChildOf>,
    mut rows: Query<(Entity, &Sideways, &ComputedNode, &mut ScrollPosition)>,
    mut state: ResMut<LobbyState>,
    mut target: Local<Option<f32>>,
    mut chosen: Local<Option<usize>>,
) {
    let Some((row, side, node, mut at)) = rows.iter_mut().next() else {
        drags.clear();
        ends.clear();
        wheels.clear();
        *target = None;
        *chosen = None;
        return;
    };
    let inside = |entity: Entity| {
        std::iter::successors(Some(entity), |e| parents.get(*e).ok().map(ChildOf::parent))
            .any(|e| e == row)
    };
    let scale = node.inverse_scale_factor();
    let view = node.size().x * scale;
    let room = (node.content_size().x - node.size().x).max(0.) * scale;
    let mut x = at.x;
    let mut rest = false;
    if hand.is_some_and(|h| h.active || h.cancelled) {
        drags.clear();
        ends.clear();
        wheels.clear();
        *target = None;
        return;
    }
    for drag in drags.read().filter(|drag| inside(drag.entity)) {
        x -= drag.delta.x / ui.as_deref().map_or(1., |ui| ui.0);
        *target = None;
    }
    for _ in ends.read().filter(|end| inside(end.entity)) {
        rest = true;
    }
    for wheel in wheels.read().filter(|wheel| inside(wheel.entity)) {
        let lines = matches!(wheel.unit, bevy::input::mouse::MouseScrollUnit::Line);
        // A plain wheel moves the pack's only row; the table's belongs to
        // its rows.
        let by = if wheel.x != 0. || side.count == 0 {
            wheel.x
        } else {
            wheel.y
        };
        if lines && side.count > 0 && by != 0. {
            let from = target.unwrap_or(x);
            *target = Some((from - by.signum() * side.step).clamp(0., room));
        } else {
            x -= by * if lines { 32. } else { 1. };
        }
    }
    x = x.clamp(0., room);
    if side.count > 0 {
        if rest {
            *target = Some(((x / side.step).round() * side.step).clamp(0., room));
        }
        // The keyboard's choice is brought into view.
        if *chosen != state.draft.card {
            *chosen = state.draft.card;
            if let Some(card) = *chosen {
                #[allow(clippy::cast_precision_loss)] // cards of one pack
                let left = card as f32 * side.step;
                let from = target.unwrap_or(x);
                if left < from {
                    *target = Some(left);
                } else if left + side.step > from + view {
                    let to = ((left + side.step - view) / side.step).ceil() * side.step;
                    *target = Some(to.clamp(0., room));
                }
            }
        }
        if let Some(to) = *target {
            let still = prefs.is_some_and(|prefs| prefs.all().reduce_motion);
            let near = (to - x).abs() < 0.5;
            if still || near {
                x = to;
                *target = None;
            } else {
                x += (to - x) * (1. - (-18. * time.delta_secs()).exp());
            }
        }
    }
    if (at.x - x).abs() > f32::EPSILON {
        at.x = x;
    }
    state.bypass_change_detection().draft.along = x;
}

type Slots<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static ComputedNode, &'static UiGlobalTransform),
    (With<LastSlot>, Without<Glide>),
>;

/// Sends the card the player took from its place in the pack to the pool.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn glide(
    mut commands: Commands,
    hand: Option<Res<crate::lobby::carry::Hand>>,
    mut carried: Local<bool>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    state: Res<LobbyState>,
    assets: Option<Res<AssetServer>>,
    cards: Query<(&PackCard, &ComputedNode, &UiGlobalTransform), Without<Glide>>,
    slots: Slots,
    mut flying: Query<(Entity, &mut Glide, &mut UiTransform)>,
    mut left: Local<Option<(CardIndex, Rect)>>,
    mut last: Local<usize>,
    mut marked: Local<f32>,
) {
    let delta = time.delta_secs();
    let still = prefs.is_some_and(|prefs| prefs.all().reduce_motion);
    for (entity, mut glide, mut transform) in &mut flying {
        glide.age += delta;
        if still || glide.age >= GLIDE {
            commands.entity(entity).try_despawn();
            continue;
        }
        let t = 1. - (1. - glide.age / GLIDE).powi(3);
        let by = (glide.to.center() - glide.from.center()) * t;
        transform.translation = Val2::px(by.x, by.y);
        transform.scale = Vec2::ONE.lerp(glide.to.size() / glide.from.size(), t);
    }
    let pool = state.draft.view().map_or(0, |view| view.pool.len());
    // A drag already sent its picture to the pool on release. Keep a
    // delayed reply from sending a second picture from the pack.
    if hand.is_some_and(|h| h.dropped == Some(crate::lobby::carry::Target::Pick)) {
        *carried = true;
        *left = None;
    }
    if *carried {
        *last = pool;
        *carried = state.draft.sending();
        return;
    }
    let slot = slots.iter().next();
    if pool == *last + 1
        && let Some(pick) = state.draft.journey.last().filter(|pick| !pick.house)
        && let Some((_, from)) = left.take().filter(|(card, _)| *card == pick.card)
        && let Some((_, node, place)) = slot
        && state.draft.visible(&state)
    {
        let to = rect_of(node, place);
        if still || from.is_empty() || to.width() < 1. {
            *marked = MARKED;
        } else {
            let hover = crate::lobby::preview::hover_of_index(pick.card.get());
            let picture = hover.url.zip(assets).map(|(url, assets)| assets.load(url));
            // Into a button the card goes small; into its place it fits.
            let height = to
                .height()
                .min(to.width() / baylee_client_core::lobby::draft::grid::RATIO);
            let to = Rect::from_center_size(
                to.center(),
                Vec2::new(
                    height * baylee_client_core::lobby::draft::grid::RATIO,
                    height,
                ),
            );
            let mut card = commands.spawn((
                Glide { from, to, age: 0. },
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(from.min.x),
                    top: Val::Px(from.min.y),
                    width: Val::Px(from.width()),
                    height: Val::Px(from.height()),
                    border_radius: BorderRadius::all(Val::Px(8.)),
                    ..default()
                },
                BackgroundColor(crate::shellkit::tokens::CONTROL),
                GlobalZIndex(crate::lobby::preview::PREVIEW_Z - 1),
                Pickable::IGNORE,
            ));
            if let Some(picture) = picture {
                card.insert(ImageNode::new(picture));
            }
        }
    }
    *last = pool;
    if *marked > 0. {
        *marked -= delta;
        if let Some((entity, ..)) = slot {
            if *marked > 0. {
                commands.entity(entity).try_insert(Outline {
                    width: Val::Px(3.),
                    offset: Val::Px(0.),
                    color: crate::shellkit::tokens::SELECTION.with_alpha(1.),
                });
            } else {
                commands.entity(entity).try_remove::<Outline>();
            }
        }
    }
    // Where the chosen card stands now, for the moment it is taken.
    if let Some(chosen) = state.draft.card
        && let Some((card, node, place)) = cards.iter().find(|(card, ..)| card.slot.index == chosen)
        && node.size().x > 0.
    {
        *left = Some((card.card, rect_of(node, place)));
    }
}

pub(super) fn install(app: &mut App) {
    // A test's app has no picking plugin that would bring them.
    app.add_message::<PointerPress>()
        .add_message::<PointerRelease>()
        .add_message::<PointerMove>()
        .init_resource::<Prints>()
        .init_resource::<Pinned>()
        .add_systems(
            Update,
            (
                load,
                put_down,
                pin,
                slide.after(crate::lobby::carry::Carried),
            )
                .chain()
                .before(crate::lobby::shell::ui)
                .run_if(in_state(crate::DuelPhase::Closed)),
        )
        .add_systems(
            PostUpdate,
            (measure, lengthen, glide)
                .chain()
                .after(UiSystems::Layout)
                .run_if(in_state(crate::DuelPhase::Closed)),
        );
}
