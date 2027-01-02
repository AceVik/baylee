//! The one surface a call has at a time: the card that rings, the bar while
//! one talks, and the window with the picture ([`super::picture`]).
use super::{
    Act, Away, Call, Calls, End, Lang, P, Placed, Press, Shape, Sheet, Size, Stage, clock,
    hold::{Grip, LEAST, MARGIN, within},
    parts::{Clock, Pen, Ring, Round, Tone, row},
    picture, talked, zoom,
    zoom::{finger, z, zpx},
};
use crate::{
    DuelPhase,
    hud::{StackPanel, UiFonts, glyph},
    shellkit::{
        InputClass, glass,
        look::{DUSK, Look, TAVERN},
        pointer::Grabbable,
        surfaces, tokens,
    },
    social::{fade, window},
};
use bevy::{
    ecs::system::SystemParam,
    math::Rect,
    picking::hover::PickingInteraction,
    prelude::*,
    ui::{RelativeCursorPosition, UiGlobalTransform},
};

/// The one surface a call has at a time.
#[derive(Component)]
pub(super) struct Surface;

/// Which face a call wears.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Face {
    /// It rings, or nobody took it.
    Card,
    /// One talks, and where a picture was made small.
    Bar,
    Window,
    Full,
}

/// Somebody's picture is there or on its way.
pub(super) fn pictured(call: &Call) -> bool {
    [&call.theirs, &call.own]
        .into_iter()
        .any(|side| side.camera || side.picture.is_some())
}

/// The face of `call`, which wore `was` until now.
pub(super) fn face_of(call: &Call, size: Size, was: Option<Face>) -> Face {
    match call.stage {
        Stage::Incoming | Stage::Outgoing { .. } => Face::Card,
        // What had begun ends where it was, as a bar.
        Stage::Over(_) if matches!(was, None | Some(Face::Card)) && call.since.is_none() => {
            Face::Card
        }
        Stage::Over(_) => Face::Bar,
        _ if !pictured(call) || size == Size::Bar => Face::Bar,
        _ if size == Size::Full => Face::Full,
        _ => Face::Window,
    }
}

/// The card's and the bar's measures. Both keep their width while the words
/// in them change, so that nothing beside them moves.
struct Small {
    disc: f32,
    button: f32,
    gap: f32,
    words: f32,
    text: (f32, f32),
    pad: Vec2,
}

/// The card in the lobby of a desktop.
const CARD: Small = Small {
    disc: 60.,
    button: 46.,
    gap: 10.,
    words: 164.,
    text: (17., 13.),
    pad: Vec2::new(18., 15.),
};
/// The card over a game and on a phone.
const CARD_SMALL: Small = Small {
    disc: 42.,
    button: 36.,
    gap: 8.,
    words: 142.,
    text: (14., 12.),
    pad: Vec2::new(12., 10.),
};
const BAR: Small = Small {
    disc: 36.,
    button: 34.,
    gap: 6.,
    words: 126.,
    text: (13.5, 12.),
    pad: Vec2::new(9., 6.),
};
/// The line's sign in a bar.
const SIGN: f32 = 26.;
/// The air between a surface's three parts.
const AIR: f32 = 12.;

impl Small {
    fn of(face: Face, small: bool) -> &'static Self {
        match face {
            Face::Bar => &BAR,
            _ if small => &CARD_SMALL,
            _ => &CARD,
        }
    }

    /// As wide as its parts, with `buttons` and the line's sign.
    fn wide(&self, buttons: u8, sign: bool) -> f32 {
        let n = f32::from(buttons);
        let sign = if sign { finger(SIGN) + AIR } else { 0. };
        2. * self.pad.x
            + 2.
            + self.disc
            + 2. * AIR
            + self.words
            + sign
            + n * finger(self.button)
            + (n - 1.).max(0.) * self.gap
    }

    fn high(&self) -> f32 {
        2. * self.pad.y + 2. + self.disc.max(finger(self.button))
    }
}

/// How many buttons the card or the bar has.
fn buttons(call: &Call, face: Face) -> u8 {
    match call.stage {
        Stage::Incoming => 2 + u8::from(call.film),
        Stage::Outgoing { .. } | Stage::Over(End::Elsewhere) => 1,
        Stage::Over(_) => 2,
        _ if face == Face::Bar => 4 + u8::from(pictured(call)),
        _ => 0,
    }
}

