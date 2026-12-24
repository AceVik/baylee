//! The light on the table: what is under the pointer or the keys, how bright
//! it is, how far the camera has moved in, and what that does to the letters.

use super::places::On;
use super::scene::{LIGHTS, Stage, shape};
use super::{Home, Said, Thing, View, places};
use crate::lobby::{Hub, LobbyState, Screen};
use crate::shellkit::focus::Stop;
use baylee_client_core::lobby::home::{
    CARDS_BREATH, Curve, FLAME, LANTERN, Place, SAND, TOWER_LIGHT, Tasks, Tween, flicker, step,
};
use baylee_client_kit::motion::ReduceMotion;
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::{PointerAction, PointerInput};
use bevy::prelude::*;

/// Seconds: a light comes and goes, a press widens it, a slip of paper waits
/// and rises, the camera moves in and out, the words leave with it.
const LIGHT_IN: f32 = 0.16;
const LIGHT_OUT: f32 = 0.24;
const WIDEN: f32 = 0.09;
const NARROW: f32 = 0.16;
const SLIP_WAIT: f32 = 0.12;
const SLIP_IN: f32 = 0.14;
const CAMERA_IN: f32 = 0.26;
const CAMERA_OUT: f32 = 0.16;
const WORDS_IN: f32 = 0.2;
const WORDS_OUT: f32 = 0.12;
/// The stage's layer while it lies over a page: under the top line, which
/// stands still (`shellkit::tokens::z`).
const OVER: GlobalZIndex = GlobalZIndex(1);
/// Where the camera moves in for a page that lies on the table nowhere: the
/// middle of the table, per cent of the master.
const ELSEWHERE: (f32, f32) = (50.0, 84.0);
/// The same for a page out of the open book.
const MIDDLE: (f32, f32) = (50.0, 50.0);
/// How much larger the picture is once the camera has moved in.
const CLOSER: f32 = 0.075;
/// How much wider a light is under a press.
const WIDER: f32 = 0.25;
/// How much a word near the flame brightens with it.
const WARMTH: f32 = 0.06;
/// A page waits for the camera and then comes up through the table.
const PAGE_WAIT: f32 = 0.18;
const PAGE_IN: f32 = 0.14;
/// The home comes back over the table from close.
const STEP_BACK: f32 = 0.2;
/// The new words of a carrier come up in this many seconds.
const WORDS_FRESH: f32 = 0.15;

/// The lantern calls once when the first open table stands: up in the first
/// of these, down in the second, this much brighter.
const CALL_UP: f32 = 0.4;
const CALL_DOWN: f32 = 0.9;
const CALL: f32 = 0.5;

/// How many things lie on the two tables.
const THINGS: usize = Thing::ALL.len();

/// The lights' places in the shader after one for each place on the table.
const LAMP: usize = 6;
const CARDS: usize = 7;
const GLASS: usize = 8;
const TURRET: usize = 9;

/// What is hot, and how far everything has got.
#[derive(Resource)]
pub(in crate::lobby) struct Heat {
    /// The thing under the pointer.
    pub(super) pointed: Option<Thing>,
    /// The thing the keys are on, while the focus shows.
    pub(super) keyed: Option<Thing>,
    /// The thing a press went down on and has not come up from.
    down: Option<Thing>,
    light: [Tween; THINGS],
    wide: [Tween; THINGS],
    slip: [Tween; THINGS],
    /// How long each thing has been hot, for the slip that waits.
    since: [f32; THINGS],
    camera: Tween,
    /// What the camera moves in on, per cent of the master.
    about: (f32, f32),
    /// The thing whose page was opened last: the keys come back to it.
    pub(in crate::lobby) left: Option<Thing>,
    words: Tween,
    /// The same for the words of Play's step.
    close_words: Tween,
    /// How much of the painting one came back from still lies over the home,
    /// and which that is.
    back: Tween,
    over: View,
    /// The painting the stage itself shows.
    drawn: View,
    /// The renderer's clock when the last place went cold.
    cold: f32,
    /// Whether a table was in front a frame ago.
    was_table: bool,
    /// How long ago the page in front was opened from the table, while it is
    /// still coming up.
    page: Option<f32>,
    /// How many tables were open a frame ago, and how long ago the lantern
    /// began to call for the first of them.
    tables: usize,
    call: Option<f32>,
}

