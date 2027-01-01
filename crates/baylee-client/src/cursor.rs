//! The pointer's shape over the whole client (owner, 09.10.2026): a hand over
//! everything a click acts on, a text bar over a field, an open hand over
//! what can be carried and a closed one while it is, the arrow everywhere
//! else. Its words are `shellkit::pointer`'s; this system stands above the
//! table and the lobby because it knows the buttons of both.
//!
//! One system for the whole client, reading bevy's [`HoverMap`] for the
//! mouse: the shape is decided by what lies under the pointer and every
//! ancestor of it, so a control is a hand wherever its label, icon or padding
//! is hovered. What counts as acting on a click is what the client already
//! marks: a lobby [`Press`], a kit hit area ([`Role::Hit`]), anything that
//! answers the pointer with a [`Feel`], the table's buttons, a slider's
//! track, and [`Clickable`] for the rest (a playable card in the hand). A
//! control drawn but off ([`Disabled`]) keeps the arrow: it says why, it
//! does nothing.
//!
//! What tells more when it is pointed at is a hand as well, with or without a
//! click (owner, 01.01.2027): a person's name, a card's, anything with a
//! tooltip ([`Tells`]), and every card on the felt, which the pointer lights
//! and shows large.
//!
//! The window's [`CursorIcon`] is written only when the shape changes, so a
//! still pointer writes nothing (`rest_tests`).

use crate::ui_button::UiButton;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use bevy::window::{CursorIcon, PrimaryWindow};

use crate::ambience::Feel;
use crate::lobby::LobbyState;
use crate::shellkit::controls::{Disabled, Slider};
use crate::shellkit::pointer::{Clickable, Grabbable, Pullable, Shape, Writable};
use crate::shellkit::role::Role;
use crate::social::drawer::DrawerPress;
use crate::softkeys::{Place, SoftKeyboard};

/// What a node is to the pointer, read off its components.
#[derive(bevy::ecs::query::QueryData)]
pub(crate) struct Marks {
    role: Option<&'static Role>,
    off: Has<Disabled>,
    press: Option<&'static crate::lobby::Press>,
    feel: Has<Feel>,
    clickable: Has<Clickable>,
    writable: Has<Writable>,
    drawer: Option<&'static DrawerPress>,
    row: Option<&'static crate::filterui::FilterAct>,
    grabbable: Has<Grabbable>,
    pullable: Option<&'static Pullable>,
    tells: Tells,
    slider: Has<Slider>,
    button: Has<UiButton>,
    brand: Has<crate::shellkit::header::BrandMark>,
    update: Has<crate::update::UpdateButton>,
}

/// What shows something of its own while the pointer rests on it.
#[derive(bevy::ecs::query::QueryData)]
pub(crate) struct Tells {
    person: Has<crate::lobby::ranked_profile::table::Preview>,
    card: Has<crate::social::rows::ChatCardLink>,
    printing: Has<crate::lobby::preview::HoverCard>,
    sentence: Has<crate::lobby::HoverHint>,
    hint: Has<crate::hud::Hint>,
}

impl TellsItem<'_, '_> {
    fn any(&self) -> bool {
        self.person || self.card || self.printing || self.sentence || self.hint
    }
}

/// The zone dialog's, and the bar it waits as.
type DialogButtons = Or<(
    With<crate::hud::TrayTab>,
    With<crate::hud::tray::TrayPile>,
    With<crate::hud::TrayMinimise>,
    With<crate::hud::TrayMaximise>,
    With<crate::hud::WaitingBar>,
    With<crate::hud::TraySort>,
    With<crate::hud::TrayView>,
    With<crate::hud::TrayGear>,
    With<crate::hud::TrayFilter>,
    With<crate::hud::tray::TrayTaken>,
    With<crate::hud::tray::TrayAll>,
    With<crate::hud::tray::TrayUndo>,
    With<crate::hud::tray::TrayNoneBack>,
)>;

/// The table's own buttons, which answer through their own components.
pub(crate) type TableButtons = Or<(
    With<crate::hud::MenuButton>,
    With<crate::hud::PromptButton>,
    With<crate::hud::AbilityButton>,
    With<crate::hud::ChoiceButton>,
    With<crate::hud::PlayerTab>,
    DialogButtons,
    With<crate::filterui::FilterAct>,
    With<crate::report::DeskPress>,
)>;

