//! The light on the table: what is under the pointer or the keys, how bright
//! it is, how far the camera has moved in, and what that does to the letters.

use super::hand::Pointed;
use super::places::On;
use super::scene::{LIGHTS, Pictures, Stage, shape};
use super::{Home, Said, Thing, View, places};
use crate::lobby::{Hub, LobbyState, Press, Screen};
use crate::shellkit::focus::Stop;
use baylee_client_core::lobby::home::{
    CARDS_BREATH, Curve, FLAME, Fit, Flame, LANTERN, Page, Place, SAND, Stand, Stir, TOWER_LIGHT,
    Touch, Tween, flicker, step,
};
use baylee_client_kit::motion::{ReduceMotion, sanitize_dt};
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;

/// Seconds: a slip of paper rises and sinks, the Tower's window is lit, the
/// camera moves in and out, the words leave with it.
const SLIP_IN: f32 = 0.14;
const SLIP_OUT: f32 = 0.24;
const KINDLES: f32 = 0.4;
/// The ribbon takes its colour in this many seconds.
const DYES: f32 = 0.5;
/// How much of its colour it loses without a connection, and how much of its
/// light it keeps: it must not turn into another league's metal.
const FADES: f32 = 0.25;
const DULLS: f32 = 0.55;
const CAMERA_IN: f32 = 0.26;
const CAMERA_OUT: f32 = 0.16;
/// The same out of a page whose picture goes meanwhile.
const CAMERA_BACK: f32 = 0.34;
const WORDS_IN: f32 = 0.2;
const WORDS_OUT: f32 = 0.12;
/// The stage's layer while it lies over a page: under the top line, which
/// stands still (`shellkit::tokens::z`).
pub(in crate::lobby) const OVER: GlobalZIndex = GlobalZIndex(1);
/// Where the camera moves in for a page that lies on the table nowhere: the
/// middle of the table, per cent of the master.
const ELSEWHERE: (f32, f32) = (50.0, 84.0);
/// The same for a page out of the open book.
const MIDDLE: (f32, f32) = (50.0, 50.0);
/// How much larger the picture is once the camera has moved in.
const CLOSER: f32 = 0.075;
/// In a waiting room everybody sits at the table: what lies along its far
/// edge is out of sight behind the seats, and only its wood is under them.
/// How much larger that is, about the middle of the picture's lowest row.
const SEATED: f32 = 2.17;
const SEAT: (f32, f32) = (50.0, 100.0);
const SITS: f32 = 0.45;
/// The longest a frame counts for. A frame that took longer, because a page
/// was built in it, must not swallow a movement: after it everything goes on
/// from where it was seen last.
const LONGEST: f32 = 0.05;
/// Nor, this soon after a page was opened, for more than this: the frames that
/// build and first draw it are the longest there are, and the camera leapt.
const YOUNG: (f32, f32) = (0.05, 1.0 / 60.0);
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

/// A pointer held down on the table.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Held {
    pub(super) pointer: PointerId,
    /// What it went down on.
    pub(super) thing: Thing,
    /// What letting go of the same thing does.
    pub(super) press: Option<Press>,
}

