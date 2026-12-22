//! Reward details come exclusively from authorized metadata. In particular,
//! an unknown source never gets a season or a league inferred from its name.
use super::{Finish, Item, Kind, Kit, Phrase, px_fixed, surfaces, tier, tokens};
use crate::{
    hud::{glyph, icon_tf, tf, tf_bold},
    lobby::advent::collection,
    shellkit::Frame,
};
use baylee_account::advent::collection::Source;
use baylee_client_core::Lang;
use bevy::prelude::*;

#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    sleeves: usize,
    mats: usize,
    doors: Option<u32>,
}

fn season(source: Source) -> Option<(u16, u8)> {
    match source {
        Source::Advent { year, door } if year > 0 && (1..=24).contains(&door) => Some((year, door)),
        _ => None,
    }
}

fn totals(items: &[Item], source: Source) -> Counts {
    let year = season(source).map(|s| s.0);
    let mut counts = Counts::default();
    let mut doors = 0u32;
    for item in items {
        match item.kind {
            Kind::Sleeve => counts.sleeves += 1,
            Kind::Playmat => counts.mats += 1,
        }
        if let Some((campaign, door)) = season(item.source)
            && Some(campaign) == year
        {
            doors |= 1 << (door - 1);
        }
    }
    counts.doors = year.map(|_| doors.count_ones());
    counts
}

fn earned(lang: Lang, timestamp: i64) -> Option<String> {
    if timestamp <= 0 {
        return None;
    }
    let date = ::time::OffsetDateTime::from_unix_timestamp(timestamp)
        .ok()?
        .date();
    let day = lang.month_day(date);
    let year = date.year();
    let text = match lang {
        Lang::Ja | Lang::ZhHans | Lang::ZhHant => format!("{year}年{day}"),
        Lang::Ko => format!("{year}년 {day}"),
        _ => format!("{day} {year}"),
    };
    Some(Phrase::RewardEarned.fill(lang, &[&text]))
}

