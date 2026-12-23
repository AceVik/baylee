//! What the player has picked so far: the newest card, the colours, the
//! curve, and every card in the order they want to read them.
use super::act::Action;
use super::bits::{Page, column, label, row, words};
use super::pack::{CORNER, title};
use super::prints::{Beside, LastSlot};
use crate::hud::palette;
use crate::lobby::{List, Scrollable, orders, preview, press::Press, thumbnails};
use crate::shellkit::{
    Role, controls,
    focus::{Current, Stop, TabOrder},
    px_fixed,
    surfaces::{self, SheetHeader, SheetWidth},
};
use baylee_cards::draft::DraftView;
use baylee_client_core::{
    i18n::Phrase,
    lobby::draft::{
        grid::RATIO,
        pool::{Counts, Group, Hue, Order, Shelf, groups},
    },
};
use baylee_core::{color::Color as Mana, ids::CardIndex};
use bevy::prelude::*;

/// The newest card's print.
const LAST: f32 = 72.;
/// The curve's bars.
const CURVE: f32 = 56.;

/// The pool beside the pack.
pub(super) fn panel(
    c: &mut Commands,
    parent: Entity,
    page: Page,
    view: &DraftView,
    table: &'static TabOrder,
) -> Entity {
    let side = column(c, parent, 8.);
    c.entity(side)
        .entry::<Node>()
        .and_modify(|mut n| n.min_height = px_fixed(0.));
    fill(c, side, page, view, table);
    side
}

/// The same in a sheet, where it has no room beside the pack.
pub(super) fn sheet(c: &mut Commands, root: Entity, page: Page, view: &DraftView) {
    let body = c
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(8.),
                min_height: px_fixed(0.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    fill(c, body, page, view, &orders::DRAFT_SHEET);
    let boxed = surfaces::sheet_box_headed(
        c,
        page.kit,
        SheetWidth::Small,
        SheetHeader::new(page.say(Phrase::DraftPool)).close((
            Press::Draft(Action::Pool(false)),
            Stop::new(orders::DRAFT_SHEET.name, "close"),
        )),
        &[body],
        &[],
        (),
    );
    let sheet = surfaces::sheet(c, boxed);
    c.entity(root).add_child(sheet);
}

fn fill(
    c: &mut Commands,
    side: Entity,
    page: Page,
    view: &DraftView,
    table: &'static TabOrder,
) {
    let kit = page.kit;
    let desk = &page.state.draft;
    last(c, side, page);
    label(
        c,
        side,
        page,
        &format!("{} · {}", page.say(Phrase::DraftPool), view.pool.len()),
        kit.m.text,
        palette::INK,
    );
    let counts = Counts::of(&view.pool);
    hues(c, side, page, &counts);
    curve(c, side, page, &counts);
    words(
        c,
        side,
        page,
        &[
            Phrase::DraftCreatures.text_count(page.lang(), counts.creatures),
            Phrase::DraftOthers.text_count(page.lang(), counts.other),
            Phrase::DraftLands.text_count(page.lang(), counts.lands),
        ]
        .join(" · "),
        kit.m.small,
        palette::MUTED,
    );
    if view.pool.is_empty() {
        words(
            c,
            side,
            page,
            page.say(Phrase::DraftPoolEmpty),
            kit.m.text,
            palette::MUTED,
        );
        return;
    }
    let orders_of = [
        (Order::Colour, Phrase::DraftByColour),
        (Order::Curve, Phrase::DraftByCurve),
        (Order::Picked, Phrase::DraftByOrder),
    ];
    let names = orders_of.map(|(_, name)| page.say(name));
    let at = orders_of
        .iter()
        .position(|(order, _)| *order == desk.order)
        .unwrap_or(0);
    let switch = controls::segmented(c, kit, &names, at, |i| {
        (
            Press::Draft(Action::Order(orders_of[i].0)),
            Current(i == at),
        )
    });
    orders::items_of(c, switch, table, "order");
    c.entity(side).add_child(switch);
    let list = c
        .spawn((
            Role::Scroll,
            Node {
                flex_grow: 1.,
                min_height: px_fixed(if page.one_column() { 160. } else { 0. }),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(2.),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            Scrollable(List::Draft),
            ScrollPosition(Vec2::new(0., page.scroll.get(List::Draft))),
        ))
        .id();
    crate::lobby::scrollbars::attach_stable(
        c,
        side,
        list,
        crate::lobby::front::faces::field_metrics(kit),
    );
    let mut at = 0;
    for group in groups(&view.pool, desk.order) {
        heading(c, list, page, &group);
        for (card, copies) in group.rows {
            let line = card_row(c, list, page, card, copies);
            orders::item(c, line, table, "pool", at);
            at += 1;
        }
    }
}

/// The newest card, and whether the house took it.
fn last(c: &mut Commands, side: Entity, page: Page) {
    let desk = &page.state.draft;
    let kit = page.kit;
    let line = row(c, side, page, false);
    c.entity(line)
        .entry::<Node>()
        .and_modify(|mut n| n.min_height = px_fixed(LAST / RATIO));
    let Some(last) = desk.journey.last() else {
        label(
            c,
            line,
            page,
            page.say(Phrase::DraftLastPick),
            kit.m.small,
            palette::MUTED,
        );
        return;
    };
    let hover = preview::hover_of_index(last.card.get());
    let print = thumbnails::spawn_sized(
        c,
        &hover,
        px_fixed(LAST),
        px_fixed(LAST / RATIO),
        px_fixed(LAST * CORNER),
    );
    c.entity(print)
        .remove::<Pickable>()
        .insert((LastSlot, Beside, hover));
    c.entity(line).add_child(print);
    let text = column(c, line, 2.);
    c.entity(text)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 1.);
    let name = title(page.state, last.card);
    if last.house {
        words(
            c,
            text,
            page,
            &Phrase::DraftPickedForYou.fill(page.lang(), &[&name]),
            kit.m.text,
            palette::ACTIVE,
        );
    } else {
        words(
            c,
            text,
            page,
            page.say(Phrase::DraftLastPick),
            kit.m.small,
            palette::MUTED,
        );
        words(c, text, page, &name, kit.m.text, palette::INK);
    }
}

fn pips(hue: Hue) -> &'static str {
    match hue {
        Hue::One(Mana::White) => "W",
        Hue::One(Mana::Blue) => "U",
        Hue::One(Mana::Black) => "B",
        Hue::One(Mana::Red) => "R",
        Hue::One(Mana::Green) => "G",
        Hue::Many => "WUBRG",
        Hue::None => "C",
    }
}