/// What is hot, and how far everything has got.
#[derive(Resource)]
pub(in crate::lobby) struct Heat {
    /// Where the pointer is on the table.
    pub(super) pointed: Option<Pointed>,
    /// The thing the keys are on, while the focus shows.
    pub(super) keyed: Option<Thing>,
    /// Where the pointer is over the table, on a thing or beside it.
    pub(super) hand: Option<(f32, f32)>,
    /// The pointer that went down on a thing and has not come up yet, and
    /// what it does there.
    pub(super) held: Option<Held>,
    /// The sound of the press that was just made (`sounds::press`).
    pub(super) sounds: Option<super::sounds::Sounds>,
    /// How each thing moves.
    stirs: [Stir; THINGS],
    slip: [Tween; THINGS],
    /// How much of the light in the Tower's window is there.
    window: Tween,
    /// The lantern's flame in the wind of the hand.
    flame: Flame,
    /// The league's metal on the book's ribbon, and how much of it is there:
    /// the ribbon is painted red.
    metal: Vec3,
    dye: Tween,
    camera: Tween,
    /// How far one has sat down at the table of a waiting room.
    seat: Tween,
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
            hand: None,
            flame: Flame::default(),
            held: None,
            sounds: None,
            stirs: [Stir::default(); THINGS],
            slip: [Tween::at(0.0); THINGS],
            window: Tween::at(0.0),
            metal: Vec3::ZERO,
            dye: Tween::at(0.0),
            camera: Tween::at(0.0),
            seat: Tween::at(0.0),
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
        self.stirs[thing.index()].light()
    }

    /// How this thing moves.
    pub(super) const fn stir_of(&self, thing: Thing) -> &Stir {
        &self.stirs[thing.index()]
    }

    /// A key pressed this thing.
    pub(super) const fn tap(&mut self, thing: Thing) {
        self.stirs[thing.index()].tap();
    }

    /// This thing was pressed and cannot be entered.
    pub(super) const fn refuse(&mut self, thing: Thing) {
        self.stirs[thing.index()].refuse();
    }

    /// How far the flame's tip leans to the right, in its own heights.
    pub(super) fn leans(&self) -> f32 {
        self.flame.lean()
    }

    /// The colour of the book's ribbon and how much of it is there.
    pub(super) fn ribbon(&self) -> Vec4 {
        self.metal.extend(self.dye.now())
    }

    /// Dyes the ribbon in the metal of the league the page tells of, and in a
    /// faded one for somebody who is away: half gold over red would be another
    /// league's bronze.
    fn dye(&mut self, page: Option<&Page>, still: bool, seconds: f32) {
        let league = page.and_then(|page| Some((page.league?.metal, page.away())));
        if let Some(([r, g, b], away)) = league {
            let metal = Color::srgb_u8(r, g, b).to_linear();
            let grey = Vec3::splat(metal.luminance());
            let metal = if away {
                metal.to_vec3().lerp(grey, FADES) * DULLS
            } else {
                metal.to_vec3()
            };
            // From one colour into the other, and never by way of the red.
            let near = self.metal.abs_diff_eq(metal, 0.002);
            self.metal = if still || near || self.dye.now() <= 0.0 {
                metal
            } else {
                self.metal.lerp(metal, 1.0 - (-seconds * 4.0 / DYES).exp())
            };
        }
        let much = f32::from(u8::from(league.is_some()));
        self.dye
            .send(much, if still { 0.0 } else { DYES }, Curve::Out);
    }

    /// Where the camera stands: how much larger the picture is, and how far
    /// its middle has moved.
    pub(super) fn stands(&self, fit: &Fit) -> (f32, Vec2) {
        let middle = Vec2::new(fit.window.0, fit.window.1) * 0.5;
        let from = |at| middle - Vec2::from(fit.point(at));
        // A node grows about its own middle; this keeps `about` where it is,
        // and then the seat.
        let closer = CLOSER * self.camera.now();
        let sits = (SEATED - 1.0) * self.seat.now();
        let off = from(self.about) * closer;
        (
            (1.0 + closer) * (1.0 + sits),
            off * (1.0 + sits) + from(SEAT) * sits,
        )
    }

    /// How much larger the picture is for good, while one sits at a table.
    pub(super) fn sits(&self) -> f32 {
        1.0 + (SEATED - 1.0) * self.seat.now()
    }

    /// How much anything on the table has the pointer or the keys, 0 to 1.
    fn busy(&self) -> f32 {
        let most = self.stirs.iter().map(Stir::attention).fold(0.0, f32::max);
        most.min(1.0)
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

    /// The thing the page in front was opened from, or the middle of the table:
    /// per cent of the master.
    pub(in crate::lobby) fn came_out_of(&self) -> (f32, f32) {
        self.left
            .filter(|thing| thing.view() == View::Home)
            .map_or(ELSEWHERE, |thing| {
                let light = thing.light();
                (light.x, light.y)
            })
    }

    /// Which painting still lies over the home, and how much of it.
    pub(in crate::lobby) fn over_the_home(&self) -> Option<(View, f32)> {
        Some((self.over, self.back.now())).filter(|(_, much)| *much > 0.0)
    }

    /// The lights on this table as the shader reads them: where each falls,
    /// and how strongly.
    pub(super) fn lights(&self, view: View) -> ([Vec4; LIGHTS], [Vec4; LIGHTS]) {
        let mut shapes = [Vec4::ZERO; LIGHTS];
        let mut powers = [Vec4::ZERO; LIGHTS];
        let here = Thing::ALL.into_iter().filter(|t| t.view() == view);
        for (at, thing) in here.enumerate() {
            let stir = self.stir_of(thing);
            shapes[at] = shape(thing.light().grown(stir.spread()));
            // What is new breathes by itself, or stands in a steady light.
            let news = stir.news();
            powers[at] = Vec4::X * (stir.light() + 0.3 * news)
                + if stir.breathes() {
                    Vec4::Z * 0.15 * news
                } else {
                    Vec4::ZERO
                };
        }
        if view != View::Home {
            // Nothing is lit there at rest: the step has no chosen kind.
            return (shapes, powers);
        }
        let place = |place: Place| self.stir_of(Thing::Place(place));
        let busy = self.busy();
        shapes[LAMP] = shape(LANTERN);
        powers[LAMP] = Vec4::new(0.10 + CALL * self.calls() + 0.08 * busy, 0.08, 0.0, 0.0);
        shapes[CARDS] = shape(CARDS_BREATH);
        powers[CARDS] = Vec4::W * 0.35 * (1.0 - busy);
        shapes[GLASS] = shape(SAND);
        let sand = place(Place::Tasks);
        let glow = (sand.news() + sand.light()).min(1.0);
        powers[GLASS] = Vec4::new(0.67, 0.0, 0.14, 0.0) * glow;
        shapes[TURRET] = shape(TOWER_LIGHT);
        let kindled = f32::midpoint(1.0, place(Place::Tower).light()) * self.window.now();
        powers[TURRET] = Vec4::new(0.9, 0.04, 0.0, 0.0) * kindled;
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
fn came_from(state: &LobbyState) -> Place {
    if state.book_open() {
        return Place::Profile;
    }
    if state.lobby.awaiting().is_some() && !state.room_away {
        return Place::Play;
    }
    if state.hub == Hub::Challenges {
        if state.echoes.opened {
            Place::Tower
        } else {
            Place::Tasks
        }
    } else if matches!(state.hub, Hub::Play | Hub::Tables | Hub::Gateways) {
        Place::Play
    } else {
        // Where the device has it.
        Place::Ranked
    }
}

/// Reads what has the pointer (`hand::follow`), the focus and the page in
/// front, and lets everything on the table move on by a frame.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(in crate::lobby) fn feel(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    in_use: Option<Res<crate::quality::InUse>>,
    parting: Option<Res<crate::lobby::shell::parting::Parting>>,
    home: Res<Home>,
    said: Res<Said>,
    state: Res<LobbyState>,
    pictures: Option<Res<Pictures>>,
    focus: Option<Res<InputFocus>>,
    visible: Option<Res<InputFocusVisible>>,
    stops: Query<(Entity, &Stop, &On)>,
    mut heat: ResMut<Heat>,
) {
    let still = ReduceMotion::on(reduce.as_deref());
    let quiet = crate::quality::ambient_still(still, in_use.as_deref());
    let heat = heat.bypass_change_detection();
    let was_cold = heat.all_cold();
    heat.keyed = visible
        .is_some_and(|v| v.0)
        .then(|| places::focused(focus.as_deref(), &stops))
        .flatten()
        .map(|(_, thing)| thing);
    let parting = parting.as_deref();
    let seconds = parting.map_or_else(|| passed(&time), |parting| parting.passed(passed(&time)));
    let seconds = if heat.page.is_some_and(|age| age < YOUNG.0) {
        seconds.min(YOUNG.1)
    } else {
        seconds
    };
    for thing in Thing::ALL {
        let touch = heat.touch(thing, &home, &said, quiet);
        let i = thing.index();
        heat.stirs[i].pass(&touch, still, seconds);
        let (to, time) = if heat.stirs[i].wants_its_slip() {
            (1.0, SLIP_IN)
        } else {
            (0.0, SLIP_OUT)
        };
        heat.slip[i].send(to, if still { 0.0 } else { time }, Curve::Out);
    }
    let lit = said.0.stand(Place::Tower) == Stand::Open;
    let kindles = if still { 0.0 } else { KINDLES };
    heat.window
        .send(f32::from(u8::from(lit)), kindles, Curve::Out);
    heat.dye(said.0.page.as_ref(), still, seconds);
    let hand = heat.hand;
    heat.flame.pass(hand, still, seconds);
    if !was_cold && heat.all_cold() {
        heat.cold = time.elapsed_secs_wrapped();
    }
    heat.follow_the_tables(said.0.tables, home.front && !still, seconds);
    let read = pictures.is_none_or(|pictures| pictures.read(home.view));
    let lies = parting.is_some_and(crate::lobby::shell::parting::Parting::lies);
    heat.follow_the_page(&home, &state, (read, lies), still, seconds);
    heat.pass(seconds);
}

/// How much time a frame moves what lies on the table by.
pub(super) fn passed(time: &Time) -> f32 {
    sanitize_dt(time.delta_secs()).min(LONGEST)
}

impl Heat {
    /// What touches a thing in this frame.
    fn touch(&self, thing: Thing, home: &Home, said: &Said, quiet: bool) -> Touch {
        let shows = home.shows(thing);
        let on_it = self.pointed.filter(|on| shows && on.thing == thing);
        let stand = said.0.of(thing);
        Touch {
            pointed: on_it.map(|on| thing.on_it(on.at)),
            keyed: shows && self.keyed == Some(thing),
            elsewhere: self.pointed.is_some_and(|on| on.thing != thing),
            down: on_it.is_some() && self.held.is_some_and(|held| held.thing == thing),
            answers: places::answers(thing, stand),
            stand,
            fresh: said.0.fresh(thing),
            quiet,
        }
    }

    /// The page in front, and what it does to the picture: which of the two
    /// paintings stands behind it, how the one gives way to the other, how
    /// far the camera is in, and which words are there.
    ///
    /// A painting that is not `read` yet is waited for: the table one comes
    /// from stands until then. While the picture of the page one leaves `lies`
    /// over everything, the painting behind that page is in it.
    fn follow_the_page(
        &mut self,
        home: &Home,
        state: &LobbyState,
        (read, lies): (bool, bool),
        still: bool,
        seconds: f32,
    ) {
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
            if lies {
                // One steps back from the thing one went in to.
                self.about = self.came_out_of();
                self.camera = Tween::at(1.0);
            } else {
                self.back = Tween::at(1.0);
                self.back.send(0.0, took(STEP_BACK), Curve::Out);
            }
        }
        // Play's step comes up out of the home's table like a page, and a page
        // of its own comes up out of it.
        let stands = home.step || home.book;
        let closer = home.view != self.drawn;
        // Under the picture of the page one leaves it does so at once: the bare
        // painting was seen between the two of them.
        let opened = closer || (self.was_table && !stands && !lies);
        self.page = match self.page {
            Some(age) if paged && !still && closer && !read => Some((age + seconds).min(PAGE_WAIT)),
            Some(age) if paged && !still && age < PAGE_WAIT + PAGE_IN => Some(age + seconds),
            None if paged && !still && opened => Some(0.0),
            _ => None,
        };
        self.was_table = home.table() || home.book;
        if self.page.is_none() && closer && read {
            self.drawn = home.view;
            if stands {
                // Its picture was drawn without the camera all along.
                self.camera = Tween::at(0.0);
            }
        }
        let seated = f32::from(u8::from(home.room));
        self.seat.send(seated, took(SITS), Curve::Out);
        let moved_in = paged && !(stands && self.page.is_none());
        if moved_in && self.camera.goal() < 0.5 {
            self.left = if closer || home.view != View::Close {
                Some(Thing::Place(came_from(state)))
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
            let out = if lies { CAMERA_BACK } else { CAMERA_OUT };
            self.camera.send(0.0, took(out), Curve::Out);
        }
        // The cards go along to the page they were pressed for, and lie in
        // their box again when nobody sees it.
        let play = Thing::Place(Place::Play);
        self.stirs[play.index()].leave(self.page.is_some() && self.left == Some(play));
        // The words belong to their table alone: not behind a page, and not
        // under the front door either.
        for (words, there) in [
            (&mut self.words, home.front),
            (
                &mut self.close_words,
                home.step && self.page.is_none() && self.drawn == View::Close,
            ),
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
            slip,
            window,
            dye,
            camera,
            seat,
            words,
            close_words,
            back,
            ..
        } = self;
        for tween in slip
            .iter_mut()
            .chain([window, dye, camera, seat, words, close_words, back])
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
        let (closer, off) = heat.stands(&fit);
        if closer <= 1.0 {
            return UiTransform::IDENTITY;
        }
        UiTransform {
            scale: Vec2::splat(closer),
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
