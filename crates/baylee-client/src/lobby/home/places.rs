//! The things on the two tables as the keys meet them: their stops, what a
//! press on them does, and the marks round the one with the focus on Play's
//! step. The pointer is `hand`'s.

use super::hand::TableTop;
use super::light::Heat;
use super::{Home, Said};
use crate::lobby::header::{self, HeaderPress};
use crate::lobby::play::PlayPress;
use crate::lobby::{Hub, HubPress, LobbyState, Press, orders};
use crate::shellkit::focus::Stop;
use baylee_client_core::lobby::home::step::Kind;
use baylee_client_core::lobby::home::{Leads, Place, Stand, Step, Thing, View, Why};
use baylee_client_kit::motion::ReduceMotion;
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
        View::Book => orders::BOOK.name,
    }
}

/// The node of a thing the keys stop at. It stands for as long as the lobby
/// does: what a press on it does changes in place.
#[derive(Component)]
pub(super) struct Anchor;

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
    /// Whether the profile's look can be opened now.
    pub(in crate::lobby) customize: Option<fn(&LobbyState) -> bool>,
}

/// What a press on this thing does now.
pub(super) fn press_on(thing: Thing, state: &LobbyState, ways: &Ways) -> Option<Press> {
    match thing {
        Thing::Place(place) => press_of(place, state, ways),
        // Whoever sits at a table, or plays at one, goes back to that one.
        Thing::Kind(Kind::Table) if header::seated(state).is_some() => {
            Some(Press::Header(HeaderPress::Return))
        }
        Thing::Kind(Kind::Table) => Some(Press::Play(PlayPress::CreateTable)),
        Thing::Kind(Kind::Draft) => Some(Press::Draft(crate::lobby::drafting::Action::Open)),
        Thing::Kind(Kind::House) => Some(Press::Play(PlayPress::House)),
    }
}

/// What a press on this place does now.
pub(super) fn press_of(place: Place, state: &LobbyState, ways: &Ways) -> Option<Press> {
    let way = |way: Option<Way>| way.and_then(|way| way(state).1);
    match place {
        Place::Play => Some(Press::Hub(HubPress::Tab(Hub::Tables))),
        Place::Ranked => way(ways.ranked),
        Place::Adventure => way(ways.adventure),
        Place::Profile => Some(Press::Hub(HubPress::Book(super::BookPress::Open))),
        Place::Tower => Some(Press::Echoes(crate::lobby::echoes::Action::Open)),
        Place::Tasks => Some(Press::Hub(HubPress::Tab(Hub::Challenges))),
    }
}

/// A world that does not answer is asked again by a press on its map.
fn asks_again(thing: Thing, stand: Stand) -> bool {
    thing == Thing::Place(Place::Adventure) && stand == Stand::Barred(Why::Unreachable)
}

/// Whether a press on this thing does something now.
pub(super) fn answers(thing: Thing, stand: Stand) -> bool {
    stand.answers() || asks_again(thing, stand)
}

