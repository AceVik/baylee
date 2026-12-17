//! Character progression. Only the page and its confirmation live
//! in the UI. A local preview uses the same eligibility checks as the realm.
mod attributes;
mod build;
mod canopy;
pub(crate) use canopy::{Lens, navigate};
pub(super) mod expedition;
mod labels;
pub(crate) use labels::effects;
mod plan;
pub(crate) use plan::{Plan, Preview};
mod overview;
mod school;
#[cfg(test)]
mod tests;
pub(crate) mod tooltip;

use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, px_fixed, tokens,
};
use baylee_world_protocol::{
    Character, Command as Intent, Snapshot, decks,
    rpg::{FOCUS_LIMIT, Progress, Talent, TalentEdit},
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
    Rank(Talent),
}

impl Reset {
    fn change(self) -> Progress {
        match self {
            Self::Attributes => Progress::ResetAttributes,
            Self::Rank(node) => Progress::Talent(TalentEdit::Refund(node)),
            Self::Talents => Progress::Talent(TalentEdit::Reset),
        }
    }

    fn question(self) -> Phrase {
        match self {
            Self::Attributes => Phrase::GrowthResetStatsWarning,
            Self::Rank(_) => Phrase::GrowthRefundWarning,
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
enum Side {
    Details,
    Build(build::Filter),
    Stats,
    Traditions,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Page {
    node: Talent,
    side: Side,
    confirm: Option<Confirmation>,
}

impl Default for Page {
    fn default() -> Self {
        Self::select(Talent::Hardy)
    }
}

impl Page {
    fn select(node: Talent) -> Self {
        Self {
            node,
            side: Side::Details,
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
        let selected = |node| self.side == Side::Details && self.node == node;
        let visible = match (self.confirm, change) {
            (Some(Confirmation::Reset(reset)), _) => change == reset.change(),
            (Some(Confirmation::Expand(_)), _)
            | (
                None,
                Progress::ResetAttributes
                | Progress::Talent(TalentEdit::Reset | TalentEdit::Refund(_)),
            ) => false,
            (None, Progress::Talent(TalentEdit::Learn(node) | TalentEdit::Toggle(node))) => {
                selected(node)
            }
            (None, Progress::Talent(TalentEdit::Socket(tree, _))) => selected(tree.socket()),
            (None, Progress::Talent(TalentEdit::Tradition(_))) => self.side == Side::Traditions,
            (None, Progress::Talent(TalentEdit::Signature(_))) => selected(Talent::Signature),
            (None, Progress::Talent(TalentEdit::Permanent(_))) => selected(Talent::Bond),
            (None, Progress::Allocate(_)) => self.side == Side::Stats,
            (None, Progress::Rest) => true,
        };
        visible && eligible(&view.me, change)
    }
}

fn can_edit(view: &Snapshot, slot: u8) -> bool {
    !view.battling && !view.paused && !view.committed() && slot == view.me.starter
}

fn eligible(me: &Character, change: Progress) -> bool {
    match change {
        Progress::Rest => me.zone.is_town() && me.current_life() < me.max_life(),
        Progress::Talent(TalentEdit::Reset | TalentEdit::Refund(_)) if decks::is_expedition(me) => {
            let mut next = me.clone();
            change.apply(&mut next) && decks::usable(&next, next.starter)
        }
        _ => change.apply(&mut me.clone()),
    }
}

/// Checking the rank in the shared rules catches upgrades that would push
/// another deck over its focus limit. The copied loadout never leaves the UI.
fn available(me: &Character, node: Talent) -> bool {
    let mut talents = me.rpg.talents;
    talents.rank(node) < node.max_rank()
        && talents.prerequisites_met(node)
        && (node != Talent::Echo || expedition::size(me, me.starter).is_some())
        && talents.edit(
            TalentEdit::Learn(node),
            me.level(),
            me.appearance.people,
            me.starter,
        )
}

fn progress(plan: Option<Plan>, me: &Character, change: Progress) -> Action {
    if plan.is_some() {
        return Action::Preview(Preview::Edit(change));
    }
    Action::Send(Intent::Progress {
        slot: me.starter,
        change,
    })
}

impl Canvas<'_, '_, '_> {
    pub(super) fn growth(&mut self, view: &Snapshot, page: Page) {
        let projection = self.plan.map(|plan| plan.project(&view.me));
        let me = projection.as_ref().unwrap_or(&view.me);
        let m = self.kit.m;
        let pane = self.glass(
            self.root,
            Node {
                width: m.px(if page.confirm.is_some() { 1050. } else { 1620. }),
                height: if page.confirm.is_some() {
                    Val::Auto
                } else {
                    px_fixed((self.size.y * 0.91).min(m.scaled(1010.)))
                },
                max_width: Val::Percent(96.),
                max_height: Val::Percent(95.),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(m.pad)),
                row_gap: m.px(10.),
                ..default()
            },
        );
        self.engrave(pane);
        self.cmd
            .entity(pane)
            .insert(BackgroundColor(Color::srgba(0.033, 0.062, 0.09, 0.975)));
        self.growth_header(pane, view, me, page);
        self.rule(pane);
        if let Some(confirm) = page.confirm {
            match confirm {
                Confirmation::Reset(reset) => self.reset_progress(pane, me, page, reset),
                Confirmation::Expand(offer) => self.expansion_preview(pane, me, page, offer),
            }
            return;
        }
        let body = self.node(
            pane,
            Node {
                flex_grow: 1.,
                min_height: px_fixed(0.),
                column_gap: m.px(14.),
                ..default()
            },
        );
        let plot = self.column(body, 5.);
        let width = m.scaled(400.).min(self.size.x * 0.36);
        let side = self.node(
            body,
            Node {
                width: px_fixed(width),
                min_height: px_fixed(0.),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                row_gap: m.px(8.),
                ..default()
            },
        );
        self.canopy(plot, me, page);
        self.growth_sidebar(side, me, page);
    }

    fn growth_sidebar(&mut self, side: Entity, me: &Character, page: Page) {
        let m = self.kit.m;
        let tabs = self.row(side, 4.);
        self.cmd
            .entity(tabs)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.flex_wrap = FlexWrap::Wrap;
                n.row_gap = m.px(4.);
            });
        for (key, id, label) in [
            (Side::Details, "growth-details", Phrase::GrowthDetails),
            (
                Side::Build(build::Filter::Summary),
                "growth-build",
                Phrase::GrowthBuild,
            ),
            (Side::Stats, "growth-stats", Phrase::WorldRpgAttributes),
            (
                Side::Traditions,
                "growth-traditions",
                Phrase::GrowthTraditions,
            ),
        ] {
            let item = controls::chip(
                self.cmd,
                self.kit,
                self.tr(label),
                key == page.side || matches!((key, page.side), (Side::Build(_), Side::Build(_))),
                None,
                false,
                button(id, Page { side: key, ..page }.open()),
            );
            self.cmd.entity(tabs).add_child(item);
        }
        if let Side::Build(filter) = page.side {
            self.growth_filters(side, page, filter);
        }
        let detail = self.scroller(side);
        match page.side {
            Side::Details => {
                self.growth_node(detail, me, page);
                self.rule(detail);
                self.focus_slots(detail, me, page);
                if me.rpg.talents.spent() > 0 {
                    self.reset_link(detail, me, page, Reset::Talents);
                }
                if page.node == Talent::Echo {
                    self.copy_rules(detail, me);
                }
            }
            Side::Build(filter) => self.growth_build(detail, me, filter),
            Side::Stats => self.growth_attributes(detail, me, page),
            Side::Traditions => self.traditions(detail, me),
        }
    }

    fn growth_decks(&mut self, parent: Entity, me: &Character) {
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
                    if self.plan.is_some() {
                        Action::Preview(Preview::Deck(slot))
                    } else {
                        Action::Send(Intent::UseDeck(slot))
                    },
                ),
            );
            if let Some(hint) = expedition::hint(me, slot, self.lang()) {
                self.cmd.entity(item).insert(controls::FocusTooltip);
                controls::attach_tooltip(self.cmd, item, self.kit, &hint);
            }
            self.cmd.entity(row).add_child(item);
        }
        let deck = starter(me.starter);
        let deck_name = expedition::summary(me, me.starter, self.lang());
        self.spacer(row);
        let spent = me.rpg.talents.focused(me.starter);
        self.icon(row, glyph::ENERGY, self.kit.m.text, tokens::GOLD);
        let label = format!("{}  {spent}/{FOCUS_LIMIT}", self.tr(Phrase::GrowthFocus));
        self.badge(row, &label, tokens::GOLD);
        self.bold(
            parent,
            deck_name.as_deref().unwrap_or_else(|| self.tr(deck.title)),
            deck.color,
        );
    }

    fn focus_slots(&mut self, parent: Entity, me: &Character, page: Page) {
        self.growth_decks(parent, me);
        if self.plan.is_none() {
            self.deck_limits(parent, me, page);
        }
        self.note(parent, self.tr(Phrase::GrowthFocusHelp), tokens::SILVER);
        self.active_focus(parent, me);
    }

    fn active_focus(&mut self, parent: Entity, me: &Character) {
        if me.rpg.talents.focused(me.starter) > 0 {
            let opening = me.rpg.talents.opening(me.starter);
            let equipped = Talent::ALL
                .into_iter()
                .filter(|&node| node.focus_cost() != 0 && me.rpg.talents.active(node, me.starter))
                .map(|node| {
                    let name = self.tr(labels::name(node));
                    let card = match node {
                        Talent::Signature => opening.signature,
                        Talent::Bond => opening.permanent,
                        _ => None,
                    };
                    if let Some(title) =
                        card.and_then(|i| decks::expedition::CARDS.get(usize::from(i)))
                    {
                        format!("{name} ({title})")
                    } else if node.max_rank() > 1 {
                        format!("{name} {}", me.rpg.talents.rank(node))
                    } else {
                        name.to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join(" · ");
            let label = format!("{} · {equipped}", self.tr(Phrase::GrowthActive));
            self.note(parent, &label, tokens::GAIN);
        }
    }

    fn reset_link(&mut self, parent: Entity, me: &Character, page: Page, reset: Reset) {
        if !eligible(me, reset.change()) {
            if !me.zone.is_town() {
                self.note(parent, self.tr(Phrase::GrowthResetHelp), tokens::MUTED);
            } else if reset == Reset::Rank(Talent::Echo) && decks::is_expedition(me) {
                self.note(parent, self.tr(Phrase::ExpeditionConflict), tokens::DANGER);
            } else if matches!(reset, Reset::Rank(_)) {
                self.note(parent, self.tr(Phrase::GrowthRefundHelp), tokens::MUTED);
            } else if reset == Reset::Talents && expedition::size(me, me.starter).is_some() {
                self.note(parent, self.tr(Phrase::ExpeditionConflict), tokens::DANGER);
            }
            return;
        }
        let (stop, label) = match reset {
            Reset::Attributes => ("growth-reset-points", Phrase::GrowthResetAttributes),
            Reset::Rank(_) => ("growth-refund", Phrase::GrowthRefund),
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
        if let Reset::Rank(node) = reset {
            let rank = me.rpg.talents.rank(node);
            self.bold(
                parent,
                &format!(
                    "{}   {rank} → {}",
                    self.tr(labels::name(node)),
                    rank.saturating_sub(1)
                ),
                tokens::GOLD,
            );
            self.body(parent, &labels::benefit(node, self.lang()));
        }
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
                button("growth-confirm", progress(self.plan, me, reset.change())),
            );
        }
    }
}
