//! The three faces of a call: the card that rings, the bar, and the picture.
use super::{
    Call, Calls, Lang, Line, P, Placed, Press, Shape, Show, Size, Stage, clock, hint_bundle,
    hold::{MARGIN, within},
    status, talked,
    zoom::{self, fpx, z, zpx},
};
use crate::{
    DuelPhase,
    ambience::Feel,
    hud::{UiFonts, glyph, icon_tf, tf, tf_bold},
    shellkit::{avatar, pointer::Grabbable, surfaces, tokens},
    social::{fade, window},
    ui_button::UiButton,
};
use bevy::{picking::hover::PickingInteraction, prelude::*, ui::RelativeCursorPosition};

/// The one surface a call has at a time.
#[derive(Component)]
pub(super) struct Surface;

/// The time, or the word that stands for it.
#[derive(Component)]
pub(super) struct Clock;

/// The ring that swells with the voice, and with a ringing call.
#[derive(Component)]
pub(super) struct Ring {
    own: bool,
}

/// The bars of the line.
#[derive(Component)]
pub(super) struct Bars;

/// The other side's picture, which fills the glass where that hides little.
#[derive(Component)]
pub(super) struct Theirs;

/// What goes when the pointer rests, over a picture.
#[derive(Component)]
pub(super) struct Over;

/// The kinds of round button.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    /// On dark glass over a picture, or on the bar.
    Plain,
    /// Switched off: light, so that it is seen at once.
    Off,
    Go,
    End,
}

const GO: Color = Color::srgb(0.20, 0.55, 0.30);
const END: Color = Color::srgb(0.76, 0.22, 0.20);