/// Keeps the node that takes the pointer and the keys' stops: they stand once,
/// and only what changes on them is written. A page over the table has the
/// pointer and the keys to itself.
#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system: every one is an injection
pub(super) fn lay(
    mut commands: Commands,
    home: Res<Home>,
    said: Res<Said>,
    state: Res<LobbyState>,
    ways: Res<Ways>,
    mut tops: Query<&mut Visibility, With<TableTop>>,
    mut anchors: Query<(Entity, &On, &mut Node, Option<&Press>, Has<Stop>), With<Anchor>>,
) {
    let covered = super::hand::covered(&state);
    for mut shown in &mut tops {
        shown.set_if_neq(if home.table() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (entity, on, mut node, press, stops) in &mut anchors {
        let thing = on.0;
        let stand = said.0.of(thing);
        let Some(fit) = home.fit.filter(|_| home.shows(thing) && stand.offered()) else {
            if stops {
                commands.entity(entity).remove::<(Stop, Press)>();
            }
            continue;
        };
        if !stops {
            commands
                .entity(entity)
                .insert(Stop::new(order_of(thing.view()), thing.id()));
        }
        let next = (answers(thing, stand) && !covered)
            .then(|| press_on(thing, &state, &ways))
            .flatten();
        if press != next.as_ref() {
            match next {
                Some(next) => commands.entity(entity).insert(next),
                None => commands.entity(entity).remove::<Press>(),
            };
        }
        let area = fit.area(thing.boxes()[0]);
        let place = Node {
            position_type: PositionType::Absolute,
            left: px(area.x0),
            top: px(area.y0),
            width: px(area.width()),
            height: px(area.height()),
            ..default()
        };
        if *node != place {
            *node = place;
        }
    }
}

/// The node that takes the pointer, and a place for the keys on each thing.
/// It stands before [`lay`] in the same frame, so the keys have a place to
/// start from in the first one.
pub(super) fn stand_up(
    mut commands: Commands,
    stages: Query<Entity, With<super::scene::Stage>>,
    tops: Query<(), With<TableTop>>,
) {
    let (true, Ok(stage)) = (tops.is_empty(), stages.single()) else {
        return;
    };
    let top = commands
        .spawn((
            TableTop,
            ChildOf(stage),
            super::again::full(),
            Visibility::Hidden,
        ))
        .id();
    let places = Place::BACK_TO_FRONT.map(Thing::Place);
    for thing in places.into_iter().chain(Kind::ALL.map(Thing::Kind)) {
        commands.spawn((
            On(thing),
            Anchor,
            ChildOf(top),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            Pickable::IGNORE,
        ));
    }
}

/// The places' focus is shown by their light and their marks and a line's by
/// its ink, and the invitation's by its own, never by the kit's ring.
#[allow(clippy::type_complexity)] // one filter
pub(super) fn no_ring(
    mut commands: Commands,
    rings: Query<
        Entity,
        (
            Or<(With<On>, With<super::sheet::Inked>, With<super::lan::Way>)>,
            Added<Outline>,
        ),
    >,
) {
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

/// Where an arrow leads on Play's step, by the name of a stop and its place
/// among those of that name: from thing to thing, down into the lines of the
/// sheet, along them, and up onto the beam.
pub(super) fn on_the_step(
    (at, item): (&'static str, usize),
    step: Step,
    lines: usize,
    has: impl Fn(&str) -> bool,
) -> Option<(&'static str, usize)> {
    let beam = super::beam::STEP_ORDER;
    let table = Kind::Table.id();
    if let Some(kind) = Kind::ALL.into_iter().find(|kind| kind.id() == at) {
        return match step {
            Step::Up => Some(("back", 0)),
            Step::Down if has("find") => Some(("find", 0)),
            Step::Down if lines > 0 => Some(("open", 0)),
            Step::Down => Some(("all", 0)),
            Step::Left | Step::Right => kind.beside(step).map(|kind| (kind.id(), 0)),
        };
    }
    let list = if lines > 0 { "open" } else { "all" };
    match (at, step) {
        // The unfolded sheet: the search and the order, the chips, the lines.
        // Along the search field an arrow moves the caret.
        ("find" | "sort", Step::Down) => Some(("chips", 0)),
        ("sort", Step::Left) | ("chips", Step::Up) => Some(("find", 0)),
        ("chips", Step::Down) => Some((list, 0)),
        ("chips", Step::Left) => item.checked_sub(1).map(|item| ("chips", item)),
        ("chips", Step::Right) => Some(("chips", item + 1)),
        ("pages", Step::Left) => Some(("pages", 0)),
        ("pages", Step::Right) => Some(("pages", 1)),
        ("open", Step::Up) if item == 0 && has("chips") => Some(("chips", 0)),
        ("all", Step::Up) if lines == 0 && has("chips") => Some(("chips", 0)),
        ("open", Step::Up) if item > 0 => Some(("open", item - 1)),
        ("open", Step::Down) if item + 1 < lines => Some(("open", item + 1)),
        ("open" | "pages", Step::Down) => Some(("all", 0)),
        ("all" | "pages", Step::Up) if lines > 0 => Some(("open", lines - 1)),
        ("open" | "all" | "find" | "sort", Step::Up) => Some((table, 0)),
        ("open" | "all" | "find" | "sort", _) | (_, Step::Up) => None,
        (_, Step::Down) => Some((table, 0)),
        (_, Step::Left) => {
            let i = beam.iter().position(|id| *id == at)?;
            beam[..i].iter().rev().find(|id| has(id)).map(|id| (*id, 0))
        }
        (_, Step::Right) => {
            let i = beam.iter().position(|id| *id == at)?;
            beam[i + 1..].iter().find(|id| has(id)).map(|id| (*id, 0))
        }
    }
}

/// Where an arrow leads from this stop of the book: along its lines, along the
/// beam, and from one to the other.
fn in_the_book(
    book: &baylee_client_core::lobby::home::book::Book,
    at: &'static str,
    step: Step,
    has: impl Fn(&str) -> bool,
) -> Option<&'static str> {
    use baylee_client_core::lobby::home::book::Line;
    if let Some(line) = Line::ALL.into_iter().find(|line| line.id() == at) {
        return match (book.leads(line, step), step) {
            (Some(next), _) => Some(next.id()),
            (None, Step::Up) => Some("back"),
            (None, _) => None,
        };
    }
    let beam = super::beam::STEP_ORDER;
    let i = beam.iter().position(|id| *id == at)?;
    match step {
        Step::Left => beam[..i].iter().rev().copied().find(|id| has(id)),
        Step::Right => beam[i + 1..].iter().copied().find(|id| has(id)),
        Step::Up => None,
        Step::Down => Some(book.first().id()),
    }
}

/// Whether a key is held that makes a command of an arrow.
fn commands(codes: &ButtonInput<KeyCode>) -> bool {
    codes.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::AltLeft,
        KeyCode::AltRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ])
}

/// The arrows go from object to object, as they lie on the table, and up
/// onto the beam over it.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn arrows(
    mut keys: MessageReader<KeyboardInput>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    (home, state, said): (Res<Home>, Res<LobbyState>, Res<Said>),
    stops: Query<(Entity, &Stop, &On)>,
    others: Query<(Entity, &Stop), Without<On>>,
    (seen, pages): (Query<&InheritedVisibility>, Query<&super::book::Pages>),
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
) {
    let book = pages.iter().next().filter(|_| home.book);
    if stops.is_empty() && book.is_none() || state.header_menu.is_some() || state.menu.is_some() {
        keys.clear();
        return;
    }
    let command = codes.as_deref().is_some_and(commands);
    // What hangs there out of its season is no way to go.
    let shown = |entity: Entity| seen.get(entity).map_or(true, |seen| seen.get());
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
        if let Some(book) = book {
            let all = || {
                others
                    .iter()
                    .filter(|(at, stop)| stop.table == orders::BOOK.name && shown(*at))
            };
            let here = all().find(|(entity, _)| focus.get() == Some(*entity));
            let Some((_, here)) = here else {
                continue;
            };
            let has = |id: &str| all().any(|(_, stop)| stop.id == id);
            let next = in_the_book(book.says(), here.id, step, has);
            if let Some((entity, _)) = next.and_then(|id| all().find(|(_, stop)| stop.id == id)) {
                focus.set(entity, FocusCause::Navigated);
            }
            visible.0 = true;
            continue;
        }
        if home.step {
            let all = || {
                stops
                    .iter()
                    .map(|(entity, stop, _)| (entity, *stop))
                    .chain(others.iter().map(|(entity, stop)| (entity, *stop)))
                    .filter(|(at, stop)| stop.table == orders::STEP.name && shown(*at))
            };
            let Some((_, here)) = all().find(|(entity, _)| focus.get() == Some(*entity)) else {
                continue;
            };
            let lines = all().filter(|(_, stop)| stop.id == "open").count();
            let has = |id: &str| all().any(|(_, stop)| stop.id == id);
            let next = on_the_step((here.id, usize::from(here.item)), step, lines, has);
            let next = next.and_then(|(id, item)| {
                all().find(|(_, stop)| stop.id == id && usize::from(stop.item) == item)
            });
            if let Some((entity, _)) = next {
                focus.set(entity, FocusCause::Navigated);
            }
            visible.0 = true;
            continue;
        }
        let offered = |place: Place| said.0.stand(place).offered();
        let beam = || {
            let home = crate::lobby::orders::HOME.name;
            others
                .iter()
                .filter(move |(at, stop)| stop.table == home && shown(*at))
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

/// How fast the marks go from thing to thing, and come and go, per second.
const GLIDES: f32 = 22.0;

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

/// Where the marks stand on their way from thing to thing, and how much of
/// them is there.
#[derive(Default)]
pub(super) struct Marked {
    at: [Vec2; 4],
    shown: f32,
}

/// Stands the marks round the thing the keys are on, on Play's step: what
/// lies there is no layer of its own, and has no outline.
#[allow(clippy::type_complexity)] // two disjoint queries over nodes
pub(super) fn mark(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    home: Res<Home>,
    heat: Res<Heat>,
    mut roots: Query<&mut Visibility, With<Marks>>,
    mut marks: Query<(&Mark, &mut Node, &mut BorderColor)>,
    mut now: Local<Marked>,
) {
    let still = ReduceMotion::on(reduce.as_deref());
    let next = home.fit.filter(|_| home.step).zip(heat.keyed);
    let part = if still {
        1.0
    } else {
        1.0 - (-GLIDES * time.delta_secs()).exp()
    };
    if let Some((fit, thing)) = next {
        let to = thing.corners().map(|at| Vec2::from(fit.point(at)));
        let along = if now.shown > 0.0 { part } else { 1.0 };
        now.at = std::array::from_fn(|i| now.at[i].lerp(to[i], along));
    }
    let shown = f32::from(u8::from(next.is_some()));
    now.shown += (shown - now.shown) * part;
    if (shown - now.shown).abs() < 0.01 {
        now.shown = shown;
    }
    for mut root in &mut roots {
        root.set_if_neq(if now.shown > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let Some(fit) = home.fit.filter(|_| now.shown > 0.0) else {
        return;
    };
    let leg = (LEG * fit.u).max(9.0);
    for (mark, mut node, mut colour) in &mut marks {
        // To a quarter of a pixel: what is finer is laid out for nobody.
        let at = (now.at[mark.corner] * 4.0).round() / 4.0;
        // A pixel down and right, for the dark one under each.
        let shade = if mark.dark { 1.0 } else { 0.0 };
        let (right, low) = (matches!(mark.corner, 1 | 2), mark.corner >= 2);
        let edge = |on: bool| if on { px(THICK) } else { px(0) };
        let place = Node {
            position_type: PositionType::Absolute,
            left: px(if right { at.x - leg } else { at.x } + shade),
            top: px(if low { at.y - leg } else { at.y } + shade),
            width: px(leg),
            height: px(leg),
            border: UiRect {
                left: edge(!right),
                right: edge(right),
                top: edge(!low),
                bottom: edge(low),
            },
            ..default()
        };
        if *node != place {
            *node = place;
        }
        let full = if mark.dark { DARK } else { LIGHT };
        colour.set_if_neq(BorderColor::all(full.with_alpha(full.alpha() * now.shown)));
    }
}
