//! The graph owns selection. This column only offers actions for the
//! selected node and the deck confirmed by the realm.
mod socket;

use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, tokens};
use baylee_world_protocol::{
    Character, Opening, People, decks,
    rpg::{FOCUS_LIMIT, Progress, TRADITION_LEVEL, Talent, TalentEdit, Talents},
};
use bevy::prelude::*;

use super::{Page, Reset, eligible, expedition, labels, progress};
use crate::{input::choice, projection::ancestry, shell::Canvas};

fn may_focus(me: &Character, node: Talent) -> bool {
    let talents = &me.rpg.talents;
    talents.active(node, me.starter)
        || talents
            .focused(me.starter)
            .saturating_add(talents.cost(node))
            <= FOCUS_LIMIT
}

impl Canvas<'_, '_, '_> {
    pub(super) fn growth_node(&mut self, pane: Entity, me: &Character, page: Page) {
        let node = page.node;
        let talents = &me.rpg.talents;
        let rank = talents.rank(node);
        let change = Progress::Talent(TalentEdit::Learn(node));
        let learn = rank < node.max_rank() && eligible(me, change);
        let row = self.row(pane, 10.);
        self.talent_image(row, me, node, 54.);
        let title = self.column(row, 2.);
        let category = labels::category(node, self.lang());
        self.note(title, &category, tokens::GOLD);
        self.title(title, self.tr(labels::name(node)));
        let active = talents.active(node, me.starter);
        let accent = if active { tokens::GAIN } else { tokens::SILVER };
        self.badge(row, &format!("{rank}/{}", node.max_rank()), accent);

        self.talent_description(pane, me, node);
        if learn && (node != Talent::Echo || expedition::size(me, me.starter).is_some()) {
            let label = if rank == 0 {
                Phrase::GrowthLearn
            } else {
                Phrase::GrowthRank
            };
            self.submit(
                pane,
                self.tr(label),
                choice(
                    "growth-learn",
                    node as u8,
                    false,
                    progress(self.plan, me, change),
                ),
            );
        } else if self.plan.is_some()
            && let Some((_, cost)) = super::plan::route(me, node)
        {
            let name = format!("{}  ·  {cost}", self.tr(Phrase::GrowthPlanPath));
            self.submit(
                pane,
                &name,
                choice(
                    "growth-plan-path",
                    node as u8,
                    false,
                    crate::input::Action::Preview(super::Preview::Path(node)),
                ),
            );
        }
        if rank > 0 && node.focus_cost() > 0 {
            self.focus_control(pane, me, node);
        }
        if node.is_socket() {
            self.rune_picker(pane, me, node.tree());
        }
        if let Some(first) = node.prerequisite() {
            self.section(pane, self.tr(Phrase::GrowthPath), "");
            for parent in std::iter::once(first).chain(node.second_parent()) {
                let learned = talents.rank(parent) != 0;
                self.compact(
                    pane,
                    if learned { glyph::CHECK } else { glyph::LOCK },
                    self.tr(labels::name(parent)),
                    choice(
                        "growth-parent",
                        parent as u8,
                        false,
                        Page::select(parent).open(),
                    ),
                );
            }
        }
        if rank > 0 && me.zone.is_town() {
            self.reset_link(pane, me, page, Reset::Rank(node));
        }
    }

    fn focus_control(&mut self, parent: Entity, me: &Character, node: Talent) {
        if !may_focus(me, node) {
            self.note(parent, self.tr(Phrase::GrowthNoFocus), tokens::BRONZE);
            return;
        }
        let active = me.rpg.talents.active(node, me.starter);
        if matches!(node, Talent::Signature | Talent::Bond) {
            self.focus_cards(parent, me, node);
            if !active {
                return;
            }
        }
        let (glyph, name) = if active {
            (glyph::MINUS, Phrase::GrowthDeactivate)
        } else {
            (glyph::ENERGY, Phrase::GrowthActivate)
        };
        let action = progress(self.plan, me, Progress::Talent(TalentEdit::Toggle(node)));
        self.compact(
            parent,
            glyph,
            self.tr(name),
            choice("growth-focus", node as u8, active, action),
        );
    }

    fn focus_cards(&mut self, parent: Entity, me: &Character, node: Talent) {
        let opening = me.rpg.talents.opening(me.starter);
        let (options, selected): (&[u8], _) = match node {
            Talent::Signature => (&Opening::SIGNATURES, opening.signature),
            Talent::Bond => (&Opening::PERMANENTS, opening.permanent),
            _ => return,
        };
        let mut available = false;
        for &index in options {
            if !Talents::can_select_card(me, me.starter, index) {
                continue;
            }
            let card = decks::expedition::CARDS[usize::from(index)];
            if selected == Some(index) {
                self.bold(parent, card, tokens::GAIN);
                available = true;
                continue;
            }
            let change = Progress::Talent(if node == Talent::Signature {
                TalentEdit::Signature(index)
            } else {
                TalentEdit::Permanent(index)
            });
            if eligible(me, change) {
                available = true;
                self.compact(
                    parent,
                    glyph::ENERGY,
                    card,
                    choice("growth-card", index, false, progress(self.plan, me, change)),
                );
            }
        }
        if !available {
            self.note(parent, self.tr(Phrase::GrowthNoCards), tokens::BRONZE);
        }
    }

    pub(super) fn traditions(&mut self, pane: Entity, me: &Character) {
        self.section(pane, self.tr(Phrase::GrowthTraditions), "");
        let hint = Phrase::GrowthPractice.fill(self.lang(), &[&TRADITION_LEVEL.to_string()]);
        self.note(pane, &hint, tokens::SILVER);
        if !me.zone.is_town() {
            self.note(pane, self.tr(Phrase::GrowthResetHelp), tokens::GOLD);
        }
        let active = me.rpg.talents.tradition(me.appearance.people);
        for (index, people) in (0u8..).zip(People::PLAYABLE) {
            let row = self.row(pane, 10.);
            self.portrait(row, people, 42.);
            let details = self.column(row, 1.);
            self.bold(details, self.tr(ancestry(people)), tokens::INK);
            let benefit = labels::effects(people.tradition_effects(), self.lang());
            self.talent_effect(details, &benefit, self.kit.m.small);
            let change = Progress::Talent(TalentEdit::Tradition(people));
            if active == people {
                self.icon(row, glyph::CHECK, self.kit.m.text, tokens::GAIN);
                self.badge(row, self.tr(Phrase::GrowthActive), tokens::GAIN);
            } else if eligible(me, change) {
                self.compact(
                    row,
                    glyph::CROWN,
                    self.tr(Phrase::GrowthActivate),
                    choice(
                        "growth-tradition",
                        index,
                        false,
                        progress(self.plan, me, change),
                    ),
                );
            }
            self.rule(pane);
        }
    }
}
