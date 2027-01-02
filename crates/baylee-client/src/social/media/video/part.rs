//! A chosen video before it goes out: its pictures in a strip, and the frame
//! on them that says which part of it is sent.
use super::{Act, Video};
use crate::{
    hud::{UiFonts, tf},
    shellkit::{
        pointer::{Grabbable, Pullable},
        tokens,
    },
    social::{
        hint_bundle,
        media::{
            Failure, Files, Lang, P, Page, Press, SocialHost, Transfer,
            draw::{group, sign},
            edit::Edit,
            stage,
            voice::duration,
            worker::reader::{Found, Strip, Tile},
        },
        sheet,
        zoom::{fpx, z, zpx},
    },
    ui_button::UiButton,
};
use baylee_client_core::social::media::MAX_VIDEO_MS as MOST;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageSampler, TRANSPARENT_IMAGE_HANDLE},
    picking::{
        events::{PointerDrag, PointerDragEnd},
        pointer::PointerButton,
    },
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::SystemCursorIcon,
};
use std::{path::PathBuf, sync::Arc};

/// Pictures in the strip.
const TILES: u32 = 12;
/// How high they are at most. The line shows one of them while the video is
/// on its way.
const HIGH: u32 = 400;
/// The shortest part, in milliseconds.
const LEAST: u32 = 500;

/// A file the player chose, and the part of it that goes out.
pub(in crate::social::media) struct Clip {
    pub path: Arc<PathBuf>,
    strip: Option<Strip>,
    /// How long all of it is. Zero until that is known.
    ms: u32,
    tiles: Vec<(Handle<Image>, Vec2)>,
    from: u32,
    to: u32,
    /// What it is pulled by, and the part when that began.
    pull: Option<(Grip, (u32, u32))>,
}

/// What a part is pulled by.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::social::media) enum Grip {
    From,
    To,
    All,
}

/// A picture of the strip.
#[derive(Component)]
pub(in crate::social::media) struct Cell(usize);

/// What stands where the part begins and ends.
#[derive(Component, Clone, Copy)]
pub(in crate::social::media) enum Edge {
    Before,
    Frame,
    After,
    Head,
    Words,
}

#[derive(Component)]
pub(in crate::social::media) struct Board;

/// The part after a grip was carried `by` milliseconds. It is never longer
/// than a message may be: the other end comes along.
fn pulled(grip: Grip, (from, to): (u32, u32), by: i64, all: u32) -> (u32, u32) {
    let (from, to, all) = (i64::from(from), i64::from(to), i64::from(all));
    let (least, most) = (i64::from(LEAST).min(all), i64::from(MOST));
    let (from, to) = match grip {
        Grip::All => {
            let by = by.clamp(-from, (all - to).max(-from));
            (from + by, to + by)
        }
        Grip::From => {
            let from = (from + by).clamp(0, (to - least).max(0));
            (from, to.min(from + most))
        }
        Grip::To => {
            let to = (to + by).clamp((from + least).min(all), all);
            (from.max(to - most), to)
        }
    };
    let whole = |ms: i64| u32::try_from(ms).unwrap_or_default();
    (whole(from), whole(to))
}

impl Clip {
    fn new(path: PathBuf) -> Self {
        Self {
            strip: Strip::of(path.clone(), (TILES, HIGH)),
            path: Arc::new(path),
            ms: 0,
            tiles: Vec::new(),
            from: 0,
            to: 0,
            pull: None,
        }
    }

    /// Where the part begins and how long it is, unless it is being pulled.
    pub fn part(&self) -> Option<(u32, u32)> {
        (self.ms > 0 && self.pull.is_none()).then(|| (self.from, self.to - self.from))
    }

    /// It is not known yet what it is.
    pub fn waits(&self) -> bool {
        self.ms == 0
    }

    /// The picture of the strip that was taken nearest to `ms`.
    fn tile(&self, ms: u32) -> Option<&Handle<Image>> {
        let at = u64::from(ms) * u64::from(TILES) + u64::from(self.ms) / 2;
        let at = usize::try_from(at / u64::from(self.ms.max(1))).ok()?;
        let last = self.tiles.len().checked_sub(1)?;
        self.tiles.get(at.min(last)).map(|(tile, _)| tile)
    }

    fn preview(&self) -> Option<Video> {
        Video::chosen(self.path.to_path_buf(), (self.from, self.to))
    }

