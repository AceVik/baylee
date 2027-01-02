//! What hangs from a call when it is asked for: the line's figures, or the
//! microphone, the loudspeaker and the camera to choose from.
use super::{
    Calls, Lang, P, Placed, Sheet,
    ask::{Asks, Way},
    draw::{Face, Ground, Surface},
    hint_bundle,
    hold::{MARGIN, within},
    parts::{Pen, line_words},
    state::{Call, Device, Devices, Flow, Kind, Press},
    zoom::{self, fpx, z, zpx},
};
use crate::{
    ambience::Feel,
    hud::{UiFonts, glyph, tf, tf_bold},
    lobby::Uncovered,
    settings::ClientSettings,
    shellkit::{glass, surfaces, tokens},
    social::{SocialHost, fade, rows::short_name, window},
    ui_button::UiButton,
};
use baylee_client_core::calls::CallSettings;
use baylee_client_kit::elide::ElideText;
use bevy::{math::Rect, prelude::*, ui::RelativeCursorPosition};

/// Opens a sheet, or shuts it where it is open.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(super) struct Open(pub Sheet);

/// A press in the list of devices.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(super) enum Choice {
    /// Unfold the devices of a kind, or fold them.
    Unfold(Kind),
    /// Use this one, `None` being the system's own choice.
    Pick(Kind, Option<String>),
}

/// The sheet itself.
#[derive(Component)]
pub(super) struct Hung;

const WIDE: f32 = 292.;
const ROW: f32 = 34.;
/// The list of one kind scrolls from here on.
const MOST: usize = 4;

/// The chosen device of a kind.
pub(crate) fn chosen(settings: &CallSettings, kind: Kind) -> Option<&str> {
    match kind {
        Kind::Microphone => &settings.microphone,
        Kind::Speaker => &settings.speaker,
        Kind::Camera => &settings.camera,
    }
    .as_deref()
}

/// Keeps the choice on this device. [`tell`] passes it on.
pub(crate) fn choose(settings: &mut ClientSettings, kind: Kind, id: Option<String>) {
    let calls = &mut settings.calls;
    let kept = match kind {
        Kind::Microphone => &mut calls.microphone,
        Kind::Speaker => &mut calls.speaker,
        Kind::Camera => &mut calls.camera,
    };
    if *kept != id {
        *kept = id;
        settings.save();
    }
}

/// What the chosen device is called: its name while it is there, and where it
/// is not, what the system takes instead is said by its absence.
pub(crate) fn name(devices: &[Device], id: Option<&str>, lang: Lang) -> String {
    match id {
        None => P::CallDeviceSystem.text(lang).to_owned(),
        Some(id) => devices.iter().find(|device| device.id == id).map_or_else(
            || P::CallDeviceGone.text(lang).to_owned(),
            |device| device.name.clone(),
        ),
    }
}

pub(super) fn press(
    mut opens: crate::ui_button::Clicks<Open>,
    mut choices: crate::ui_button::Clicks<Choice>,
    mut ways: crate::ui_button::Clicks<Way>,
    mut walked: super::keys::WalkedSheet,
    mut asks: Asks,
) {
    let (opened, chosen, answered) = walked.read();
    for way in ways.read().into_iter().chain(answered) {
        asks.choose(way);
    }
    let Asks {
        placed, settings, ..
    } = &mut asks;
    let placed = placed.bypass_change_detection();
    for Open(sheet) in opens.read().into_iter().chain(opened) {
        placed.sheet = (placed.sheet != Some(sheet)).then_some(sheet);
        placed.unfolded = None;
    }
    for choice in choices.read().into_iter().chain(chosen) {
        match choice {
            Choice::Unfold(kind) => {
                placed.unfolded = (placed.unfolded != Some(kind)).then_some(kind);
            }
            Choice::Pick(kind, id) => {
                if let Some(settings) = settings.as_deref_mut() {
                    choose(settings, kind, id);
                }
                placed.unfolded = None;
            }
        }
    }
}

