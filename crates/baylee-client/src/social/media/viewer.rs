//! A picture over the whole window: the wheel, two fingers and a double click
//! bring it nearer, a drag carries it, and the arrows go to the next picture
//! of the conversation that was opened.
use super::{
    ChatUi, Files, Lang, LineKey, P, Press, Sheet, Social, SocialHost, draw, line, stage::stand,
    video,
};
use crate::{
    hud::{UiFonts, glyph, tf, tf_bold},
    shellkit::tokens,
    social::{
        rows,
        zoom::{self, fpx, z, zpx},
    },
};
use baylee_client_core::social::LineKind;
use bevy::{
    input::{
        gestures::PinchGesture,
        mouse::{MouseScrollUnit, MouseWheel},
        touch::Touch,
    },
    math::{Rect, Vec2},
    picking::{
        events::{PointerClick, PointerDrag, PointerPress},
        pointer::PointerButton,
    },
    prelude::*,
    window::PrimaryWindow,
};

/// The nearest a picture comes, over the size that fits the window.
const NEAREST: f32 = 12.;

/// The room under the picture. It is dragged and clicked as one surface.
#[derive(Component)]
pub(super) struct Canvas;

#[derive(Component)]
pub(super) struct Shown;

/// How near the picture is and where its middle stands, from the middle of
/// the room, in the layout's pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Look {
    zoom: f32,
    at: Vec2,
    /// What is on the glass, on its way there.
    drawn: (f32, Vec2),
}

impl Default for Look {
    fn default() -> Self {
        Self {
            zoom: 1.,
            at: Vec2::ZERO,
            drawn: (1., Vec2::ZERO),
        }
    }
}

impl Look {
    /// All of the picture is seen.
    pub(super) fn whole(&self) -> bool {
        self.zoom < 1.01
    }

    /// A picture smaller than the room stays in the middle; a larger one
    /// never leaves a gap between its rim and the room's.
    fn bound(&mut self, fit: Vec2, room: Vec2) {
        let most = ((fit * self.zoom - room) / 2.).max(Vec2::ZERO);
        self.at = self.at.clamp(-most, most);
    }

    /// Nearer by `by`, with the point `about` staying under the pointer.
    fn nearer(&mut self, by: f32, about: Vec2, fit: Vec2, room: Vec2) {
        let to = (self.zoom * by).clamp(1., NEAREST);
        self.at = about + (self.at - about) * (to / self.zoom);
        self.zoom = to;
        self.bound(fit, room);
    }

    fn carried(&mut self, by: Vec2, fit: Vec2, room: Vec2) {
        self.at += by;
        self.bound(fit, room);
    }
}

/// The room the picture fits into: under the bar, over the caption. A video
/// has all of the window, and what lies over it goes while it plays.
fn room(window: Vec2, (bar, foot): (f32, f32)) -> Rect {
    let side = match window.x {
        _ if bar <= 0. => 0.,
        wide if wide > 700. => 20.,
        _ => 8.,
    };
    Rect::new(side, bar, window.x - side, (window.y - foot).max(bar + 1.))
}

fn fits(size: Vec2, room: Vec2) -> Vec2 {
    size * (room / size).min_element().min(3.)
}

impl Files {
    /// A picture of a line, looked at rather than reported or withdrawn.
    pub(in crate::social) fn full(&self) -> bool {
        let p = &self.page;
        p.line.is_some() && p.image.is_some() && !p.report && !p.delete
    }

    /// The opened picture before or after this one in its conversation.
    pub(super) fn beside(&self, m: &Social, on: bool) -> Option<LineKey> {
        let key = self.page.line.as_ref()?;
        let lines = &m.conversation(&key.conv)?.lines;
        let here = lines.iter().position(|l| l.key == *key)?;
        let opened = |l: &&baylee_client_core::social::ChatLine| {
            self.history
                .get(&l.key)
                .is_some_and(|file| file.samples.is_none())
                && line(m, &l.key).is_some()
        };
        if on {
            lines.iter().skip(here + 1).find(opened)
        } else {
            lines.iter().take(here).rev().find(opened)
        }
        .map(|l| l.key.clone())
    }
}

