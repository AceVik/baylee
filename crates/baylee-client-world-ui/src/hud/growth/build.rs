//! A second view of the same confirmed hero or private build preview.
//! The index selects a node. It never learns, equips or refunds it.
use super::{Page, Side, available, canopy::tint, expedition, labels};
use crate::{input::choice, shell::Canvas};
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, controls, feel::Feel, glyph, tokens};
use baylee_world_protocol::{
    Character,
    rpg::{Talent, Tree, talent_budget},
};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Filter {
    Summary,
    Available,
    Learned,
    Focus,
    Runes,
}

impl Filter {
    const TABS: [(Self, Phrase); 5] = [
        (Self::Summary, Phrase::GrowthOverview),
        (Self::Available, Phrase::GrowthAvailable),
        (Self::Learned, Phrase::GrowthLearned),
        (Self::Focus, Phrase::GrowthFocus),
        (Self::Runes, Phrase::GrowthRunes),
    ];

    pub(super) fn includes(self, me: &Character, node: Talent) -> bool {
        if node == Talent::Echo && expedition::size(me, me.starter).is_none() {
            return false;
        }
        match self {
            Self::Summary => false,
            Self::Available => available(me, node),
            Self::Learned => me.rpg.talents.rank(node) > 0,
            Self::Focus => node.focus_cost() != 0,
            Self::Runes => node.is_socket(),
        }
    }
}