impl Default for Heat {
    fn default() -> Self {
        Self {
            pointed: None,
            keyed: None,
            down: None,
            light: [Tween::at(0.0); THINGS],
            wide: [Tween::at(0.0); THINGS],
            slip: [Tween::at(0.0); THINGS],
            since: [0.0; THINGS],
            camera: Tween::at(0.0),
            about: ELSEWHERE,
            left: None,
            words: Tween::at(0.0),
            close_words: Tween::at(0.0),
            back: Tween::at(0.0),
            over: View::Close,
            drawn: View::Home,
            cold: 0.0,
            was_table: false,
            page: None,
            tables: 0,
            call: None,
        }
    }
}

impl Heat {
    /// Whether this thing is under the pointer or the keys.
    fn hot(&self, thing: Thing) -> bool {
        self.pointed == Some(thing) || self.keyed == Some(thing)
    }

    /// Whether nothing is.
    fn all_cold(&self) -> bool {
        self.pointed.is_none() && self.keyed.is_none()
    }

    /// How far this thing's slip of paper has come up, 0 to 1.
    pub(super) fn slip(&self, thing: Thing) -> f32 {
        self.slip[thing.index()].now()
    }

    /// How bright this thing's own light is, 0 to 1.
    pub(super) fn light(&self, thing: Thing) -> f32 {
        self.light[thing.index()].now()
    }

    /// How much of the words on this table is there.
    pub(super) fn words(&self, view: View) -> f32 {
        match view {
            View::Home => self.words.now(),
            View::Close => self.close_words.now(),
            // Its ink is a page's, not set on the picture.
            View::Book => 0.0,
        }
    }

    /// Which painting still lies over the home, and how much of it.
    pub(in crate::lobby) fn over_the_home(&self) -> Option<(View, f32)> {
        Some((self.over, self.back.now())).filter(|(_, much)| *much > 0.0)
    }

    /// The lights on this table as the shader reads them: where each falls,
    /// and how strongly.
    pub(super) fn lights(&self, said: &Said, view: View) -> ([Vec4; LIGHTS], [Vec4; LIGHTS]) {
        let mut shapes = [Vec4::ZERO; LIGHTS];
        let mut powers = [Vec4::ZERO; LIGHTS];
        let here = Thing::ALL.into_iter().filter(|t| t.view() == view);
        for (at, thing) in here.enumerate() {
            let i = thing.index();
            shapes[at] = shape(thing.light().grown(1.0 + WIDER * self.wide[i].now()));
            powers[at] = Vec4::X * self.light[i].now();
        }
        if view != View::Home {
            // Nothing is lit there at rest: the step has no chosen kind.
            return (shapes, powers);
        }
        shapes[LAMP] = shape(LANTERN);
        powers[LAMP] = Vec4::new(0.10 + CALL * self.calls(), 0.08, 0.0, 0.0);
        shapes[CARDS] = shape(CARDS_BREATH);
        powers[CARDS] = Vec4::W * if self.all_cold() { 0.35 } else { 0.0 };
        shapes[GLASS] = shape(SAND);
        if matches!(said.0.tasks, Some(Tasks::New(_))) {
            powers[GLASS] = Vec4::new(0.67, 0.0, 0.14, 0.0);
        }
        shapes[TURRET] = shape(TOWER_LIGHT);
        if said.0.stand(Place::Tower).lights() {
            powers[TURRET] = Vec4::new(0.76, 0.04, 0.0, 0.0);
        }
        (shapes, powers)
    }

    /// How loud the lantern calls, 0 to 1.
    fn calls(&self) -> f32 {
        self.call.map_or(0.0, |age| {
            let up = (age / CALL_UP).min(1.0);
            up * (1.0 - ((age - CALL_UP) / CALL_DOWN).clamp(0.0, 1.0))
        })
    }

