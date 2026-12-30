//! Printed faces and public counts only. There is no call to the engine.
use super::frame::{Content, act, strip, turn, words, zone};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::{
    browser::{BrowseRow, BrowseZone, figures::Figures, group::kind_of},
    card_face::CardFace,
};
use baylee_core::types::TypeSet;

fn face(p: &Paper, shown: &ShownCard) -> Option<CardFace> {
    let card = shown.card?;
    crate::face::of_identity(card.index, card.face, p.texts?)
}

fn row(shown: &ShownCard, face: &CardFace) -> BrowseRow {
    BrowseRow {
        id: shown.id,
        name: face.name.clone(),
        art: link(shown).art(ArtSize::Normal),
        zone: BrowseZone::Looking,
        standing: default(),
        place: None,
        pile: None,
        mana_value: face.cost.iter().map(|s| s.cmc_contribution()).sum(),
        types: face.types,
        colors: face.colors,
        token: shown.token.is_some(),
        marks: default(),
        time: None,
        symbols: None,
        often: None,
        secret: None,
    }
}

fn name(c: &mut Commands, p: &Paper, body: Entity, f: &CardFace, size: f32) {
    let line = strip(c, body, false, 4.);
    words(c, p, line, &f.name, size, palette::DIALOG_INK);
    for &s in &f.cost {
        let pip =
            crate::manaui::spawn_pip(c, p.fonts, baylee_client_core::manapip::pip(s), size * 0.9);
        c.entity(line).add_child(pip);
    }
}

// A count of lands is never a claim about mana abilities, colours or timing.
// Only put it next to a single fixed printed cost.
fn fixed_cost(shown: &ShownCard, f: &CardFace) -> Option<u32> {
    use baylee_core::mana::ManaSymbol as M;
    let card = shown.card?;
    let face = baylee_cards::by_index(card.index)?
        .faces
        .get(usize::from(card.face))?;
    if f.types.contains(TypeSet::LAND)
        || f.cost.is_empty()
        || !face.castable_from_hand
        || !face.alternative_costs.is_empty()
        || !face.additional_costs.is_empty()
        || !face.mandatory_additional_costs.is_empty()
        || face.delve
        || face.convoke
        || face.improvise
        || face.bargain
        || face.waterbend
        || face.casualty.is_some()
        || face.gift.is_some()
        || !std::ptr::eq(face.rare, baylee_cards_dsl::FaceDef::DEFAULT.rare)
        || f.cost.iter().any(|s| {
            !matches!(
                s,
                M::Generic(_)
                    | M::White
                    | M::Blue
                    | M::Black
                    | M::Red
                    | M::Green
                    | M::Colorless
                    | M::Snow
                    | M::Hybrid(_)
            )
        })
    {
        return None;
    }
    Some(f.cost.iter().map(|symbol| symbol.cmc_contribution()).sum())
}

fn facts(c: &mut Commands, p: &Paper, d: &Content, body: Entity, f: &CardFace) {
    let phone = p.rev.phone || p.compact;
    let col = strip(
        c,
        body,
        true,
        if p.compact {
            3.
        } else if phone {
            5.
        } else {
            12.
        },
    );
    c.entity(col)
        .insert((
            super::super::scroll::Scrolls,
            super::controls::Reading::Body,
            ScrollPosition(p.offsets.body),
            Pickable::default(),
        ))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.flex_grow = 1.;
            n.flex_basis = px(0);
            n.overflow = Overflow::scroll_y();
            n.padding = UiRect::all(px(if phone { 4. } else { 12. }));
        });
    let lang = p.lang;
    name(c, p, col, f, if phone { 17. } else { 23. });
    let mut kind = baylee_client_core::type_names::type_line(&f.type_line, lang);
    if let Some((left, right)) = kind.split_once('—') {
        kind = format!("{} — {}", left.trim(), right.trim());
    }
    if let Some(baylee_client_core::card_face::Stats::PowerToughness {
        power, toughness, ..
    }) = f.stats
    {
        kind = format!("{kind}  ·  {power}/{toughness}");
    }
    words(
        c,
        p,
        col,
        &kind,
        if phone { 14. } else { 16. },
        palette::CANDLE,
    );
    let prose = super::super::tf(p.fonts, if phone { 14. } else { 16. });
    for rule in f.rules() {
        let line = c
            .spawn((Text::default(), prose.clone(), Pickable::IGNORE))
            .id();
        crate::manaui::spawn_inline_spans(c, p.fonts, line, rule, &prose, palette::DIALOG_INK);
        c.entity(col).add_child(line);
    }
    let previous = d.cards[0].previous.map_or_else(
        || Phrase::SeenFirst.text(lang).to_owned(),
        |t| format!("{} · {}", Phrase::SeenBook.text(lang), turn(lang, t)),
    );
    if let Some(mana) = fixed_cost(&d.cards[0], f) {
        let (lands, ready) = p.rev.lands;
        let label = Phrase::SeenLands.fill(
            lang,
            &[&lands.to_string(), &ready.to_string(), &mana.to_string()],
        );
        let info = strip(c, col, true, 6.);
        c.entity(info)
            .insert((
                BackgroundColor(palette::DIALOG_LIT),
                BorderColor::all(palette::CANDLE),
            ))
            .entry::<Node>()
            .and_modify(|mut n| {
                n.border = UiRect::left(px(2));
                n.padding = UiRect::all(px(8));
                n.flex_shrink = 0.;
            });
        words(c, p, info, &label, 14., palette::DIALOG_INK);
    }
    words(c, p, col, &previous, 14., palette::DIALOG_SOFT);
}

