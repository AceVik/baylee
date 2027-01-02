//! The picture on the review sheet: what will go out, and while it is being
//! cropped the whole of it under a frame that is pulled on the picture itself.
use super::{Files, Page, SocialHost, edit::pulled};
use crate::{
    shellkit::{
        pointer::{Grabbable, Pullable},
        tokens,
    },
    social::zoom::{fpx, zpx},
};
use bevy::{
    math::{IVec2, Rect, Vec2},
    picking::{
        events::{PointerDrag, PointerDragEnd},
        pointer::PointerButton,
    },
    prelude::*,
    window::SystemCursorIcon,
};

#[derive(Component)]
pub(super) struct Stage;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Picture,
    /// Above, below, left and right of the frame.
    Shade(u8),
    Frame,
}

/// What the frame is taken by: an edge, a corner, or all of it.
#[derive(Component, Clone, Copy)]
pub(super) struct Grip(IVec2);

/// The room the grips need past the picture's own rim.
const RIM: f32 = 14.;

/// Where the picture and the frame stand, in the stage's own pixels.
struct Laid {
    picture: Rect,
    frame: Rect,
    scale: f32,
}

fn laid(room: Vec2, page: &Page, rim: f32) -> Option<Laid> {
    let known = page.source.is_some() || page.clip.as_ref().is_some_and(|clip| !clip.waits());
    let size = known.then(|| page.size())?;
    let whole = Rect::from_corners(Vec2::ZERO, page.edit.room(size));
    let seen = page.edit.seen(size);
    let shown = if page.crop { whole } else { seen };
    let space = (room - 2. * if page.crop { rim } else { 0. }).max(Vec2::ONE);
    let scale = (space / shown.size()).min_element().min(4.);
    let at = ((room - shown.size() * scale) / 2.).round();
    let picture = Rect::from_corners(at, at + shown.size() * scale);
    let frame = if page.crop {
        Rect::from_corners(at + seen.min * scale, at + seen.max * scale)
    } else {
        picture
    };
    Some(Laid {
        picture,
        frame,
        scale,
    })
}

impl Part {
    fn rect(self, page: &Page, to: &Laid) -> Rect {
        let (all, frame) = (to.picture, to.frame);
        match self {
            // Turned by its transform, about the middle it has here.
            Self::Picture if page.edit.turns % 2 == 1 => {
                let half = all.half_size();
                Rect::from_center_half_size(all.center(), Vec2::new(half.y, half.x))
            }
            Self::Picture => all,
            Self::Frame => frame,
            Self::Shade(0) => Rect::new(all.min.x, all.min.y, all.max.x, frame.min.y),
            Self::Shade(1) => Rect::new(all.min.x, frame.max.y, all.max.x, all.max.y),
            Self::Shade(2) => Rect::new(all.min.x, frame.min.y, frame.min.x, frame.max.y),
            Self::Shade(_) => Rect::new(frame.max.x, frame.min.y, all.max.x, frame.max.y),
        }
    }
}

/// Stand `node` at `rect`, writing only what changes.
pub(super) fn stand(node: &mut Mut<Node>, rect: Rect) {
    let want = [rect.min.x, rect.min.y, rect.width(), rect.height()].map(Val::Px);
    if [node.left, node.top, node.width, node.height] != want {
        [node.left, node.top, node.width, node.height] = want;
    }
}

fn at(rect: Option<Rect>) -> Node {
    let mut node = Node {
        position_type: PositionType::Absolute,
        ..default()
    };
    if let Some(rect) = rect {
        node.left = px_of(rect.min.x);
        node.top = px_of(rect.min.y);
        node.width = px_of(rect.width());
        node.height = px_of(rect.height());
    }
    node
}

const fn px_of(n: f32) -> Val {
    Val::Px(n)
}

