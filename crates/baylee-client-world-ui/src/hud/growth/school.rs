use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, px_fixed, tokens};
use baylee_world_protocol::{
    Character, Opening, People, Zone, decks,
    rpg::{
        Progress, TRADITION_LEVEL, Talent, TalentEdit, Talents, Tree, focus_capacity, talent_budget,
    },
};
use bevy::prelude::*;

use super::{eligible, expedition, labels, progress};
use crate::{input::choice, projection::ancestry, shell::Canvas};

fn can_learn(me: &Character, node: Talent) -> bool {
    eligible(me, Progress::Talent(TalentEdit::Learn(node)))
}

fn may_focus(me: &Character, node: Talent) -> bool {
    let talents = &me.rpg.talents;
    talents.active(node, me.starter)
        || talents
            .focused(me.starter)
            .saturating_add(talents.cost(node))
            <= focus_capacity(me.level())
}

impl Canvas<'_, '_, '_> {
    pub(super) fn growth_tree(&mut self, pane: Entity, me: &Character, tree: Tree) {
        let (name, _) = labels::school(tree);
        self.section(pane, self.tr(name), "");
        for &node in tree.talents() {
            if node == Talent::Echo && expedition::size(me, me.starter).is_none() {
                continue;
            }
            self.growth_node(pane, me, node);
        }
    }

    fn growth_node(&mut self, pane: Entity, me: &Character, node: Talent) {
        let talents = &me.rpg.talents;
        let rank = talents.rank(node);
        let active = talents.active(node, me.starter);
        let learn = rank < node.max_rank() && can_learn(me, node);
        let accent = match (active, rank > 0, learn) {
            (true, _, _) => tokens::GAIN,
            (_, true, _) => tokens::GOLD,
            (_, _, true) => tokens::ACCENT,
            _ => tokens::BORDER,
        };
        let m = self.kit.m;
        // Keep dependency depth visible even after all prerequisites
        // are met and the requirement hints disappear.
        let indent = std::iter::successors(node.prerequisite(), |n| n.prerequisite())
            .take(node.tree().talents().len())
            .fold(0., |left, _| left + 12.);
        let card = self.node(
            pane,
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                padding: UiRect::axes(m.px(10.), m.px(6.)),
                margin: UiRect::left(m.px(indent)),
                border: UiRect::left(px_fixed(3.)),
                row_gap: m.px(4.),
                ..default()
            },
        );
        self.cmd.entity(card).insert((
            BorderColor::all(accent),
            BackgroundColor(if active {
                tokens::SELECTED
            } else {
                tokens::MIST
            }),
        ));
        let row = self.row(card, 8.);
        let text = self.column(row, 2.);
        let header = self.row(text, 6.);
        let status = if active {
            glyph::CHECK
        } else if learn {
            glyph::PLUS
        } else if rank > 0 {
            glyph::ENERGY
        } else {
            glyph::LOCK
        };
        self.icon(
            header,
            status,
            m.small,
            if active { tokens::GAIN } else { tokens::SILVER },
        );
        let title = format!(
            "{}  {rank}/{}",
            self.tr(labels::name(node)),
            node.max_rank()
        );
        let name = self.column(header, 0.);
        self.bold(
            name,
            &title,
            if rank > 0 { tokens::GOLD } else { tokens::INK },
        );
        self.note(text, &labels::benefit(node, self.lang()), tokens::SILVER);
        let state = self.talent_status(me, node, learn);
        self.note(
            text,
            &state,
            if active { tokens::GAIN } else { tokens::GOLD },
        );
        if learn {
            let learn = if rank == 0 {
                Phrase::GrowthLearn
            } else {
                Phrase::GrowthRank
            };
            let action = progress(me, Progress::Talent(TalentEdit::Learn(node)));
            self.compact(
                row,
                glyph::PLUS,
                self.tr(learn),
                choice("growth-learn", node as u8, false, action),
            );
        }
        if rank > 0 && node.focus_cost() > 0 {
            self.focus_control(card, me, node);
        }
    }

    fn talent_status(&self, me: &Character, node: Talent, learn: bool) -> String {
        let talents = &me.rpg.talents;
        let rank = talents.rank(node);
        let state = if node.focus_cost() == 0 {
            self.tr(Phrase::GrowthPassive).to_owned()
        } else if rank > 0 && rank < node.max_rank() {
            let current = talents.cost(node);
            let next = current.saturating_add(node.focus_cost());
            format!("{} {current} → {next}", self.tr(Phrase::GrowthFocus))
        } else {
            format!("{} {}", self.tr(Phrase::GrowthFocus), talents.cost(node))
        };
        match self.requirements(me, node, learn) {
            Some(needs) => format!("{state}  ·  {needs}"),
            None if talents.active(node, me.starter) => {
                format!("{state}  ·  {}", self.tr(Phrase::GrowthActive))
            }
            None => state,
        }
    }

    fn requirements(&self, me: &Character, node: Talent, learn: bool) -> Option<String> {
        let talents = &me.rpg.talents;
        if learn || talents.rank(node) == node.max_rank() {
            return None;
        }
        let mut missing = Vec::new();
        let required_level = talents.next_level(node);
        if me.level() < required_level {
            missing.push(Phrase::WorldRpgLevel.fill(self.lang(), &[&required_level.to_string()]));
        }
        if let Some(parent) = node.prerequisite()
            && talents.rank(parent) == 0
        {
            missing.push(self.tr(labels::name(parent)).to_owned());
        }
        if !missing.is_empty() {
            return Some(format!(
                "{} {}",
                self.tr(Phrase::GrowthRequires),
                missing.join(" + ")
            ));
        }
        if talent_budget(me.level()) == talents.spent() {
            return Some(self.tr(Phrase::GrowthNoPoints).to_owned());
        }
        // Improving a focused rank can exceed the budget on a different
        // deck. Surface exactly which slot would need more space.
        let busy = (0u8..)
            .take(decks::STARTERS.len())
            .filter(|&slot| {
                talents.active(node, slot)
                    && talents.focused(slot).saturating_add(node.focus_cost())
                        > focus_capacity(me.level())
            })
            .map(|i| (i + 1).to_string())
            .collect::<Vec<_>>()
            .join(", ");
        Some(format!(
            "{} · {} {busy}",
            self.tr(Phrase::GrowthNoFocus),
            self.tr(Phrase::ShellDecks)
        ))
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
        let action = progress(me, Progress::Talent(TalentEdit::Toggle(node)));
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
                    choice("growth-card", index, false, progress(me, change)),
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
        if me.zone != Zone::Town {
            self.note(pane, self.tr(Phrase::GrowthResetHelp), tokens::GOLD);
        }
        let active = me.rpg.talents.tradition(me.appearance.people);
        for (index, people) in (0u8..).zip(People::PLAYABLE) {
            let row = self.row(pane, 10.);
            self.portrait(row, people, 42.);
            let details = self.column(row, 1.);
            self.bold(details, self.tr(ancestry(people)), tokens::INK);
            let benefit = labels::effects(people.tradition_effects(), self.lang());
            self.note(details, &benefit, tokens::SILVER);
            let change = Progress::Talent(TalentEdit::Tradition(people));
            if active == people {
                self.icon(row, glyph::CHECK, self.kit.m.text, tokens::GAIN);
                self.badge(row, self.tr(Phrase::GrowthActive), tokens::GAIN);
            } else if eligible(me, change) {
                self.compact(
                    row,
                    glyph::CROWN,
                    self.tr(Phrase::GrowthActivate),
                    choice("growth-tradition", index, false, progress(me, change)),
                );
            }
            self.rule(pane);
        }
    }
}
