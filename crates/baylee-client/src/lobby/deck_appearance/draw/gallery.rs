//! Localized inventory order, paged thumbnails and the active slot.
use super::super::Deck;
use super::media::{artwork, label, preview_panel};
use super::{
    Action, Book, Item, Kind, Kit, Lang, ORDER, Page, Phrase, Stop, choice, collection, controls,
    glyph, line, slots, stop, tokens, worker,
};
use crate::{
    lobby::parts,
    shellkit::{Frame, focus::Current},
};
use bevy::prelude::*;

const PER_PAGE: usize = 4;

fn tile(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    item: &Item,
    index: usize,
    selected: bool,
    worn: bool,
) {
    let ground = if selected {
        tokens::SELECTED
    } else {
        tokens::MIST.with_alpha(0.55)
    };
    let rim = if selected {
        tokens::ACCENT
    } else {
        tokens::SHEET_EDGE
    };
    let feel = baylee_client_kit::feel::Feel::tinting_to(ground, tokens::PRIMARY);
    let edge = baylee_client_kit::feel::FeelBorder {
        rest: rim,
        hot: tokens::ACCENT,
        press: tokens::GOLD,
    };
    let hit = c
        .spawn((
            Node {
                width: percent(49),
                height: kit.m.px(152.),
                ..default()
            },
            Action::Select(Some(item.id)),
            choice(index),
            Current(selected),
            ChildOf(parent),
        ))
        .id();
    let face = c
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(kit.m.px(12.)),
                border: UiRect::all(px(1)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(rim),
            feel,
            edge,
            Pickable::IGNORE,
            ChildOf(hit),
        ))
        .id();
    let media = c
        .spawn((
            Node {
                width: percent(100),
                height: kit.m.px(116.),
                flex_shrink: 0.,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(face),
        ))
        .id();
    artwork(c, media, kit, item, false);
    label(
        c,
        face,
        kit,
        collection::title(item, kit.lang()),
        kit.m.small,
        if selected { tokens::GOLD } else { tokens::INK },
    );
    if worn || selected {
        marker(c, face, kit, worn);
    }
}

fn marker(c: &mut Commands, face: Entity, kit: Kit, worn: bool) {
    let mark = c
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: kit.m.px(6.),
                right: kit.m.px(6.),
                width: kit.m.px(24.),
                height: kit.m.px(24.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(tokens::OPAQUE),
            Pickable::IGNORE,
            ChildOf(face),
        ))
        .id();
    c.spawn((
        Text::new(if worn { glyph::CHECK } else { glyph::EYE }.to_string()),
        crate::hud::icon_tf(kit.fonts, kit.m.small),
        TextColor(if worn { tokens::GAIN } else { tokens::GOLD }),
        Pickable::IGNORE,
        ChildOf(mark),
    ));
}

fn row(c: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    c.spawn((
        Node {
            width: percent(100),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: kit.m.px(4.),
            ..default()
        },
        ChildOf(parent),
    ))
    .id()
}

fn gallery<'a>(p: &Page, items: &'a [Item], kind: Kind, lang: Lang) -> (Vec<&'a Item>, usize) {
    let mut list: Vec<_> = items
        .iter()
        .filter(|r| p.framing.is_some() || r.kind == kind)
        .collect();
    if p.by_name {
        list.sort_by_cached_key(|i| (collection::title(i, lang).to_lowercase(), i.id));
    } else {
        list.sort_by_key(|i| (std::cmp::Reverse(i.earned_at), i.id));
    }
    let page = p
        .gallery_index
        .unwrap_or_else(|| {
            list.iter()
                .position(|i| Some(i.id) == p.selected)
                .unwrap_or_default()
                / PER_PAGE
        })
        .min(list.len().saturating_sub(1) / PER_PAGE);
    (list, page)
}

