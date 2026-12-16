//! Offers are private, one-use proposals. Only the local inventory is known.
//! The other player's possessions never filter which items we may ask for.
use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, px_fixed, tokens,
};
use baylee_world_protocol::{Actor, Character, Command as Intent, Item, Snapshot, Trade};
use bevy::prelude::*;
use uuid::Uuid;

use crate::{
    hud::inventory::{details::Preview, item_panel},
    input::{Action, Panel, button, choice},
    projection::{item_name, rarity_color},
    shell::Canvas,
};

fn payments(me: &Character) -> impl Iterator<Item = Item> + '_ {
    Item::ALL
        .into_iter()
        .filter(move |&give| me.can_give(give) && requests(me, give).next().is_some())
}

fn requests(me: &Character, give: Item) -> impl Iterator<Item = Item> + '_ {
    Item::ALL
        .into_iter()
        .filter(move |&receive| me.barter(give, receive).is_some())
}

fn peer(view: &Snapshot, other: Uuid) -> Option<&Actor> {
    view.actors
        .iter()
        .find(|actor| actor.id == other && other != view.me.id)
}

pub(crate) fn available(view: &Snapshot, other: Uuid) -> bool {
    !view.paused
        && !view.battling
        && !view.committed()
        && peer(view, other).is_some_and(|actor| !actor.busy)
}