pub(super) fn pin(
    c: &mut Commands,
    p: &Paper,
    parent: Entity,
    player: PlayerId,
    shown: &ShownCard,
) {
    if let Some(card) = shown.card {
        let pinned = p
            .rev
            .pins
            .iter()
            .any(|(seat, item)| *seat == player && item.index == card.index);
        if pinned || p.rev.pins.len() < 4 {
            act(
                c,
                p,
                parent,
                if pinned {
                    Phrase::SeenUnpin
                } else {
                    Phrase::SeenPin
                }
                .text(p.lang),
                Action::Pin(player, card),
            );
        }
    }
}

fn picture(
    c: &mut Commands,
    p: &mut Paper,
    parent: Entity,
    shown: &ShownCard,
    width: f32,
    edge: Color,
) -> Entity {
    let link = link(shown);
    let id = (p.card)(c, link, width);
    let lens = c
        .spawn((
            link,
            CardLens,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .id();
    c.entity(id)
        .insert((RevealCard, tray::looks::halo(edge, 9.)))
        .add_child(lens);
    c.entity(parent).add_child(id);
    id
}

#[allow(clippy::too_many_lines)] // The same pass draws the prints, list rows and their captions in order.
pub(super) fn draw(
    c: &mut Commands,
    p: &mut Paper,
    d: &Content,
    body: Entity,
    room: Vec2,
    wide: bool,
) {
    let mut list = d
        .cards
        .iter()
        .map(|s| (s, face(p, s).map(|f| (row(s, &f), f))))
        .collect::<Vec<_>>();
    if wide {
        list.sort_by_key(|(_, data)| {
            data.as_ref()
                .map(|(r, _)| kind_of(r.types).label().text(p.lang))
        });
    }
    let phone = p.rev.phone || p.compact;
    let mut width = room.x;
    let n = list.len();
    let mut grid = body;
    if wide {
        grid = strip(c, body, !p.rev.tiles, 6.);
        let tiles = p.rev.tiles;
        c.entity(grid)
            .insert((
                super::super::scroll::Scrolls,
                super::controls::Reading::Body,
                ScrollPosition(p.offsets.body),
                Pickable::default(),
            ))
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.flex_grow = 1.;
                n.flex_basis = px(0);
                n.overflow = Overflow::scroll_y();
                if tiles {
                    n.flex_wrap = FlexWrap::Wrap;
                    n.align_content = AlignContent::Start;
                }
            });
        if let Some(view) = &p.duel.view
            && n > 0
        {
            let rows = list
                .iter()
                .filter_map(|(_, item)| item.as_ref().map(|(row, _)| row.clone()))
                .collect::<Vec<_>>();
            let figures = Figures::of(&rows, view);
            let aside = strip(c, body, true, 6.);
            let side = if phone { 208. } else { 264. };
            c.entity(aside)
                .insert((
                    super::super::scroll::Scrolls,
                    super::controls::Reading::Figures,
                    ScrollPosition(p.offsets.figures),
                    Pickable::default(),
                    BackgroundColor(palette::DIALOG_LIT),
                ))
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.width = px(side);
                    n.flex_shrink = 0.;
                    n.overflow = Overflow::scroll_y();
                    n.padding = UiRect::all(px(10));
                });
            let charts = tray::figures::charts(c, p.fonts, p.lang, &figures);
            c.entity(aside).add_child(charts);
            width -= side + GAP;
        }
    }
    let count = f32::from(u16::try_from(n).unwrap_or(1)).max(1.);
    let only = n == 1 && !wide;
    let gap = if phone { 6. } else { GAP };
    let common = d
        .cards
        .first()
        .and_then(|s| s.to)
        .filter(|to| d.cards.iter().all(|s| s.to == Some(*to)));
    let mut prev = None;
    for (i, (shown, item)) in list.iter().enumerate() {
        let edge = item.as_ref().map_or(palette::DIALOG_SOFT, |(row, _)| {
            tray::looks::edge_color(row.edge())
        });
        let table = wide && !p.rev.tiles;
        if wide && let Some((r, _)) = item {
            let kind = kind_of(r.types);
            if prev != Some(kind) {
                let heading = words(c, p, grid, kind.label().text(p.lang), 14., palette::CANDLE);
                c.entity(heading).entry::<Node>().and_modify(|mut node| {
                    node.width = percent(100);
                    node.flex_shrink = 0.;
                });
                prev = Some(kind);
            }
        }
        let cell = strip(c, grid, !table, gap);
        if wide && let Some(card) = shown.card {
            c.entity(cell).insert(super::controls::Row {
                index: i,
                pin: Action::Pin(d.player, card),
            });
        }
        c.entity(cell)
            .insert(BorderColor::all(edge))
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.align_items = AlignItems::Center;
                node.justify_content = if table {
                    JustifyContent::Start
                } else {
                    JustifyContent::Center
                };
                node.flex_shrink = 0.;
                if table {
                    node.width = percent(100);
                    node.padding = UiRect::all(px(4));
                    node.border = UiRect::left(px(3));
                }
            });
        if table {
            c.entity(cell).insert(BackgroundColor(palette::DIALOG_LIT));
        }
        let print_width = if table {
            32.
        } else if wide {
            if phone { 84. } else { 126. }
        } else {
            let labels = if only {
                0.
            } else if common.is_some() {
                52.
            } else {
                86.
            };
            ((room.y - labels) * 63. / 88.)
                .min((width + gap) / count - gap)
                .clamp(28., WIDEST)
        };
        let id = picture(c, p, cell, shown, print_width, edge);
        if d.event.is_some() {
            motion::destination(c, p, id, d.player, shown);
        }
        if p.entering && d.event.is_some() {
            if p.reduced {
                let fade = c
                    .spawn((
                        motion::Fade,
                        Node {
                            position_type: PositionType::Absolute,
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        BackgroundColor(palette::DIALOG),
                        Pickable::IGNORE,
                    ))
                    .id();
                c.entity(id).add_child(fade);
            }
            motion::start(c, p, id, i, d.player, shown);
        }
        if only {
            let rail = strip(c, body, true, 6.);
            c.entity(rail).entry::<Node>().and_modify(|mut n| {
                n.flex_grow = 1.;
                n.flex_basis = px(0);
            });
            if let Some((_, f)) = item {
                facts(c, p, d, rail, f);
            }
            if !p.compact {
                let pins = strip(c, rail, false, 6.);
                pin(c, p, pins, d.player, shown);
            }
            continue;
        }
        let label = if table {
            strip(c, cell, true, 2.)
        } else {
            cell
        };
        if table {
            c.entity(label).entry::<Node>().and_modify(|mut n| {
                n.flex_grow = 1.;
                n.flex_basis = px(0);
                n.overflow = Overflow::clip();
            });
            if let Some((_, f)) = item {
                name(c, p, label, f, if phone { 14. } else { 16. });
            }
        }
        let mut info = Vec::new();
        if (d.event.is_none() || common.is_none())
            && let Some(to) = shown.to
        {
            if wide {
                info.push(zone(to, p.lang).to_owned());
            } else {
                let badge = strip(c, cell, false, 0.);
                c.entity(badge)
                    .insert(BackgroundColor(palette::DIALOG_LIT))
                    .entry::<Node>()
                    .and_modify(|mut n| {
                        n.padding = UiRect::axes(px(9), px(3));
                        n.border_radius = BorderRadius::MAX;
                    });
                words(c, p, badge, zone(to, p.lang), 13., palette::DIALOG_INK);
            }
        }
        if d.event.is_none()
            && let Some(t) = shown.previous
        {
            if shown.to == Some(LogZone::Hand) {
                info.push(
                    if shown.certain {
                        Phrase::SeenSure
                    } else {
                        Phrase::SeenMaybe
                    }
                    .text(p.lang)
                    .to_owned(),
                );
            }
            info.push(turn(p.lang, t));
        }
        if !info.is_empty() {
            words(c, p, label, &info.join(" · "), 13., palette::DIALOG_SOFT);
        }
        pin(c, p, cell, d.player, shown);
    }
}