/// Tells the call of a device chosen here or in the settings, and of one the
/// settings were put back from.
pub(super) fn tell(
    settings: Option<Res<ClientSettings>>,
    mut asked: MessageWriter<Press>,
    mut known: Local<Option<CallSettings>>,
) {
    let Some(settings) = settings else { return };
    let now = &settings.calls;
    if known.as_ref() == Some(now) {
        return;
    }
    if let Some(known) = &*known {
        for kind in [Kind::Microphone, Kind::Speaker, Kind::Camera] {
            let id = chosen(now, kind);
            if chosen(known, kind) != id {
                asked.write(Press::Device(kind, id.map(str::to_owned)));
            }
        }
    }
    *known = Some(now.clone());
}

/// What a sheet asks the rest of the client.
type Around<'w> = (
    Option<Res<'w, ClientSettings>>,
    Option<Res<'w, crate::lobby::LobbyState>>,
    Option<Res<'w, SocialHost>>,
);

/// What belongs to a call on the glass.
pub(super) type OfTheCall = Or<(With<Hung>, With<Surface>)>;

/// What a sheet is drawn from.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Drawn {
    Line(Option<super::Line>, Vec<(P, String)>, Lang, zoom::Zoom),
    Devices(Box<(Devices, CallSettings, Option<Kind>, Lang, zoom::Zoom)>),
    /// Whom a direct call would show one's address.
    Address(String, Lang, zoom::Zoom),
}

/// The line's figures, each always in its own place. A dash is one that is
/// not known.
fn figures(call: &Call, lang: Lang) -> Vec<(P, String)> {
    let q = &call.quality;
    let none = || "\u{2013}".to_owned();
    let film = |film: Option<Flow>| {
        film.map_or_else(none, |f| {
            format!("{} × {} · {:.0} fps", f.width, f.height, f.rate)
        })
    };
    let mut all = vec![
        (
            P::CallTrip,
            q.trip
                .map_or_else(none, |trip| format!("{} ms", trip.as_millis())),
        ),
        (
            P::CallLoss,
            q.loss
                .map_or_else(none, |loss| format!("{:.0} %", loss.clamp(0., 1.) * 100.)),
        ),
        (
            P::CallWay,
            if q.relayed {
                P::CallRelayed
            } else {
                P::CallDirect
            }
            .text(lang)
            .to_owned(),
        ),
    ];
    if super::draw::pictured(call) {
        all.push((P::CallComes, film(q.comes)));
        all.push((P::CallGoes, film(q.goes)));
    }
    all
}

/// Draws the sheet under the call, and where there is no room over it or
/// beside it. Over the whole glass it hangs under the head's buttons.
#[allow(clippy::too_many_arguments)] // the sheet, what it says and where it hangs
pub(super) fn stand(
    mut c: Commands,
    (calls, mut placed): (Res<Calls>, ResMut<Placed>),
    ground: Ground,
    (settings, lobby, host): Around,
    mut devices: ResMut<Devices>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    touches: Option<Res<Touches>>,
    over: Query<&RelativeCursorPosition, OfTheCall>,
    faces: Query<&Face, With<Surface>>,
    mut roots: Query<(&mut Node, &ComputedNode), With<Hung>>,
    mut stood: Local<(Option<Entity>, Option<Drawn>)>,
) {
    let placed = placed.bypass_change_detection();
    // A press anywhere else shuts it.
    let pressed = mouse.is_some_and(|m| m.just_pressed(MouseButton::Left))
        || touches.is_some_and(|t| t.iter_just_pressed().next().is_some());
    if pressed && placed.sheet.is_some() && !over.iter().any(RelativeCursorPosition::cursor_over) {
        placed.sheet = None;
        placed.held = None;
    }
    let pen = ground.pen();
    let question = whom(placed.held.as_ref(), calls.call.as_ref(), host.as_deref())
        .map(|name| Drawn::Address(name, pen.lang, ground.zoom()));
    if question.is_none() && placed.held.take().is_some() {
        // Nobody rings any more.
        placed.sheet = None;
    }
    let want = question.or_else(|| {
        let (call, sheet) = calls.call.as_ref().zip(placed.sheet)?;
        Some(match sheet {
            Sheet::Address => return None,
            Sheet::Line => Drawn::Line(
                super::line(call),
                figures(call, pen.lang),
                pen.lang,
                ground.zoom(),
            ),
            Sheet::Devices => Drawn::Devices(Box::new((
                Devices {
                    wanted: true,
                    level: None,
                    ..devices.clone()
                },
                settings
                    .as_ref()
                    .map_or_else(CallSettings::default, |s| s.calls.clone()),
                placed.unfolded,
                pen.lang,
                ground.zoom(),
            ))),
        })
    });
    let wanted = placed.sheet == Some(Sheet::Devices)
        || lobby.is_some_and(|lobby| crate::settingsui::calls::shown(&lobby));
    if devices.wanted != wanted {
        devices.wanted = wanted;
    }
    let _scope = zoom::Scope::new(ground.zoom());
    if stood.1 != want {
        let fresh = stood.0.is_none();
        match (stood.0.take(), &want) {
            (Some(old), None) => fade::leave(&mut c, old, 0.12),
            (Some(old), Some(_)) => c.entity(old).despawn(),
            (None, _) => {}
        }
        if let Some(want) = &want {
            let root = draw(&mut c, &pen, want);
            if fresh {
                fade::appear(&mut c, root, 0.12);
            }
            stood.0 = Some(root);
        }
        stood.1 = want;
    }
    let Some((mut node, size)) = stood.0.and_then(|root| roots.get_mut(root).ok()) else {
        return;
    };
    let size = size.size() * size.inverse_scale_factor();
    let full = faces.iter().any(|face| *face == Face::Full);
    let at = if calls.call.is_some() {
        hangs(placed.drawn, size, placed.glass, full)
    } else {
        ground.home(size, ground.glass())
    };
    let (left, top) = (Val::Px(at.x), Val::Px(at.y));
    if node.left != left || node.top != top {
        (node.left, node.top) = (left, top);
    }
}

