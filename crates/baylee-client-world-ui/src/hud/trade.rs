//! Offers are private, one-use proposals. Only the local inventory is known.
//! The other player's possessions never filter which items we may ask for.
use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    glyph, tokens,
};
use baylee_world_protocol::{Character, Command as Intent, Item, Member, Snapshot, Trade};
use bevy::prelude::*;
use uuid::Uuid;

use crate::{
    input::{Action, Panel, button, choice},
    projection::{SLOTS, item_name},
    shell::Canvas,
};

fn pairs(me: &Character) -> impl Iterator<Item = (Item, Item)> + '_ {
    SLOTS
        .into_iter()
        .filter(move |item| me.inventory.contains(item) && !me.equipped.contains(item))
        .flat_map(move |give| {
            SLOTS
                .into_iter()
                .filter(move |item| !me.inventory.contains(item))
                .map(move |receive| (give, receive))
        })
}

fn peer(view: &Snapshot, other: Uuid) -> Option<&Member> {
    view.party
        .iter()
        .find(|m| m.id == other && other != view.me.id && m.zone == view.me.zone)
}

impl Canvas<'_, '_, '_> {
    pub(super) fn trade_link(&mut self, row: Entity, view: &Snapshot, member: &Member, index: u8) {
        if view.trade.is_some() || view.proposal.is_some() || peer(view, member.id).is_none() {
            return;
        }
        let live = if pairs(&view.me).next().is_some() {
            Live::Yes
        } else {
            Live::No(self.tr(Phrase::WorldTradeRule))
        };
        let action = choice(
            "trade",
            index,
            false,
            Action::Open(Panel::Barter(member.id)),
        );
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

    fn terms(&mut self, parent: Entity, give: Item, receive: Item) {
        for (caption, item, ink) in [
            (Phrase::WorldGive, give, tokens::GOLD),
            (Phrase::WorldReceive, receive, tokens::GAIN),
        ] {
            let row = self.row(parent, 8.);
            self.item_art(row, item, 38., true);
            self.badge(row, self.tr(caption), tokens::INK);
            let item_label = self.column(row, 0.);
            self.bold(item_label, self.tr(item_name(item)), ink);
        }
    }

    pub(super) fn barter(&mut self, view: &Snapshot, with: Uuid) {
        let Some(other) = peer(view, with) else {
            return self.party(view);
        };
        let title = Phrase::WorldWith.fill(self.lang(), &[&other.name]);
        let body = self.detail(glyph::REFRESH, &title);
        self.body(body, self.tr(Phrase::WorldTradeRule));
        self.note(body, self.tr(Phrase::WorldExpires), tokens::MUTED);
        // Three slots yield at most two pairs. The terms and the exact
        // proposal button stay together so a roster update cannot remap a draft.
        for (index, (give, receive)) in (0u8..).zip(pairs(&view.me)) {
            self.rule(body);
            self.terms(body, give, receive);
            let request = Intent::Barter {
                with,
                give,
                receive,
            };
            self.compact(
                body,
                glyph::SEND,
                self.tr(Phrase::WorldOffer),
                choice("barter", index, false, Action::Send(request)),
            );
        }
        self.compact(
            body,
            glyph::ARROW_LEFT,
            self.tr(Phrase::WorldParty),
            button("party", Action::Open(Panel::Party)),
        );
    }

    pub(super) fn trade_offer(&mut self, body: Entity, view: &Snapshot, trade: Trade) {
        let other = peer(view, trade.other);
        let title = other.map_or_else(
            || self.tr(Phrase::WorldTrade).to_owned(),
            |partner| Phrase::WorldWith.fill(self.lang(), &[&partner.name]),
        );
        self.bold(body, &title, tokens::ACCENT);
        self.terms(body, trade.give, trade.receive);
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
                other.is_some() && pairs(&view.me).any(|p| p == (trade.give, trade.receive));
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