impl Canvas<'_, '_, '_> {
    pub(super) fn trade_link(&mut self, row: Entity, view: &Snapshot, other: Uuid, index: u8) {
        if view.trade.is_some() || !available(view, other) {
            return;
        }
        let live = if payments(&view.me).next().is_some() {
            Live::Yes
        } else {
            Live::No(self.tr(Phrase::WorldTradeRule))
        };
        let action = choice("trade", index, false, Action::Open(Panel::Barter(other)));
        let label = self.tr(Phrase::WorldTrade);
        let entity = controls::button_compact_squared(
            self.cmd,
            self.kit,
            Some(glyph::REFRESH),
            label,
            Weight::Secondary,
            live,
            action,
        );
        self.cmd.entity(row).add_child(entity);
    }

    fn trade_item(
        &mut self,
        parent: Entity,
        item: Item,
        direction: Option<(Phrase, Color)>,
    ) -> Entity {
        let m = self.kit.m;
        let tint = rarity_color(item.rarity());
        let row = self.node(
            parent,
            Node {
                align_items: AlignItems::Center,
                column_gap: m.px(8.),
                min_height: m.px(58.),
                flex_shrink: 0.,
                padding: UiRect::axes(m.px(7.), m.px(5.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(m.px(6.)),
                ..default()
            },
        );
        self.cmd
            .entity(row)
            .insert((Preview::Trade(item), Pickable::default(), item_panel(tint)));
        self.item_art(row, item, 43., true);
        let name = self.column(row, 0.);
        if let Some((label, ink)) = direction {
            self.note(name, self.tr(label), ink);
        }
        self.bold(name, self.tr(item_name(item)), tint);
        self.note(name, &self.gear_detail(item), tokens::SILVER);
        row
    }

    pub(super) fn barter(&mut self, view: &Snapshot, with: Uuid) {
        let Some(other) = peer(view, with) else {
            return;
        };
        let title = Phrase::WorldWith.fill(self.lang(), &[&other.name]);
        let body = self.detail(glyph::REFRESH, &title);
        let brief = self.row(body, 9.);
        self.portrait(brief, other.appearance.people, 46.);
        let rules = self.column(brief, 2.);
        self.body(rules, self.tr(Phrase::WorldTradeRule));
        self.note(rules, self.tr(Phrase::WorldExpires), tokens::SILVER);
        // Show one payment at a time. Enumerating the Cartesian product
        // would exhaust the focus index and bury later payments offscreen.
        let gifts = payments(&view.me).collect::<Vec<_>>();
        let position = gifts
            .iter()
            .position(|&gift| Some(gift) == self.selection.gift)
            .unwrap_or_default();
        let Some(&give) = gifts.get(position) else {
            return;
        };
        self.section(body, self.tr(Phrase::WorldGive), "");
        let row = self.trade_item(body, give, None);
        if gifts.len() > 1 {
            let prev = gifts[(position + gifts.len() - 1) % gifts.len()];
            let next = gifts[(position + 1) % gifts.len()];
            self.compact(
                row,
                glyph::ARROW_LEFT,
                "",
                button("gift-before", Action::Gift(prev)),
            );
            self.compact(
                row,
                glyph::ARROW_RIGHT,
                "",
                button("gift-after", Action::Gift(next)),
            );
        }
        self.section(body, self.tr(Phrase::WorldReceive), "");
        for (index, receive) in (0u8..).zip(requests(&view.me, give)) {
            let row = self.trade_item(body, receive, None);
            let request = Intent::Barter {
                with,
                give,
                receive,
            };
            self.compact(
                row,
                glyph::SEND,
                self.tr(Phrase::WorldOffer),
                choice("barter", index, false, Action::Send(request)),
            );
        }
        if view.party.iter().any(|member| member.id == with) {
            self.compact(
                body,
                glyph::ARROW_LEFT,
                self.tr(Phrase::WorldParty),
                button("party", Action::Open(Panel::Party)),
            );
        }
    }

    pub(super) fn trade_offer(&mut self, body: Entity, view: &Snapshot, trade: Trade) {
        let other = peer(view, trade.other);
        let title = other.map_or_else(
            || self.tr(Phrase::WorldTrade).to_owned(),
            |partner| Phrase::WorldWith.fill(self.lang(), &[&partner.name]),
        );
        let top = self.row(body, 8.);
        if let Some(partner) = other {
            self.portrait(top, partner.appearance.people, 38.);
        } else {
            self.icon(top, glyph::REFRESH, self.kit.m.text, tokens::GOLD);
        }
        let heading = self.column(top, 2.);
        self.bold(heading, &title, tokens::GOLD);
        if trade.outgoing {
            self.note(heading, self.tr(Phrase::WorldSent), tokens::GAIN);
        }
        self.trade_item(body, trade.give, Some((Phrase::WorldGive, tokens::GOLD)));
        self.trade_item(
            body,
            trade.receive,
            Some((Phrase::WorldReceive, tokens::GAIN)),
        );
        self.note(body, self.tr(Phrase::WorldExpires), tokens::MUTED);
        let row = self.row(body, 8.);
        let answer = |accept| {
            Action::Send(Intent::Respond {
                offer: trade.id,
                accept,
            })
        };
        let decline = if trade.outgoing {
            Phrase::ActCancel
        } else {
            Phrase::PlaceDecline
        };
        if !trade.outgoing {
            let can_swap =
                available(view, trade.other) && view.me.barter(trade.give, trade.receive).is_some();
            let live = if can_swap {
                Live::Yes
            } else {
                Live::No(self.tr(Phrase::WorldTradeRule))
            };
            let label = self.tr(Phrase::PlaceAccept);
            let accept = controls::button_compact_squared(
                self.cmd,
                self.kit,
                Some(glyph::CHECK),
                label,
                Weight::Primary,
                live,
                button("confirm", answer(true)),
            );
            self.cmd.entity(row).add_child(accept);
            if let Live::No(why) = live {
                self.note(body, why, tokens::SILVER);
            }
        }
        self.compact(
            row,
            glyph::CLOSE,
            self.tr(decline),
            button("reject", answer(false)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{
        control,
        layout::{bounds, layout, one_line},
        show, snapshot,
    };
    use baylee_world_protocol::Event;

    #[test]
    fn incoming_offer_keeps_both_directions_and_answers_legible() {
        let size = UVec2::new(1280, 720);
        let mut game = layout(size);
        let mut view = snapshot();
        assert!(view.me.grant(Item::Band));
        view.trade = Some(Trade {
            id: Uuid::now_v7(),
            other: view.actors[0].id,
            give: Item::Band,
            receive: Item::GriffinGuard,
            outgoing: false,
        });
        show(&mut game, Event::View(view));
        game.update();
        game.update();
        one_line(&mut game, "Du gibst");
        one_line(&mut game, "Du erhältst");
        let accept = control(&mut game, "confirm", 0).unwrap();
        let cancel = control(&mut game, "reject", 0).unwrap();
        let accept = bounds(game.world(), accept);
        let cancel = bounds(game.world(), cancel);
        for rect in [accept, cancel] {
            assert!(rect.min.cmpge(Vec2::ZERO).all() && rect.max.cmple(size.as_vec2()).all());
        }
        assert!(accept.max.x <= cancel.min.x);
    }
}
