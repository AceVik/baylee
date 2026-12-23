//! The things on the two tables as the pointer and the keys meet them: their
//! rectangles, what a press on them does, and the marks round the one with
//! the focus.

use super::light::Heat;
use super::{Home, Said};
use crate::lobby::play::PlayPress;
use crate::lobby::{Hub, HubPress, LobbyState, Press, orders};
use crate::shellkit::focus::Stop;
use baylee_client_core::lobby::home::step::Kind;
use baylee_client_core::lobby::home::{Fit, Leads, Place, Stand, Step, Thing, View, Why};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::prelude::*;

/// Which thing a node that takes the pointer belongs to.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::lobby) struct On(pub(in crate::lobby) Thing);

/// The keys' table of a painted one.
const fn order_of(view: View) -> &'static str {
    match view {
        View::Home => orders::HOME.name,
        View::Close => orders::STEP.name,
    }
}

/// The rectangles' own tree, a child of the stage.
#[derive(Component)]
pub(super) struct Rectangles;

/// One leg of a corner mark: which corner, and whether it is the upright one.
#[derive(Component, Clone, Copy)]
pub(super) struct Mark {
    corner: usize,
    dark: bool,
}

/// The marks' own tree.
#[derive(Component)]
pub(super) struct Marks;

/// How a place whose way depends on the device or the server stands, and
/// what a press on it does.
pub(in crate::lobby) type Way = fn(&LobbyState) -> (Stand, Option<Press>);

/// The ways only some devices have. Each is told here by the module that has
/// it; a place nobody told of is an ornament on this device.
#[derive(Resource, Default)]
pub(in crate::lobby) struct Ways {
    pub(in crate::lobby) ranked: Option<Way>,
    pub(in crate::lobby) adventure: Option<Way>,
    pub(in crate::lobby) profile: Option<Way>,
}

/// What a press on this thing does now.
fn press_on(thing: Thing, state: &LobbyState, ways: &Ways) -> Option<Press> {
    match thing {
        Thing::Place(place) => press_of(place, state, ways),
        Thing::Kind(Kind::Table) => Some(Press::Play(PlayPress::CreateTable)),
        Thing::Kind(Kind::Draft) => Some(Press::Draft(crate::lobby::drafting::Action::Open)),
        Thing::Kind(Kind::House) => Some(Press::Play(PlayPress::PlayHouse)),
    }
}

/// What a press on this place does now.
pub(super) fn press_of(place: Place, state: &LobbyState, ways: &Ways) -> Option<Press> {
    let way = |way: Option<Way>| way.and_then(|way| way(state).1);
    match place {
        Place::Play => Some(Press::Hub(HubPress::Tab(Hub::Tables))),
        Place::Ranked => way(ways.ranked),
        Place::Adventure => way(ways.adventure),
        Place::Profile => {
            if state.lobby.offline() || state.lobby.guest() {
                Some(Press::Hub(HubPress::SignOut))
            } else {
                way(ways.profile)
            }
        }
        Place::Tower => Some(Press::Echoes(crate::lobby::echoes::Action::Open)),
        Place::Tasks => Some(Press::Hub(HubPress::Tab(Hub::Challenges))),
    }
}

/// A world that does not answer is asked again by a press on its map.
fn asks_again(thing: Thing, stand: Stand) -> bool {
    thing == Thing::Place(Place::Adventure) && stand == Stand::Barred(Why::Unreachable)
}

/// What a press on each thing does: nothing where it is not offered or lies
/// on the other table, and `Some(None)` where it is and cannot be entered.
type Presses = [Option<Option<Press>>; Thing::ALL.len()];