fn disc_of(c: &mut Commands, parent: Entity, page: Page, hue: Hue, side: f32) {
    let sign = if hue == Hue::Many {
        // One round in five parts, as the client shows a gold card.
        let sign = c
            .spawn((
                Node {
                    width: px_fixed(side),
                    height: px_fixed(side),
                    flex_shrink: 0.,
                    border_radius: BorderRadius::all(px_fixed(side / 2.)),
                    ..default()
                },
                BackgroundColor(crate::shellkit::tokens::GOLD),
                Pickable::IGNORE,
            ))
            .id();
        Some(sign)
    } else {
        baylee_client_core::manapip::symbol(pips(hue))
            .map(|pip| crate::manaui::spawn_pip(c, page.kit.fonts, pip, side))
    };
    if let Some(sign) = sign {
        c.entity(parent).add_child(sign);
    }
}

fn hues(c: &mut Commands, side: Entity, page: Page, counts: &Counts) {
    let line = row(c, side, page, false);
    c.entity(line).entry::<Node>().and_modify(|mut n| {
        n.width = percent(100);
        n.column_gap = px_fixed(0.);
        n.justify_content = JustifyContent::SpaceBetween;
    });
    for hue in Hue::ALL {
        let cell = column(c, line, 2.);
        c.entity(cell).entry::<Node>().and_modify(|mut n| {
            n.flex_grow = 1.;
            n.flex_basis = px_fixed(0.);
            n.align_items = AlignItems::Center;
        });
        disc_of(c, cell, page, hue, 18.);
        let count = counts.hues[hue.place()];
        label(
            c,
            cell,
            page,
            &count.to_string(),
            page.kit.m.small,
            if count == 0 {
                palette::DEAD
            } else {
                palette::INK
            },
        );
    }
}