/// The buttons of a call that rings or is over.
fn answers(c: &mut Commands, pen: &Pen, call: &Call, side: f32) -> Vec<Entity> {
    let round = |mark, tip, act, tone| Round {
        mark,
        tip,
        act,
        tone,
        side,
    };
    match call.stage {
        Stage::Incoming => {
            let no = round(glyph::PHONE_END, P::CallDecline, Some(Act::End), Tone::End);
            let mut all = vec![pen.round(c, Press::Decline, &no)];
            let (tip, tone) = if call.film {
                (P::CallAcceptVoice, Tone::Plain)
            } else {
                (P::CallAccept, Tone::Take)
            };
            let act = (!call.film).then_some(Act::Answer);
            let voice = round(glyph::PHONE, tip, act, tone);
            all.push(pen.round(c, Press::Take { film: false }, &voice));
            if call.film {
                let film = round(
                    glyph::VIDEO,
                    P::CallAcceptVideo,
                    Some(Act::Answer),
                    Tone::Take,
                );
                all.push(pen.round(c, Press::Take { film: true }, &film));
            }
            all
        }
        Stage::Outgoing { .. } => {
            let end = round(glyph::PHONE_END, P::CallHangUp, Some(Act::End), Tone::End);
            vec![pen.round(c, Press::HangUp, &end)]
        }
        Stage::Over(end) => {
            let mut all = Vec::new();
            if end != End::Elsewhere {
                let again = Press::Ring {
                    tag: call.tag.clone(),
                    film: call.film,
                };
                let (mark, tip) = (
                    if call.film {
                        glyph::VIDEO
                    } else {
                        glyph::PHONE
                    },
                    if end == End::Missed {
                        P::CallBack
                    } else {
                        P::CallAgain
                    },
                );
                all.push(pen.round(c, again, &round(mark, tip, None, Tone::Take)));
            }
            let close = round(glyph::CLOSE, P::CallClose, Some(Act::End), Tone::Plain);
            all.push(pen.round(c, Away, &close));
            all
        }
        _ => Vec::new(),
    }
}

/// The card or the bar: the portrait, the words, and what can be done.
fn small(c: &mut Commands, pen: &Pen, root: Entity, call: &Call, now: &Now) {
    let (face, sheet) = (now.face, now.sheet);
    let s = Small::of(face, now.small);
    let portrait = pen.face(c, &call.handle, s.disc);
    let words = pen.words(c, call, s.text);
    let mut kids = vec![portrait, words];
    let tools = if matches!(call.stage, Stage::Talking | Stage::Mending) {
        kids.push(pen.bars(c, super::line(call), SIGN, sheet == Some(Sheet::Line)));
        let mut tools = Vec::new();
        if pictured(call) {
            tools.push(pen.show(c, Size::Window, glyph::EXPAND, P::CallLarger, s.button));
        }
        tools.extend(pen.controls(c, call, s.button, sheet == Some(Sheet::Devices)));
        tools
    } else {
        answers(c, pen, call, s.button)
    };
    kids.push(row(c, &tools, s.gap));
    c.entity(root).add_children(&kids);
}

/// What the surface is drawn from, apart from what moves all the time. What
/// differs here draws it anew.
struct Now {
    face: Face,
    /// The small card: at a table, and on a phone.
    small: bool,
    sheet: Option<Sheet>,
}

/// The glass, and what on it a call keeps clear of.
#[derive(SystemParam)]
pub(super) struct Ground<'w, 's> {
    fonts: Res<'w, UiFonts>,
    zoom: Res<'w, zoom::Zoom>,
    shell: Option<Res<'w, zoom::Shell>>,
    input: Option<Res<'w, InputClass>>,
    phase: Option<Res<'w, State<DuelPhase>>>,
    settings: Option<Res<'w, crate::settings::ClientSettings>>,
    windows: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
    scale: Option<Res<'w, UiScale>>,
    stack: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<StackPanel>>,
}

impl Ground<'_, '_> {
    pub(super) fn at_table(&self) -> bool {
        self.phase
            .as_ref()
            .is_some_and(|phase| *phase.get() != DuelPhase::Closed)
    }

    pub(super) fn glass(&self) -> Vec2 {
        let scale = self.scale.as_deref().map_or(1., |scale| scale.0);
        self.windows
            .iter()
            .next()
            .map_or(Vec2::new(1280., 720.), |w| {
                Vec2::new(w.width(), w.height()) / scale
            })
    }

    pub(super) fn zoom(&self) -> zoom::Zoom {
        *self.zoom
    }