    /// The lantern calls when a table opens where there was none.
    fn follow_the_tables(&mut self, tables: usize, seen: bool, seconds: f32) {
        self.call = match self.call {
            Some(age) if seen && age < CALL_UP + CALL_DOWN => Some(age + seconds),
            None if seen && self.tables == 0 && tables > 0 => Some(0.0),
            _ => None,
        };
        self.tables = tables;
    }

    /// How much of the table still lies over a page that is coming up out of
    /// it. `None` once the page stands, and while there is none.
    pub(in crate::lobby) fn over_the_page(&self) -> Option<f32> {
        self.page
            .map(|age| 1.0 - ((age - PAGE_WAIT) / PAGE_IN).clamp(0.0, 1.0))
    }

    /// The painting the stage itself shows: while Play's step comes up, the
    /// one it comes out of.
    pub(in crate::lobby) const fn drawn(&self) -> View {
        self.drawn
    }

    /// When the wait for the next invitation began.
    pub(super) const fn waiting_since(&self) -> f32 {
        self.cold
    }
}

/// Which thing on Play's step the page in front came out of.
fn came_from_the_step(state: &LobbyState) -> Thing {
    Thing::Kind(if state.draft.visible(state) {
        step::Kind::Draft
    } else if state.play.page == crate::lobby::play::StepPage::House {
        step::Kind::House
    } else {
        step::Kind::Table
    })
}

/// Which thing on the home's table the page in front came out of.
fn came_from(state: &LobbyState) -> Option<Place> {
    if state.book.open {
        return Some(Place::Profile);
    }
    if state.lobby.awaiting().is_some() && !state.room_away {
        return Some(Place::Play);
    }
    match state.hub {
        Hub::Play | Hub::Tables | Hub::Decks | Hub::Gateways => Some(Place::Play),
        Hub::Challenges if state.echoes.opened => Some(Place::Tower),
        Hub::Challenges => Some(Place::Tasks),
        // Ranked, where the device has it.
        other => (other != Hub::Replays).then_some(Place::Ranked),
    }
}

/// Reads the pointer, the focus and the page in front, and sends every light
/// and the camera on their way.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn feel(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    home: Res<Home>,
    said: Res<Said>,
    state: Res<LobbyState>,
    hover: Option<Res<HoverMap>>,
    mut inputs: MessageReader<PointerInput>,
    focus: Option<Res<InputFocus>>,
    visible: Option<Res<InputFocusVisible>>,
    stops: Query<(Entity, &Stop, &On)>,
    on: Query<&On>,
    parents: Query<&ChildOf>,
    mut heat: ResMut<Heat>,
) {
    let still = ReduceMotion::on(reduce.as_deref());
    let took = |seconds: f32| if still { 0.0 } else { seconds };
    let under = |entity: Entity| {
        std::iter::successors(Some(entity), |e| parents.get(*e).ok().map(ChildOf::parent))
            .find_map(|e| on.get(e).ok())
            .map(|on| on.0)
    };
    let heat = heat.bypass_change_detection();
    let pointed = hover.as_deref().filter(|_| home.table()).and_then(|map| {
        map.iter()
            .filter(|(pointer, _)| !pointer.is_touch() || heat.down.is_some())
            .flat_map(|(_, hits)| hits.keys())
            .find_map(|e| under(*e))
    });
    let was_cold = heat.all_cold();
    heat.pointed = pointed;
    heat.keyed = visible
        .is_some_and(|v| v.0)
        .then(|| places::focused(focus.as_deref(), &stops))
        .flatten()
        .map(|(_, thing)| thing);
    for input in inputs.read() {
        match input.action {
            PointerAction::Press(PointerButton::Primary) => {
                heat.down = hover
                    .as_deref()
                    .and_then(|map| map.get(&input.pointer_id))
                    .and_then(|hits| hits.keys().find_map(|e| under(*e)))
                    .filter(|thing| said.0.of(*thing).answers());
            }
            PointerAction::Release(PointerButton::Primary) | PointerAction::Cancel => {
                heat.down = None;
            }
            _ => {}
        }
    }
    if !home.table() {
        heat.down = None;
    }
    let seconds = time.delta_secs();
    for thing in Thing::ALL {
        let i = thing.index();
        let hot = home.shows(thing) && heat.hot(thing);
        let lit = hot && said.0.of(thing).lights();
        let (to, time) = if lit {
            (1.0, LIGHT_IN)
        } else {
            (0.0, LIGHT_OUT)
        };
        heat.light[i].send(to, took(time), Curve::Out);
        let pressed = heat.down == Some(thing) && hot;
        let (to, time) = if pressed { (1.0, WIDEN) } else { (0.0, NARROW) };
        heat.wide[i].send(to, took(time), Curve::Out);
        heat.since[i] = if hot { heat.since[i] + seconds } else { 0.0 };
        if hot && (still || heat.since[i] >= SLIP_WAIT) {
            heat.slip[i].send(1.0, took(SLIP_IN), Curve::Out);
        } else if !hot {
            heat.slip[i].send(0.0, took(LIGHT_OUT), Curve::Out);
        }
    }
    if !was_cold && heat.all_cold() {
        heat.cold = time.elapsed_secs_wrapped();
    }
    heat.follow_the_tables(said.0.tables, home.front && !still, seconds);
    heat.follow_the_page(&home, &state, still, seconds);
    heat.pass(seconds);
}