impl MarksItem<'_, '_> {
    /// Whether it is the field with the caret, as far as somebody has to be told:
    /// the lobby's forms have several, and Enter leads from one to the next; the
    /// chat's question is opened by a menu or a button, and no finger was on it.
    fn has_the_caret(&self, served: Option<Place>, lobby: Option<&LobbyState>) -> bool {
        use crate::lobby::{BuildPress, Press, SharedPress};
        if served == Some(Place::ChatEntry) {
            return self.drawer == Some(&DrawerPress::Entry);
        }
        lobby.is_some_and(|state| match self.press {
            Some(Press::Shared(SharedPress::Focus(field))) => *field == state.lobby.focus(),
            Some(Press::Build(BuildPress::FocusBuild(field))) => {
                *field == state.lobby.builder().focus()
            }
            _ => false,
        })
    }

    /// What this node alone says the pointer is over, if anything.
    fn shape(&self) -> Option<Shape> {
        if self.off {
            return Some(Shape::Arrow);
        }
        if self.writable
            || matches!(self.role, Some(Role::Field))
            || matches!(
                self.press,
                Some(
                    crate::lobby::Press::Shared(crate::lobby::SharedPress::Focus(_))
                        | crate::lobby::Press::Build(crate::lobby::BuildPress::FocusBuild(_))
                )
            )
            || self
                .row
                .is_some_and(|act| matches!(act.0, baylee_client_core::filterdialog::Act::Edit(_)))
        {
            return Some(Shape::Text);
        }
        if matches!(
            self.press,
            Some(crate::lobby::Press::Header(
                crate::lobby::HeaderPress::CloseMenu
            ))
        ) || (matches!(self.role, Some(Role::Opaque))
            && matches!(
                self.press,
                Some(crate::lobby::Press::Shared(
                    crate::lobby::SharedPress::PickerNothing
                ))
            ))
        {
            return Some(Shape::Arrow);
        }
        if let Some(edge) = self.pullable {
            return Some(Shape::Pull(edge.way));
        }
        if self.grabbable {
            return Some(Shape::Grab);
        }
        let acts = self.press.is_some()
            || matches!(self.role, Some(Role::Hit | Role::MenuItem | Role::Slider))
            || self.feel
            || self.clickable
            || self.slider
            || self.button
            || self.brand
            || self.update
            || self.tells.any();
        acts.then_some(Shape::Hand)
    }
}

/// The shape for the entities under the pointer: the first of them (nearest
/// the eye first) that is, or stands inside, something a click acts on.
pub(crate) fn shape_under(
    hovered: impl IntoIterator<Item = Entity>,
    marks: &Query<Marks>,
    tables: &Query<(), TableButtons>,
    parents: &Query<&ChildOf>,
) -> Shape {
    for entity in hovered {
        let mut at = Some(entity);
        while let Some(here) = at {
            if let Some(shape) = marks.get(here).ok().and_then(|m| m.shape()) {
                return shape;
            }
            if tables.contains(here) {
                return Shape::Hand;
            }
            at = parents.get(here).ok().map(ChildOf::parent);
        }
    }
    Shape::Arrow
}

/// Sets the window's pointer from what lies under the mouse.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(crate) fn follow_the_pointer(
    mut commands: Commands,
    hovers: Option<Res<HoverMap>>,
    marks: Query<Marks>,
    tables: Query<(), TableButtons>,
    parents: Query<&ChildOf>,
    grabbed: Query<&Grabbable>,
    pulled: Query<&Pullable>,
    duel: Option<Res<crate::Duel>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    windows: Query<(Entity, Option<&CursorIcon>), With<PrimaryWindow>>,
) {
    let Ok((window, now)) = windows.single() else {
        return;
    };
    let mut shape = hovers
        .as_deref()
        .and_then(|h| h.get(&PointerId::Mouse))
        .map_or(Shape::Arrow, |over| {
            // Nearest the eye first: a button over a card is the button.
            let mut hits: Vec<(Entity, f32)> =
                over.iter().map(|(e, hit)| (*e, hit.depth)).collect();
            hits.sort_by(|a, b| a.1.total_cmp(&b.1));
            shape_under(hits.into_iter().map(|(e, _)| e), &marks, &tables, &parents)
        });
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    if shape == Shape::Arrow && at_table && duel.is_some_and(|d| d.hovered.is_some()) {
        shape = Shape::Hand;
    }
    // What is held stays held, whatever the pointer is carried over.
    if grabbed.iter().any(|g| g.held) {
        shape = Shape::Grabbing;
    }
    if let Some(edge) = pulled.iter().find(|edge| edge.held) {
        shape = Shape::Pull(edge.way);
    }
    let want = shape.icon();
    if now != Some(&want) {
        commands.entity(window).try_insert(want);
    }
}