/// Who would see the address if the held press went on.
fn whom(held: Option<&Press>, call: Option<&Call>, host: Option<&SocialHost>) -> Option<String> {
    match held? {
        Press::Ring { tag, .. } => {
            let machine = host?.machine()?;
            let friend = machine.contacts().friend(tag)?;
            Some(short_name(&machine.shown_name(&friend.person)))
        }
        Press::Take { .. } => call
            .filter(|call| call.stage == super::Stage::Incoming)
            .map(|call| call.name().to_owned()),
        _ => None,
    }
}

/// Where a sheet of `size` hangs from a call at `from`.
fn hangs(from: Rect, size: Vec2, glass: Vec2, full: bool) -> Vec2 {
    const AIR: f32 = 8.;
    let mut x = from.max.x - size.x - if full { MARGIN } else { 0. };
    let y = if full {
        // Under the head's buttons.
        z(62.)
    } else if from.max.y + AIR + size.y <= glass.y {
        from.max.y + AIR
    } else if from.min.y >= size.y + AIR {
        from.min.y - AIR - size.y
    } else if from.max.x + AIR + size.x <= glass.x {
        x = from.max.x + AIR;
        from.min.y
    } else {
        // Where that is too little it goes over the picture's left edge, and
        // leaves its buttons free.
        x = from.min.x - AIR - size.x;
        from.min.y
    };
    let at = Vec2::new(x, y);
    within(Rect::from_corners(at, at + size), Vec2::ZERO, glass).min
}

fn words(c: &mut Commands, text: String, font: TextFont, ink: Color) -> Entity {
    c.spawn((
        Text::new(text),
        font,
        TextColor(ink),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    ))
    .id()
}

