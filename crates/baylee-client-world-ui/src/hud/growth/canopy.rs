//! A single graph for every school. Nodes are local navigation targets.
//! Spending a point is always a separate action in the inspector.
mod art;
mod layout;
mod navigation;
mod paths;

use super::{Page, expedition, labels};
use crate::{
    input::{Action, choice},
    shell::Canvas,
};
use art::Motif;
use baylee_client_core::Phrase;
use baylee_client_kit::{
    Role,
    controls::{self, Live, Weight},
    feel::Feel,
    glyph, px_fixed, tokens,
};
use baylee_world_protocol::{
    Character,
    rpg::{MASTERY_LIMIT, RUNE_LIMIT, Talent, Tree, talent_budget},
};
use bevy::prelude::*;
pub(super) use layout::path;
use layout::{EXTENT, diameter, point};
pub(crate) use navigation::{Lens, navigate};

pub(super) fn tint(tree: Tree) -> Color {
    match tree {
        Tree::Mysticism => Color::srgb(0.82, 0.65, 1.),
        Tree::Survival => Color::srgb(1., 0.54, 0.45),
        Tree::Summoning => Color::srgb(1., 0.73, 0.32),
        Tree::Fate => Color::srgb(0.36, 0.84, 0.98),
        Tree::Trade => Color::srgb(1., 0.87, 0.55),
        Tree::Exploration => Color::srgb(0.44, 0.94, 0.73),
    }
}