/// Where a node stands in the window, and how high.
#[derive(bevy::ecs::query::QueryData)]
struct Placed {
    node: &'static ComputedNode,
    at: &'static UiGlobalTransform,
    visible: &'static InheritedVisibility,
    clip: Option<&'static bevy::ui::CalculatedClip>,
    stack: &'static bevy::ui::ComputedStackIndex,
}

impl PlacedItem<'_, '_> {
    /// As much of it as is seen.
    fn seen(&self) -> Option<Rect> {
        let mut part = Rect::from_center_size(self.at.translation, self.node.size());
        if let Some(clip) = self.clip {
            for clip in clip.rects()? {
                let back = clip.world_to_clip_local.inverse();
                let corner = |of| back.transform_point2(of);
                part = part.intersect(Rect::from_corners(
                    corner(clip.rect.min),
                    corner(clip.rect.max),
                ));
            }
        }
        (self.visible.get() && !part.is_empty()).then_some(part)
    }
}

/// Tells the page where the fields are while a finger is at work
/// ([`SoftKeyboard::fields_are`]).
fn fields_under_a_finger(
    soft: Option<ResMut<SoftKeyboard>>,
    marks: Query<(Marks, Placed)>,
    lobby: Option<Res<LobbyState>>,
) {
    let Some(mut soft) = soft else {
        return;
    };
    let soft = soft.bypass_change_detection();
    if !soft.wants_fields() {
        return;
    }
    let served = soft.served().map(|field| field.place);
    let (mut fields, mut covers) = (Vec::new(), Vec::new());
    for (marks, placed) in &marks {
        let place = placed.stack.0;
        if matches!(marks.role, Some(Role::Opaque)) {
            covers.extend(placed.seen().map(|rect| (rect, place)));
        } else if marks.shape() == Some(Shape::Text) {
            let caret = marks.has_the_caret(served, lobby.as_deref());
            fields.extend(placed.seen().map(|rect| (rect, place, caret)));
        }
    }
    // A sheet lies over the fields behind it.
    fields.retain(|(field, place, _)| {
        !covers
            .iter()
            .any(|(cover, above)| above > place && cover.contains(field.center()))
    });
    let caret = fields
        .iter()
        .find(|(.., caret)| *caret)
        .map(|field| field.0);
    soft.fields_are(fields.into_iter().map(|field| field.0).collect(), caret);
}

/// Puts the keyboard away when a finger taps beside everything: a control keeps
/// it, as "Send" does. The finger saw what was drawn last, and so this asks before
/// the press is answered: "Send" goes dead with the words it sends, and a
/// suggestion that is taken is gone.
fn a_tap_beside_everything(
    soft: Option<ResMut<SoftKeyboard>>,
    marks: Query<(Marks, Placed)>,
    tables: Query<Placed, TableButtons>,
) {
    let Some(mut soft) = soft else {
        return;
    };
    let soft = soft.bypass_change_detection();
    let Some(point) = soft.tapped_beside() else {
        return;
    };
    // What lies behind a sheet is not what the finger was on.
    let sheet = marks
        .iter()
        .filter(|(marks, _)| matches!(marks.role, Some(Role::Opaque)))
        .filter(|(_, placed)| placed.seen().is_some_and(|rect| rect.contains(point)))
        .map(|(_, placed)| placed.stack.0)
        .max();
    let under = |placed: PlacedItem| {
        Some(placed.stack.0) > sheet && placed.seen().is_some_and(|rect| rect.contains(point))
    };
    let control = marks
        .iter()
        .any(|(marks, placed)| marks.shape() == Some(Shape::Hand) && under(placed));
    if !control && !tables.iter().any(under) {
        soft.rest();
    }
}