fn pixels(v: Val) -> f32 {
    if let Val::Px(n) = v { n } else { 0. }
}

/// How high the bar over the picture is, in the layout's pixels.
fn bar() -> f32 {
    pixels(fpx(if zoom::a_sheet() { 40. } else { 52. }))
}

/// What the bar and the foot take from the picture's room.
fn margins(caption: bool, film: bool) -> (f32, f32) {
    match (film, caption) {
        (true, _) => (0., 0.),
        (_, true) => (bar(), bar()),
        _ => (bar(), pixels(zpx(14.))),
    }
}

fn caption<'a>(m: &'a Social, key: &LineKey) -> Option<&'a str> {
    let body = m.conversation(&key.conv)?.line(&key.id)?.body()?;
    Some(super::draw::caption(&body.text)).filter(|s| !s.is_empty())
}

/// Fill the sheet's own scrim with the picture, its bar and its caption.
pub(in crate::social) fn build(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    files: &Files,
    m: &Social,
    root: Entity,
) {
    let page = &files.page;
    let (Some(image), Some(key)) = (&page.image, &page.line) else {
        return;
    };
    let word = |p: P| p.text(lang);
    let words = caption(m, key);
    let around = margins(words.is_some(), page.film);
    let canvas = c
        .spawn((
            Canvas,
            crate::shellkit::pointer::Clickable,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::default(),
        ))
        .id();
    let mut node = Node {
        position_type: PositionType::Absolute,
        ..default()
    };
    if page.room != Vec2::ZERO {
        let size = source_size(page.size());
        let r = drawn(page.room, size, page.look.drawn, around);
        [node.left, node.top] = [Val::Px(r.min.x), Val::Px(r.min.y)];
        [node.width, node.height] = [Val::Px(r.width()), Val::Px(r.height())];
    }
    let picture = c
        .spawn((Shown, ImageNode::new(image.clone()), node, Pickable::IGNORE))
        .id();
    if page.film {
        let surface = video::surface(c, page.video.as_ref());
        c.entity(picture).add_child(surface);
    }
    c.entity(canvas).add_child(picture);
    if page.video.as_ref().is_some_and(|video| !video.running) {
        let sign = draw::sign(c, fonts, 74.);
        let middle = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        };
        let middle = draw::group(c, &[sign], middle);
        c.entity(canvas).add_child(middle);
    }
    c.entity(root).add_child(canvas);

    let head = head(c, fonts, lang, files, m, key);
    aside(c, page, head);
    c.entity(root).add_child(head);
    for (on, mark, tip) in [
        (false, glyph::CHEVRON_LEFT, P::MediaBefore),
        (true, glyph::CHEVRON_RIGHT, P::MediaAfter),
    ] {
        if files.beside(m, on).is_none() {
            continue;
        }
        let id = draw::tool(
            c,
            fonts,
            mark,
            word(tip),
            Press::Beside(on),
            draw::Tone::Over,
        );
        c.entity(id).entry::<Node>().and_modify(move |mut n| {
            n.position_type = PositionType::Absolute;
            n.top = percent(50);
            *(if on { &mut n.right } else { &mut n.left }) = px(14);
        });
        aside(c, page, id);
        c.entity(root).add_child(id);
    }
    if let Some(words) = page.notice.map(word).or(words) {
        let up = if page.film { bar() } else { 0. };
        let foot = foot(c, fonts, words, up);
        aside(c, page, foot);
        c.entity(root).add_child(foot);
    }
    if let Some(controls) = video::bar::build(c, fonts, lang, files, bar()) {
        c.entity(root).add_child(controls);
    }
}

/// What lies over a video goes while it plays and nobody moves.
fn aside(c: &mut Commands, page: &super::Page, id: Entity) {
    if page.film {
        c.entity(id).insert(video::bar::Aside::default());
    }
}