    pub(super) fn pen(&self) -> Pen<'_> {
        Pen {
            fonts: &self.fonts,
            look: if self.at_table() { &DUSK } else { &TAVERN },
            lang: self
                .settings
                .as_ref()
                .map_or(Lang::En, |settings| Lang::of(&settings.lang)),
            touch: self.input.as_deref() == Some(&InputClass::Touch),
        }
    }

    /// Where a surface of `size` stands that nobody has moved. In the lobby
    /// it hangs under the middle of the header; at a table it lies in the
    /// upper right corner, which the hand, the questions and the answers leave
    /// free, and beside the stack where that is open there.
    pub(super) fn home(&self, size: Vec2, glass: Vec2) -> Vec2 {
        if !self.at_table() {
            let header = self.shell.as_deref().map_or(62., |shell| shell.0.header);
            return Vec2::new((glass.x - size.x) / 2., header + MARGIN);
        }
        let mut at = Vec2::new(glass.x - size.x - MARGIN, MARGIN);
        for (node, place) in &self.stack {
            let scale = node.inverse_scale_factor();
            let stack = Rect::from_center_size(place.translation * scale, node.size() * scale);
            let here = Rect::from_corners(at, at + size);
            if stack.size().min_element() > 0. && !stack.intersect(here).is_empty() {
                at.x = (stack.min.x - size.x - 8.).max(0.);
            }
        }
        at
    }
}

#[derive(Default)]
pub(super) struct Stood {
    root: Option<Entity>,
    shape: Option<Shape>,
}

/// Draws the call's surface, and keeps it whole on the glass.
pub(super) fn stand(
    mut c: Commands,
    (calls, mut placed): (Res<Calls>, ResMut<Placed>),
    mut stood: Local<Stood>,
    ground: Ground,
    mut nodes: Query<&mut Node, With<Surface>>,
) {
    let placed = placed.bypass_change_detection();
    let Some(call) = &calls.call else {
        if let Some(root) = stood.root.take() {
            fade::leave(&mut c, root, 0.18);
            stood.shape = None;
            placed.sheet = None;
            placed.walking = false;
        }
        return;
    };
    let pen = ground.pen();
    let _scope = zoom::Scope::new(ground.zoom());
    placed.at_table = ground.at_table();
    placed.glass = ground.glass();
    let glass = placed.glass;
    if !matches!(call.stage, Stage::Talking | Stage::Mending) && placed.held.is_none() {
        placed.sheet = None;
    }
    let now = Now {
        face: face_of(
            call,
            calls.size,
            stood.shape.as_ref().map(|shape| shape.face),
        ),
        small: placed.at_table || zoom::a_sheet(),
        sheet: placed.sheet,
    };
    let shape = Shape::of(call, &now, &pen, ground.zoom());
    if stood.shape.as_ref() != Some(&shape) {
        let fresh = stood.root.is_none();
        if let Some(old) = stood.root.take() {
            c.entity(old).despawn();
        }
        let root = base(&mut c, now.face, now.small, pen.look);
        match now.face {
            Face::Card | Face::Bar => small(&mut c, &pen, root, call, &now),
            Face::Window | Face::Full => {
                picture::build(&mut c, &pen, root, call, now.face == Face::Full, now.sheet);
            }
        }
        if fresh {
            fade::appear(&mut c, root, 0.18);
            placed.still = 0.;
        }
        stood.root = Some(root);
        stood.shape = Some(shape);
    }
    let spot = *placed.spot();
    let to = match now.face {
        Face::Full => Rect::from_corners(Vec2::ZERO, glass),
        Face::Window => {
            let least = LEAST * ground.zoom().0;
            let rect = spot.window.unwrap_or_else(|| {
                let size = picture::home(glass, placed.at_table);
                let at = ground.home(size, glass);
                Rect::from_corners(at, at + size)
            });
            within(rect, least, glass)
        }
        face => {
            let s = Small::of(face, now.small);
            let sign = matches!(call.stage, Stage::Talking | Stage::Mending);
            let size = Vec2::new(z(s.wide(buttons(call, face), sign)), z(s.high()));
            let size = size.min(glass);
            let at = match spot.small {
                Some(middle) => Vec2::new(middle.x - size.x / 2., middle.y),
                None => ground.home(size, glass),
            };
            within(Rect::from_corners(at, at + size), Vec2::ZERO, glass)
        }
    };
    placed.drawn = to;
    let Some(mut node) = stood.root.and_then(|root| nodes.get_mut(root).ok()) else {
        // It was drawn in this frame: the next one finds it.
        if let Some(root) = stood.root {
            c.entity(root)
                .entry::<Node>()
                .and_modify(move |mut node| lay(&mut node, to));
        }
        return;
    };
    let mut want = node.clone();
    lay(&mut want, to);
    if *node != want {
        *node = want;
    }
}