fn row(c: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    c.spawn((
        Node {
            width: percent(100),
            align_items: AlignItems::Center,
            column_gap: kit.m.px(8.),
            row_gap: kit.m.px(3.),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(parent),
    ))
    .id()
}

fn words(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    text: &str,
    size: f32,
    ink: Color,
    bold: bool,
) {
    let font = if bold { tf_bold } else { tf };
    c.spawn((
        Text::new(text),
        font(kit.fonts, surfaces::whole_pixels(size)),
        TextColor(ink),
        Node {
            min_width: px_fixed(0.),
            max_width: percent(100),
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(parent),
    ));
}

fn icon(c: &mut Commands, parent: Entity, kit: Kit, mark: char, ink: Color) {
    c.spawn((
        Text::new(mark.to_string()),
        icon_tf(kit.fonts, kit.m.small),
        TextColor(ink),
        Pickable::IGNORE,
        ChildOf(parent),
    ));
}

/// Keep the glyph fixed and give the caption all remaining space. A
/// wrapping flex row can otherwise measure it at the longest word's width.
fn metadata(c: &mut Commands, parent: Entity, kit: Kit, mark: char, text: &str, primary: bool) {
    let (font, ink) = if primary {
        (
            tf_bold(kit.fonts, surfaces::whole_pixels(kit.m.text)),
            tokens::GOLD,
        )
    } else {
        (
            tf(kit.fonts, surfaces::whole_pixels(kit.m.small)),
            tokens::MUTED,
        )
    };
    let line = c
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    icon(c, line, kit, mark, ink);
    c.spawn((
        Text::new(text),
        font,
        TextColor(ink),
        Node {
            flex_grow: 1.,
            flex_basis: px_fixed(0.),
            min_width: px_fixed(0.),
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(line),
    ));
}

fn tag(c: &mut Commands, parent: Entity, kit: Kit, mark: char, phrase: Phrase, ink: Color) {
    let pill = c
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(6.),
                padding: UiRect::axes(kit.m.px(9.), kit.m.px(3.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(ink.with_alpha(0.10)),
            BorderColor::all(ink.with_alpha(0.45)),
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    icon(c, pill, kit, mark, ink);
    words(
        c,
        pill,
        kit,
        phrase.text(kit.lang()),
        kit.m.small,
        ink,
        true,
    );
}

fn counters(c: &mut Commands, parent: Entity, kit: Kit, counts: Counts) {
    let band = row(c, parent, kit);
    for (name, value) in [
        (Phrase::RewardSleeves, counts.sleeves),
        (Phrase::RewardPlaymats, counts.mats),
    ] {
        let tile = c
            .spawn((
                Node {
                    flex_basis: px_fixed(0.),
                    min_width: px_fixed(0.),
                    flex_grow: 1.,
                    padding: UiRect::axes(kit.m.px(8.), kit.m.px(4.)),
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(4.),
                    justify_content: JustifyContent::SpaceBetween,
                    border_radius: BorderRadius::all(kit.m.px(7.)),
                    ..default()
                },
                BackgroundColor(tokens::CONTROL),
                Pickable::IGNORE,
                ChildOf(band),
            ))
            .id();
        words(
            c,
            tile,
            kit,
            name.text(kit.lang()),
            kit.m.small,
            tokens::MUTED,
            false,
        );
        words(
            c,
            tile,
            kit,
            &value.to_string(),
            kit.m.text,
            tokens::INK,
            true,
        );
    }
    if let Some(count) = counts.doors {
        let progress = row(c, parent, kit);
        words(
            c,
            progress,
            kit,
            Phrase::AdventDoors.text(kit.lang()),
            kit.m.small,
            tokens::MUTED,
            false,
        );
        let track = c
            .spawn((
                Node {
                    flex_grow: 1.,
                    height: kit.m.px(5.),
                    border_radius: BorderRadius::all(kit.m.px(4.)),
                    ..default()
                },
                BackgroundColor(tokens::PRIMARY),
                Pickable::IGNORE,
                ChildOf(progress),
            ))
            .id();
        c.spawn((
            Node {
                width: percent(count as f32 * 100. / 24.),
                height: percent(100),
                border_radius: BorderRadius::all(kit.m.px(4.)),
                ..default()
            },
            BackgroundColor(tokens::GOLD),
            Pickable::IGNORE,
            ChildOf(track),
        ));
        words(
            c,
            progress,
            kit,
            &format!("{count}/24"),
            kit.m.small,
            tokens::GOLD,
            true,
        );
    }
}

/// The emblem shares the heading's line, never the artwork. Long titles can
/// grow vertically and the provenance and date below retain the entire row.
fn heading(c: &mut Commands, parent: Entity, kit: Kit, item: &Item) -> Entity {
    let group = c
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    let labels = c
        .spawn((
            Node {
                min_width: px_fixed(0.),
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(if kit.m.frame == Frame::Phone { 5. } else { 10. }),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(group),
        ))
        .id();
    let size = kit.m.px(match kit.m.frame {
        Frame::Phone => 48.,
        Frame::Compact | Frame::Narrow => 58.,
        Frame::Wide | Frame::Vast => 78.,
    });
    c.spawn((
        super::crest::Crest {
            id: item.id,
            tier: item.asset.tier,
        },
        Node {
            width: size,
            height: size,
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(group),
    ));
    labels
}

pub(super) fn draw(
    c: &mut Commands,
    parent: Entity,
    kit: Kit,
    item: &Item,
    inventory: Option<&[Item]>,
) {
    let lang = kit.lang();
    let narrow = kit.m.frame == Frame::Compact;
    let info = c
        .spawn((
            Node {
                width: if narrow { percent(100) } else { Val::Auto },
                flex_grow: 1.,
                min_width: px_fixed(0.),
                flex_basis: if narrow { Val::Auto } else { px_fixed(0.) },
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(if kit.m.frame == Frame::Phone { 5. } else { 10. }),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    let labels = heading(c, info, kit, item);
    let head = row(c, labels, kit);
    let (kind_icon, kind) = match item.kind {
        Kind::Sleeve => (glyph::LIBRARY, Phrase::DeckAppearanceSleeve),
        Kind::Playmat => ('\u{f0c8}', Phrase::DeckAppearanceMat),
    };
    tag(c, head, kit, kind_icon, kind, tokens::INK);
    let (finish, accent) = tier(item.asset.tier);
    let mark = if item.asset.tier == Finish::Finale {
        glyph::CROWN
    } else {
        '\u{f005}'
    };
    tag(c, head, kit, mark, finish, accent);
    words(
        c,
        labels,
        kit,
        collection::title(item, lang),
        kit.m.head,
        tokens::INK,
        true,
    );
    if let Some(source) = collection::source_label(item.source, lang) {
        let icon_id = match item.source {
            Source::Personal => '\u{f06b}',
            _ if season(item.source).is_some() => glyph::CALENDAR,
            _ => glyph::CROWN,
        };
        metadata(c, info, kit, icon_id, &source, true);
    }
    if let Some(label) = earned(lang, item.earned_at) {
        metadata(c, info, kit, glyph::CLOCK, &label, false);
    }
    if let Some(items) = inventory {
        counters(c, info, kit, totals(items, item.source));
    }
}

#[cfg(test)]
mod tests {
    use super::{Counts, Item, Kind, Lang, Source, earned, totals};
    use baylee_account::advent::{AssetMeta, Finish, Mime, Text};

    #[test]
    fn counts_are_per_slot_but_progress_is_per_year_and_distinct_door() {
        let make = |n, year, door, kind| Item {
            id: [n; 16],
            kind,
            title: Text {
                de: String::new(),
                en: String::new(),
            },
            source: Source::Advent { year, door },
            earned_at: 0,
            asset: AssetMeta {
                mime: Mime::Webp,
                tier: Finish::Finale,
                size: 128,
                width: 128,
                height: 128,
                mat_framing: None,
                digest: [n; 32],
            },
        };
        let items = [
            make(1, 2026, 1, Kind::Sleeve),
            make(2, 2026, 1, Kind::Playmat),
            make(3, 2026, 24, Kind::Sleeve),
            make(4, 2025, 2, Kind::Sleeve),
            make(5, 2026, 255, Kind::Playmat),
        ];
        assert_eq!(
            totals(&items, items[0].source),
            Counts {
                sleeves: 3,
                mats: 2,
                doors: Some(2)
            }
        );
        assert_eq!(totals(&items, items[3].source).doors, Some(1));
        assert_eq!(totals(&items, Source::Unknown).doors, None);
        assert_eq!(earned(Lang::De, 0), None);
        assert_eq!(earned(Lang::De, i64::MAX), None);
    }
}