impl Canvas<'_, '_, '_> {
    /// Keep the filters above the scroller so even a long list of learned
    /// ranks can be changed without first returning to the top.
    pub(super) fn growth_filters(&mut self, pane: Entity, page: Page, filter: Filter) {
        let m = self.kit.m;
        let tabs = self.node(
            pane,
            Node {
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.,
                column_gap: m.px(4.),
                row_gap: m.px(4.),
                ..default()
            },
        );
        for (i, (kind, title)) in (0u8..).zip(Filter::TABS) {
            let selected = kind == filter;
            let target = Page {
                side: Side::Build(kind),
                ..page
            };
            let chip = controls::chip(
                self.cmd,
                self.kit,
                self.tr(title),
                selected,
                None,
                false,
                choice("growth-filter", i, selected, target.open()),
            );
            self.cmd.entity(tabs).add_child(chip);
        }
    }

    pub(super) fn growth_build(&mut self, pane: Entity, me: &Character, filter: Filter) {
        if filter == Filter::Summary {
            self.investment(pane, me);
        }
        if matches!(filter, Filter::Summary | Filter::Focus | Filter::Runes) {
            self.section(pane, self.tr(Phrase::GrowthFocusSlots), "");
            self.growth_decks(pane, me);
        }
        if filter == Filter::Summary {
            self.active_focus(pane, me);
            let runes = Tree::ALL
                .into_iter()
                .filter_map(|tree| me.rpg.talents.rune(tree, me.starter))
                .map(|rune| self.tr(labels::rune(rune)))
                .collect::<Vec<_>>()
                .join(" · ");
            if !runes.is_empty() {
                let label = format!("{} · {runes}", self.tr(Phrase::GrowthRunes));
                self.note(pane, &label, tokens::GOLD);
            }
            self.growth_totals(pane, me);
            return;
        }
        if filter == Filter::Runes && me.rpg.talents.rune_count(me.starter) == 0 {
            self.note(pane, self.tr(Phrase::GrowthRunesUnlock), tokens::SILVER);
        }
        // Keep catalogue order within each school so upgrades, sockets and
        // cross-school nodes never move around as the player learns ranks.
        let mut any = false;
        for tree in Tree::ALL {
            let mut rows = tree
                .talents()
                .iter()
                .copied()
                .filter(|&node| filter.includes(me, node))
                .peekable();
            if rows.peek().is_none() {
                continue;
            }
            any = true;
            self.section(pane, self.tr(labels::school(tree).0), "");
            for node in rows {
                self.build_entry(pane, me, node);
            }
        }
        if !any {
            let message = if filter == Filter::Available
                && me.rpg.talents.spent() >= talent_budget(me.level())
            {
                Phrase::GrowthNoPoints
            } else {
                Phrase::GrowthFindNone
            };
            self.body(pane, self.tr(message));
        }
    }

    fn investment(&mut self, pane: Entity, me: &Character) {
        let talents = &me.rpg.talents;
        let budget = talent_budget(me.level());
        self.section(
            pane,
            self.tr(Phrase::GrowthInvested),
            &format!("{} / {budget}", talents.spent()),
        );
        // A shared scale leaves unused points visible at the end of the bar.
        // A bridge contributes once to its owning school.
        let track = self.node(
            pane,
            Node {
                height: self.kit.m.px(8.),
                border_radius: BorderRadius::MAX,
                overflow: Overflow::clip(),
                ..default()
            },
        );
        self.cmd
            .entity(track)
            .insert(BackgroundColor(tokens::BORDER));
        for pair in Tree::ALL.chunks(2) {
            let line = self.row(pane, 12.);
            for &tree in pair {
                let spent = talents.spent_in(tree);
                let ink = tint(tree);
                if spent > 0 {
                    let part = self.node(
                        track,
                        Node {
                            width: Val::Percent(100. * f32::from(spent) / f32::from(budget.max(1))),
                            ..default()
                        },
                    );
                    self.cmd.entity(part).insert(BackgroundColor(ink));
                }
                let cell = self.node(
                    line,
                    Node {
                        flex_basis: Val::ZERO,
                        flex_grow: 1.,
                        min_width: Val::ZERO,
                        column_gap: self.kit.m.px(6.),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                );
                let (name, icon) = labels::school(tree);
                self.icon(cell, icon, self.kit.m.small, ink);
                let caption = self.column(cell, 0.);
                self.note(caption, self.tr(name), ink);
                self.badge(
                    cell,
                    &spent.to_string(),
                    if spent > 0 {
                        tokens::INK
                    } else {
                        tokens::MUTED
                    },
                );
            }
        }
    }

    /// Use the same capped values as the realm. Adding up raw per-rank
    /// percentages would overstate capped speed, loot, discovery and prices.
    fn growth_totals(&mut self, pane: Entity, me: &Character) {
        self.section(pane, self.tr(Phrase::GrowthBenefits), "");
        let bonuses = me.effects();
        for (label, sign, amount) in [
            (Phrase::GrowthExperience, '+', bonuses.xp_percent),
            (Phrase::GrowthGold, '+', bonuses.fight_gold_percent),
            (Phrase::GrowthQuality, '+', bonuses.luck_percent),
            (Phrase::GrowthCards, '+', bonuses.card_percent),
            (Phrase::GrowthDiscount, '−', bonuses.discount_percent),
            (Phrase::GrowthPayout, '+', bonuses.sale_percent),
            (Phrase::GrowthExcess, '+', bonuses.heal_percent),
            (Phrase::GrowthAggro, '−', bonuses.aggro_percent),
            (Phrase::GrowthReach, '+', bonuses.portal_percent),
            (Phrase::GrowthSpeed, '+', bonuses.speed_percent),
        ] {
            let row = self.row(pane, 8.);
            let title = self.column(row, 0.);
            self.note(title, self.tr(label), tokens::SILVER);
            if amount == 0 {
                self.badge(row, "0 %", tokens::MUTED);
            } else {
                self.badge(row, &format!("{sign}{amount} %"), tokens::GAIN);
            }
        }
    }

    fn build_entry(&mut self, pane: Entity, me: &Character, node: Talent) {
        let t = &me.rpg.talents;
        let rank = t.rank(node);
        let ink = tint(node.tree());
        let m = self.kit.m;
        let active = t.active(node, me.starter);
        let fill = ink.with_alpha(if active { 0.11 } else { 0.04 });
        let row = self.node(
            pane,
            Node {
                min_height: Val::Px(m.hit),
                padding: UiRect::axes(m.px(8.), m.px(5.)),
                column_gap: m.px(8.),
                border_radius: BorderRadius::all(m.px(10.)),
                align_items: AlignItems::Center,
                ..default()
            },
        );
        let name = self.tr(labels::name(node));
        let rank_text = format!("{rank}/{}", node.max_rank());
        let mut info = Vec::new();
        if node.is_socket() {
            if let Some(rune) = t.rune(node.tree(), me.starter) {
                info.push(self.tr(labels::rune(rune)).to_owned());
                if rune.affinity() == Some(node.tree()) {
                    info.push(self.tr(Phrase::GrowthResonance).to_owned());
                }
            }
        } else if node.focus_cost() > 0 {
            info.push(format!("{} {}", self.tr(Phrase::GrowthFocus), t.cost(node)));
            if active {
                info.push(self.tr(Phrase::GrowthActive).to_owned());
            }
        }
        let subtitle = info.join(" · ");
        let school = self.tr(labels::school(node.tree()).0);
        self.cmd.entity(row).insert((
            choice("growth-jump", node as u8, false, Page::select(node).open()),
            Role::Button,
            Pickable::default(),
            BackgroundColor(fill),
            AccessibleLabel::new(format!("{school} · {name} {rank_text} {subtitle}")),
            Feel::tinting_to(fill, ink.with_alpha(0.23)),
        ));
        self.talent_image(row, me, node, 31.);
        let text = self.column(row, 1.);
        self.bold(text, name, tokens::INK);
        if !subtitle.is_empty() {
            self.note(
                text,
                &subtitle,
                if active { tokens::GAIN } else { tokens::SILVER },
            );
        }
        self.badge(row, &rank_text, ink);
        self.icon(row, glyph::ARROW_RIGHT, m.small, tokens::GOLD);
    }
}
