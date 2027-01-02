//! The window with the picture: the other side fills it, one's own stands in
//! its corner, and the controls lie over both while the pointer moves.
use super::{
    Call, Calls, P, Placed, Size,
    draw::{Face, Surface},
    hint_bundle,
    hold::{self, Grip},
    parts::{Pen, row},
    zoom::{self, fpx, z, zpx},
};
use crate::{
    hud::{glyph, tf},
    shellkit::tokens,
    social::{fade, media::Film, pull},
    ui_button::UiButton,
};
use bevy::{
    ecs::system::SystemParam, math::Rect, picking::hover::PickingInteraction, prelude::*,
    ui::RelativeCursorPosition,
};

/// The other side's picture.
#[derive(Component)]
pub(super) struct Theirs;

/// One's own picture, and the picture's own frame.
#[derive(Component)]
pub(super) struct Own;

/// What goes when the pointer rests over a picture.
#[derive(Component)]
pub(super) struct Over;

/// What stands in the middle of the window: between its head and its buttons,
/// and beside one's own picture where that lies over the buttons.
#[derive(Component)]
pub(super) struct Middle;

/// The other side's portrait, which is smaller in a low window.
#[derive(Component)]
pub(super) struct Portrait;

/// How long the controls stay after the last move, in seconds.
const REST: f32 = 3.;

/// The sizes of the window's controls. Over the whole glass they are larger.
struct Sizes {
    name: (f32, f32),
    head: f32,
    tool: f32,
    gap: f32,
    face: f32,
}

const WINDOW: Sizes = Sizes {
    name: (14., 12.5),
    head: 30.,
    tool: 38.,
    gap: 10.,
    face: 88.,
};
const FULL: Sizes = Sizes {
    name: (17., 14.),
    head: 36.,
    tool: 50.,
    gap: 16.,
    face: 148.,
};

const fn sizes(full: bool) -> &'static Sizes {
    if full { &FULL } else { &WINDOW }
}

/// A dark strip at the head or the foot that gives its words and buttons a
/// ground over any picture.
fn strip(c: &mut Commands, top: bool, full: bool, kids: &[Entity]) -> Entity {
    let dark = |alpha: f32| Color::srgba(0., 0., 0., alpha);
    let round = if full {
        Val::ZERO
    } else {
        zpx(tokens::RADIUS_PANEL - 1.)
    };
    c.spawn((
        Over,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: if top { px(0) } else { Val::Auto },
            bottom: if top { Val::Auto } else { px(0) },
            padding: if top {
                UiRect::new(zpx(14.), zpx(10.), zpx(9.), zpx(24.))
            } else {
                UiRect::new(zpx(14.), zpx(14.), zpx(30.), zpx(12.))
            },
            align_items: AlignItems::Center,
            justify_content: if top {
                JustifyContent::Start
            } else {
                JustifyContent::Center
            },
            column_gap: zpx(8.),
            border_radius: if top {
                BorderRadius::top(round)
            } else {
                BorderRadius::bottom(round)
            },
            ..default()
        },
        BackgroundGradient::from(LinearGradient {
            angle: if top {
                LinearGradient::TO_BOTTOM
            } else {
                LinearGradient::TO_TOP
            },
            stops: vec![
                ColorStop::percent(dark(0.72), 0.),
                ColorStop::percent(dark(0.5), 55.),
                ColorStop::percent(dark(0.), 100.),
            ],
            ..default()
        }),
        Pickable::IGNORE,
    ))
    .add_children(kids)
    .id()
}