#[test]
fn paging_follows_selection_after_sort_and_clamps_after_inventory_changes() {
    let book = crate::lobby::advent::collection::tests::collection();
    let mut items = vec![book.inventory()[0].clone(); 6];
    for (n, item) in (0u8..).zip(&mut items) {
        item.kind = Kind::Sleeve;
        item.id = [n; 16];
        item.earned_at = i64::from(n);
        item.title.de = format!("Sol {n}");
    }
    let mut p = Page {
        selected: Some([0; 16]),
        ..default()
    };
    let (newest, at) = gallery(&p, &items, Kind::Sleeve, Lang::De);
    assert_eq!((at, newest[0].id), (1, [5; 16]));
    p.by_name = true;
    let (named, at) = gallery(&p, &items, Kind::Sleeve, Lang::De);
    assert_eq!((at, named[0].id), (0, [0; 16]));
    p.gallery_index = Some(usize::MAX);
    assert_eq!(gallery(&p, &items[..2], Kind::Sleeve, Lang::De).1, 0);
    assert!(gallery(&p, &items, Kind::Playmat, Lang::De).0.is_empty());
}

pub(super) fn draw(
    c: &mut Commands,
    body: Entity,
    kit: Kit,
    p: &Page,
    b: &Book,
    deck: &Deck,
    kind: Kind,
) {
    let lang = kit.lang();
    let stacked = matches!(kit.m.frame, Frame::Compact | Frame::Phone);
    let head = row(c, body, kit);
    let title_box = c
        .spawn((
            Node {
                max_width: percent(if stacked { 100. } else { 46. }),
                overflow: Overflow::clip_x(),
                ..default()
            },
            ChildOf(head),
        ))
        .id();
    label(c, title_box, kit, &deck.name, kit.m.head, tokens::INK);
    slots(c, head, kit, kind, p.framing.is_some());
    let split = row(c, body, kit);
    let mut column = |width| {
        c.spawn((
            Node {
                width: percent(if stacked { 100. } else { width }),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(8.),
                align_items: AlignItems::Center,
                ..default()
            },
            ChildOf(split),
        ))
        .id()
    };
    let left = column(48.);
    let right = column(50.);
    preview_panel(c, left, kit, p, b);
    let (list, page) = gallery(p, b.inventory(), kind, lang);
    let bar = row(c, right, kit);
    let count = if p.framing.is_some() {
        Phrase::ShelfBanner
    } else if kind == Kind::Sleeve {
        Phrase::RewardSleeves
    } else {
        Phrase::RewardPlaymats
    };
    let pages = list.len().div_ceil(PER_PAGE);
    if pages > 1 {
        pager(c, bar, kit, page, pages);
    } else {
        let heading = parts::marked_line(
            c,
            kit,
            glyph::VIEW_GRID,
            &format!("{}  ·  {}", count.text(lang), list.len()),
            kit.m.text,
            tokens::INK,
        );
        c.entity(bar).add_child(heading);
    }
    let sort = controls::segmented(
        c,
        kit,
        &[
            Phrase::ReplaysSortNewest.text(lang),
            Phrase::SortName.text(lang),
        ],
        usize::from(p.by_name),
        |i| {
            (
                Action::GallerySort(i == 1),
                Stop::item(ORDER.name, "sort", u8::from(i == 1)),
            )
        },
    );
    c.entity(bar).add_child(sort);
    let worn = if p.framing.is_some() {
        p.banner_item()
    } else {
        worker::slot(deck.look, kind)
    };
    for (r, pair) in list[page * PER_PAGE..].chunks(2).take(2).enumerate() {
        let band = row(c, right, kit);
        for (i, item) in pair.iter().enumerate() {
            tile(
                c,
                band,
                kit,
                item,
                r * 2 + i,
                p.selected == Some(item.id),
                worn == Some(item.id),
            );
        }
    }
    if list.is_empty() {
        line(c, right, kit, Phrase::DeckAppearanceNoItems.text(lang));
    }
}

fn pager(c: &mut Commands, parent: Entity, kit: Kit, page: usize, pages: usize) {
    let pager = parts::row(c, kit, true);
    c.entity(parent).add_child(pager);
    for (key, icon, next) in [
        ("previous", glyph::ARROW_LEFT, (page + pages - 1) % pages),
        ("next", glyph::ARROW_RIGHT, (page + 1) % pages),
    ] {
        if key == "next" {
            label(
                c,
                pager,
                kit,
                &format!("{} / {pages}", page + 1),
                kit.m.text,
                tokens::INK,
            );
        }
        let arrow = parts::icon_button(c, kit, icon, (Action::Page(next), stop(key)));
        c.entity(pager).add_child(arrow);
    }
}
