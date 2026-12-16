//! A single graph for every school. Nodes are local navigation targets.
//! Spending a point is always a separate action in the inspector.
mod art;
mod layout;
mod navigation;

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
    rpg::{MASTERY_LIMIT, Talent, TalentEdit, Tree, rune_capacity, talent_budget},
};
use bevy::prelude::*;
use layout::{EXTENT, diameter, point};
pub(crate) use navigation::{Lens, navigate};

fn tint(tree: Tree) -> Color {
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
        let m = self.kit.m;
        let schools = self.row(parent, 5.);
        self.cmd
            .entity(schools)
            .entry::<Node>()
            .and_modify(|mut n| {
                n.flex_wrap = FlexWrap::Wrap;
                n.justify_content = JustifyContent::Center;
            });
        for (index, tree) in (0u8..).zip(Tree::ALL) {
            let active = page.node.tree() == tree;
            let root = tree.talents()[0];
            let item = controls::category_chip(
                self.cmd,
                self.kit,
                self.tr(labels::school(tree).0),
                active,
                tint(tree),
                choice("growth-tree", index, active, Page::select(root).open()),
            );
            self.cmd.entity(schools).add_child(item);
        }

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
        let route = layout::path(page.node);
        let expedition = expedition::size(me, me.starter).is_some();
        let nodes = Talent::ALL
            .into_iter()
            .filter(|n| *n != Talent::Echo || expedition);
        for node in nodes.clone() {
            let ink = if me.rpg.talents.rank(node) > 0 {
                tokens::GAIN
            } else if route[node as usize] {
                tokens::GOLD
            } else {
                tint(node.tree()).with_alpha(if node.tree() == page.node.tree() {
                    0.78
                } else {
                    0.51
                })
            };
            let at = point(node);
            if let Some(first) = node.prerequisite() {
                for p in std::iter::once(first).chain(node.second_parent()) {
                    self.vine(layer, point(p), at, ink);
                }
            } else {
                self.vine(layer, Vec2::ZERO, at, ink);
            }
        }
        let heart = self.node(
            layer,
            Node {
                border_radius: BorderRadius::MAX,
                border: UiRect::all(px_fixed(3.)),
                ..place(Vec2::ZERO, Vec2::splat(81.))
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
        let level = me.level();
        let free = talent_budget(level).saturating_sub(me.rpg.talents.spent());
        for node in nodes {
            // Only untouched nodes use the available colour. Check cheap
            // exclusions before validating a whole build for its preview.
            let available = free > 0
                && level >= node.level()
                && me.rpg.talents.rank(node) == 0
                && node
                    .prerequisite()
                    .into_iter()
                    .chain(node.second_parent())
                    .all(|parent| me.rpg.talents.rank(parent) != 0)
                && {
                    let mut preview = me.rpg.talents;
                    preview.edit(
                        TalentEdit::Learn(node),
                        level,
                        me.appearance.people,
                        me.starter,
                    )
                };
            self.bud(layer, me, node, page.node, route[node as usize], available);
        }

        let footer = self.row(parent, 7.);
        self.icon(footer, glyph::DIAMOND, m.text, tokens::GOLD);
        let points = format!("{}  ·  {free}", self.tr(Phrase::GrowthTalentPoints));
        self.badge(
            footer,
            &points,
            if free > 0 { tokens::GAIN } else { tokens::INK },
        );
        self.spacer(footer);
        let guide = self.column(footer, 0.);
        self.note(guide, self.tr(Phrase::GrowthMapHelp), tokens::SILVER);
        for (i, (lens, icon, title)) in (0u8..).zip([
            (Lens::Out, glyph::MINUS, Phrase::GrowthZoomOut),
            (Lens::Overview, glyph::COMPASS, Phrase::GrowthOverview),
            (Lens::In, glyph::PLUS, Phrase::GrowthZoomIn),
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

    fn vine(&mut self, layer: Entity, from: Vec2, to: Vec2, ink: Color) {
        let delta = to - from;
        let turn = UiTransform::from_rotation(Rot2::radians(delta.y.atan2(delta.x)));
        let width = if ink.alpha() > 0.9 { 3.8 } else { 2.6 };
        let line = self.node(
            layer,
            Node {
                border_radius: BorderRadius::MAX,
                ..place((from + to) * 0.5, Vec2::new(delta.length(), width))
            },
        );
        self.cmd.entity(line).insert((
            turn,
            BackgroundColor(ink),
            BoxShadow::new(
                Color::BLACK.with_alpha(0.82),
                Val::ZERO,
                Val::ZERO,
                px_fixed(1.),
                px_fixed(3.),
            ),
        ));
    }

    fn bud(
        &mut self,
        layer: Entity,
        me: &Character,
        node: Talent,
        selection: Talent,
        path: bool,
        available: bool,
    ) {
        let selected = node == selection;
        let talents = &me.rpg.talents;
        let rank = talents.rank(node);
        let active = talents.active(node, me.starter);
        let accent = tint(node.tree());
        let rim = if selected {
            Color::WHITE
        } else if active {
            tokens::GAIN
        } else if path || rank > 0 {
            tokens::GOLD
        } else if available || node.discounts().is_some() {
            accent
        } else {
            accent.with_alpha(0.61)
        };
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
            tokens::GOLD
        } else if rank > 0 || available {
            rim.with_alpha(0.72)
        } else {
            Color::BLACK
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
                px_fixed(if selected { 5. } else { 1. }),
                px_fixed(if selected { 17. } else { 7. }),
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
        let color = if selected || available || rank > 0 {
            Color::WHITE
        } else if node.is_socket() {
            Color::srgb(0.53, 0.67, 0.82)
        } else {
            Color::srgb(0.76, 0.76, 0.80)
        };
        let image = Motif::for_node(me, node).image(self, color);
        self.cmd.entity(face).insert(image);
        if selected {
            self.cmd.entity(face).insert(navigation::SelectedArt);
        }
        if rank > 0 {
            self.rank_marks(cell, node, rank, active);
        }
        let school = self.tr(labels::school(node.tree()).0);
        let name = self.tr(labels::name(node));
        let level =
            Phrase::WorldRpgLevel.fill(self.lang(), &[&talents.next_level(node).to_string()]);
        let benefit = labels::benefit(node, self.lang());
        let hint = format!(
            "{name}  {rank}/{}  ·  {school}\n{benefit}\n{level}",
            node.max_rank()
        );
        self.slot_hint(cell, &hint);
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
            "{}   {} / {}",
            self.tr(Phrase::GrowthRunes),
            t.rune_count(me.starter),
            rune_capacity(me.level())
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