fn place(center: Vec2, size: Vec2) -> Node {
    let edge = (EXTENT - size) * 0.5 + center;
    Node {
        position_type: PositionType::Absolute,
        left: px_fixed(edge.x),
        top: px_fixed(edge.y),
        width: px_fixed(size.x),
        height: px_fixed(size.y),
        ..default()
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn canopy(&mut self, parent: Entity, me: &Character, page: Page) {
        self.school_shortcuts(parent, me, page);
        self.talent_graph(parent, me, page);
        self.tree_controls(parent, me);
    }

    fn school_shortcuts(&mut self, parent: Entity, me: &Character, page: Page) {
        let m = self.kit.m;
        let schools = self.row(parent, 5.);
        self.cmd
            .entity(schools)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.flex_wrap = FlexWrap::Wrap;
                n.row_gap = m.px(4.);
                n.justify_content = JustifyContent::Center;
            });
        for (index, tree) in (0u8..).zip(Tree::ALL) {
            let active = page.node.tree() == tree;
            let root = tree.talents()[0];
            let name = self.tr(labels::school(tree).0);
            let spent = me.rpg.talents.spent_in(tree);
            let label = format!("{name}  ·  {spent}");
            let item = controls::category_chip(
                self.cmd,
                self.kit,
                &label,
                active,
                tint(tree),
                choice("growth-tree", index, active, Page::select(root).open()),
            );
            let hint = format!("{name}\n{}  {spent}", self.tr(Phrase::GrowthInvested));
            self.slot_hint(item, &hint);
            self.cmd.entity(schools).add_child(item);
        }
    }

    fn talent_graph(&mut self, parent: Entity, me: &Character, page: Page) {
        let m = self.kit.m;
        let frame = self.node(
            parent,
            Node {
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_height: px_fixed(0.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(m.px(16.)),
                overflow: Overflow::clip(),
                ..default()
            },
        );
        self.cmd.entity(frame).insert((
            Name::new("Adventure · talent tree"),
            navigation::Viewport,
            Pickable::default(),
            BackgroundColor(Color::srgb(0.019, 0.042, 0.055)),
        ));
        let bg = self.node(
            frame,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                border_radius: BorderRadius::all(m.px(16.)),
                ..default()
            },
        );
        self.cmd.entity(bg).insert(ImageNode {
            image_mode: bevy::ui::widget::NodeImageMode::Stretch,
            color: Color::srgb(0.62, 0.69, 0.76),
            ..ImageNode::new(self.art.world_tree.clone())
        });
        let layer = self.node(
            frame,
            Node {
                width: px_fixed(EXTENT.x),
                height: px_fixed(EXTENT.y),
                flex_shrink: 0.,
                ..default()
            },
        );
        self.cmd.entity(layer).insert(navigation::Layer);
        let route = path(page.node);
        let paths =
            Talent::ALL.map(|node| paths::Branch::new(&me.rpg.talents, node, route[node as usize]));
        let expedition = expedition::size(me, me.starter).is_some();
        let nodes = Talent::ALL
            .into_iter()
            .filter(|n| *n != Talent::Echo || expedition);
        for node in nodes.clone() {
            paths[node as usize].draw(self, layer, node);
        }
        let heart = self.node(
            layer,
            Node {
                border_radius: BorderRadius::MAX,
                border: UiRect::all(px_fixed(3.)),
                ..place(Vec2::ZERO, Vec2::splat(paths::HEART))
            },
        );
        let image = Motif::Sigil(7).image(self, Color::WHITE);
        self.cmd.entity(heart).insert((
            image,
            BorderColor::all(tokens::GOLD),
            BoxShadow::new(
                tokens::GOLD.with_alpha(0.45),
                Val::ZERO,
                Val::ZERO,
                px_fixed(3.),
                px_fixed(23.),
            ),
        ));
        for node in nodes {
            self.bud(layer, me, node, page.node, paths[node as usize]);
        }
    }

    fn tree_controls(&mut self, parent: Entity, me: &Character) {
        let m = self.kit.m;
        let footer = self.row(parent, 7.);
        self.icon(footer, glyph::DIAMOND, m.text, tokens::GOLD);
        let free = talent_budget(me.level()).saturating_sub(me.rpg.talents.spent());
        let points = format!("{}  {free}", self.tr(Phrase::GrowthPointsFree));
        self.badge(
            footer,
            &points,
            if free > 0 { tokens::GAIN } else { tokens::INK },
        );
        let guide = self.column(footer, 0.);
        self.note(guide, self.tr(Phrase::GrowthMapHelp), tokens::SILVER);
        for (i, (lens, icon, title)) in (0u8..).zip([
            (Lens::Out, glyph::MINUS, Phrase::GrowthZoomOut),
            (Lens::Overview, glyph::COMPASS, Phrase::GrowthOverview),
            (Lens::In, glyph::PLUS, Phrase::GrowthZoomIn),
            (Lens::Selection, glyph::EYE, Phrase::GrowthViewSelection),
        ]) {
            let item = controls::button_compact(
                self.cmd,
                self.kit,
                Some(icon),
                "",
                Weight::Secondary,
                Live::Yes,
                choice("growth-zoom", i, false, Action::GrowthLens(lens)),
            );
            self.slot_hint(item, self.tr(title));
            self.cmd.entity(footer).add_child(item);
        }
    }

    fn bud(
        &mut self,
        layer: Entity,
        me: &Character,
        node: Talent,
        selection: Talent,
        path: paths::Branch,
    ) {
        let selected = node == selection;
        let talents = &me.rpg.talents;
        let rank = talents.rank(node);
        let active = talents.active(node, me.starter);
        let accent = tint(node.tree());
        let available = path.reachable() && super::available(me, node);
        let rim = path.rim(accent, selected, active);
        let side = diameter(node);
        let radius = if node.is_socket() {
            BorderRadius::all(px_fixed(10.))
        } else if node.second_parent().is_some() && node.discounts().is_none() {
            BorderRadius::all(px_fixed(15.))
        } else {
            BorderRadius::MAX
        };
        let cell = self.node(
            layer,
            Node {
                border_radius: radius,
                border: UiRect::all(px_fixed(if selected || rank > 0 { 3. } else { 2. })),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..place(point(node), Vec2::splat(side))
            },
        );
        let fill = Color::srgb(0.047, 0.065, 0.09);
        let glow = if selected {
            accent.with_alpha(0.72)
        } else if rank > 0 || available {
            rim.with_alpha(if available { 0.55 } else { 0.36 })
        } else {
            Color::BLACK.with_alpha(0.62)
        };
        self.cmd.entity(cell).insert((
            choice(
                "growth-node",
                node as u8,
                selected,
                Page::select(node).open(),
            ),
            Role::Button,
            Pickable::default(),
            BackgroundColor(fill),
            BorderColor::all(rim),
            Feel::tinting_to(fill, accent),
            BoxShadow::new(
                glow,
                Val::ZERO,
                Val::ZERO,
                px_fixed(if selected { 3. } else { 1. }),
                px_fixed(if selected { 14. } else { 6. }),
            ),
        ));
        let face = self.node(
            cell,
            Node {
                width: Val::Percent(91.),
                height: Val::Percent(91.),
                border_radius: radius,
                ..default()
            },
        );
        let color = path.art_tint(available);
        let image = Motif::for_node(me, node).image(self, color);
        self.cmd.entity(face).insert(image);
        if selected {
            self.cmd.entity(face).insert(navigation::SelectedArt);
        }
        if rank > 0 {
            self.rank_marks(cell, node, rank, active);
        }
        let art = Motif::for_node(me, node).image(self, Color::WHITE);
        self.talent_tip(cell, me, node, accent, art);
    }

    fn rank_marks(&mut self, cell: Entity, node: Talent, rank: u8, active: bool) {
        let marks = self.node(
            cell,
            Node {
                position_type: PositionType::Absolute,
                bottom: px_fixed(-5.),
                column_gap: px_fixed(2.),
                padding: UiRect::all(px_fixed(2.)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
        );
        self.cmd.entity(marks).insert(BackgroundColor(Color::BLACK));
        for n in 0..node.max_rank() {
            let dot = self.node(
                marks,
                Node {
                    width: px_fixed(5.),
                    height: px_fixed(5.),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
            );
            self.cmd.entity(dot).insert(BackgroundColor(if n >= rank {
                tokens::MUTED
            } else if active {
                tokens::GAIN
            } else {
                tokens::GOLD
            }));
        }
    }

    pub(super) fn build_summary(&mut self, row: Entity, me: &Character) {
        let t = &me.rpg.talents;
        let stats = self.column(row, 3.);
        let runes = format!(
            "{}   {} / {RUNE_LIMIT}",
            self.tr(Phrase::GrowthRunes),
            t.rune_count(me.starter)
        );
        let masters = format!(
            "{}   {} / {MASTERY_LIMIT}",
            self.tr(Phrase::GrowthMastery),
            t.mastery_count()
        );
        self.bold(stats, &runes, tokens::GOLD);
        self.note(stats, &masters, tokens::SILVER);
    }
}