/// Lays the rectangles out while a table is in front, and takes them away
/// with it: a page over it has the pointer and the keys to itself.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn lay(
    mut commands: Commands,
    home: Res<Home>,
    said: Res<Said>,
    state: Res<LobbyState>,
    ways: Res<Ways>,
    stages: Query<Entity, With<super::scene::Stage>>,
    standing: Query<Entity, With<Rectangles>>,
    mut drawn: Local<Option<(Fit, Presses)>>,
) {
    let menu = state.header_menu.is_some() || state.menu.is_some() || state.front_menu;
    let next = home.fit.filter(|_| home.table()).map(|fit| {
        let ways = Thing::ALL.map(|thing| {
            let stand = said.0.of(thing);
            // A menu open over the table is closed by a press beside it,
            // which must not also be a press on what lies there.
            let answers = !menu && (stand.answers() || asks_again(thing, stand));
            (home.shows(thing) && stand.offered())
                .then(|| answers.then(|| press_on(thing, &state, &ways)).flatten())
        });
        (fit, ways)
    });
    if *drawn == next && standing.is_empty() == next.is_none() {
        return;
    }
    let Ok(stage) = stages.single() else {
        return;
    };
    for old in &standing {
        commands.entity(old).try_despawn();
    }
    drawn.clone_from(&next);
    let Some((fit, presses)) = next else {
        return;
    };
    let root = commands
        .spawn((
            Rectangles,
            ChildOf(stage),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let places = Place::BACK_TO_FRONT.map(Thing::Place);
    for thing in places.into_iter().chain(Kind::ALL.map(Thing::Kind)) {
        let Some(press) = presses[thing.index()] else {
            continue;
        };
        for (i, area) in thing.boxes().iter().enumerate() {
            let area = fit.area(*area);
            let node = commands
                .spawn((
                    On(thing),
                    ChildOf(root),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(area.x0),
                        top: px(area.y0),
                        width: px(area.width()),
                        height: px(area.height()),
                        ..default()
                    },
                ))
                .id();
            if let Some(press) = press {
                commands.entity(node).insert(press);
            }
            if i == 0 {
                commands
                    .entity(node)
                    .insert(Stop::new(order_of(thing.view()), thing.id()));
            }
        }
    }
}

/// The places' focus is shown by their light and their marks, never by the
/// kit's ring round a rectangle nobody drew.
pub(super) fn no_ring(mut commands: Commands, rings: Query<Entity, (With<On>, Added<Outline>)>) {
    for ringed in &rings {
        commands.entity(ringed).try_remove::<Outline>();
    }
}

/// The thing whose stop has the focus.
pub(super) fn focused(
    focus: Option<&InputFocus>,
    stops: &Query<(Entity, &Stop, &On)>,
) -> Option<(Entity, Thing)> {
    let at = focus?.get()?;
    stops
        .iter()
        .find(|(e, ..)| *e == at)
        .map(|(e, _, on)| (e, on.0))
}

/// Where an arrow leads from a chip of the beam: along it, or down onto the
/// half of the table it hangs over.
pub(super) fn from_the_beam(
    at: &'static str,
    step: Step,
    has: impl Fn(&str) -> bool,
    offered: impl Fn(Place) -> bool,
) -> Option<&'static str> {
    let beam = super::beam::ORDER;
    let i = beam.iter().position(|id| *id == at)?;
    match step {
        Step::Left => beam[..i].iter().rev().copied().find(|id| has(id)),
        Step::Right => beam[i + 1..].iter().copied().find(|id| has(id)),
        Step::Up => None,
        Step::Down if i < super::beam::RIGHT_HALF => Some(Place::Play.id()),
        Step::Down if offered(Place::Tower) => Some(Place::Tower.id()),
        Step::Down => Some(Place::Tasks.id()),
    }
}

/// Where an arrow leads on Play's step: from thing to thing, down into the
/// lines of the sheet, along them, and up again.
fn on_the_step(here: Option<Thing>, line: Option<usize>, step: Step, lines: usize) -> Option<StepTo> {
    match (here, line) {
        (Some(Thing::Kind(_)), _) if step == Step::Down => (lines > 0).then_some(StepTo::Line(0)),
        (Some(Thing::Kind(kind)), _) => kind.beside(step).map(StepTo::Kind),
        (_, Some(0)) if step == Step::Up => Some(StepTo::Kind(Kind::Table)),
        (_, Some(at)) if step == Step::Up => Some(StepTo::Line(at - 1)),
        (_, Some(at)) if step == Step::Down => (at + 1 < lines).then_some(StepTo::Line(at + 1)),
        _ => None,
    }
}

/// A stop of Play's step.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StepTo {
    Kind(Kind),
    /// A line of the sheet, by its place on it.
    Line(usize),
}