/// Follows the pointer over the whole client.
pub(crate) fn install(app: &mut App) {
    app.add_systems(
        PreUpdate,
        // The finger lifts before `InputSystems`, its press is a click in `Hover`.
        a_tap_beside_everything
            .after(bevy::input::InputSystems)
            .before(bevy::picking::PickingSystems::Hover),
    )
    .add_systems(
        PostUpdate,
        (
            follow_the_pointer,
            fields_under_a_finger.after(bevy::ui::UiSystems::PostLayout),
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::{Press, SharedPress};

    #[allow(clippy::type_complexity)] // the three queries `shape_under` reads
    fn shape_of(app: &mut App, entity: Entity) -> Shape {
        let mut state: bevy::ecs::system::SystemState<(
            Query<Marks>,
            Query<(), TableButtons>,
            Query<&ChildOf>,
        )> = bevy::ecs::system::SystemState::new(app.world_mut());
        let (marks, tables, parents) = state.get(app.world()).expect("the queries");
        shape_under([entity], &marks, &tables, &parents)
    }

    /// Every clickable role the kit draws shows the hand, wherever on it the
    /// pointer rests (a label inside a face inside a hit area); a field shows
    /// the text bar; a control drawn but off, and plain words, the arrow.
    #[test]
    fn every_clickable_role_shows_the_hand() {
        let mut app = App::new();
        let world = app.world_mut();
        let wrapped = |world: &mut World, role: Role, extra: Option<Press>| {
            let label = world.spawn(Text::new("x")).id();
            let face = world.spawn(role).add_child(label).id();
            let mut hit = world.spawn(Role::Hit);
            if let Some(press) = extra {
                hit.insert(press);
            }
            hit.add_child(face);
            label
        };
        let roles = [
            Role::Button,
            Role::Chip,
            Role::Tab,
            Role::Nav,
            Role::Pill,
            Role::Segment,
            Role::Toggle,
            Role::MenuItem,
        ];
        let labels: Vec<Entity> = roles
            .iter()
            .map(|role| wrapped(world, *role, None))
            .collect();
        let tile = world.spawn((Role::Tile, Feel::new(Color::NONE))).id();
        let row_label = world.spawn(Text::new("a row")).id();
        world
            .spawn((Role::Row, Press::Shared(SharedPress::PickerNothing)))
            .add_child(row_label);
        let field = world
            .spawn((
                Role::Field,
                Press::Shared(SharedPress::Focus(
                    baylee_client_core::lobby::Field::Username,
                )),
            ))
            .id();
        let dead_label = world.spawn(Text::new("off")).id();
        let dead_face = world.spawn(Role::Button).add_child(dead_label).id();
        world.spawn((Role::Hit, Disabled)).add_child(dead_face);
        let words = world.spawn(Text::new("just words")).id();
        let card = world.spawn(Clickable).id();
        let track = world.spawn(Role::Slider).id();
        for (role, label) in roles.iter().zip(labels) {
            assert_eq!(shape_of(&mut app, label), Shape::Hand, "{role:?}");
        }
        assert_eq!(shape_of(&mut app, tile), Shape::Hand, "a tile");
        assert_eq!(shape_of(&mut app, row_label), Shape::Hand, "a row's words");
        assert_eq!(shape_of(&mut app, card), Shape::Hand, "a playable card");
        assert_eq!(shape_of(&mut app, track), Shape::Hand, "a slider's track");
        assert_eq!(shape_of(&mut app, field), Shape::Text, "a field");
        assert_eq!(
            shape_of(&mut app, dead_label),
            Shape::Arrow,
            "a control that is off"
        );
        assert_eq!(shape_of(&mut app, words), Shape::Arrow, "words");
    }

    /// What shows a card or a sentence while it is pointed at is a hand
    /// without any click to it (owner, 01.01.2027): a person, a card's name, a
    /// mark with a tooltip. A control that is off keeps the arrow, and an edge
    /// the way it gives.
    #[test]
    fn whatever_answers_the_pointer_shows_the_hand() {
        let mut app = App::new();
        let world = app.world_mut();
        let person = world
            .spawn(crate::lobby::ranked_profile::table::Preview::default())
            .id();
        let card = world
            .spawn(crate::social::rows::ChatCardLink {
                card: 7,
                face: 0,
                print: None,
            })
            .id();
        let marks = [
            world.spawn(crate::lobby::HoverHint("why".to_owned())).id(),
            world.spawn(crate::hud::Hint("who".to_owned())).id(),
        ];
        let off = world
            .spawn((crate::hud::Hint("not now".to_owned()), Disabled))
            .id();
        let edge = world
            .spawn(Pullable {
                way: bevy::window::SystemCursorIcon::NsResize,
                held: false,
            })
            .id();
        for entity in [person, card].into_iter().chain(marks) {
            assert_eq!(shape_of(&mut app, entity), Shape::Hand);
        }
        assert_eq!(shape_of(&mut app, off), Shape::Arrow);
        assert_eq!(
            shape_of(&mut app, edge),
            Shape::Pull(bevy::window::SystemCursorIcon::NsResize)
        );
    }

    #[test]
    fn a_native_button_label_shows_the_hand_unless_disabled() {
        let mut app = App::new();
        let button = app.world_mut().spawn(UiButton).id();
        let label = app.world_mut().spawn(ChildOf(button)).id();
        assert_eq!(shape_of(&mut app, label), Shape::Hand);
        app.world_mut()
            .entity_mut(button)
            .insert(bevy::ui::InteractionDisabled);
        assert_eq!(shape_of(&mut app, label), Shape::Arrow);
    }

    /// Where the chat asks for a name, that box has the caret and no form of the
    /// lobby's behind it; the chat's other boxes were tapped, and none is told.
    #[test]
    fn the_chats_question_is_the_field_with_the_caret() {
        let mut lobby = LobbyState::new();
        let _ = lobby.lobby.play_offline();
        let here = Press::Shared(SharedPress::Focus(lobby.lobby.focus()));
        let mut world = World::new();
        let form = world.spawn((Role::Field, here)).id();
        let [asks, finds] = [DrawerPress::Entry, DrawerPress::Find]
            .map(|press| world.spawn((UiButton, Writable, press)).id());
        let mut marks = world.query::<Marks>();
        let mut has = |served, field| {
            let marks = marks.get(&world, field).unwrap();
            marks.has_the_caret(served, Some(&lobby))
        };
        assert!(has(Some(Place::ChatEntry), asks));
        assert!(!has(Some(Place::ChatEntry), form) && !has(Some(Place::ChatEntry), finds));
        for served in [None, Some(Place::Chat), Some(Place::ChatFind)] {
            assert!(has(served, form), "{served:?}");
            assert!(!has(served, asks) && !has(served, finds), "{served:?}");
        }
    }

    /// The window's pointer is written when the shape changes and not again
    /// while it stays (a still pointer writes nothing).
    #[test]
    fn the_window_is_written_only_when_the_shape_changes() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<HoverMap>()
            .add_systems(Update, follow_the_pointer);
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        let button = app.world_mut().spawn(Role::Hit).id();
        app.update();
        assert_eq!(
            app.world().get::<CursorIcon>(window),
            Some(&Shape::Arrow.icon())
        );
        let mut over = bevy::ecs::entity::EntityHashMap::default();
        over.insert(
            button,
            bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        );
        app.world_mut()
            .resource_mut::<HoverMap>()
            .insert(PointerId::Mouse, over);
        app.update();
        assert_eq!(
            app.world().get::<CursorIcon>(window),
            Some(&Shape::Hand.icon())
        );
        let tick = app
            .world()
            .entity(window)
            .get_ref::<CursorIcon>()
            .map(|r| r.last_changed());
        app.update();
        app.update();
        let again = app
            .world()
            .entity(window)
            .get_ref::<CursorIcon>()
            .map(|r| r.last_changed());
        assert_eq!(tick, again, "a still pointer wrote the window");
    }
}