/// Bars for the mana values from nought to six and more.
fn curve(c: &mut Commands, side: Entity, page: Page, counts: &Counts) {
    let most = counts.curve.iter().copied().max().unwrap_or(0).max(4);
    let line = row(c, side, page, false);
    c.entity(line).entry::<Node>().and_modify(|mut n| {
        n.width = percent(100);
        n.column_gap = px_fixed(6.);
        n.align_items = AlignItems::FlexEnd;
    });
    let last = counts.curve.len() - 1;
    for (value, &count) in counts.curve.iter().enumerate() {
        let cell = column(c, line, 2.);
        c.entity(cell).entry::<Node>().and_modify(|mut n| {
            n.flex_grow = 1.;
            n.flex_basis = px_fixed(0.);
            n.height = px_fixed(CURVE + 20.);
            n.align_items = AlignItems::Center;
            n.justify_content = JustifyContent::FlexEnd;
        });
        #[allow(clippy::cast_precision_loss)] // cards of one pool
        let tall = (count as f32 / most as f32 * (CURVE - 16.)).max(2.);
        if count > 0 {
            label(
                c,
                cell,
                page,
                &count.to_string(),
                page.kit.m.small,
                palette::INK,
            );
        }
        let bar = c
            .spawn((
                Node {
                    width: percent(100),
                    height: px_fixed(tall),
                    flex_shrink: 0.,
                    border_radius: BorderRadius::all(px_fixed(2.)),
                    ..default()
                },
                BackgroundColor(if count == 0 {
                    palette::PANEL_LIT
                } else {
                    palette::MUTED
                }),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(cell).add_child(bar);
        let name = if value == last {
            format!("{value}+")
        } else {
            value.to_string()
        };
        label(c, cell, page, &name, page.kit.m.small, palette::MUTED);
    }
}

fn heading(c: &mut Commands, list: Entity, page: Page, group: &Group) {
    let line = row(c, list, page, false);
    c.entity(line)
        .entry::<Node>()
        .and_modify(|mut n| n.padding = UiRect::top(px_fixed(6.)));
    let name = match group.shelf {
        Shelf::Hue(hue) => {
            disc_of(c, line, page, hue, 14.);
            None
        }
        Shelf::Value(value) => {
            Some(Phrase::DraftManaValue.fill(page.lang(), &[&value.to_string()]))
        }
        Shelf::Lands => Some(Phrase::GroupLands.text(page.lang()).to_owned()),
        Shelf::All => None,
    };
    if group.shelf == Shelf::All {
        return;
    }
    let count = group.cards().to_string();
    let said = name.map_or_else(|| count.clone(), |name| format!("{name} · {count}"));
    label(c, line, page, &said, page.kit.m.small, palette::MUTED);
}

fn card_row(
    c: &mut Commands,
    list: Entity,
    page: Page,
    card: CardIndex,
    copies: usize,
) -> Entity {
    let kit = page.kit;
    let line = c
        .spawn((
            Role::Row,
            Beside,
            Node {
                width: percent(100),
                height: px_fixed(if page.one_column() { 44. } else { 28. }),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                column_gap: px_fixed(6.),
                padding: UiRect::horizontal(px_fixed(8.)),
                border_radius: BorderRadius::all(px_fixed(6.)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::ambience::Feel::rising_to(Color::NONE, palette::PANEL_HOT),
            preview::hover_of_index(card.get()),
        ))
        .id();
    c.entity(list).add_child(line);
    if copies > 1 {
        label(
            c,
            line,
            page,
            &format!("{copies}×"),
            kit.m.small,
            palette::MUTED,
        );
    }
    let name = label(
        c,
        line,
        page,
        &title(page.state, card),
        kit.m.text,
        palette::INK,
    );
    c.entity(name).entry::<Node>().and_modify(|mut n| {
        n.flex_shrink = 1.;
        n.flex_grow = 1.;
        n.min_width = px_fixed(0.);
        n.overflow = Overflow::clip();
    });
    let cost = super::pack::data(page.state, card).map(|data| data.mana_cost);
    if let Some(cost) = cost
        && let Some(cost) = crate::manaui::spawn_cost_or_text(c, kit.fonts, &cost, 14.)
    {
        c.entity(cost)
            .entry::<Node>()
            .and_modify(|mut n| n.flex_shrink = 0.);
        c.entity(line).add_child(cost);
    }
    line
}
