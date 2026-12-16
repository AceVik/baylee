//! Offers are private, one-use proposals. Only the local inventory is known.
//! The other player's possessions never filter which items we may ask for.
use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, tokens,
};
use baylee_world_protocol::{Actor, Character, Command as Intent, Item, Snapshot, Trade};
use bevy::prelude::*;
use uuid::Uuid;

use crate::{
    hud::inventory::details::Preview,
    input::{Action, Panel, button, choice},
    projection::item_name,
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
        && view.proposal.is_none()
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

    fn trade_item(&mut self, parent: Entity, item: Item, giving: bool) -> Entity {
        let (caption, ink) = if giving {
            (Phrase::WorldGive, tokens::GOLD)
        } else {
            (Phrase::WorldReceive, tokens::GAIN)
        };
        let row = self.row(parent, 8.);
        self.cmd
            .entity(row)
            .insert((Preview::Trade(item), Pickable::default()));
        self.item_art(row, item, 44., true);
        self.badge(row, self.tr(caption), tokens::INK);
        let name = self.column(row, 0.);
        self.bold(name, self.tr(item_name(item)), ink);
        self.note(name, &self.gear_detail(item), tokens::MUTED);
        row
    }

    pub(super) fn barter(&mut self, view: &Snapshot, with: Uuid) {
        let Some(other) = peer(view, with) else {
            return;
        };
        let title = Phrase::WorldWith.fill(self.lang(), &[&other.name]);
        let body = self.detail(glyph::REFRESH, &title);
        self.body(body, self.tr(Phrase::WorldTradeRule));
        self.note(body, self.tr(Phrase::WorldExpires), tokens::MUTED);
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
        self.rule(body);
        let row = self.trade_item(body, give, true);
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
        self.rule(body);
        for (index, receive) in (0u8..).zip(requests(&view.me, give)) {
            let row = self.trade_item(body, receive, false);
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
        self.bold(body, &title, tokens::ACCENT);
        self.trade_item(body, trade.give, true);
        self.trade_item(body, trade.receive, false);
        if trade.outgoing {
            self.note(body, self.tr(Phrase::WorldSent), tokens::INK);
        }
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
                self.note(body, why, tokens::GOLD);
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