/// A line over the middle of the picture: why it stands still, or that no one
/// is heard.
fn note(c: &mut Commands, pen: &Pen, mark: char, words: P) -> Entity {
    let icon = pen.icon(c, mark, 13., pen.look.ink);
    let text = c
        .spawn((
            Text::new(words.text(pen.lang)),
            tf(pen.fonts, z(13.)),
            TextColor(pen.look.ink),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    let pill = c
        .spawn((
            Node {
                max_width: percent(86),
                align_items: AlignItems::Center,
                column_gap: zpx(8.),
                padding: UiRect::axes(zpx(14.), zpx(8.)),
                border_radius: BorderRadius::all(zpx(18.)),
                ..default()
            },
            BackgroundColor(Color::srgba(0., 0., 0., 0.62)),
            Pickable::IGNORE,
        ))
        .add_children(&[icon, text])
        .id();
    middle(c, pill)
}

fn middle(c: &mut Commands, kid: Entity) -> Entity {
    c.spawn((
        Middle,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .add_child(kid)
    .id()
}

/// The other side's picture, or their portrait, and one's own in the corner.
fn images(c: &mut Commands, pen: &Pen, call: &Call, full: bool) -> Vec<Entity> {
    let mut kids = Vec::new();
    if let Some(film) = &call.theirs.picture {
        kids.push(
            c.spawn((
                Theirs,
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                MaterialNode(film.clone()),
                Pickable::IGNORE,
            ))
            .id(),
        );
        if call.theirs.held {
            kids.push(note(c, pen, glyph::PAUSE, P::CallHeld));
        }
    } else {
        let face = pen.face(c, &call.handle, sizes(full).face);
        c.entity(face).insert((Portrait, UiTransform::default()));
        kids.push(middle(c, face));
    }
    if let Some(film) = &call.own.picture {
        kids.push(
            c.spawn((
                Own,
                Node {
                    position_type: PositionType::Absolute,
                    border: UiRect::all(zpx(1.5)),
                    border_radius: BorderRadius::all(zpx(9.)),
                    ..default()
                },
                BorderColor::all(pen.look.ink.with_alpha(0.4)),
                BoxShadow::new(
                    Color::srgba(0., 0., 0., 0.5),
                    Val::ZERO,
                    zpx(2.),
                    Val::ZERO,
                    zpx(10.),
                ),
                MaterialNode(film.clone()),
                Pickable::IGNORE,
            ))
            .id(),
        );
    }
    kids
}

/// Builds the window, or the whole glass.
pub(super) fn build(
    c: &mut Commands,
    pen: &Pen,
    root: Entity,
    call: &Call,
    full: bool,
    sheet: Option<super::Sheet>,
) {
    let s = sizes(full);
    let mut kids = images(c, pen, call, full);
    let words = pen.words(c, call, s.name, pen.look.ink.with_alpha(0.86));
    let mut head = vec![words];
    if call.theirs.muted {
        let icon = pen.icon(c, glyph::MICROPHONE_OFF, s.head * 0.5, pen.look.ink);
        head.push(
            c.spawn((
                Node {
                    width: fpx(s.head),
                    height: fpx(s.head),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                hint_bundle(P::CallTheirMute.text(pen.lang)),
            ))
            .add_child(icon)
            .id(),
        );
    }
    let line = sheet == Some(super::Sheet::Line);
    head.push(pen.bars(c, super::line(call), s.head, line));
    head.push(pen.show(c, Size::Bar, glyph::WINDOW_MIN, P::CallSmaller, s.head));
    head.push(if full {
        pen.show(c, Size::Window, glyph::COMPRESS, P::CallWindow, s.head)
    } else {
        pen.show(c, Size::Full, glyph::EXPAND, P::CallFull, s.head)
    });
    kids.push(strip(c, true, full, &head));
    let devices = sheet == Some(super::Sheet::Devices);
    let tools = pen.controls(c, call, s.tool, devices);
    let tools = row(c, &tools, s.gap);
    kids.push(strip(c, false, full, &[tools]));
    if !full {
        kids.push(pull::grips(c, Grip::Pull));
    }
    c.entity(root).add_children(&kids);
}

/// Where a picture lies in `room`, and the piece of it that is shown there.
/// It covers the room, and where that would hide more than a fifth of its
/// height or its width, a phone held upright say, it stands in it whole.
fn lay(picture: Vec2, room: Vec2) -> (Rect, Option<Rect>) {
    let (fit, cover) = (
        (room / picture).min_element(),
        (room / picture).max_element(),
    );
    if fit / cover >= 0.8 {
        let seen = room / cover;
        let crop = Rect::from_center_size(picture / 2., seen);
        (Rect::from_corners(Vec2::ZERO, room), Some(crop))
    } else {
        (Rect::from_center_size(room / 2., picture * fit), None)
    }
}

/// How large one's own picture is in `room`, and how far from its lower right
/// corner it stands: beside the buttons where there is room for both, over
/// them where not.
fn corner(picture: Vec2, room: Vec2, full: bool) -> (Vec2, Vec2) {
    let s = sizes(full);
    let long = (room.x * 0.2)
        .clamp(z(72.), z(300.))
        .min(room.y * 0.34 * 16. / 9.);
    let size = picture * (long / picture.max_element());
    let edge = z(if full { 20. } else { 10. });
    let tools = 4. * z(zoom::finger(s.tool)) + 3. * z(s.gap);
    let beside = (room.x - tools) / 2. >= size.x + edge + z(10.);
    let up = if beside {
        edge
    } else {
        z(zoom::finger(s.tool)) + z(12. + 12.)
    };
    (size, Vec2::new(edge, up))
}

/// What the middle keeps free at the right, the top and the bottom, and how
/// much of its size the portrait has there. `own` is one's own picture, as
/// [`corner`] lays it.
fn inner(room: Vec2, own: Option<(Vec2, Vec2)>, full: bool) -> ([f32; 3], f32) {
    let s = sizes(full);
    let (top, buttons) = (z(zoom::finger(s.head) + 12.), z(zoom::finger(s.tool) + 16.));
    let right = own
        .filter(|(_, from)| from.y >= buttons)
        .map_or(0., |(size, from)| size.x + from.x + z(8.));
    // The ring of the portrait lies four round it.
    let fits = (room.y - top - buttons) / z(s.face + 8.);
    ([right, top, buttons], fits.clamp(0.4, 1.))
}

/// The [`Middle`] and the [`Portrait`] in it.
type Inside<'w, 's> = (
    Query<'w, 's, &'static mut Node, (With<Middle>, Without<Theirs>, Without<Own>)>,
    Query<'w, 's, &'static mut UiTransform, With<Portrait>>,
);

type Picture<'a> = (&'a MaterialNode<Film>, &'a mut Node, &'a ComputedNode);

/// How bright a picture is that stands still: it must not pass for a live one.
const HELD: f32 = 0.5;

/// Lays both pictures into the surface, and says how large theirs is, or would
/// be if it was there.
#[allow(clippy::too_many_arguments)] // a Bevy system: both pictures and what lies over them
pub(super) fn fill(
    zoom: Res<zoom::Zoom>,
    placed: Res<Placed>,
    faces: Query<(&Face, &ComputedNode), With<Surface>>,
    films: Option<ResMut<Assets<Film>>>,
    mut theirs: Query<Picture, (With<Theirs>, Without<Own>)>,
    mut own: Query<Picture, With<Own>>,
    (mut middles, mut portraits): Inside,
    mut calls: ResMut<Calls>,
) {
    let Some(mut films) = films else { return };
    let _scope = zoom::Scope::new(*zoom);
    let (face, pixels) = match faces.iter().next() {
        Some((face, drawn)) => (Some(*face), drawn.inverse_scale_factor().recip()),
        None => (None, 1.),
    };
    let full = face == Some(Face::Full);
    let held = calls.call.as_ref().is_some_and(|call| call.theirs.held);
    // The window's rim lies round its picture.
    let room = placed.drawn.size() - Vec2::splat(if full { 0. } else { 2. });
    let size_of = |films: &Assets<Film>, film: &MaterialNode<Film>| {
        let size = films.get(&film.0).map(Film::size);
        size.filter(|size| size.min_element() > 0.)
    };
    let mut seen = UVec2::ZERO;
    if room.min_element() > 0. && matches!(face, Some(Face::Window | Face::Full)) {
        seen = (room * pixels).as_uvec2();
        for (film, mut node, drawn) in &mut theirs {
            let Some(size) = size_of(&films, film) else {
                continue;
            };
            let (at, crop) = lay(size, room);
            let light = if held { HELD } else { 1. };
            // Writing it costs the graphics card a little, so only if need be.
            if let Some(next) = films.get(&film.0).and_then(|film| film.shows(crop, light)) {
                let _ = films.insert(film.0.id(), next);
            }
            let round = if full || crop.is_none() {
                BorderRadius::ZERO
            } else {
                BorderRadius::all(zpx(tokens::RADIUS_PANEL - 1.))
            };
            place(
                &mut node,
                [at.min.x, at.min.y, at.width(), at.height()],
                round,
                false,
            );
            // The whole of it, with what the window cuts off.
            let part = crop.map_or(Vec2::ONE, |crop| size / crop.size());
            seen = (drawn.size() * part).as_uvec2();
        }
        let mut mine = None;
        for (film, mut node, _) in &mut own {
            let Some(size) = size_of(&films, film) else {
                continue;
            };
            let (size, from) = corner(size, room, full);
            mine = Some((size, from));
            let round = BorderRadius::all(zpx(9.));
            place(&mut node, [from.x, from.y, size.x, size.y], round, true);
        }
        let ([right, top, bottom], fits) = inner(room, mine, full);
        let free = UiRect::new(px(0), px(right), px(top), px(bottom));
        for mut node in &mut middles {
            if node.padding != free {
                node.padding = free;
            }
        }
        for mut portrait in &mut portraits {
            if portrait.scale != Vec2::splat(fits) {
                portrait.scale = Vec2::splat(fits);
            }
        }
    }
    if calls.seen != seen {
        calls.seen = seen;
    }
}

/// Writes a place only where it is another one. `from_end` measures from the
/// lower right corner.
fn place(node: &mut Mut<Node>, to: [f32; 4], round: BorderRadius, from_end: bool) {
    let [x, y, w, h] = to.map(Val::Px);
    let now = if from_end {
        [node.right, node.bottom, node.width, node.height]
    } else {
        [node.left, node.top, node.width, node.height]
    };
    if now == [x, y, w, h] && node.border_radius == round {
        return;
    }
    if from_end {
        (node.right, node.bottom) = (x, y);
    } else {
        (node.left, node.top) = (x, y);
    }
    (node.width, node.height, node.border_radius) = (w, h, round);
}

/// What the pointer rests on.
#[derive(SystemParam)]
pub(super) struct Under<'w, 's> {
    buttons: Query<'w, 's, (Entity, &'static PickingInteraction), With<UiButton>>,
    above: Query<'w, 's, &'static ChildOf>,
}

impl Under<'_, '_> {
    /// Whether it is a button that lies in something of this kind.
    fn any(&self, kind: impl Fn(Entity) -> bool) -> bool {
        self.buttons.iter().any(|(button, at)| {
            *at != PickingInteraction::None && self.above.iter_ancestors(button).any(&kind)
        })
    }
}

/// Over a picture the controls go after three quiet seconds, and with the
/// pointer's next move, a finger or the keyboard they are there again. Under a
/// pointer that rests on one of them they stay: its next press is meant for it.
pub(super) fn rest(
    mut c: Commands,
    (calls, mut placed): (Res<Calls>, ResMut<Placed>),
    (time, touches): (Res<Time<Real>>, Option<Res<Touches>>),
    surface: Query<&RelativeCursorPosition, With<Surface>>,
    strips: Query<(Entity, &Visibility, Option<&fade::Fade>), With<Over>>,
    under: Under,
    mut last: Local<Option<Vec2>>,
) {
    let placed = placed.bypass_change_detection();
    let (Some(call), Some(pointer)) = (&calls.call, surface.iter().next()) else {
        return;
    };
    let touched = touches.is_some_and(|touches| touches.iter().next().is_some());
    if pointer.normalized != *last || touched {
        *last = pointer.normalized;
        if pointer.cursor_over() || touched {
            placed.still = 0.;
        }
    }
    if under.any(|e| strips.contains(e)) {
        placed.still = 0.;
    }
    let stays = call.theirs.picture.is_none() || placed.walking || placed.sheet.is_some();
    placed.still += time.delta_secs();
    let show = stays || placed.still < REST;
    for (strip, seen, fading) in &strips {
        let shown = match fading {
            Some(fading) => !fading.leaves(),
            None => *seen != Visibility::Hidden,
        };
        if shown != show {
            fade::reveal(&mut c, strip, show);
        }
    }
}

/// Used by [`draw`] for the size of a window nobody has sized yet.
pub(super) fn home(glass: Vec2, at_table: bool) -> Vec2 {
    let wide = if at_table {
        (glass.x * 0.2).clamp(hold::LEAST.x, 400.)
    } else {
        (glass.x / 3.).clamp(320., 640.)
    };
    zoomed(Vec2::new(wide, wide * 9. / 16.))
}

fn zoomed(size: Vec2) -> Vec2 {
    size.max(Vec2::new(z(hold::LEAST.x), z(hold::LEAST.y)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::call::{
        state::{Side, Stage},
        tests::call,
    };
    use std::time::Duration;

    /// Whoever turns their camera off and on again does not move the mouse.
    #[test]
    fn a_button_stays_under_the_pointer_that_rests_on_it() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<Placed>()
            .insert_resource(Calls {
                call: Some(Call {
                    theirs: Side {
                        picture: Some(Handle::default()),
                        ..default()
                    },
                    ..call(Stage::Talking)
                }),
                ..default()
            })
            .add_systems(Update, rest);
        app.world_mut()
            .spawn((Surface, RelativeCursorPosition::default()));
        let button = app
            .world_mut()
            .spawn((UiButton, PickingInteraction::Hovered))
            .id();
        let strip = app
            .world_mut()
            .spawn((Over, Visibility::Inherited))
            .add_child(button)
            .id();
        let goes = |app: &mut App, seconds: u64| {
            for _ in 0..seconds {
                let mut time = app.world_mut().resource_mut::<Time<Real>>();
                time.advance_by(Duration::from_secs(1));
                app.update();
            }
            let fade = app.world().get::<fade::Fade>(strip);
            fade.is_some_and(fade::Fade::leaves)
        };
        assert!(!goes(&mut app, 9));
        app.world_mut()
            .entity_mut(button)
            .insert(PickingInteraction::None);
        assert!(!goes(&mut app, 1));
        assert!(goes(&mut app, 2));
    }

    #[test]
    fn a_picture_covers_the_glass_unless_that_hides_much_of_it() {
        let wide = Vec2::new(1280., 720.);
        // A phone across, and a desktop a little higher than the picture.
        for room in [Vec2::new(844., 390.), Vec2::new(1440., 900.)] {
            let (at, crop) = lay(wide, room);
            assert_eq!(at, Rect::from_corners(Vec2::ZERO, room));
            let crop = crop.unwrap();
            // Nothing is stretched, and the middle stays in the middle.
            assert!((crop.width() / crop.height() - room.x / room.y).abs() < 0.001);
            assert!((crop.center() - wide / 2.).abs().max_element() < 0.01);
            assert!(crop.min.cmpge(Vec2::splat(-0.01)).all());
        }
        // A phone that is held upright stands in the middle, whole.
        let room = Vec2::new(844., 390.);
        let (at, crop) = lay(Vec2::new(720., 1280.), room);
        assert!(crop.is_none());
        assert!((at.height() - 390.).abs() < 0.01 && at.width() < 220.);
        assert!((at.center() - room / 2.).abs().max_element() < 0.01);
    }

    #[test]
    fn a_low_window_keeps_its_middle_off_the_buttons_and_ones_own_picture() {
        let wide = Vec2::new(1280., 720.);
        let low = Vec2::new(290., 181.);
        let own = corner(wide, low, false);
        let ([right, top, bottom], fits) = inner(low, Some(own), false);
        assert!(low.x - right <= low.x - own.1.x - own.0.x, "{right}");
        let high = (WINDOW.face + 8.) * fits;
        assert!(high <= low.y - top - bottom + 0.01 && high > 50., "{high}");
        // Where there is room one's own picture stands beside the buttons, and
        // the portrait is whole.
        for (room, full) in [
            (Vec2::new(640., 360.), false),
            (Vec2::new(1280., 720.), true),
        ] {
            let ([right, ..], fits) = inner(room, Some(corner(wide, room, full)), full);
            assert!(right.abs() < 0.01 && (fits - 1.).abs() < 0.01, "{room}");
        }
    }

    #[test]
    fn ones_own_picture_never_lies_on_the_buttons() {
        for (w, h) in [
            (288., 180.),
            (400., 225.),
            (640., 360.),
            (1280., 720.),
            (844., 390.),
        ] {
            for full in [false, true] {
                let room = Vec2::new(w, h);
                for picture in [Vec2::new(1280., 720.), Vec2::new(720., 1280.)] {
                    let (size, from) = corner(picture, room, full);
                    let s = sizes(full);
                    let tools = 4. * s.tool + 3. * s.gap;
                    let right = f32::midpoint(room.x, tools);
                    let left = room.x - from.x - size.x;
                    let over = from.y >= s.tool + 12.;
                    assert!(left >= right || over, "{room} {picture} {full}");
                    assert!(size.cmple(room * 0.7).all(), "{room} {size}");
                }
            }
        }
    }
}