impl Heat {
    /// The page in front, and what it does to the picture: which of the two
    /// paintings stands behind it, how the one gives way to the other, how
    /// far the camera is in, and which words are there.
    fn follow_the_page(&mut self, home: &Home, state: &LobbyState, still: bool, seconds: f32) {
        let took = |seconds: f32| if still { 0.0 } else { seconds };
        let paged = home.fit.is_some()
            && !home.front
            && match state.lobby.screen() {
                Screen::Table | Screen::Build => true,
                Screen::SignIn { .. } => state.central_ready() && !state.showing_gateway_hub(),
                _ => false,
            };
        if self.drawn != View::Home && home.view == View::Home {
            // Back from the close table or the book: it goes from over the
            // home.
            self.over = self.drawn;
            self.drawn = View::Home;
            self.back = Tween::at(1.0);
            self.back.send(0.0, took(STEP_BACK), Curve::Out);
        }
        // Play's step comes up out of the home's table like a page, and a page
        // of its own comes up out of it.
        let stands = home.step || home.book;
        let closer = home.view != self.drawn;
        let opened = closer || (self.was_table && !stands);
        self.page = match self.page {
            Some(age) if paged && !still && age < PAGE_WAIT + PAGE_IN => Some(age + seconds),
            None if paged && !still && opened => Some(0.0),
            _ => None,
        };
        self.was_table = home.table() || home.book;
        if self.page.is_none() && closer {
            self.drawn = home.view;
            // Its picture was drawn without the camera all along.
            self.camera = Tween::at(0.0);
        }
        let moved_in = paged && !(stands && self.page.is_none());
        if moved_in && self.camera.goal() < 0.5 {
            self.left = if closer || home.view != View::Close {
                came_from(state).map(Thing::Place)
            } else {
                Some(came_from_the_step(state))
            };
            self.about = match self.left {
                // A page out of the open book.
                Some(_) if home.view == View::Book && !closer => MIDDLE,
                Some(thing) => {
                    let light = thing.light();
                    (light.x, light.y)
                }
                None => ELSEWHERE,
            };
        }
        if moved_in {
            // Without motion there is no camera at all.
            let to = if still { 0.0 } else { 1.0 };
            self.camera.send(to, took(CAMERA_IN), Curve::In);
        } else {
            self.camera.send(0.0, took(CAMERA_OUT), Curve::Out);
        }
        // The words belong to their table alone: not behind a page, and not
        // under the front door either.
        for (words, there) in [
            (&mut self.words, home.front),
            (&mut self.close_words, home.step && self.page.is_none()),
        ] {
            if there {
                words.send(1.0, took(WORDS_IN), Curve::Out);
            } else {
                words.send(0.0, took(WORDS_OUT), Curve::Out);
            }
        }
    }

    /// Lets this much time go by for every light, the camera and the words.
    fn pass(&mut self, seconds: f32) {
        let Self {
            light,
            wide,
            slip,
            camera,
            words,
            close_words,
            back,
            ..
        } = self;
        for tween in
            light
                .iter_mut()
                .chain(wide)
                .chain(slip)
                .chain([camera, words, close_words, back])
        {
            tween.pass(seconds);
        }
    }
}