/// A line of writing that ends in `…` where its room ends.
fn cut(c: &mut Commands, text: String, font: TextFont, ink: Color) -> Entity {
    let words = words(c, text.clone(), font, ink);
    c.entity(words).insert(ElideText::new(text));
    c.spawn((
        Node {
            flex_grow: 1.,
            flex_basis: px(0),
            min_width: px(0),
            overflow: Overflow::clip_x(),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .add_child(words)
    .id()
}

fn draw(c: &mut Commands, pen: &Pen, drawn: &Drawn) -> Entity {
    let look = pen.look;
    let fonts: &UiFonts = pen.fonts;
    let mut rows = Vec::new();
    match drawn {
        Drawn::Line(line, figures, lang, _) => {
            let sign = pen.sign(c, *line, 1.);
            let head = words(
                c,
                line_words(*line).text(*lang).to_owned(),
                tf_bold(fonts, z(14.)),
                look.ink,
            );
            rows.push(line_of(c, &[sign, head], 30.));
            for (label, value) in figures {
                let label = cut(
                    c,
                    label.text(*lang).to_owned(),
                    tf(fonts, z(13.)),
                    look.muted,
                );
                let value = words(c, value.clone(), tf(fonts, z(13.)), look.ink);
                rows.push(line_of(c, &[label, value], 24.));
            }
        }
        Drawn::Address(name, lang, _) => {
            let text = c
                .spawn((
                    Text::new(P::CallAddress.fill(*lang, &[name])),
                    tf(fonts, z(13.5)),
                    TextColor(look.ink),
                    Node {
                        margin: UiRect::bottom(zpx(10.)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            rows.push(text);
            for (way, mark, label) in [
                (Way::Direct, glyph::LINK, P::CallAddressDirect),
                (Way::Relayed, glyph::SHIELD, P::CallAddressServer),
            ] {
                rows.push(answer(c, pen, way, mark, label.text(*lang)));
            }
        }
        Drawn::Devices(what) => {
            let (devices, kept, unfolded, lang, _) = &**what;
            for (kind, mark, title) in [
                (Kind::Microphone, glyph::MICROPHONE, P::CallMicrophone),
                (Kind::Speaker, glyph::SPEAKER, P::CallSpeaker),
                (Kind::Camera, glyph::VIDEO, P::CallCamera),
            ] {
                let (all, id) = (devices.of(kind), chosen(kept, kind));
                let open = *unfolded == Some(kind);
                rows.push(folded(
                    c,
                    pen,
                    kind,
                    mark,
                    title,
                    &name(all, id, *lang),
                    open,
                ));
                if open {
                    rows.push(list(c, pen, kind, all, id));
                }
            }
        }
    }
    c.spawn((
        Hung,
        Uncovered,
        RelativeCursorPosition::default(),
        Pickable::default(),
        Node {
            position_type: PositionType::Absolute,
            width: zpx(WIDE),
            max_width: percent(96),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(zpx(if matches!(drawn, Drawn::Devices(..)) {
                6.
            } else {
                12.
            })),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(zpx(tokens::RADIUS_PANEL)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        glass::ground_of(look, glass::Density::Solid),
        glass::rim_of(look),
        surfaces::elevation_popover(),
        window::stacked(41),
    ))
    .add_children(&rows)
    .id()
}

fn line_of(c: &mut Commands, kids: &[Entity], high: f32) -> Entity {
    c.spawn((
        Node {
            width: percent(100),
            height: zpx(high),
            align_items: AlignItems::Center,
            column_gap: zpx(10.),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .add_children(kids)
    .id()
}

/// A row of the devices' sheet that is pressed.
fn pressed(c: &mut Commands, pen: &Pen, choice: Choice, kids: &[Entity], lit: bool) -> Entity {
    let hot = pen.look.ink.with_alpha(0.12);
    let rest = if lit {
        pen.look.ink.with_alpha(0.07)
    } else {
        Color::NONE
    };
    c.spawn((
        UiButton,
        choice,
        Node {
            width: percent(100),
            height: fpx(ROW),
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            column_gap: zpx(10.),
            padding: UiRect::horizontal(zpx(10.)),
            border_radius: BorderRadius::all(zpx(tokens::RADIUS_CONTROL)),
            ..default()
        },
        BackgroundColor(rest),
        Feel::tinting_to(rest, hot),
        Pickable::default(),
    ))
    .add_children(kids)
    .id()
}

/// One of the two ways, as wide as the other.
/// Both look alike: which way a call goes is the player's to say.
fn answer(c: &mut Commands, pen: &Pen, way: Way, mark: char, label: &str) -> Entity {
    let rest = pen.look.ink.with_alpha(0.06);
    let icon = pen.icon(c, mark, 14., tokens::ACCENT);
    let icon = sized(c, icon, 20.);
    let text = words(
        c,
        label.to_owned(),
        tf_bold(pen.fonts, z(13.5)),
        pen.look.ink,
    );
    c.spawn((
        UiButton,
        way,
        Node {
            width: percent(100),
            height: fpx(ROW),
            flex_shrink: 0.,
            margin: UiRect::top(zpx(6.)),
            align_items: AlignItems::Center,
            column_gap: zpx(8.),
            padding: UiRect::horizontal(zpx(10.)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(zpx(tokens::RADIUS_CONTROL)),
            ..default()
        },
        BackgroundColor(rest),
        BorderColor::all(tokens::ACCENT.with_alpha(0.45)),
        Feel::tinting_to(rest, pen.look.ink.with_alpha(0.18)),
    ))
    .add_children(&[icon, text])
    .id()
}

fn sized(c: &mut Commands, icon: Entity, wide: f32) -> Entity {
    c.spawn((
        Node {
            width: zpx(wide),
            flex_shrink: 0.,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .add_child(icon)
    .id()
}

fn folded(
    c: &mut Commands,
    pen: &Pen,
    kind: Kind,
    mark: char,
    title: P,
    name: &str,
    open: bool,
) -> Entity {
    let icon = pen.icon(c, mark, 14., pen.look.muted);
    let icon = sized(c, icon, 18.);
    let text = cut(c, name.to_owned(), tf(pen.fonts, z(13.5)), pen.look.ink);
    let turn = if open {
        glyph::CHEVRON_UP
    } else {
        glyph::CHEVRON_DOWN
    };
    let turn = pen.icon(c, turn, 10., pen.look.muted);
    let row = pressed(c, pen, Choice::Unfold(kind), &[icon, text, turn], open);
    let tip = format!("{}\n{name}", title.text(pen.lang));
    c.entity(row).insert(hint_bundle(tip));
    row
}

fn list(c: &mut Commands, pen: &Pen, kind: Kind, all: &[Device], id: Option<&str>) -> Entity {
    let system = P::CallDeviceSystem.text(pen.lang).to_owned();
    let rows: Vec<Entity> = std::iter::once((None, system))
        .chain(all.iter().map(|d| (Some(d.id.clone()), d.name.clone())))
        .map(|(own, name)| {
            let on = own.as_deref() == id;
            let ink = if on { pen.look.accent } else { Color::NONE };
            let tick = pen.icon(c, glyph::CHECK, 11., ink);
            let tick = sized(c, tick, 18.);
            let text = cut(
                c,
                name,
                tf(pen.fonts, z(13.)),
                if on { pen.look.ink } else { pen.look.muted },
            );
            pressed(c, pen, Choice::Pick(kind, own), &[tick, text], false)
        })
        .collect();
    let most = zoom::finger(ROW) * MOST as f32;
    c.spawn((
        crate::hud::Scrolls,
        Node {
            width: percent(100),
            max_height: zpx(most),
            flex_direction: FlexDirection::Column,
            padding: UiRect::left(zpx(8.)),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        ScrollPosition::default(),
        Pickable::default(),
    ))
    .add_children(&rows)
    .id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_hangs_under_the_call_and_over_it_where_the_glass_ends() {
        let glass = Vec2::new(1280., 720.);
        let size = Vec2::new(292., 180.);
        let bar = Rect::new(400., 70., 780., 120.);
        assert_eq!(hangs(bar, size, glass, false), Vec2::new(488., 128.));
        let low = Rect::new(400., 600., 780., 650.);
        assert_eq!(hangs(low, size, glass, false), Vec2::new(488., 412.));
        // A window as high as a phone's glass: on it, and still whole.
        let phone = Vec2::new(844., 390.);
        let window = Rect::new(0., 0., 690., 390.);
        assert_eq!(hangs(window, size, phone, false), Vec2::ZERO);
        // A little too narrow on both sides: most of the picture stays free.
        let window = Rect::new(276., 50., 567., 231.);
        assert_eq!(hangs(window, size, phone, false), Vec2::new(0., 50.));
        // One in the middle of it: beside it, on the side with room.
        let window = Rect::new(300., 50., 540., 230.);
        assert_eq!(hangs(window, size, phone, false), Vec2::new(548., 50.));
        let window = Rect::new(400., 50., 640., 230.);
        assert_eq!(hangs(window, size, phone, false), Vec2::new(100., 50.));
    }

    #[test]
    fn a_device_that_is_gone_is_said_to_be_gone() {
        let all = [Device {
            id: "a".into(),
            name: "Desk microphone".into(),
        }];
        assert_eq!(name(&all, Some("a"), Lang::En), "Desk microphone");
        assert_eq!(name(&all, None, Lang::En), "System default");
        assert_ne!(name(&all, Some("b"), Lang::En), "Desk microphone");
    }
}
