//! A single non-pickable child of the HUD follows the cursor. Hovering
//! never replaces the controls being dragged and never captures a click.
mod text;

use baylee_client_core::Lang;
use baylee_client_kit::{ShellMetrics, controls::Kit, fonts::UiFonts, px_fixed, scale};
use baylee_world_client_core::{GroundHover, WorldClient};
use baylee_world_protocol::{Item, Prize, Slot, Stack};
use bevy::{
    ecs::system::SystemParam,
    picking::{
        events::PointerState,
        hover::Hovered,
        pointer::{PointerButton, PointerId},
    },
    prelude::*,
    window::PrimaryWindow,
};

use super::gestures::Cell;
use crate::{icons::ItemArt, projection::rarity_color, shell::Canvas};

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
#[require(Hovered)]
pub(crate) enum Preview {
    Bag { stack: Stack, selling: bool },
    Worn(Slot, Option<Item>),
    Stock(Item, u16),
    Trade(Item),
    Card(u16),
    Ground(Prize),
    Drag(Item),
}

#[derive(Component)]
pub(super) struct Host {
    m: ShellMetrics,
    lang: Lang,
    size: Vec2,
}

#[derive(Component)]
pub(super) struct Overlay(Preview);

impl Canvas<'_, '_, '_> {
    pub(crate) fn hover_host(&mut self) {
        self.cmd.entity(self.root).insert(Host {
            m: self.kit.m,
            lang: self.kit.lang(),
            size: self.size,
        });
    }
}

type HoverTarget = (
    &'static Hovered,
    &'static Preview,
    &'static ComputedNode,
    &'static UiGlobalTransform,
);

#[derive(SystemParam)]
pub(super) struct Pointer<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    ui: Res<'w, UiScale>,
    items: Query<'w, 's, HoverTarget>,
    links: Query<'w, 's, (&'static Hovered, &'static Preview), With<TextSpan>>,
    cells: Query<'w, 's, &'static Cell>,
    state: Res<'w, PointerState>,
    ground: Option<Res<'w, GroundHover>>,
}

impl Pointer<'_, '_> {
    fn preview(&self, client: &WorldClient) -> Option<(Rect, Preview)> {
        let cursor = scale::cursor(self.windows.single().ok()?, Some(&self.ui))?;
        let point = Rect::from_center_size(cursor, Vec2::ZERO);
        let dragged = self
            .state
            .get(PointerId::Mouse, PointerButton::Primary)
            .and_then(|state| {
                state
                    .dragging
                    .keys()
                    .find_map(|entity| self.cells.get(*entity).ok()?.item())
            })
            .map(Preview::Drag);
        if let Some(item) = dragged {
            return Some((point, item));
        }
        // Text spans share their paragraph's node. Anchor an inline item
        // preview to the pointer instead of covering the whole transcript.
        if let Some((_, preview)) = self.links.iter().find(|(hover, _)| hover.get()) {
            return Some((point, *preview));
        }
        // Anchor to the entire socket, not the mouse tip. The overlay
        // must leave the item's art and status visible while inspecting it.
        if let Some((_, preview, node, transform)) =
            self.items.iter().find(|(hover, ..)| hover.get())
        {
            let (_, _, center) = transform.to_scale_angle_translation();
            let scale = node.inverse_scale_factor();
            let bounds = Rect::from_center_size(center * scale, node.size() * scale);
            return Some((bounds, *preview));
        }
        let ground = self
            .ground
            .as_ref()
            .and_then(|g| g.0)
            .filter(|_| !client.blocked)
            .map(Preview::Ground);
        Some((point, ground?))
    }
}

impl Host {
    fn place(&self, anchor: Rect, preview: Preview, measured: f32) -> Node {
        let drag = matches!(preview, Preview::Drag(_));
        let m = self.m;
        let width = m
            .scaled(if drag { 60. } else { 338. })
            .min(self.size.x * 0.48);
        let height = if measured > 0. {
            measured
        } else if drag {
            width
        } else {
            m.scaled(296.)
        };
        let gap = m.scaled(if drag { 6. } else { 18. });
        let x = if anchor.max.x + width + gap <= self.size.x {
            anchor.max.x + gap
        } else {
            anchor.min.x - width - gap
        };
        let y = if drag {
            anchor.max.y + gap
        } else {
            anchor.center().y - height * 0.5
        };
        Node {
            position_type: PositionType::Absolute,
            left: px_fixed(x.max(0.)),
            top: px_fixed(y.clamp(0., (self.size.y - height).max(0.))),
            width: px_fixed(width),
            flex_direction: FlexDirection::Column,
            row_gap: m.px(6.),
            padding: UiRect::all(m.px(if drag { 2. } else { 15. })),
            ..default()
        }
    }
}

pub(super) fn hover(
    mut commands: Commands,
    clients: Option<Res<WorldClient>>,
    hosts: Query<(Entity, &Host)>,
    mut overlays: Query<(Entity, &Overlay, &ComputedNode, &mut Node)>,
    pointer: Pointer,
    fonts: Res<UiFonts>,
    art: Res<ItemArt>,
) {
    let (Some(client), Ok((root, host))) = (clients, hosts.single()) else {
        return;
    };
    let Some(view) = client.view.as_deref() else {
        return;
    };
    let target = pointer.preview(&client);
    for (entity, existing, computed, mut node) in &mut overlays {
        if let Some((anchor, preview)) = target
            && existing.0 == preview
        {
            let position = host.place(
                anchor,
                preview,
                computed.size().y * computed.inverse_scale_factor(),
            );
            if (node.left, node.top) != (position.left, position.top) {
                node.left = position.left;
                node.top = position.top;
            }
            return;
        }
        commands.entity(entity).despawn();
    }
    let Some((anchor, preview)) = target else {
        return;
    };
    let mut canvas = Canvas {
        plan: None,
        tracker_folded: false,
        music: false,
        tracker_scroll: default(),
        guild_info: None,
        guild_confirm: None,
        root,
        cmd: &mut commands,
        kit: Kit {
            fonts: &fonts,
            m: host.m,
            language: host.lang,
        },
        size: host.size,
        selection: default(),
        market_draft: default(),
        market_view: None,
        map_art: None,
        character_portrait: None,
        speaker: None,
        art: &art,
        greeting: None,
        follow_up: None,
        quest_detail: None,
        scroll: default(),
    };
    let card = canvas.glass(root, host.place(anchor, preview, 0.));
    canvas
        .cmd
        .entity(card)
        .insert((Overlay(preview), GlobalZIndex(230), Pickable::IGNORE));
    if let Preview::Drag(item) = preview {
        canvas.item_art(card, item, 54., true);
    } else {
        canvas
            .cmd
            .entity(card)
            .insert(crate::shell::motion::Reveal::default());
        canvas.item_details(card, preview, view);
    }
    if let Some(item) = preview.item() {
        canvas
            .cmd
            .entity(card)
            .insert(BorderColor::all(rarity_color(item.rarity())));
    }
}