    fn words(&self) -> String {
        let [from, to, long] = [self.from, self.to, self.to - self.from].map(duration);
        format!("{from} – {to}  ·  {long}")
    }
}

/// A picture without its smaller copies: it is drawn about as large as it is.
fn image(tile: Tile) -> Image {
    let size = Extent3d {
        width: tile.size.0,
        height: tile.size.1,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        tile.rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

impl Files {
    /// Somebody chose a video.
    pub(in crate::social::media) fn clip(&mut self, path: PathBuf) {
        self.page.film = true;
        self.page.clip = Some(Clip::new(path));
    }

    /// Takes in what was found out about the chosen video.
    pub(super) fn follow_part(&mut self, images: &mut Assets<Image>) {
        let page = &mut self.page;
        let Some(clip) = &mut page.clip else { return };
        let (mut news, mut broken) = (false, false);
        while let Some(strip) = &clip.strip {
            match strip.next() {
                Ok(Some(Found::Facts(facts))) => {
                    (clip.ms, clip.to) = (facts.ms, facts.ms.min(MOST));
                    page.dims = facts.size;
                    page.edit = Edit::all(facts.size);
                    page.transfer = Transfer::Prepared;
                    page.video = clip.preview();
                    news = true;
                }
                Ok(Some(Found::Tile(tile))) => {
                    let size = UVec2::from(tile.size).as_vec2();
                    let handle = images.add(image(tile));
                    if page.image.is_none() {
                        page.image = Some(handle.clone());
                        news = true;
                    }
                    clip.tiles.push((handle, size));
                }
                Ok(None) => break,
                Err(()) => {
                    clip.strip = None;
                    broken = clip.ms == 0;
                }
            }
        }
        if broken {
            page.clip = None;
            self.refuse(Failure::Broken);
        } else if news {
            self.touch();
        }
    }
}

/// The video on its stage, the strip under it, and the times.
pub(in crate::social::media) fn build(
    c: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    page: &Page,
    height: Val,
) -> Entity {
    let stage = stage::build(c, page, height);
    let mut kids = vec![stage];
    if let Some(video) = &page.video {
        let word = if video.running {
            P::VideoPause
        } else {
            P::VoicePlay
        };
        let whole = c
            .spawn((
                UiButton,
                Press::Act(Act::Toggle),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                hint_bundle(word.text(lang)),
            ))
            .id();
        if !video.running {
            let sign = sign(c, fonts, 58.);
            c.entity(whole).add_child(sign);
        }
        c.entity(stage).add_child(whole);
    }
    if let Some(clip) = page.clip.as_ref().filter(|clip| !clip.waits()) {
        kids.push(strip(c, clip));
        let times = c
            .spawn((
                Edge::Words,
                Text::new(clip.words()),
                tf(fonts, z(12.)),
                TextColor(tokens::INK),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let mut row = vec![times];
        if clip.ms > MOST {
            let hint = P::VideoPart.text(lang).into();
            row.insert(0, sheet::words(c, fonts, hint, tokens::MUTED, 12.));
        }
        let node = Node {
            width: percent(100),
            justify_content: if row.len() > 1 {
                JustifyContent::SpaceBetween
            } else {
                JustifyContent::FlexEnd
            },
            column_gap: zpx(12.),
            ..default()
        };
        kids.push(group(c, &row, node));
    }
    group(
        c,
        &kids,
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: zpx(8.),
            ..default()
        },
    )
}

fn strip(c: &mut Commands, clip: &Clip) -> Entity {
    let over = |left: Val, right: Val| Node {
        position_type: PositionType::Absolute,
        top: px(0),
        bottom: px(0),
        left,
        right,
        ..default()
    };
    let places = places(clip, 0);
    let pictures = pictures(c, clip, over(px(0), px(0)));
    let shade = Color::srgba(0.02, 0.02, 0.03, 0.72);
    let before = (
        Edge::Before,
        over(px(0), places[0].1),
        BackgroundColor(shade),
    );
    let after = (
        Edge::After,
        over(places[2].0, px(0)),
        BackgroundColor(shade),
    );
    let head = (
        Edge::Head,
        Node {
            width: zpx(2.),
            ..over(places[3].0, Val::Auto)
        },
        BackgroundColor(tokens::INK),
    );
    let frame = c
        .spawn((
            Edge::Frame,
            Grip::All,
            Grabbable::default(),
            Node {
                min_width: zpx(8.),
                border: UiRect::vertical(zpx(2.)),
                ..over(places[1].0, places[1].1)
            },
            BorderColor::all(tokens::ACCENT),
            Pickable::default(),
        ))
        .id();
    for grip in [Grip::From, Grip::To] {
        let handle = handle(c, grip);
        c.entity(frame).add_child(handle);
    }
    let parts = [
        c.spawn((before, Pickable::IGNORE)).id(),
        c.spawn((after, Pickable::IGNORE)).id(),
        c.spawn((head, Pickable::IGNORE)).id(),
    ];
    let board = c
        .spawn((
            Board,
            Node {
                height: fpx(46.),
                flex_shrink: 0.,
                // The grips stand outside of what they hold.
                margin: UiRect::horizontal(zpx(14.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(board)
        .add_child(pictures)
        .add_children(&parts)
        .add_child(frame);
    board
}

/// The strip itself. What is not read yet leaves its place dark.
fn pictures(c: &mut Commands, clip: &Clip, place: Node) -> Entity {
    let cells: Vec<_> = (0..TILES as usize)
        .map(|at| {
            let handle = clip.tiles.get(at).map(|(tile, _)| tile.clone());
            c.spawn((
                Cell(at),
                ImageNode {
                    image: handle.unwrap_or(TRANSPARENT_IMAGE_HANDLE),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px(0),
                    height: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
        })
        .collect();
    let round = BorderRadius::all(zpx(tokens::RADIUS_CONTROL));
    c.spawn((
        Node {
            overflow: Overflow::clip(),
            border_radius: round,
            ..place
        },
        BackgroundColor(Color::srgba(0., 0., 0., 0.4)),
        Pickable::IGNORE,
    ))
    .add_children(&cells)
    .id()
}

/// The end of a part: a bar to see, and a finger's room to take it by.
fn handle(c: &mut Commands, grip: Grip) -> Entity {
    let first = grip == Grip::From;
    let (wide, seen) = (fpx(28.), zpx(12.));
    let outward = match wide {
        Val::Px(n) => Val::Px(-n),
        other => other,
    };
    let round = zpx(tokens::RADIUS_CONTROL);
    c.spawn((
        grip,
        Pullable {
            way: SystemCursorIcon::EwResize,
            held: false,
        },
        Node {
            position_type: PositionType::Absolute,
            top: zpx(-2.),
            bottom: zpx(-2.),
            left: if first { outward } else { Val::Auto },
            right: if first { Val::Auto } else { outward },
            width: wide,
            justify_content: if first {
                JustifyContent::FlexEnd
            } else {
                JustifyContent::FlexStart
            },
            ..default()
        },
        Pickable::default(),
        children![(
            Node {
                width: seen,
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: if first {
                    BorderRadius::left(round)
                } else {
                    BorderRadius::right(round)
                },
                ..default()
            },
            BackgroundColor(tokens::ACCENT),
            Pickable::IGNORE,
            children![(
                Node {
                    width: zpx(2.),
                    height: zpx(14.),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(Color::srgba(0., 0., 0., 0.55)),
                Pickable::IGNORE,
            )],
        )],
    ))
    .id()
}

/// Left and right of what lies before the part, the part, what follows it,
/// and the place that is played, `at` milliseconds into the part.
fn places(clip: &Clip, at: u32) -> [(Val, Val); 4] {
    let share = |ms: u32| 100. * ms as f32 / clip.ms.max(1) as f32;
    let (from, to) = (share(clip.from), share(clip.to));
    let left = percent(from);
    let right = percent(100. - to);
    let rest = (percent(100. - from), percent(to));
    [
        (px(0), rest.0),
        (left, right),
        (rest.1, px(0)),
        (percent(share(clip.from + at)), Val::Auto),
    ]
}

/// The strip's pictures fill their places, and the part stands where it was
/// pulled.
pub(in crate::social::media) fn lay(
    host: Res<SocialHost>,
    mut cells: Query<(&Cell, &ComputedNode, &mut ImageNode), Without<stage::Part>>,
    mut edges: Query<(&Edge, &mut Node, Option<&mut Text>)>,
    mut pictures: Query<(&stage::Part, &mut ImageNode), Without<Cell>>,
) {
    let page = &host.files.page;
    let Some(clip) = &page.clip else { return };
    for (cell, node, mut image) in &mut cells {
        let Some((tile, size)) = clip.tiles.get(cell.0) else {
            continue;
        };
        let room = node.size();
        if room.min_element() < 1. {
            continue;
        }
        // The middle of it, in the place's own shape.
        let seen = room * (*size / room).min_element();
        let rect = Some(Rect::from_center_size(*size / 2., seen));
        if image.image != *tile || image.rect != rect {
            (image.image, image.rect) = (tile.clone(), rect);
        }
    }
    let at = page.video.as_ref().map_or(0, Video::at);
    let places = places(clip, at);
    for (edge, mut node, text) in &mut edges {
        let (left, right) = match edge {
            Edge::Before => places[0],
            Edge::Frame => places[1],
            Edge::After => places[2],
            Edge::Head => places[3],
            Edge::Words => {
                let words = clip.words();
                if let Some(mut text) = text
                    && text.0 != words
                {
                    text.0 = words;
                }
                continue;
            }
        };
        if (node.left, node.right) != (left, right) {
            (node.left, node.right) = (left, right);
        }
    }
    if let Some(shown) = &page.image {
        for (part, mut image) in &mut pictures {
            if *part == stage::Part::Picture && image.image != *shown {
                image.image = shown.clone();
            }
        }
    }
}

/// A grip carried along the strip keeps the whole distance of its drag.
pub(in crate::social::media) fn hold(
    drags: Option<MessageReader<PointerDrag>>,
    ends: Option<MessageReader<PointerDragEnd>>,
    mut grips: Query<(&Grip, Option<&mut Pullable>, Option<&mut Grabbable>)>,
    boards: Query<&ComputedNode, With<Board>>,
    scale: Option<Res<UiScale>>,
    mut host: ResMut<SocialHost>,
) {
    let (Some(mut drags), Some(mut ends)) = (drags, ends) else {
        return;
    };
    let files = &mut host.bypass_change_detection().files;
    let page = &mut files.page;
    let (Some(clip), Some(board)) = (&mut page.clip, boards.iter().next()) else {
        drags.clear();
        ends.clear();
        return;
    };
    let mut held = |entity: Entity, now: bool| {
        let (grip, pull, grab) = grips.get_mut(entity).ok()?;
        if let Some(mut pull) = pull {
            pull.held = now;
        }
        if let Some(mut grab) = grab {
            grab.held = now;
        }
        Some(*grip)
    };
    let wide = board.size().x * board.inverse_scale_factor();
    let wide = wide * scale.as_deref().map_or(1., |s| s.0);
    for drag in drags.read().filter(|d| d.button == PointerButton::Primary) {
        let Some(grip) = held(drag.entity, true) else {
            continue;
        };
        let (grip, start) = *clip.pull.get_or_insert((grip, (clip.from, clip.to)));
        let by = drag.distance.x / wide.max(1.) * clip.ms as f32;
        (clip.from, clip.to) = pulled(grip, start, by as i64, clip.ms);
        let seen = if grip == Grip::To { clip.to } else { clip.from };
        page.image = clip.tile(seen).cloned().or(page.image.take());
        page.video = None;
    }
    let mut over = false;
    for end in ends.read().filter(|e| e.button == PointerButton::Primary) {
        over |= held(end.entity, false).is_some();
    }
    if over && clip.pull.take().is_some() {
        page.video = clip.preview();
        files.touch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_keeps_its_bounds_however_it_is_pulled() {
        let all = 200_000;
        for grip in [Grip::From, Grip::To, Grip::All] {
            for start in [(0, 60_000), (10_000, 10_500), (150_000, 200_000)] {
                for by in [-900_000, -30_000, -1, 0, 1, 30_000, 900_000] {
                    let (from, to) = pulled(grip, start, by, all);
                    assert!(from + LEAST <= to && to <= all && to - from <= MOST);
                    if grip == Grip::All {
                        assert_eq!(to - from, start.1 - start.0);
                    }
                }
            }
        }
        // The other end stands while there is room for it, and then follows.
        assert_eq!(pulled(Grip::To, (0, 20_000), 10_000, all), (0, 30_000));
        assert_eq!(pulled(Grip::To, (0, 60_000), 10_000, all), (10_000, 70_000));
        assert_eq!(pulled(Grip::From, (0, 60_000), 5_000, all), (5_000, 60_000));
        // What is shorter than the shortest part stays as it is.
        for grip in [Grip::From, Grip::To, Grip::All] {
            assert_eq!(pulled(grip, (0, 300), 100, 300), (0, 300));
            // One that turns out shorter than it was while it is pulled.
            pulled(grip, (100, 60_000), 5_000, 10);
        }
    }
}
