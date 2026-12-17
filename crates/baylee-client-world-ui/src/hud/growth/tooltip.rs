//! The inspector and the hover card share their text. The floating shell
//! belongs to its node. Only a card opened by pointer or keyboard needs
//! a measured hierarchy of text spans.
mod details;
mod rich;
#[cfg(test)]
mod tests;

use super::labels;
use crate::shell::Canvas;
use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{
    Role, ShellMetrics,
    controls::{self, Kit},
    fonts::{UiFonts, icon_tf, tf, tf_bold, tf_italic},
    glyph, px_fixed, surfaces, tokens,
};
use baylee_world_protocol::{Character, rpg::Talent};
use bevy::prelude::*;
use details::Details;

#[derive(Component)]
pub(crate) struct Pending {
    data: Details,
    m: ShellMetrics,
    lang: Lang,
    art: ImageNode,
    accent: Color,
}

impl Canvas<'_, '_, '_> {
    pub(super) fn talent_tip(
        &mut self,
        cell: Entity,
        me: &Character,
        node: Talent,
        accent: Color,
        art: ImageNode,
    ) {
        let m = self.kit.m;
        let lang = self.lang();
        let data = Details::new(me, node, lang);
        let accessible = AccessibleLabel::new(data.readable());
        let width = m.scaled(394.).min((self.size.x - 20.).max(80.));
        let id = self
            .cmd
            .spawn((
                Pending {
                    data,
                    m,
                    lang,
                    art,
                    accent,
                },
                controls::FloatingTooltip,
                Role::Opaque,
                Node {
                    display: Display::None,
                    position_type: PositionType::Absolute,
                    top: px_fixed(8.),
                    left: px_fixed(8.),
                    width: px_fixed(width),
                    flex_direction: FlexDirection::Column,
                    row_gap: m.px(7.),
                    padding: UiRect::all(m.px(13.)),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(m.px(15.)),
                    ..default()
                },
                BackgroundColor(tokens::OPAQUE),
                BorderColor::all(accent.with_alpha(0.7)),
                surfaces::popover_shadow(),
                GlobalZIndex(tokens::z::TOOLTIP),
                Visibility::Hidden,
                Pickable::IGNORE,
            ))
            .id();
        self.cmd
            .entity(cell)
            .insert((accessible, controls::Tooltip(id), controls::FocusTooltip));
    }

    pub(super) fn talent_effect(&mut self, parent: Entity, value: &str, size: f32) {
        rich::line(self.cmd, self.kit, parent, value, size, rich::Style::Effect);
    }

    pub(super) fn talent_description(&mut self, pane: Entity, me: &Character, node: Talent) {
        let data = Details::new(me, node, self.lang());
        describe(self.cmd, self.kit, pane, &data);
        if data.blocked {
            self.note(pane, &data.status, tokens::GOLD);
        }
    }
}

fn describe(cmd: &mut Commands, kit: Kit, pane: Entity, data: &Details) {
    let m = kit.m;
    rich::line(cmd, kit, pane, &data.effect, m.text, rich::Style::Effect);
    if let Some(next) = &data.next {
        rich::line(cmd, kit, pane, next, m.small, rich::Style::Preview);
    }
    cmd.spawn((
        Text::new(data.explanation),
        tf_italic(kit.fonts, m.small),
        TextColor(tokens::SILVER),
        Pickable::IGNORE,
        ChildOf(pane),
    ));
    rich::line(cmd, kit, pane, &data.action, m.small, rich::Style::Cost);
}

/// Run after the kit chooses the visible card and before the first layout
/// pass. Keeping the same floating root lets the kit clamp it to the window
/// and remove it when its owner leaves the tree.
pub(crate) fn populate(
    mut cmd: Commands,
    fonts: Res<UiFonts>,
    pending: Query<(Entity, &Node, &Pending), Changed<Node>>,
) {
    for (root, node, p) in &pending {
        if node.display == Display::None {
            continue;
        }
        let kit = Kit {
            m: p.m,
            language: p.lang,
            fonts: &fonts,
        };
        heading(&mut cmd, kit, root, p);
        describe(&mut cmd, kit, root, &p.data);
        footer(&mut cmd, kit, root, &p.data);
        cmd.entity(root).remove::<Pending>();
    }
}

fn heading(cmd: &mut Commands, kit: Kit, root: Entity, p: &Pending) {
    let m = kit.m;
    let data = &p.data;
    let row = cmd
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: m.px(10.),
                padding: UiRect::bottom(m.px(9.)),
                border: UiRect::bottom(px_fixed(1.)),
                ..default()
            },
            BorderColor::all(p.accent.with_alpha(0.46)),
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    cmd.spawn((
        p.art.clone(),
        Node {
            width: m.px(50.),
            height: m.px(50.),
            flex_shrink: 0.,
            border_radius: BorderRadius::MAX,
            border: UiRect::all(px_fixed(1.)),
            ..default()
        },
        BorderColor::all(p.accent),
        Pickable::IGNORE,
        ChildOf(row),
    ));
    let text = cmd
        .spawn((
            Node {
                min_width: px_fixed(0.),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                row_gap: m.px(2.),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(row),
        ))
        .id();
    cmd.spawn((
        Text::new(data.title),
        tf_bold(kit.fonts, m.head),
        TextColor(tokens::INK),
        Pickable::IGNORE,
        ChildOf(text),
    ));
    cmd.spawn((
        Text::new(&data.category),
        tf(kit.fonts, m.small),
        TextColor(p.accent.mix(&Color::WHITE, 0.39)),
        Pickable::IGNORE,
        ChildOf(text),
    ));
    cmd.spawn((
        Node {
            padding: UiRect::axes(m.px(8.), m.px(4.)),
            border_radius: BorderRadius::all(m.px(10.)),
            flex_shrink: 0.,
            ..default()
        },
        BackgroundColor(tokens::GOLD.with_alpha(0.12)),
        Text::new(&data.rank),
        tf_bold(kit.fonts, m.small),
        TextColor(tokens::GOLD),
        Pickable::IGNORE,
        ChildOf(row),
    ));
}

fn footer(cmd: &mut Commands, kit: Kit, root: Entity, data: &Details) {
    let m = kit.m;
    let (tint, icon) = if data.blocked {
        (tokens::GOLD, glyph::LOCK)
    } else {
        (tokens::GAIN, glyph::CHECK)
    };
    let row = cmd
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: m.px(8.),
                padding: UiRect::all(m.px(8.)),
                border_radius: BorderRadius::all(m.px(9.)),
                ..default()
            },
            BackgroundColor(tint.with_alpha(0.09)),
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    cmd.spawn((
        Text::new(icon.to_string()),
        icon_tf(kit.fonts, m.small),
        TextColor(tint),
        Pickable::IGNORE,
        ChildOf(row),
    ));
    cmd.spawn((
        Text::new(&data.status),
        tf_bold(kit.fonts, m.small),
        TextColor(tint),
        Node {
            min_width: px_fixed(0.),
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(row),
    ));
    if let Some(budget) = &data.budget {
        rich::line(cmd, kit, root, budget, m.small, rich::Style::Cost);
    }
}