fn round(
    c: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    tip: &str,
    press: impl Bundle,
    look: Look,
    side: f32,
) -> Entity {
    let (rest, hot, ink) = match look {
        Look::Plain => (
            tokens::INK.with_alpha(0.12),
            tokens::INK.with_alpha(0.24),
            tokens::INK,
        ),
        Look::Off => (tokens::INK, tokens::INK, tokens::INK_ON_LIGHT),
        Look::Go => (GO, GO.lighter(0.08), Color::WHITE),
        Look::End => (END, END.lighter(0.08), Color::WHITE),
    };
    c.spawn((
        UiButton,
        press,
        Node {
            width: fpx(side),
            height: fpx(side),
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(rest),
        Feel::tinting_to(rest, hot),
        hint_bundle(tip),
        children![(
            Text::new(mark.to_string()),
            icon_tf(fonts, z(side * 0.4)),
            TextColor(ink),
            Pickable::IGNORE,
        )],
    ))
    .id()
}

fn row(c: &mut Commands, kids: &[Entity], gap: f32) -> Entity {
    let id = c
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: zpx(gap),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(id).add_children(kids);
    id
}

/// The contact's picture with the ring their voice moves.
fn face(c: &mut Commands, fonts: &UiFonts, handle: &str, side: f32) -> Entity {
    let ring = c
        .spawn((
            Ring { own: false },
            Node {
                position_type: PositionType::Absolute,
                left: zpx(-4.),
                right: zpx(-4.),
                top: zpx(-4.),
                bottom: zpx(-4.),
                border: UiRect::all(zpx(2.5)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(tokens::ACCENT.with_alpha(0.)),
            UiTransform::default(),
            Pickable::IGNORE,
        ))
        .id();
    let disc = avatar::disc(c, fonts, handle, z(side));
    let id = c
        .spawn((
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(id).add_children(&[ring, disc]);
    id
}

/// The name, and under it the time or what the call is waiting for.
fn words(c: &mut Commands, fonts: &UiFonts, call: &Call, lang: Lang, sizes: (f32, f32)) -> Entity {
    let name = c
        .spawn((
            Text::new(call.name()),
            tf_bold(fonts, z(sizes.0)),
            TextColor(tokens::INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let under = status(call, lang).map_or_else(|| clock(talked(call)), str::to_owned);
    let clock = c
        .spawn((
            Clock,
            Text::new(under),
            tf(fonts, z(sizes.1)),
            TextColor(if call.stage == Stage::Mending {
                tokens::GOLD
            } else {
                tokens::MUTED
            }),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let id = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                min_width: zpx(0.),
                overflow: Overflow::clip_x(),
                row_gap: zpx(1.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(id).add_children(&[name, clock]);
    id
}

/// Three bars, lit by how good the line is.
fn bars(c: &mut Commands, lang: Lang, line: Line, scale: f32) -> Entity {
    let lit = match line {
        Line::Good => 3,
        Line::Weak => 2,
        Line::VeryWeak => 1,
    };
    let kids: Vec<Entity> = (0..3_u8)
        .map(|n| {
            c.spawn((
                Node {
                    width: zpx(3. * scale),
                    height: zpx((5. + 4. * f32::from(n)) * scale),
                    border_radius: BorderRadius::all(zpx(1.5)),
                    ..default()
                },
                BackgroundColor(ink_of(line, n < lit)),
                Pickable::IGNORE,
            ))
            .id()
        })
        .collect();
    let id = c
        .spawn((
            Bars,
            Node {
                align_items: AlignItems::End,
                column_gap: zpx(2.),
                flex_shrink: 0.,
                ..default()
            },
            hint_bundle(
                match line {
                    Line::Good => P::CallLineGood,
                    Line::Weak => P::CallLineWeak,
                    Line::VeryWeak => P::CallLineVeryWeak,
                }
                .text(lang),
            ),
        ))
        .id();
    c.entity(id).add_children(&kids);
    id
}

fn ink_of(line: Line, lit: bool) -> Color {
    match (lit, line) {
        (false, _) => tokens::INK.with_alpha(0.25),
        (true, Line::Good) => tokens::GAIN,
        (true, Line::Weak) => tokens::GOLD,
        (true, Line::VeryWeak) => tokens::DANGER,
    }
}

/// The microphone, the camera, and the red button, in this order everywhere.
fn controls(c: &mut Commands, fonts: &UiFonts, call: &Call, lang: Lang, side: f32) -> Vec<Entity> {
    let mic = round(
        c,
        fonts,
        if call.own.muted || call.deaf {
            glyph::MICROPHONE_OFF
        } else {
            glyph::MICROPHONE
        },
        if call.deaf {
            P::CallNoMicrophone
        } else if call.own.muted {
            P::CallUnmute
        } else {
            P::CallMute
        }
        .text(lang),
        Press::Mute(!call.own.muted),
        if call.own.muted || call.deaf {
            Look::Off
        } else {
            Look::Plain
        },
        side,
    );
    let on = call.own.picture.is_some();
    let camera = round(
        c,
        fonts,
        if on { glyph::VIDEO } else { glyph::VIDEO_OFF },
        if on {
            P::CallCameraOff
        } else {
            P::CallCameraOn
        }
        .text(lang),
        Press::Camera(!on),
        Look::Plain,
        side,
    );
    let end = round(
        c,
        fonts,
        glyph::PHONE_END,
        P::CallHangUp.text(lang),
        Press::HangUp,
        Look::End,
        side,
    );
    vec![mic, camera, end]
}

/// Who rings, and the answers to it.
fn card(c: &mut Commands, fonts: &UiFonts, root: Entity, call: &Call, lang: Lang, table: bool) {
    let (disc, button) = if table { (44., 38.) } else { (64., 46.) };
    let face = face(c, fonts, &call.handle, disc);
    let words = words(
        c,
        fonts,
        call,
        lang,
        if table { (14., 12.) } else { (17., 13.) },
    );
    c.entity(words)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_grow = 1.);
    let answers = match call.stage {
        Stage::Incoming => {
            let no = round(
                c,
                fonts,
                glyph::PHONE_END,
                P::CallDecline.text(lang),
                Press::Decline,
                Look::End,
                button,
            );
            let voice = round(
                c,
                fonts,
                glyph::PHONE,
                if call.film {
                    P::CallAcceptVoice
                } else {
                    P::CallAccept
                }
                .text(lang),
                Press::Take { film: false },
                if call.film { Look::Plain } else { Look::Go },
                button,
            );
            let mut all = vec![no, voice];
            if call.film {
                all.push(round(
                    c,
                    fonts,
                    glyph::VIDEO,
                    P::CallAcceptVideo.text(lang),
                    Press::Take { film: true },
                    Look::Go,
                    button,
                ));
            }
            all
        }
        Stage::Outgoing { .. } => vec![round(
            c,
            fonts,
            glyph::PHONE_END,
            P::CallHangUp.text(lang),
            Press::HangUp,
            Look::End,
            button,
        )],
        _ => Vec::new(),
    };
    let answers = row(c, &answers, 10.);
    c.entity(root).add_children(&[face, words, answers]);
}

/// A call without a picture, or one that was made small.
fn bar(c: &mut Commands, fonts: &UiFonts, root: Entity, call: &Call, lang: Lang) {
    let face = face(c, fonts, &call.handle, 36.);
    let words = words(c, fonts, call, lang, (13.5, 12.));
    let line = bars(c, lang, call.quality.line, 1.);
    let mut kids = vec![face, words, line];
    let mut tools = controls(c, fonts, call, lang, 34.);
    if call.filmed() {
        tools.insert(
            0,
            round(
                c,
                fonts,
                glyph::EXPAND,
                P::CallLarger.text(lang),
                Show(Size::Window),
                Look::Plain,
                34.,
            ),
        );
    }
    kids.push(row(c, &tools, 6.));
    c.entity(root).add_children(&kids);
}

fn strip(c: &mut Commands, top: bool, kids: &[Entity]) -> Entity {
    let dark = Color::srgba(0., 0., 0., 0.66);
    let clear = Color::srgba(0., 0., 0., 0.);
    let id = c
        .spawn((
            Over,
            Node {
                position_type: PositionType::Absolute,
                left: zpx(0.),
                right: zpx(0.),
                top: if top { zpx(0.) } else { Val::Auto },
                bottom: if top { Val::Auto } else { zpx(0.) },
                padding: if top {
                    UiRect::new(zpx(14.), zpx(10.), zpx(9.), zpx(22.))
                } else {
                    UiRect::new(zpx(14.), zpx(14.), zpx(26.), zpx(12.))
                },
                align_items: AlignItems::Center,
                justify_content: if top {
                    JustifyContent::Start
                } else {
                    JustifyContent::Center
                },
                column_gap: zpx(10.),
                ..default()
            },
            BackgroundGradient::from(LinearGradient {
                angle: if top {
                    LinearGradient::TO_BOTTOM
                } else {
                    LinearGradient::TO_TOP
                },
                stops: vec![
                    ColorStop::percent(dark, 0.),
                    ColorStop::percent(clear, 100.),
                ],
                ..default()
            }),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(id).add_children(kids);
    id
}

/// The other side's picture, or their portrait, and one's own in the corner.
fn images(c: &mut Commands, fonts: &UiFonts, call: &Call, big: bool) -> Vec<Entity> {
    let mut kids = Vec::new();
    if let Some(image) = &call.theirs.picture {
        kids.push(
            c.spawn((
                Theirs,
                Node {
                    position_type: PositionType::Absolute,
                    border_radius: BorderRadius::all(zpx(if big { 0. } else { 13. })),
                    ..default()
                },
                ImageNode::new(image.clone()).with_mode(NodeImageMode::Stretch),
                Pickable::IGNORE,
            ))
            .id(),
        );
    } else {
        let face = face(c, fonts, &call.handle, if big { 148. } else { 84. });
        let middle = c
            .spawn((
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
            .id();
        c.entity(middle).add_child(face);
        kids.push(middle);
    }
    if let Some(image) = &call.own.picture {
        kids.push(
            c.spawn((
                Ring { own: true },
                Node {
                    position_type: PositionType::Absolute,
                    right: zpx(if big { 22. } else { 10. }),
                    bottom: zpx(if big { 22. } else { 10. }),
                    width: percent(if big { 17. } else { 25. }),
                    aspect_ratio: Some(16. / 9.),
                    border: UiRect::all(zpx(1.5)),
                    border_radius: BorderRadius::all(zpx(9.)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BorderColor::all(tokens::INK.with_alpha(0.35)),
                BoxShadow::new(
                    Color::srgba(0., 0., 0., 0.5),
                    Val::ZERO,
                    zpx(2.),
                    Val::ZERO,
                    zpx(10.),
                ),
                // As in a mirror.
                ImageNode {
                    image: image.clone(),
                    flip_x: true,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id(),
        );
    }
    kids
}

/// The picture of the other side, one's own in its corner, and the controls
/// over both while the pointer moves.
fn picture(c: &mut Commands, fonts: &UiFonts, root: Entity, call: &Call, lang: Lang, size: Size) {
    let big = size == Size::Full;
    let mut kids = images(c, fonts, call, big);
    let words = words(
        c,
        fonts,
        call,
        lang,
        if big { (17., 13.5) } else { (13.5, 12.) },
    );
    c.entity(words)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_grow = 1.);
    let mut head = vec![words];
    if call.theirs.muted {
        head.push(
            c.spawn((
                Text::new(glyph::MICROPHONE_OFF.to_string()),
                icon_tf(fonts, z(if big { 18. } else { 15. })),
                TextColor(tokens::INK),
                hint_bundle(P::CallTheirMute.text(lang)),
            ))
            .id(),
        );
    }
    head.push(bars(
        c,
        lang,
        call.quality.line,
        if big { 1.5 } else { 1.2 },
    ));
    let side = if big { 38. } else { 30. };
    for (mark, word, to) in [
        (glyph::WINDOW_MIN, P::CallSmaller, Size::Bar),
        if big {
            (glyph::COMPRESS, P::CallWindow, Size::Window)
        } else {
            (glyph::EXPAND, P::CallFull, Size::Full)
        },
    ] {
        head.push(round(
            c,
            fonts,
            mark,
            word.text(lang),
            Show(to),
            Look::Plain,
            side,
        ));
    }
    kids.push(strip(c, true, &head));
    let tools = controls(c, fonts, call, lang, if big { 52. } else { 38. });
    let tools = row(c, &tools, if big { 16. } else { 10. });
    kids.push(strip(c, false, &[tools]));
    c.entity(root).add_children(&kids);
}

/// Which of the three faces a call wears.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Face {
    Card,
    Bar,
    Window,
    Full,
}

fn face_of(call: &Call, size: Size) -> Face {
    match call.stage {
        Stage::Incoming | Stage::Outgoing { .. } | Stage::Over(_) => Face::Card,
        _ if !call.filmed() || size == Size::Bar => Face::Bar,
        _ if size == Size::Full => Face::Full,
        _ => Face::Window,
    }
}

#[derive(Default)]
pub(super) struct Stood {
    root: Option<Entity>,
    shape: Option<Shape>,
}

/// Draws the call's surface, and keeps it whole on the glass.
#[allow(clippy::too_many_arguments)] // one surface and what it stands on
pub(super) fn stand(
    mut c: Commands,
    (calls, mut placed): (Res<Calls>, ResMut<Placed>),
    mut stood: Local<Stood>,
    fonts: Res<UiFonts>,
    zoom: Res<zoom::Zoom>,
    phase: Option<Res<State<DuelPhase>>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    scale: Option<Res<UiScale>>,
    mut nodes: Query<(&mut Node, &ComputedNode), With<Surface>>,
) {
    let placed = placed.bypass_change_detection();
    let Some(call) = &calls.call else {
        if let Some(root) = stood.root.take() {
            fade::leave(&mut c, root, 0.18);
            stood.shape = None;
        }
        return;
    };
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let at_table = phase.is_some_and(|p| *p.get() != DuelPhase::Closed);
    let glass = windows.iter().next().map_or(Vec2::new(1280., 720.), |w| {
        Vec2::new(w.width(), w.height()) / scale.as_deref().map_or(1., |s| s.0)
    });
    if placed.wide == 0. {
        placed.wide = if glass.x > 1000. { 480. } else { 320. };
    }
    let face = face_of(call, calls.size);
    let shape = Shape {
        handle: call.handle.clone(),
        stage: call.stage,
        line: call.quality.line,
        switches: [
            call.film,
            call.own.muted,
            call.theirs.muted,
            call.deaf,
            at_table,
            glass.x > 1000.,
        ],
        pictures: [&call.theirs, &call.own].map(|s| s.picture.as_ref().map(Handle::id)),
        size: calls.size,
        lang,
        zoom: zoom.0.to_bits(),
    };
    let _scope = zoom::Scope::new(*zoom);
    let px = |v: Val| if let Val::Px(v) = v { v } else { 0. };
    let wide = match face {
        // Nothing to press any more, so it is as wide as its words.
        Face::Card if matches!(call.stage, Stage::Over(_)) => None,
        Face::Card if at_table => Some(px(zpx(300.))),
        Face::Card => Some(px(zpx(if call.film { 440. } else { 400. }))),
        Face::Bar => None,
        Face::Window => Some(placed.wide.min(glass.x - 2. * MARGIN)),
        Face::Full => Some(glass.x),
    };
    let high = match (face, wide) {
        (Face::Window, Some(w)) => Some(w * 9. / 16.),
        (Face::Full, _) => Some(glass.y),
        _ => None,
    };
    if stood.shape.as_ref() != Some(&shape) {
        let fresh = stood.root.is_none();
        if let Some(old) = stood.root.take() {
            c.entity(old).despawn();
        }
        let root = base(&mut c, face, at_table, call.theirs.picture.is_some());
        match face {
            Face::Card => card(&mut c, &fonts, root, call, lang, at_table),
            Face::Bar => bar(&mut c, &fonts, root, call, lang),
            Face::Window | Face::Full => {
                picture(&mut c, &fonts, root, call, lang, calls.size);
            }
        }
        if fresh {
            fade::appear(&mut c, root, 0.18);
        }
        stood.root = Some(root);
        stood.shape = Some(shape);
        placed.still = 0.;
    }
    let Some((mut node, size)) = stood.root.and_then(|r| nodes.get_mut(r).ok()) else {
        return;
    };
    let size = Vec2::new(
        wide.unwrap_or(size.size().x * size.inverse_scale_factor()),
        high.unwrap_or(size.size().y * size.inverse_scale_factor()),
    );
    // In the lobby it stands under the header's middle, at a table in the
    // corner the hand, the stack and the answers leave free.
    let at = if face == Face::Full {
        Vec2::ZERO
    } else {
        let home = if at_table {
            Vec2::new(glass.x - size.x - MARGIN, MARGIN)
        } else {
            Vec2::new((glass.x - size.x) / 2., 74.)
        };
        within(
            placed.at.filter(|_| face != Face::Card).unwrap_or(home),
            size,
            glass,
        )
    };
    let mut set = |field: fn(&mut Node) -> &mut Val, to: Val| {
        if *field(node.bypass_change_detection()) != to {
            *field(&mut node) = to;
        }
    };
    set(|n| &mut n.left, Val::Px(at.x));
    set(|n| &mut n.top, Val::Px(at.y));
    set(|n| &mut n.width, wide.map_or(Val::Auto, Val::Px));
    set(|n| &mut n.height, high.map_or(Val::Auto, Val::Px));
}

fn base(c: &mut Commands, face: Face, at_table: bool, filmed: bool) -> Entity {
    let radius = match face {
        Face::Card | Face::Window => BorderRadius::all(zpx(tokens::RADIUS_PANEL)),
        Face::Bar => BorderRadius::MAX,
        Face::Full => BorderRadius::ZERO,
    };
    let pictured = matches!(face, Face::Window | Face::Full);
    let id = c
        .spawn((
            Surface,
            Grabbable::default(),
            RelativeCursorPosition::default(),
            PickingInteraction::default(),
            Pickable::default(),
            Node {
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                column_gap: zpx(if face == Face::Bar { 12. } else { 16. }),
                padding: match face {
                    Face::Card if at_table => UiRect::all(zpx(12.)),
                    Face::Card => UiRect::axes(zpx(18.), zpx(16.)),
                    Face::Bar => UiRect::new(zpx(8.), zpx(8.), zpx(6.), zpx(6.)),
                    _ => UiRect::ZERO,
                },
                border: UiRect::all(zpx(if face == Face::Full { 0. } else { 1. })),
                border_radius: radius,
                overflow: if pictured {
                    Overflow::clip()
                } else {
                    Overflow::visible()
                },
                ..default()
            },
            BackgroundColor(if pictured && filmed {
                Color::srgb(0.03, 0.022, 0.016)
            } else {
                tokens::PANEL
            }),
            BorderColor::all(tokens::POPOVER_EDGE),
            window::stacked(40),
        ))
        .id();
    if face != Face::Full {
        c.entity(id).insert(surfaces::elevation_floating());
    }
    id
}

/// The size at which a picture covers `room`, or stands in it whole where
/// covering would hide more than a fifth of its height or its width.
fn covering(picture: Vec2, room: Vec2) -> Vec2 {
    let (fit, cover) = (
        (room / picture).min_element(),
        (room / picture).max_element(),
    );
    picture * if fit / cover >= 0.8 { cover } else { fit }
}

/// Lays the other side's picture into its surface.
pub(super) fn fill(
    surface: Query<&ComputedNode, With<Surface>>,
    images: Option<Res<Assets<Image>>>,
    mut pictures: Query<(&ImageNode, &ChildOf, &mut Node), With<Theirs>>,
) {
    let Some(images) = images else { return };
    for (image, parent, mut node) in &mut pictures {
        let (Ok(room), Some(image)) = (surface.get(parent.parent()), images.get(&image.image))
        else {
            continue;
        };
        let room = room.size() * room.inverse_scale_factor();
        let size = image.size_f32();
        if room.min_element() <= 0. || size.min_element() <= 0. {
            continue;
        }
        let to = covering(size, room);
        let at = (room - to) / 2.;
        let place = [at.x, at.y, to.x, to.y].map(Val::Px);
        if [node.left, node.top, node.width, node.height] != place {
            [node.left, node.top, node.width, node.height] = place;
        }
    }
}

/// What moves all the time: the clock and the rings.
pub(super) fn live(
    calls: Res<Calls>,
    time: Res<Time<Real>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut clocks: Query<&mut Text, With<Clock>>,
    mut rings: Query<(&Ring, &mut BorderColor, &mut UiTransform)>,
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
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let t = time.elapsed_secs();
    for (ring, mut edge, mut shape) in &mut rings {
        if ring.own {
            continue;
        }
        let (strength, swell) = match call.stage {
            Stage::Incoming | Stage::Outgoing { .. } if still => (0.8, 0.),
            Stage::Incoming | Stage::Outgoing { .. } => {
                // One wave a second and a half, going out as it grows.
                let wave = (t / 1.5).fract();
                ((1. - wave) * 0.9, wave * 0.28)
            }
            Stage::Talking if !call.theirs.muted => {
                let level = call.theirs.level.clamp(0., 1.);
                (level.sqrt(), if still { 0. } else { level * 0.06 })
            }
            _ => (0., 0.),
        };
        let ink = BorderColor::all(tokens::ACCENT.with_alpha(strength));
        if *edge != ink {
            *edge = ink;
        }
        let scale = Vec2::splat(1. + swell);
        if shape.scale != scale {
            shape.scale = scale;
        }
    }
}

/// Over a picture the controls go after three quiet seconds, and with the
/// pointer's next move they are there again.
pub(super) fn rest(
    mut c: Commands,
    (calls, mut placed): (Res<Calls>, ResMut<Placed>),
    time: Res<Time<Real>>,
    surface: Query<&RelativeCursorPosition, With<Surface>>,
    strips: Query<(Entity, Has<fade::Fade>, &Visibility), With<Over>>,
    mut last: Local<Option<Vec2>>,
) {
    let placed = placed.bypass_change_detection();
    let (Some(call), Some(pointer)) = (&calls.call, surface.iter().next()) else {
        return;
    };
    if pointer.normalized != *last || !pointer.cursor_over() {
        *last = pointer.normalized;
        placed.still = 0.;
    }
    if !pointer.cursor_over() {
        placed.still = 3.;
    }
    placed.still += time.delta_secs();
    let show = placed.still < 3. || call.theirs.picture.is_none();
    for (strip, fading, seen) in &strips {
        let shown = *seen != Visibility::Hidden;
        if shown != show && !fading {
            fade::reveal(&mut c, strip, show);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_covers_the_glass_unless_that_hides_much_of_it() {
        let wide = Vec2::new(1280., 720.);
        // A phone across, and a desktop a little higher than the picture.
        for room in [Vec2::new(844., 390.), Vec2::new(1440., 900.)] {
            let to = covering(wide, room);
            assert!(to.cmpge(room - 0.01).all(), "{to}");
            assert!((to.x / to.y - 16. / 9.).abs() < 0.001);
        }
        // A phone that is held upright stands in the middle, whole.
        let to = covering(Vec2::new(720., 1280.), Vec2::new(844., 390.));
        assert!((to.y - 390.).abs() < 0.01 && to.x < 220.);
    }
}
