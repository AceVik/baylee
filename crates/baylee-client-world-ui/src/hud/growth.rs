//! Character progression. Only the page and its confirmation live
//! in the UI. A local preview uses the same eligibility checks as the realm.
mod attributes;
pub(super) mod expedition;
mod labels;
mod overview;
mod school;
#[cfg(test)]
mod tests;

use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, px_fixed, tokens,
};
use baylee_world_protocol::{
    Character, Command as Intent, Snapshot, Zone, decks,
    rpg::{Progress, Talent, TalentEdit, Tree, focus_capacity, talent_budget},
};
use bevy::prelude::*;

use crate::{
    creator::starter,
    input::{Action, Panel, button, choice},
    shell::Canvas,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reset {
    Attributes,
    Talents,
}

impl Reset {
    fn change(self) -> Progress {
        match self {
            Self::Attributes => Progress::ResetAttributes,
            Self::Talents => Progress::Talent(TalentEdit::Reset),
        }
    }

    fn question(self) -> Phrase {
        match self {
            Self::Attributes => Phrase::GrowthResetStatsWarning,
            Self::Talents => Phrase::GrowthResetWarning,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Confirmation {
    Reset(Reset),
    Expand(expedition::Expansion),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Page {
    tree: Option<Tree>,
    confirm: Option<Confirmation>,
}

impl Default for Page {
    fn default() -> Self {
        Self::school(Tree::Mysticism)
    }
}

impl Page {
    fn school(tree: Tree) -> Self {
        Self {
            tree: Some(tree),
            confirm: None,
        }
    }

    fn open(self) -> Action {
        Action::Open(Panel::Growth(self))
    }

    pub(crate) fn after_change(self) -> Self {
        Self {
            confirm: None,
            ..self
        }
    }

    pub(crate) fn accepts_intent(self, view: &Snapshot, intent: &Intent) -> bool {
        match *intent {
            Intent::Progress { slot, change } => self.accepts(view, slot, change),
            Intent::ExpandDeck { slot, size } => {
                matches!(self.confirm, Some(Confirmation::Expand(offer))
                    if offer.accepts(view, slot, size))
            }
            _ => false,
        }
    }

    fn accepts(self, view: &Snapshot, slot: u8, change: Progress) -> bool {
        if !can_edit(view, slot) {
            return false;
        }
        let visible = match (self.confirm, change) {
            (Some(Confirmation::Reset(reset)), _) => change == reset.change(),
            (Some(Confirmation::Expand(_)), _)
            | (None, Progress::ResetAttributes | Progress::Talent(TalentEdit::Reset)) => false,
            (None, Progress::Talent(TalentEdit::Learn(node) | TalentEdit::Toggle(node))) => {
                self.tree == Some(node.tree())
            }
            (None, Progress::Talent(TalentEdit::Tradition(_))) => self.tree.is_none(),
            (None, Progress::Talent(TalentEdit::Signature(_))) => {
                self.tree == Some(Talent::Signature.tree())
            }
            (None, Progress::Talent(TalentEdit::Permanent(_))) => {
                self.tree == Some(Talent::Bond.tree())
            }
            (None, Progress::Rest | Progress::Allocate(_)) => true,
        };
        visible && eligible(&view.me, change)
    }
}

fn can_edit(view: &Snapshot, slot: u8) -> bool {
    !view.battling && !view.paused && view.proposal.is_none() && slot == view.me.starter
}

fn eligible(me: &Character, change: Progress) -> bool {
    match change {
        Progress::Rest => me.zone == Zone::Town && me.current_life() < me.max_life(),
        Progress::Talent(TalentEdit::Reset) if decks::is_expedition(me) => {
            let mut next = me.clone();
            change.apply(&mut next) && decks::usable(&next, next.starter)
        }
        _ => change.apply(&mut me.clone()),
    }
}

fn progress(me: &Character, change: Progress) -> Action {
    Action::Send(Intent::Progress {
        slot: me.starter,
        change,
    })
}

impl Canvas<'_, '_, '_> {
    pub(super) fn growth(&mut self, view: &Snapshot, page: Page) {
        let me = &view.me;
        let m = self.kit.m;
        let pane = self.glass(
            self.root,
            Node {
                width: m.px(1208.),
                max_width: Val::Percent(96.),
                max_height: Val::Percent(95.),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(m.pad)),
                row_gap: m.px(10.),
                ..default()
            },
        );
        self.engrave(pane);
        self.growth_header(pane, view, page);
        self.rule(pane);
        if let Some(confirm) = page.confirm {
            match confirm {
                Confirmation::Reset(reset) => self.reset_progress(pane, me, page, reset),
                Confirmation::Expand(offer) => self.expansion_preview(pane, me, page, offer),
            }
            return;
        }
        let body = self.scroller(pane);
        let narrow = self.size.x < m.scaled(1000.);
        let page_body = self.node(
            body,
            Node {
                flex_direction: if narrow {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                flex_shrink: 0.,
                column_gap: m.px(20.),
                row_gap: m.px(12.),
                ..default()
            },
        );
        let attributes = self.node(
            page_body,
            Node {
                width: Val::Percent(if narrow { 100. } else { 30. }),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                row_gap: m.px(6.),
                ..default()
            },
        );
        self.growth_attributes(attributes, me, page);
        self.copy_rules(attributes, me);
        let schools = self.node(
            page_body,
            Node {
                width: Val::Percent(if narrow { 100. } else { 18. }),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                row_gap: m.px(7.),
                ..default()
            },
        );
        self.growth_schools(schools, me, page);
        let detail = self.column(page_body, 8.);
        if let Some(tree) = page.tree {
            self.focus_slots(detail, me, page);
            self.growth_tree(detail, me, tree);
        } else {
            self.traditions(detail, me);
        }
    }

    fn growth_schools(&mut self, pane: Entity, me: &Character, page: Page) {
        let talents = &me.rpg.talents;
        let free = talent_budget(me.level()).saturating_sub(talents.spent());
        self.section(pane, self.tr(Phrase::GrowthTitle), "");
        let label = format!("{}  ·  {free}", self.tr(Phrase::GrowthTalentPoints));
        self.bold(
            pane,
            &label,
            if free > 0 {
                tokens::GAIN
            } else {
                tokens::SILVER
            },
        );
        for (index, tree) in (0u8..).zip(Tree::ALL) {
            let (name, icon) = labels::school(tree);
            let active = Some(tree) == page.tree;
            let item = controls::button_compact_squared(
                self.cmd,
                self.kit,
                Some(icon),
                self.tr(name),
                if active {
                    Weight::Primary
                } else {
                    Weight::Secondary
                },
                Live::Yes,
                choice("growth-tree", index, active, Page::school(tree).open()),
            );
            self.cmd.entity(pane).add_child(item);
        }
        self.rule(pane);
        let traditions = Page {
            tree: None,
            confirm: None,
        };
        let tab = controls::button_compact_squared(
            self.cmd,
            self.kit,
            Some(glyph::CROWN),
            self.tr(Phrase::GrowthTraditions),
            if page.tree.is_none() {
                Weight::Primary
            } else {
                Weight::Secondary
            },
            Live::Yes,
            button("growth-traditions", traditions.open()),
        );
        self.cmd.entity(pane).add_child(tab);
        if talents.spent() > 0 {
            self.reset_link(pane, me, page, Reset::Talents);
        }
    }

    fn focus_slots(&mut self, parent: Entity, me: &Character, page: Page) {
        let row = self.row(parent, 5.);
        for slot in (0u8..).take(decks::STARTERS.len()) {
            let active = slot == me.starter;
            let item = controls::button_compact_squared(
                self.cmd,
                self.kit,
                None,
                &(slot + 1).to_string(),
                if active {
                    Weight::Primary
                } else {
                    Weight::Secondary
                },
                Live::Yes,
                choice(
                    "growth-deck",
                    slot,
                    active,
                    Action::Send(Intent::UseDeck(slot)),
                ),
            );
            if let Some(hint) = expedition::hint(me, slot, self.lang()) {
                self.cmd.entity(item).insert(controls::FocusTooltip);
                controls::attach_tooltip(self.cmd, item, self.kit, &hint);
            }
            self.cmd.entity(row).add_child(item);
        }
        let deck = starter(me.starter);
        let label = expedition::summary(me, me.starter, self.lang());
        let name = self.column(row, 0.);
        self.bold(
            name,
            label.as_deref().unwrap_or_else(|| self.tr(deck.title)),
            deck.color,
        );
        let capacity = focus_capacity(me.level());
        let spent = me.rpg.talents.focused(me.starter);
        self.icon(row, glyph::ENERGY, self.kit.m.text, tokens::GOLD);
        let label = format!("{}  {spent}/{capacity}", self.tr(Phrase::GrowthFocus));
        self.badge(row, &label, tokens::GOLD);
        self.deck_limits(parent, me, page);
        self.note(parent, self.tr(Phrase::GrowthFocusHelp), tokens::SILVER);
        if spent > 0 {
            let equipped = Talent::ALL
                .into_iter()
                .filter(|&node| node.focus_cost() != 0 && me.rpg.talents.active(node, me.starter))
                .map(|node| self.tr(labels::name(node)))
                .collect::<Vec<_>>()
                .join(" · ");
            let label = format!("{} · {equipped}", self.tr(Phrase::GrowthActive));
            self.note(parent, &label, tokens::GAIN);
        }
    }

    fn reset_link(&mut self, parent: Entity, me: &Character, page: Page, reset: Reset) {
        if !eligible(me, reset.change()) {
            if me.zone != Zone::Town {
                self.note(parent, self.tr(Phrase::GrowthResetHelp), tokens::MUTED);
            } else if reset == Reset::Talents && expedition::size(me, me.starter).is_some() {
                self.note(parent, self.tr(Phrase::ExpeditionConflict), tokens::DANGER);
            }
            return;
        }
        let (stop, label) = match reset {
            Reset::Attributes => ("growth-reset-points", Phrase::GrowthResetAttributes),
            Reset::Talents => ("growth-reset-talents", Phrase::GrowthResetTalents),
        };
        let confirm = Page {
            confirm: Some(Confirmation::Reset(reset)),
            ..page
        };
        self.compact(
            parent,
            glyph::REFRESH,
            self.tr(label),
            button(stop, confirm.open()),
        );
    }

    fn reset_progress(&mut self, parent: Entity, me: &Character, page: Page, reset: Reset) {
        self.title(parent, self.tr(reset.question()));
        let row = self.row(parent, 10.);
        self.compact(
            row,
            glyph::CLOSE,
            self.tr(Phrase::GrowthCancel),
            button("growth-cancel", page.after_change().open()),
        );
        if eligible(me, reset.change()) {
            self.compact(
                row,
                glyph::CHECK,
                self.tr(Phrase::GrowthConfirm),
                button("growth-confirm", progress(me, reset.change())),
            );
        }
    }
}
