//! The eye and pins use spare space beside a plate, never the hand or shelf.
use super::super::{MenuButton, glyph, icon_tf};
use super::{Action, LogLink, MenuAction, Paper, RevealRevision, frame, palette, phone};
use bevy::{
    picking::events::{PointerOut, PointerOver},
    prelude::*,
};

#[derive(Component)]
pub(crate) struct Peek(Entity);

/// Touch sends the same over and out as a mouse while the finger stays down.
pub(crate) fn peek(
    mut over: MessageReader<PointerOver>,
    mut out: MessageReader<PointerOut>,
    eyes: Query<&Peek>,
    mut panels: Query<&mut Visibility, With<Node>>,
) {
    for (eye, shown) in out
        .read()
        .map(|e| (e.entity, false))
        .chain(over.read().map(|e| (e.entity, true)))
    {
        if let Ok(Peek(panel)) = eyes.get(eye)
            && let Ok(mut visibility) = panels.get_mut(*panel)
        {
            visibility.set_if_neq(if shown {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

fn nearby(used: &mut Vec<Rect>, room: Rect, plate: Rect, size: Vec2) -> Option<Vec2> {
    let mut best = None;
    let mut distance = f32::MAX;
    let limit = room.max - size;
    if limit.x < room.min.x || limit.y < room.min.y {
        return None;
    }
    for spot in used.iter() {
        for origin in [
            Vec2::new(spot.max.x + 5., spot.min.y),
            Vec2::new(spot.min.x - size.x - 5., spot.min.y),
            Vec2::new(spot.max.x - size.x, spot.max.y + 5.),
            Vec2::new(spot.max.x - size.x, spot.min.y - size.y - 5.),
        ] {
            let from = origin.clamp(room.min, limit);
            let area = Rect::from_corners(from, from + size);
            let dist = area.center().distance_squared(plate.center());
            if dist < distance && used.iter().all(|other| area.intersect(*other).is_empty()) {
                best = Some(area);
                distance = dist;
            }
        }
    }
    let area = best?;
    used.push(area);
    Some(area.min)
}

fn position(c: &mut Commands, id: Entity, at: Vec2) {
    c.entity(id).entry::<Node>().and_modify(move |mut n| {
        n.position_type = PositionType::Absolute;
        n.left = px(at.x);
        n.top = px(at.y);
    });
}

fn room(rev: &RevealRevision) -> Rect {
    Rect::from_corners(
        Vec2::splat(6.),
        rev.window - Vec2::new(6., super::place::floor(rev)),
    )
}

pub(super) fn draw(c: &mut Commands, p: &mut Paper, band: Entity) {
    let room = room(p.rev);
    let mut used = p.rev.anchors.iter().map(|(_, r)| *r).collect::<Vec<_>>();
    for &(player, plate) in &p.rev.anchors {
        let page = p.duel.reveals.notebook.page(player);
        let count = page.map_or(0, |page| page.hand().count());
        let h = if p.rev.phone { phone::CONTROL } else { 30. };
        if let Some(page) = page
            && count > 0
            && let Some(at) = nearby(&mut used, room, plate, Vec2::new(64., h))
        {
            let eye = frame::act(c, p, band, &count.to_string(), Action::Book(player, true));
            position(c, eye, at);
            c.entity(eye).with_child((
                Text::new(glyph::EYE.to_string()),
                icon_tf(p.fonts, 13.),
                TextColor(palette::CANDLE),
                Pickable::IGNORE,
            ));
            let mut clear = used.clone();
            let shown = f32::from(u16::try_from(count.min(7)).unwrap_or(1));
            let size = Vec2::new((shown * 76. + 10.).min(room.width()), 114.);
            if let Some(start) = nearby(&mut clear, room, plate, size) {
                let panel = frame::strip(c, band, false, 4.);
                position(c, panel, start);
                c.entity(panel)
                    .insert((
                        Visibility::Hidden,
                        BackgroundColor(palette::DIALOG),
                        palette::elevation_sheet(),
                        ZIndex(2),
                    ))
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.width = px(size.x);
                        n.height = px(size.y);
                        n.justify_content = JustifyContent::Center;
                    });
                for n in page.hand().take(7) {
                    let card = (p.card)(
                        c,
                        LogLink {
                            card: Some(n.card),
                            token: None,
                        },
                        ((size.x - 10.) / shown - 4.).max(1.),
                    );
                    c.entity(panel).add_child(card);
                }
                c.entity(eye).insert(Peek(panel));
            }
        }
        for &(seat, card) in &p.rev.pins {
            if seat == player
                && let Some(at) = nearby(&mut used, room, plate, Vec2::new(52., 74.))
            {
                let id = (p.card)(
                    c,
                    LogLink {
                        card: Some(card),
                        token: None,
                    },
                    52.,
                );
                c.entity(id).insert((
                    MenuButton {
                        action: MenuAction::Reveal(Action::Pin(player, card)),
                    },
                    Pickable::default(),
                ));
                position(c, id, at);
                c.entity(band).add_child(id);
            }
        }
    }
}
