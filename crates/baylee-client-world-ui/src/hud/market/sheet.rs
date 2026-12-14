use baylee_client_core::Phrase;
use baylee_client_kit::{
    controls::{self, Live, Weight},
    fonts::{tf_bold, tf_serif},
    glyph, px_fixed, tokens,
};
use baylee_world_protocol::{
    Character, MARKET_OWN_LIMIT, MarketView, Prize, Snapshot, Zone, decks,
};
use bevy::prelude::*;

use super::{Entry, MarketAction as Pick, Order, PAGE_SIZE, Tab, entries, own};
use crate::{
    hud::inventory::details::Preview,
    input::{Action, button, choice},
    projection::{item_name, rarity_color},
    shell::Canvas,
};

impl Entry {
    fn label(self) -> Phrase {
        match self.tab() {
            Tab::Browse => Phrase::WorldBuy,
            Tab::Sell => Phrase::MarketList,
            Tab::Mine => Phrase::MarketWithdraw,
        }
    }
}

impl Canvas<'_, '_, '_> {
    fn market_gold(&mut self, parent: Entity, gold: u32, large: bool) {
        let m = self.kit.m;
        let (font, ink) = if large {
            (tf_serif(self.kit.fonts, m.head, 650), tokens::INK)
        } else {
            (tf_bold(self.kit.fonts, m.text), tokens::GOLD)
        };
        self.cmd.spawn((
            Text::new(format!("{gold} {}", self.tr(Phrase::EchoesGold))),
            font,
            TextColor(ink),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ));
    }

    pub(crate) fn market(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        // Loading, empty and full pages share the same header and tab position.
        let top = ((self.size.y - m.scaled(440.)) * 0.5).max(m.scaled(12.));
        let pane = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(top),
                width: m.px(860.),
                max_width: Val::Percent(94.),
                max_height: px_fixed((self.size.y - top - m.scaled(12.)).max(0.)),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(m.pad)),
                row_gap: m.px(8.),
                ..default()
            },
        );
        self.engrave(pane);
        let header = self.row(pane, 10.);
        self.icon(header, glyph::COINS, m.head, tokens::GOLD);
        self.title(header, self.tr(Phrase::WorldMarket));
        self.spacer(header);
        self.market_gold(header, view.me.gold, false);
        if view.me.zone == Zone::Town {
            self.compact(
                header,
                glyph::REFRESH,
                self.tr(Phrase::Refresh),
                button("market-refresh", Action::Market(Pick::Refresh)),
            );
        }
        self.compact(
            header,
            glyph::CLOSE,
            self.tr(Phrase::ShellClose),
            button("close", Action::Close),
        );
        self.rule(pane);
        if view.me.zone != Zone::Town {
            self.body(pane, self.tr(Phrase::MarketTown));
            return;
        }
        let tab = self.market_draft.tab;
        let row = self.row(pane, 7.);
        for (index, (page, label)) in (0u8..).zip([
            (Tab::Browse, Phrase::MarketBrowse),
            (Tab::Sell, Phrase::MarketSell),
            (Tab::Mine, Phrase::MarketOwn),
        ]) {
            let selected = page == tab;
            let item = controls::button_compact_squared(
                self.cmd,
                self.kit,
                None,
                self.tr(label),
                if selected {
                    Weight::Primary
                } else {
                    Weight::Secondary
                },
                Live::Yes,
                choice(
                    "market-tab",
                    index,
                    selected,
                    Action::Market(Pick::Tab(page)),
                ),
            );
            self.cmd.entity(row).add_child(item);
        }
        self.spacer(row);
        let Some(market) = self.market_view else {
            self.icon(row, glyph::HOURGLASS, m.head, tokens::GOLD);
            return;
        };
        let count = own(market);
        self.badge(row, &format!("{count} / {MARKET_OWN_LIMIT}"), tokens::GOLD);
        if market.proceeds > 0 && self.market_draft.order.is_none() {
            let collect = format!("{} · {}", self.tr(Phrase::MarketCollect), market.proceeds);
            self.compact(
                row,
                glyph::COINS,
                &collect,
                button("market-collect", Action::Market(Pick::Collect)),
            );
        }
        let body = self.scroller(pane);
        if let Some(order) = self.market_draft.order {
            self.market_review(body, &view.me, market, order);
        } else if tab == Tab::Sell && count >= MARKET_OWN_LIMIT {
            self.section(
                body,
                self.tr(Phrase::MarketOwn),
                &format!("{count} / {MARKET_OWN_LIMIT}"),
            );
            self.body(body, self.tr(Phrase::MarketGuide));
        } else {
            self.market_rows(body, &view.me, market);
        }
    }

    fn market_rows(&mut self, body: Entity, me: &Character, market: &MarketView) {
        let draft = self.market_draft;
        if draft.tab == Tab::Sell {
            self.note(body, self.tr(Phrase::MarketGuide), tokens::INK);
        }
        let rows = entries(me, market, draft.tab);
        if rows.is_empty() {
            self.body(body, self.tr(Phrase::MarketEmpty));
            return;
        }
        let pages = rows.len().div_ceil(PAGE_SIZE);
        let page = usize::from(draft.page).min(pages - 1);
        let visible = rows.iter().skip(page * PAGE_SIZE).take(PAGE_SIZE);
        for (index, &entry) in (0u8..).zip(visible) {
            let row = self.row(body, 12.);
            self.market_goods(row, entry);
            if entry.tab() != Tab::Sell {
                self.market_gold(row, u32::from(entry.price()), false);
            }
            self.compact(
                row,
                glyph::ARROW_RIGHT,
                self.tr(entry.label()),
                choice(
                    "market-row",
                    index,
                    false,
                    Action::Market(Pick::Pick(entry)),
                ),
            );
            self.rule(body);
        }
        if pages > 1 {
            let nav = self.row(body, 8.);
            self.spacer(nav);
            if page > 0 {
                self.compact(
                    nav,
                    glyph::ARROW_LEFT,
                    "",
                    button(
                        "market-back",
                        Action::Market(Pick::Page(draft.page.saturating_sub(1))),
                    ),
                );
            }
            self.badge(nav, &format!("{} / {pages}", page + 1), tokens::INK);
            if page + 1 < pages {
                self.compact(
                    nav,
                    glyph::ARROW_RIGHT,
                    "",
                    button(
                        "market-next",
                        Action::Market(Pick::Page(draft.page.saturating_add(1))),
                    ),
                );
            }
            self.spacer(nav);
        }
    }

    fn market_goods(&mut self, row: Entity, entry: Entry) {
        let goods = self.row(row, 10.);
        let (label, ink, preview) = match entry.prize() {
            Prize::Gear(item) => {
                self.item_art(goods, item, 44., true);
                (
                    self.tr(item_name(item)),
                    rarity_color(item.rarity()),
                    Preview::Trade(item),
                )
            }
            Prize::Card(index) => {
                self.icon(goods, glyph::LIBRARY, self.kit.m.head, tokens::ACCENT);
                let Some(&label) = decks::CARDS.get(usize::from(index)) else {
                    return;
                };
                (label, tokens::INK, Preview::Card(index))
            }
        };
        self.cmd
            .entity(goods)
            .insert((preview, Pickable::default()));
        self.bold(goods, label, ink);
        if let Entry::Bag(slot, _) = entry {
            self.badge(
                goods,
                &format!("{} · {}", self.tr(Phrase::WorldBag), slot + 1),
                tokens::MUTED,
            );
        }
        self.spacer(row);
    }

    fn market_review(&mut self, body: Entity, me: &Character, market: &MarketView, order: Order) {
        let entry = order.entry;
        self.section(body, self.tr(entry.label()), self.tr(Phrase::MarketOne));
        let goods = self.row(body, 12.);
        self.market_goods(goods, entry);
        self.market_gold(goods, u32::from(order.price), true);
        if entry.tab() == Tab::Sell {
            self.section(body, self.tr(Phrase::MarketPrice), "");
            let row = self.row(body, 5.);
            for (index, delta) in (0u8..).zip([-1000i16, -100, -10, -1, 1, 10, 100, 1000]) {
                if delta == 1 {
                    self.spacer(row);
                }
                let icon = if delta < 0 { glyph::MINUS } else { glyph::PLUS };
                self.compact(
                    row,
                    icon,
                    &delta.abs().to_string(),
                    choice(
                        "market-price",
                        index,
                        false,
                        Action::Market(Pick::Adjust(delta)),
                    ),
                );
            }
        }
        self.rule(body);
        let row = self.row(body, 12.);
        self.compact(
            row,
            glyph::ARROW_LEFT,
            self.tr(Phrase::SheetCancel),
            button("market-cancel", Action::Market(Pick::Back)),
        );
        self.spacer(row);
        if order.command(me, market).is_some() {
            let confirm = controls::button_compact_squared(
                self.cmd,
                self.kit,
                Some(glyph::CHECK),
                self.tr(Phrase::BrowseConfirm),
                Weight::Primary,
                Live::Yes,
                button("market-confirm", Action::Market(Pick::Confirm(order))),
            );
            self.cmd.entity(row).add_child(confirm);
        } else {
            let why = if !order.room(me) {
                match entry.prize() {
                    Prize::Card(_) => Phrase::WorldOwned,
                    Prize::Gear(_) => Phrase::WorldBagFull,
                }
            } else if entry.tab() == Tab::Browse && me.gold < u32::from(order.price) {
                Phrase::WorldInsufficient
            } else {
                Phrase::EchoesUnavailable
            };
            self.note(row, self.tr(why), tokens::DANGER);
        }
    }
}