/// Moves the camera: the whole stage, picture, film and words together.
/// While a page is still coming up, the stage lies over it.
pub(super) fn move_in(
    home: Res<Home>,
    heat: Res<Heat>,
    mut stages: Query<(&mut UiTransform, &mut GlobalZIndex), With<Stage>>,
) {
    let layer = if heat.over_the_page().is_some() {
        OVER
    } else {
        super::scene::UNDER
    };
    let next = home.fit.map_or(UiTransform::IDENTITY, |fit| {
        let closer = CLOSER * heat.camera.now();
        if closer <= 0.0 {
            return UiTransform::IDENTITY;
        }
        // A node grows about its own middle; this keeps `about` where it is.
        let (x, y) = fit.point(heat.about);
        let off = Vec2::new(fit.window.0 * 0.5 - x, fit.window.1 * 0.5 - y) * closer;
        UiTransform {
            scale: Vec2::splat(1.0 + closer),
            translation: Val2::px(off.x, off.y),
            ..default()
        }
    });
    for (mut at, mut z) in &mut stages {
        at.set_if_neq(next);
        z.set_if_neq(layer);
    }
}

/// A letter on the table: its colour at rest and in the light, and how near
/// the flame it lies.
#[derive(Component, Clone, Copy)]
pub(super) struct Letter {
    pub(super) thing: Thing,
    pub(super) rest: Color,
    pub(super) hot: Color,
    pub(super) near: f32,
}

/// Colours the letters: with their place's light, with the flame, and with
/// the page that comes over them.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system: three disjoint queries over one tree
pub(super) fn colour(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    heat: Res<Heat>,
    mut roots: Query<(&super::words::Words, &mut Visibility)>,
    mut fresh: Query<(Entity, &mut super::words::Fresh)>,
    parents: Query<&ChildOf>,
    mut letters: Query<(Entity, &Letter, &mut TextColor, Option<&mut TextShadow>)>,
    mut commands: Commands,
) {
    for (words, mut root) in &mut roots {
        root.set_if_neq(if heat.words(words.0) > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let still = ReduceMotion::on(reduce.as_deref());
    let mut coming = Vec::new();
    for (entity, mut age) in &mut fresh {
        age.0 += time.delta_secs();
        if still || age.0 >= WORDS_FRESH {
            commands.entity(entity).remove::<super::words::Fresh>();
        } else {
            coming.push((entity, age.0 / WORDS_FRESH));
        }
    }
    let flame = if still {
        0.0
    } else {
        flicker(time.elapsed_secs_wrapped())
    };
    for (entity, letter, mut ink, shadow) in &mut letters {
        let shown = heat.words(letter.thing.view());
        if shown <= 0.0 {
            continue;
        }
        let up = if coming.is_empty() {
            1.0
        } else {
            std::iter::successors(Some(entity), |e| parents.get(*e).ok().map(ChildOf::parent))
                .find_map(|e| coming.iter().find(|(c, _)| *c == e))
                .map_or(1.0, |(_, up)| *up)
        };
        let base = letter.rest.mix(&letter.hot, heat.light(letter.thing));
        let warm = 1.0 + WARMTH * flame * letter.near;
        let c = base.to_srgba();
        // To a part in 255: anything finer is written for nobody to see.
        let step = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
        let next = Color::srgba(
            step(c.red * warm),
            step(c.green * warm),
            step(c.blue * warm),
            step(c.alpha * shown * up),
        );
        if ink.0 != next {
            ink.0 = next;
        }
        if let Some(mut shadow) = shadow {
            let edge = super::words::EDGE.with_alpha(step(super::words::EDGE.alpha() * shown * up));
            if shadow.color != edge {
                shadow.color = edge;
            }
        }
    }
}

/// How near the flame a point of the master lies: 1 at it, 0 from thirty per
/// cent away.
pub(super) fn near_the_flame((x, y): (f32, f32)) -> f32 {
    (1.0 - (x - FLAME.0).hypot(y - FLAME.1) / 30.0).max(0.0)
}