/// The arrows go from object to object, as they lie on the table, and up
/// onto the beam over it.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn arrows(
    mut keys: MessageReader<KeyboardInput>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    state: Res<LobbyState>,
    said: Res<Said>,
    stops: Query<(Entity, &Stop, &On)>,
    others: Query<(Entity, &Stop), Without<On>>,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
) {
    if stops.is_empty() || state.header_menu.is_some() || state.menu.is_some() {
        keys.clear();
        return;
    }
    let command = codes.as_deref().is_some_and(|c| {
        c.any_pressed([
            KeyCode::ControlLeft,
            KeyCode::ControlRight,
            KeyCode::AltLeft,
            KeyCode::AltRight,
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
        ])
    });
    for key in keys.read() {
        if key.state != ButtonState::Pressed || command {
            continue;
        }
        let step = match key.logical_key {
            Key::ArrowLeft => Step::Left,
            Key::ArrowRight => Step::Right,
            Key::ArrowUp => Step::Up,
            Key::ArrowDown => Step::Down,
            _ => continue,
        };
        if state.hub == Hub::Tables {
            let mut lines = others
                .iter()
                .filter(|(_, stop)| stop.table == orders::STEP.name && stop.id == "open");
            let count = lines.clone().count();
            let here = focused(Some(&focus), &stops).map(|(_, thing)| thing);
            let line = focus.get().and_then(|at| {
                let (_, stop) = lines.clone().find(|(line, _)| *line == at)?;
                Some(usize::from(stop.item))
            });
            let entity = match on_the_step(here, line, step, count) {
                Some(StepTo::Kind(kind)) => stops
                    .iter()
                    .find(|(.., on)| on.0 == Thing::Kind(kind))
                    .map(|(entity, ..)| entity),
                Some(StepTo::Line(at)) => lines
                    .find(|(_, stop)| usize::from(stop.item) == at)
                    .map(|(entity, _)| entity),
                None => None,
            };
            if let Some(entity) = entity {
                focus.set(entity, FocusCause::Navigated);
            }
            visible.0 |= here.is_some() || line.is_some();
            continue;
        }
        let offered = |place: Place| said.0.stand(place).offered();
        let beam = || {
            let home = crate::lobby::orders::HOME.name;
            others.iter().filter(move |(_, stop)| stop.table == home)
        };
        let hangs = |id: &str| beam().any(|(_, stop)| stop.id == id);
        let next = if let Some((_, Thing::Place(here))) = focused(Some(&focus), &stops) {
            match here.leads(step, offered) {
                Leads::To(place) => Some(place.id()),
                Leads::Beam { bell: true } if hangs("bell") => Some("bell"),
                Leads::Beam { .. } => Some("lobby"),
                Leads::Nowhere => None,
            }
        } else if let Some((_, chip)) = focus
            .get()
            .and_then(|at| beam().find(|(chip, _)| *chip == at))
        {
            from_the_beam(chip.id, step, hangs, offered)
        } else {
            continue;
        };
        let entity = next.and_then(|id| {
            let place = stops.iter().map(|(entity, stop, _)| (entity, stop.id));
            let chips = beam().map(|(entity, stop)| (entity, stop.id));
            place.chain(chips).find(|(_, at)| *at == id)
        });
        if let Some((entity, _)) = entity {
            focus.set(entity, FocusCause::Navigated);
        }
        // A first arrow shows where the focus stands, wherever it leads.
        visible.0 = true;
    }
}

/// A leg's length and thickness at a master 1080 high.
const LEG: f32 = 14.0;
const THICK: f32 = 2.0;
/// The marks' colour, and what lifts them off the painting.
const LIGHT: Color = Color::srgb(1.0, 0.910, 0.690);
const DARK: Color = Color::srgba(0.078, 0.039, 0.0, 0.75);

/// Draws the four corner marks once; [`mark`] moves them.
pub(super) fn draw_marks(
    mut commands: Commands,
    stages: Query<Entity, With<super::scene::Stage>>,
    marks: Query<(), With<Marks>>,
) {
    let Ok(stage) = stages.single() else {
        return;
    };
    if !marks.is_empty() {
        return;
    }
    let root = commands
        .spawn((
            Marks,
            ChildOf(stage),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Visibility::Hidden,
            ZIndex(2),
            Pickable::IGNORE,
        ))
        .id();
    for dark in [true, false] {
        for corner in 0..4 {
            commands.spawn((
                Mark { corner, dark },
                ChildOf(root),
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                BorderColor::all(if dark { DARK } else { LIGHT }),
                Pickable::IGNORE,
            ));
        }
    }
}

/// Stands the marks round the thing the keys are on.
#[allow(clippy::type_complexity)] // two disjoint queries over nodes
pub(super) fn mark(
    home: Res<Home>,
    heat: Res<Heat>,
    mut roots: Query<&mut Visibility, With<Marks>>,
    mut marks: Query<(&Mark, &mut Node)>,
    mut drawn: Local<Option<(Fit, Thing)>>,
) {
    let next = home
        .fit
        .filter(|_| home.table())
        .zip(heat.keyed)
        .filter(|_| !marks.is_empty());
    for mut shown in &mut roots {
        shown.set_if_neq(if next.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if *drawn == next {
        return;
    }
    *drawn = next;
    let Some((fit, thing)) = next else {
        return;
    };
    let leg = (LEG * fit.u).max(9.0);
    for (mark, mut node) in &mut marks {
        let (x, y) = fit.point(thing.corners()[mark.corner]);
        // A pixel down and right, for the dark one under each.
        let shade = if mark.dark { 1.0 } else { 0.0 };
        let (right, low) = (matches!(mark.corner, 1 | 2), mark.corner >= 2);
        node.left = px(if right { x - leg } else { x } + shade);
        node.top = px(if low { y - leg } else { y } + shade);
        node.width = px(leg);
        node.height = px(leg);
        let edge = |on: bool| if on { px(THICK) } else { px(0) };
        node.border = UiRect {
            left: edge(!right),
            right: edge(right),
            top: edge(!low),
            bottom: edge(low),
        };
    }
}