/// Who sent it and when, and what can be done with it.
fn head(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    files: &Files,
    m: &Social,
    key: &LineKey,
) -> Entity {
    let entry = m.conversation(&key.conv).and_then(|v| v.line(&key.id));
    let mine = entry.is_some_and(|l| l.from_tag() == Some(m.me().tag.as_str()));
    let head = c
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                width: percent(100),
                height: Val::Px(bar()),
                align_items: AlignItems::Center,
                column_gap: zpx(6.),
                padding: UiRect::horizontal(zpx(14.)),
                ..default()
            },
            BackgroundColor(Color::srgba(
                0.03,
                0.03,
                0.04,
                if files.page.film { 0.78 } else { 1. },
            )),
            Pickable::default(),
        ))
        .id();
    let who = c
        .spawn((
            Node {
                flex_grow: 1.,
                min_width: px(0),
                column_gap: zpx(10.),
                align_items: AlignItems::Baseline,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(entry) = entry {
        let name = match &entry.kind {
            LineKind::Message { from, .. } => m.shown_name(from),
            _ => String::new(),
        };
        for (text, font, ink) in [
            (rows::short_name(&name), tf_bold(fonts, z(14.)), tokens::INK),
            (rows::clock(entry.at), tf(fonts, z(12.)), tokens::MUTED),
        ] {
            let id = c
                .spawn((
                    Text::new(text),
                    font,
                    TextColor(ink),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(who).add_child(id);
        }
    }
    c.entity(head).add_child(who);
    let mut tools = Vec::new();
    if !files.page.film {
        tools.push((glyph::MINUS, P::MediaFarther, Press::Near(false)));
        tools.push((glyph::PLUS, P::MediaNearer, Press::Near(true)));
    }
    if crate::filepick::takes_drops() && files.task.is_none() {
        // All of it has to be there first.
        if files.page.source.is_some() || files.page.moves || files.page.film {
            tools.push((glyph::DOWNLOAD, P::MediaSave, Press::Save));
        }
        if files.page.source.is_some() {
            tools.push((glyph::COPY, P::CopyButton, Press::Copy));
        }
    }
    if files.ready {
        tools.push(if mine {
            (glyph::TRASH, P::MediaDelete, Press::Delete)
        } else {
            (glyph::FLAG, P::ReportMessage, Press::Report)
        });
    }
    tools.push((glyph::CLOSE, P::CancelButton, Press::Cancel));
    for (mark, tip, press) in tools {
        let id = draw::tool(c, fonts, mark, tip.text(lang), press, draw::Tone::Plain);
        c.entity(head).add_child(id);
    }
    head
}

/// Words under the picture, `up` over the window's foot.
fn foot(c: &mut Commands, fonts: &UiFonts, words: &str, up: f32) -> Entity {
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(up + pixels(zpx(10.))),
            width: percent(100),
            justify_content: JustifyContent::Center,
            padding: UiRect::horizontal(zpx(20.)),
            ..default()
        },
        Pickable::IGNORE,
        children![(
            Node {
                max_width: zpx(720.),
                padding: UiRect::axes(zpx(14.), zpx(7.)),
                border_radius: BorderRadius::all(zpx(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(Color::srgba(0., 0., 0., 0.66)),
            Pickable::IGNORE,
            children![(
                Text::new(words),
                tf(fonts, z(14.)),
                TextColor(tokens::INK),
                Pickable::IGNORE
            )],
        )],
    ))
    .id()
}

fn source_size((w, h): (u32, u32)) -> Vec2 {
    Vec2::new(super::edit::count(w), super::edit::count(h))
}

/// Where a picture of `size` stands on a window while `look` is on the glass.
fn drawn(window: Vec2, size: Vec2, (zoom, at): (f32, Vec2), around: (f32, f32)) -> Rect {
    let room = room(window, around);
    Rect::from_center_size(room.center() + at, fits(size, room.size()) * zoom)
}

/// What the hand does, and where: the wheel, two fingers and a drag.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Hand<'w, 's> {
    wheels: MessageReader<'w, 's, MouseWheel>,
    pinches: Option<MessageReader<'w, 's, PinchGesture>>,
    presses: Option<MessageReader<'w, 's, PointerPress>>,
    drags: Option<MessageReader<'w, 's, PointerDrag>>,
    clicks: Option<MessageReader<'w, 's, PointerClick>>,
    touches: Option<Res<'w, Touches>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    scale: Option<Res<'w, UiScale>>,
    /// The fingers' middle and distance a frame ago.
    span: Local<'s, Option<(Vec2, f32)>>,
    /// The press has become a drag, so its release is no click.
    carried: Local<'s, bool>,
}

pub(super) fn look(
    mut hand: Hand,
    canvases: Query<(Entity, &ComputedNode), With<Canvas>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
) {
    let canvas = canvases
        .iter()
        .next()
        .filter(|_| ui.sheet == Some(Sheet::Media));
    let host = host.bypass_change_detection();
    let words = host.machine.as_ref().is_some_and(|m| {
        let line = host.files.page.line.as_ref();
        line.and_then(|key| caption(m, key)).is_some()
    });
    let page = &mut host.files.page;
    let Some((canvas, node)) = canvas else {
        hand.wheels.clear();
        *hand.span = None;
        return;
    };
    let window = node.size() * node.inverse_scale_factor();
    let space = room(window, margins(words, page.film));
    let fit = fits(source_size(page.size()), space.size());
    let scale = hand.scale.as_deref().map_or(1., |s| s.0);
    let from_middle = |p: Vec2| p / scale - space.center();
    let point = hand
        .windows
        .iter()
        .next()
        .and_then(Window::cursor_position)
        .map_or(Vec2::ZERO, from_middle);
    let look = &mut page.look;
    let size = space.size();
    for wheel in hand.wheels.read() {
        let by = match wheel.unit {
            MouseScrollUnit::Line => wheel.y * 0.16,
            MouseScrollUnit::Pixel => wheel.y * 0.004,
        };
        look.nearer(by.clamp(-1., 1.).exp(), point, fit, size);
    }
    for pinch in hand.pinches.iter_mut().flat_map(MessageReader::read) {
        look.nearer((1. + pinch.0).clamp(0.5, 2.), point, fit, size);
    }
    let fingers: Vec<Vec2> = hand
        .touches
        .iter()
        .flat_map(|t| t.iter().map(Touch::position))
        .take(2)
        .collect();
    let two = if let [a, b] = fingers[..] {
        let now = ((a + b) / 2. / scale, a.distance(b).max(1.));
        if let Some((middle, apart)) = *hand.span {
            look.nearer(now.1 / apart, middle - space.center(), fit, size);
            look.carried(now.0 - middle, fit, size);
        }
        *hand.span = Some(now);
        *hand.carried = true;
        true
    } else {
        *hand.span = None;
        false
    };
    for press in hand.presses.iter_mut().flat_map(MessageReader::read) {
        if press.entity == canvas && !two {
            *hand.carried = false;
        }
    }
    for drag in hand.drags.iter_mut().flat_map(MessageReader::read) {
        if drag.entity == canvas && !two && drag.button == PointerButton::Primary {
            *hand.carried |= drag.distance.length() > 6.;
            look.carried(drag.delta / scale, fit, size);
            // Under the finger at once, not on its way there.
            look.drawn = (look.zoom, look.at);
        }
    }
    let (mut close, mut toggled) = (false, false);
    for click in hand.clicks.iter_mut().flat_map(MessageReader::read) {
        if click.entity != canvas || click.button != PointerButton::Primary || *hand.carried {
            continue;
        }
        let at = from_middle(click.pointer.position);
        let over = Rect::from_center_size(look.at, fit * look.zoom).contains(at);
        // Two clicks leave it as it was.
        if let Some(video) = page.video.as_mut().filter(|_| over) {
            video.toggle();
            toggled = true;
        }
        if !over {
            close = true;
        } else if click.count == 2 {
            if look.zoom > 1.01 {
                *look = Look {
                    drawn: look.drawn,
                    ..default()
                };
            } else {
                look.nearer(2.5, at, fit, size);
            }
        }
    }
    if close {
        host.files.close(&mut ui);
    } else if toggled {
        host.files.touch();
    }
}

/// The picture follows the look, smoothly unless motion is reduced.
pub(super) fn lay(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut host: ResMut<SocialHost>,
    canvases: Query<(&ComputedNode, &Children), With<Canvas>>,
    mut shown: Query<&mut Node, With<Shown>>,
) {
    let Some((node, kids)) = canvases.iter().next() else {
        return;
    };
    let host = host.bypass_change_detection();
    let words = host.machine.as_ref().is_some_and(|m| {
        let line = host.files.page.line.as_ref();
        line.and_then(|key| caption(m, key)).is_some()
    });
    let page = &mut host.files.page;
    let size = source_size(page.size());
    let window = node.size() * node.inverse_scale_factor();
    if window.min_element() < 1. {
        return;
    }
    page.room = window;
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let share = if still {
        1.
    } else {
        1. - (-time.delta_secs() * 20.).exp()
    };
    let look = &mut page.look;
    let (mut zoom, mut at) = look.drawn;
    zoom += (look.zoom - zoom) * share;
    at = at.lerp(look.at, share);
    if (look.zoom - zoom).abs() < 0.002 && look.at.distance(at) < 0.3 {
        (zoom, at) = (look.zoom, look.at);
    }
    look.drawn = (zoom, at);
    let rect = drawn(window, size, look.drawn, margins(words, page.film));
    if let Some(video) = &mut page.video {
        video.fit(rect.size() / node.inverse_scale_factor());
    }
    for kid in kids {
        if let Ok(mut node) = shown.get_mut(*kid) {
            stand(&mut node, rect);
        }
    }
}

/// A button or a key brings it nearer or carries it, about the middle.
pub(super) fn step(page: &mut super::Page, near: Option<bool>, by: Vec2) {
    if page.room == Vec2::ZERO || page.image.is_none() {
        return;
    }
    let size = room(page.room, margins(false, page.film)).size();
    let fit = fits(source_size(page.size()), size);
    match near {
        Some(near) => {
            let by = if near { 1.4 } else { 1. / 1.4 };
            page.look.nearer(by, Vec2::ZERO, fit, size);
        }
        None => page.look.carried(by, fit, size),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_lies_under_the_pointer_stays_there() {
        let (fit, room) = (Vec2::new(800., 600.), Vec2::new(1000., 600.));
        let mut look = Look::default();
        let about = Vec2::new(200., -100.);
        // The point of the picture under the pointer, as a share of it.
        let under = |look: &Look| (about - look.at) / (fit * look.zoom);
        let before = under(&look);
        look.nearer(2., about, fit, room);
        assert!(under(&look).distance(before) < 1e-4);
        look.nearer(1.5, about, fit, room);
        assert!(under(&look).distance(before) < 1e-4);
        look.nearer(0.01, about, fit, room);
        assert_eq!((look.zoom, look.at), (1., Vec2::ZERO));
        look.nearer(1e6, about, fit, room);
        assert!((look.zoom - NEAREST).abs() < 1e-3);
    }

    #[test]
    fn a_picture_is_carried_no_further_than_its_rim() {
        let (fit, room) = (Vec2::new(800., 600.), Vec2::new(1000., 600.));
        let mut look = Look::default();
        look.carried(Vec2::splat(50.), fit, room);
        assert_eq!(look.at, Vec2::ZERO);
        look.nearer(2., Vec2::ZERO, fit, room);
        look.carried(Vec2::splat(9000.), fit, room);
        assert_eq!(look.at, Vec2::new(300., 300.));
    }
}