fn lay(node: &mut Node, to: Rect) {
    (node.left, node.top) = (Val::Px(to.min.x), Val::Px(to.min.y));
    (node.width, node.height) = (Val::Px(to.width()), Val::Px(to.height()));
}

fn base(c: &mut Commands, face: Face, small: bool, look: &'static Look) -> Entity {
    let pictured = matches!(face, Face::Window | Face::Full);
    let pad = if pictured {
        UiRect::ZERO
    } else {
        let pad = Small::of(face, small).pad;
        UiRect::axes(zpx(pad.x), zpx(pad.y))
    };
    let id = c
        .spawn((
            Surface,
            face,
            Grip::Body,
            RelativeCursorPosition::default(),
            PickingInteraction::default(),
            Pickable::default(),
            Node {
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                column_gap: zpx(AIR),
                padding: pad,
                border: UiRect::all(px(if face == Face::Full { 0. } else { 1. })),
                border_radius: match face {
                    Face::Card | Face::Window => BorderRadius::all(zpx(tokens::RADIUS_PANEL)),
                    Face::Bar => BorderRadius::MAX,
                    Face::Full => BorderRadius::ZERO,
                },
                ..default()
            },
            window::stacked(40),
        ))
        .id();
    if pictured {
        c.entity(id)
            .insert(BackgroundColor(Color::srgb(0.03, 0.03, 0.035)));
    } else {
        c.entity(id).insert((
            BackgroundColor(Color::NONE),
            glass::ground_of(look, glass::Density::Reading),
        ));
    }
    if face != Face::Full {
        c.entity(id).insert((
            Grabbable::default(),
            glass::rim_of(look),
            surfaces::elevation_floating(),
        ));
    }
    id
}

/// What moves all the time: the clock and the rings.
pub(super) fn live(
    calls: Res<Calls>,
    time: Res<Time<Real>>,
    ground: Ground,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut clocks: Query<&mut Text, With<Clock>>,
    mut rings: Query<(&Ring, &mut BorderColor, Option<&mut UiTransform>)>,
) {
    let Some(call) = &calls.call else {
        return;
    };
    if matches!(call.stage, Stage::Talking) {
        let now = clock(talked(call));
        for mut text in &mut clocks {
            if text.0 != now {
                text.0.clone_from(&now);
            }
        }
    }
    let accent = ground.pen().look.accent;
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (ring, mut edge, shape) in &mut rings {
        let (strength, swell) = swell(call, *ring, time.elapsed_secs(), still);
        // In steps no eye can tell, so that a voice that holds writes nothing.
        let strength = (strength * 64.).round() / 64.;
        let ink = BorderColor::all(accent.with_alpha(strength));
        if *edge != ink {
            *edge = ink;
        }
        let Some(mut shape) = shape else { continue };
        let scale = Vec2::splat(1. + swell);
        if shape.scale != scale {
            shape.scale = scale;
        }
    }
}

/// How strong a ring is drawn, and how much it has grown.
fn swell(call: &Call, ring: Ring, seconds: f32, still: bool) -> (f32, f32) {
    match (call.stage, ring) {
        (Stage::Incoming | Stage::Outgoing { .. }, Ring::Theirs) if still => (0.8, 0.),
        (Stage::Incoming | Stage::Outgoing { .. }, Ring::Theirs) => {
            // One wave a second and a half, going out as it grows.
            let wave = (seconds / 1.5).fract();
            ((1. - wave) * 0.9, wave * 0.24)
        }
        (Stage::Talking, Ring::Theirs) if !call.theirs.muted => {
            let level = call.theirs.level.clamp(0., 1.);
            (level.sqrt(), if still { 0. } else { level * 0.06 })
        }
        (Stage::Talking, Ring::Own) if !call.own.muted && !call.deaf => {
            (call.own.level.clamp(0., 1.).sqrt(), 0.)
        }
        _ => (0., 0.),
    }
}

impl Shape {
    fn of(call: &Call, now: &Now, pen: &Pen, zoom: zoom::Zoom) -> Self {
        Self {
            handle: call.handle.clone(),
            stage: call.stage,
            line: super::line(call),
            switches: [
                call.film,
                call.own.muted,
                call.own.camera,
                call.theirs.muted,
                call.theirs.camera,
                call.theirs.held,
                call.deaf,
                call.blind,
                now.small,
                pen.touch,
                std::ptr::eq(pen.look, &raw const DUSK),
            ],
            pictures: [&call.theirs, &call.own].map(|s| s.picture.as_ref().map(Handle::id)),
            face: now.face,
            sheet: now.sheet,
            lang: pen.lang,
            zoom,
        }
    }
}
