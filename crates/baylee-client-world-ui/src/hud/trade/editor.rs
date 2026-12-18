//! Compose each side separately, then review the complete exchange.
use super::{
    Action, Actor, Canvas, Character, Edit, Item, Panel, Phrase, Side, Snapshot, button, choice,
    draft::Amount, glyph, tokens,
};
use bevy::prelude::*;

impl Canvas<'_, '_, '_> {
    pub(super) fn trade_back(&mut self, row: Entity) {
        self.compact(
            row,
            glyph::ARROW_LEFT,
            self.tr(Phrase::Back),
            button("trade-back", Action::Trade(Edit::Back)),
        );
    }

    pub(super) fn trade_terms(&mut self, body: Entity, view: &Snapshot, other: &Actor) {
        let draft = self.selection.barter;
        let brief = self.row(body, 9.);
        self.portrait(brief, other.appearance.people, 46.);
        let rules = self.column(brief, 2.);
        self.body(rules, self.tr(Phrase::WorldTradeRule));
        let purse = format!("{} {}", view.me.gold, self.tr(Phrase::EchoesGold));
        for side in [Side::Give, Side::Receive] {
            let terms = draft.side(side);
            self.section(
                body,
                self.tr(side.label()),
                if side == Side::Give { &purse } else { "" },
            );
            if let Some(item) = terms.item {
                let row = self.trade_item(body, item, None);
                self.compact(
                    row,
                    glyph::CLOSE,
                    "",
                    choice(
                        "trade-remove",
                        side as u8,
                        false,
                        Action::Trade(Edit::Remove(side)),
                    ),
                );
            }
            let actions = self.row(body, 6.);
            if side == Side::Receive || view.me.bag_slots().iter().any(Option::is_some) {
                let label = if terms.item.is_some() {
                    Phrase::Edit
                } else {
                    Phrase::WorldTradeItem
                };
                self.compact(
                    actions,
                    glyph::VIEW_ROWS,
                    self.tr(label),
                    choice(
                        "trade-item",
                        side as u8,
                        false,
                        Action::Trade(Edit::Items(side)),
                    ),
                );
            }
            if draft.allows_gold(side) && (terms.gold > 0 || side.limit(&view.me) > 0) {
                self.spacer(actions);
                let label = format!("{} {}", terms.gold, self.tr(Phrase::EchoesGold));
                self.compact(
                    actions,
                    glyph::COINS,
                    &label,
                    choice(
                        "trade-gold",
                        side as u8,
                        false,
                        Action::Trade(Edit::Gold(side)),
                    ),
                );
            }
        }
        self.rule(body);
        let row = self.row(body, 8.);
        if view.party.iter().any(|member| member.id == other.id) {
            self.compact(
                row,
                glyph::ARROW_LEFT,
                self.tr(Phrase::WorldParty),
                button("party", Action::Open(Panel::Party)),
            );
        }
        self.spacer(row);
        if draft.valid(&view.me) {
            self.compact(
                row,
                glyph::ARROW_RIGHT,
                self.tr(Phrase::WorldTradeReview),
                button("trade-review", Action::Trade(Edit::Review)),
            );
        } else if !draft.give.is_empty() {
            let error = if draft.give.gold > view.me.gold {
                Phrase::WorldInsufficient
            } else {
                Phrase::EchoesUnavailable
            };
            self.note(row, self.tr(error), tokens::DANGER);
        }
    }

    pub(super) fn trade_picker(&mut self, body: Entity, me: &Character, side: Side) {
        let draft = self.selection.barter;
        let row = self.row(body, 8.);
        self.trade_back(row);
        self.spacer(row);
        self.bold(row, self.tr(side.label()), tokens::GOLD);
        let mut items = Item::ALL
            .into_iter()
            .filter(|&item| draft.allowed(me, side, item))
            .peekable();
        if items.peek().is_none() {
            self.note(body, self.tr(Phrase::EchoesUnavailable), tokens::SILVER);
        }
        for (index, item) in (0u8..).zip(items) {
            let row = self.trade_item(body, item, None);
            self.compact(
                row,
                glyph::CHECK,
                self.tr(Phrase::BuildChoose),
                choice(
                    "trade-select",
                    index,
                    draft.side(side).item == Some(item),
                    Action::Trade(Edit::Select(item)),
                ),
            );
        }
    }

    pub(super) fn trade_amount(&mut self, body: Entity, me: &Character, amount: Amount) {
        let balance = format!("{} {}", me.gold, self.tr(Phrase::EchoesGold));
        self.section(body, self.tr(amount.side.label()), &balance);
        let row = self.row(body, 10.);
        self.icon(row, glyph::COINS, self.kit.m.head, tokens::GOLD);
        let ink = if amount.valid(me) {
            tokens::GOLD
        } else {
            tokens::DANGER
        };
        let field = self.row(row, 2.);
        self.bold(field, &amount.value.to_string(), ink);
        if !amount.replace {
            let m = self.kit.m;
            self.cmd.spawn((
                Node {
                    width: m.px(2.),
                    height: m.px(19.),
                    ..default()
                },
                BackgroundColor(ink),
                ChildOf(field),
                Pickable::IGNORE,
            ));
        }
        self.bold(row, self.tr(Phrase::EchoesGold), tokens::SILVER);
        self.spacer(row);
        self.compact(
            row,
            glyph::CLOSE,
            self.tr(Phrase::FilterClear),
            button("trade-clear", Action::Trade(Edit::Clear)),
        );
        self.note(body, self.tr(Phrase::WorldTradeAmount), tokens::SILVER);
        let steps = self.row(body, 6.);
        for (index, delta) in (0u8..).zip([-10_i32, -1, 1, 10]) {
            let icon = if delta < 0 { glyph::MINUS } else { glyph::PLUS };
            self.compact(
                steps,
                icon,
                &delta.abs().to_string(),
                choice("trade-step", index, false, Action::Trade(Edit::Step(delta))),
            );
        }
        if amount.side == Side::Give {
            self.spacer(steps);
            self.compact(
                steps,
                glyph::COINS,
                self.tr(Phrase::BrowseAll),
                button("trade-all", Action::Trade(Edit::All)),
            );
        }
        self.rule(body);
        let footer = self.row(body, 8.);
        self.trade_back(footer);
        self.spacer(footer);
        if amount.valid(me) {
            self.compact(
                footer,
                glyph::CHECK,
                self.tr(Phrase::FilterDone),
                button("trade-done", Action::Trade(Edit::Done)),
            );
        } else {
            let why = if amount.side == Side::Give {
                Phrase::WorldInsufficient
            } else {
                Phrase::EchoesUnavailable
            };
            self.note(footer, self.tr(why), tokens::DANGER);
        }
    }
}