/// The stage, `height` high and as wide as its parent. It is laid out at once
/// with the size it had before, so that drawing it again shows no gap.
pub(super) fn build(c: &mut Commands, page: &Page, height: Val) -> Entity {
    let stage = c
        .spawn((
            Stage,
            Node {
                width: percent(100),
                height,
                flex_shrink: 0.,
                border_radius: BorderRadius::all(zpx(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0., 0., 0., 0.34)),
        ))
        .id();
    let Some(image) = &page.image else {
        return stage;
    };
    let to = (page.room != Vec2::ZERO)
        .then(|| laid(page.room, page, RIM))
        .flatten();
    let rect = |part: Part| to.as_ref().map(|to| part.rect(page, to));
    let picture = c
        .spawn((
            Part::Picture,
            ImageNode {
                // A video's stand-in is smaller than the video.
                rect: (!page.crop && page.clip.is_none()).then(|| page.edit.source()),
                ..ImageNode::new(image.clone())
            },
            at(rect(Part::Picture)),
            UiTransform::from_rotation(Rot2::degrees(90. * f32::from(page.edit.turns))),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(stage).add_child(picture);
    if page.clip.is_some() {
        let surface = super::video::surface(c, page.video.as_ref());
        c.entity(picture).add_child(surface);
    }
    if !page.crop {
        return stage;
    }
    for side in 0..4 {
        let part = Part::Shade(side);
        let shade = c
            .spawn((
                part,
                at(rect(part)),
                BackgroundColor(Color::srgba(0., 0., 0., 0.6)),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(stage).add_child(shade);
    }
    let frame = c
        .spawn((
            Part::Frame,
            Grip(IVec2::ZERO),
            Grabbable::default(),
            Node {
                border: UiRect::all(zpx(1.)),
                ..at(rect(Part::Frame))
            },
            BorderColor::all(tokens::INK.with_alpha(0.85)),
            Pickable::default(),
        ))
        .id();
    c.entity(stage).add_child(frame);
    for third in [100. / 3., 200. / 3.] {
        for down in [true, false] {
            let line = c
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(if down { third } else { 0. }),
                        top: percent(if down { 0. } else { third }),
                        width: if down { px(1) } else { percent(100) },
                        height: if down { percent(100) } else { px(1) },
                        ..default()
                    },
                    BackgroundColor(tokens::INK.with_alpha(0.22)),
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(frame).add_child(line);
        }
    }
    // Edges first: a corner stands over the two it ends.
    for (x, y) in [
        (0, -1),
        (0, 1),
        (-1, 0),
        (1, 0),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (1, 1),
    ] {
        let grip = grip(c, IVec2::new(x, y));
        c.entity(frame).add_child(grip);
    }
    stage
}

fn grip(c: &mut Commands, grip: IVec2) -> Entity {
    let (x, y) = (grip.x, grip.y);
    let corner = x != 0 && y != 0;
    // Twice the rim a finger needs, half of it on either side of the edge.
    let Val::Px(wide) = fpx(24.) else {
        return Entity::PLACEHOLDER;
    };
    let along = |way: i32| match way {
        -1 => (Val::Px(-wide / 2.), Val::Auto, Val::Px(wide)),
        1 => (Val::Auto, Val::Px(-wide / 2.), Val::Px(wide)),
        _ => (px(0), px(0), Val::Auto),
    };
    let ((left, right, width), (top, bottom, height)) = (along(x), along(y));
    let thick = zpx(3.);
    let arm = zpx(if corner { 15. } else { 24. });
    let mark = if corner {
        (
            Node {
                position_type: PositionType::Absolute,
                left: if x < 0 { percent(50) } else { Val::Auto },
                right: if x > 0 { percent(50) } else { Val::Auto },
                top: if y < 0 { percent(50) } else { Val::Auto },
                bottom: if y > 0 { percent(50) } else { Val::Auto },
                width: arm,
                height: arm,
                border: UiRect {
                    left: if x < 0 { thick } else { px(0) },
                    right: if x > 0 { thick } else { px(0) },
                    top: if y < 0 { thick } else { px(0) },
                    bottom: if y > 0 { thick } else { px(0) },
                },
                ..default()
            },
            BackgroundColor(Color::NONE),
        )
    } else {
        (
            Node {
                width: if x == 0 { arm } else { thick },
                height: if y == 0 { arm } else { thick },
                ..default()
            },
            BackgroundColor(tokens::INK),
        )
    };
    c.spawn((
        Grip(grip),
        Pullable {
            way: match (x, y) {
                (0, _) => SystemCursorIcon::NsResize,
                (_, 0) => SystemCursorIcon::EwResize,
                (-1, -1) | (1, 1) => SystemCursorIcon::NwseResize,
                _ => SystemCursorIcon::NeswResize,
            },
            held: false,
        },
        Node {
            position_type: PositionType::Absolute,
            left,
            right,
            top,
            bottom,
            width,
            height,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::default(),
        children![(mark, BorderColor::all(tokens::INK), Pickable::IGNORE)],
    ))
    .id()
}

/// The picture follows the stage's size and the frame what is kept.
pub(super) fn lay(
    mut host: ResMut<SocialHost>,
    stages: Query<(&ComputedNode, &Children), With<Stage>>,
    mut parts: Query<(&Part, &mut Node)>,
) {
    let Some((node, kids)) = stages.iter().next() else {
        return;
    };
    let page = &mut host.bypass_change_detection().files.page;
    let room = node.size() * node.inverse_scale_factor();
    if room.min_element() < 1. {
        return;
    }
    let Some(to) = laid(room, page, RIM) else {
        return;
    };
    page.room = room;
    page.scale = to.scale;
    for kid in kids {
        if let Ok((part, mut node)) = parts.get_mut(*kid) {
            stand(&mut node, part.rect(page, &to));
        }
    }
}

/// A grip carried across the stage keeps the whole distance of its drag, so
/// that a frame stopped at the rim comes back with the pointer.
pub(super) fn hold(
    drags: Option<MessageReader<PointerDrag>>,
    ends: Option<MessageReader<PointerDragEnd>>,
    mut grips: Query<(&Grip, Option<&mut Pullable>, Option<&mut Grabbable>)>,
    scale: Option<Res<UiScale>>,
    mut host: ResMut<SocialHost>,
) {
    let (Some(mut drags), Some(mut ends)) = (drags, ends) else {
        return;
    };
    let files: &mut Files = &mut host.bypass_change_detection().files;
    let page = &mut files.page;
    let (true, Some(size)) = (page.crop, page.source.as_ref().map(|_| page.size())) else {
        drags.clear();
        ends.clear();
        page.pull = None;
        return;
    };
    let mut held = |entity: Entity, now: bool| {
        if let Ok((_, pull, grab)) = grips.get_mut(entity) {
            if let Some(mut pull) = pull {
                pull.held = now;
            }
            if let Some(mut grab) = grab {
                grab.held = now;
            }
        }
    };
    let mut pulls = Vec::new();
    for drag in drags.read().filter(|d| d.button == PointerButton::Primary) {
        held(drag.entity, true);
        pulls.push((drag.entity, drag.distance));
    }
    for end in ends.read().filter(|e| e.button == PointerButton::Primary) {
        held(end.entity, false);
    }
    let ended = pulls.is_empty();
    for (entity, by) in pulls {
        let Ok((grip, pull, grab)) = grips.get(entity) else {
            continue;
        };
        debug_assert!(pull.is_some() || grab.is_some());
        let (from, start) = *page.pull.get_or_insert((grip.0, page.edit.seen(size)));
        let by = by / (scale.as_deref().map_or(1., |s| s.0) * page.scale.max(1e-3));
        let room = page.edit.room(size);
        page.edit
            .keep(size, pulled(start, from, by, room, page.edit.ratio));
    }
    let still = grips
        .iter()
        .all(|(_, pull, grab)| !pull.is_some_and(|p| p.held) && !grab.is_some_and(|g| g.held));
    if ended && still {
        page.pull = None;
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Arc, edit::Edit};
    use super::*;

    #[test]
    fn the_frame_and_its_shades_cover_the_whole_picture() {
        let size = (400, 200);
        let mut page = Page {
            dims: size,
            source: Some(Arc::default()),
            edit: Edit::all(size),
            crop: true,
            ..default()
        };
        page.edit.keep(size, Rect::new(100., 50., 300., 150.));
        for turns in 0..4 {
            page.edit.turns = turns;
            let to = laid(Vec2::new(500., 380.), &page, RIM).unwrap();
            let area = |r: Rect| r.width() * r.height();
            let parts = (0..4).map(Part::Shade).chain([Part::Frame]);
            let sum: f32 = parts.map(|p| area(p.rect(&page, &to))).sum();
            assert!((sum - area(to.picture)).abs() < 1., "{turns}");
            assert!((area(to.frame) * 4. - area(to.picture)).abs() < 1.);
            let image = Part::Picture.rect(&page, &to);
            assert!((image.width() / image.height() - 2.).abs() < 0.01);
            assert_eq!(image.center(), to.picture.center());
        }
        page.crop = false;
        let to = laid(Vec2::new(500., 380.), &page, RIM).unwrap();
        assert_eq!(to.picture, to.frame);
        assert!(to.scale > 1.);
    }
}
