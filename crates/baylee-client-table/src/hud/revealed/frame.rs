//! The frame and all the ways to open or leave it.
use super::super::{Hint, MenuButton, glyph, seat_colour, tf, tf_bold};
#[allow(clippy::wildcard_imports)]
use super::*;
use tray::paper::{self, Segment};

pub(super) struct Content<'a> {
    pub player: PlayerId,
    pub cards: &'a [ShownCard],
    pub event: Option<&'a Reveal>,
}

pub(super) fn words(
    c: &mut Commands,
    p: &Paper,
    parent: Entity,
    text: &str,
    size: f32,
    color: Color,
) -> Entity {
    let font = if size >= 16. {
        tf_bold(p.fonts, size)
    } else {
        tf(p.fonts, size)
    };
    let id = c
        .spawn((Text::new(text), font, TextColor(color), Pickable::IGNORE))
        .id();
    c.entity(parent).add_child(id);
    id
}

pub(super) fn strip(c: &mut Commands, parent: Entity, vertical: bool, gap: f32) -> Entity {
    let id = c
        .spawn((
            Node {
                flex_direction: if vertical {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: if vertical {
                    AlignItems::Stretch
                } else {
                    AlignItems::Center
                },
                row_gap: px(gap),
                column_gap: px(gap),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(id);
    id
}

pub(super) fn button(
    c: &mut Commands,
    p: &Paper,
    parent: Entity,
    label: &str,
    action: MenuAction,
    lit: bool,
) -> Entity {
    let id = tray::chips::chip(c, lit);
    let phone = p.rev.phone;
    let compact = p.compact;
    c.entity(id)
        .insert(MenuButton { action })
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.min_height = px(if phone { phone::CONTROL } else { 30. });
            n.min_width = px(if phone { phone::CONTROL } else { 32. });
            if compact {
                n.padding = UiRect::horizontal(px(6));
            }
        });
    words(
        c,
        p,
        id,
        label,
        if phone { 14. } else { 13. },
        if lit {
            palette::CANDLE
        } else {
            palette::DIALOG_INK
        },
    );
    c.entity(parent).add_child(id);
    id
}

pub(super) fn act(c: &mut Commands, p: &Paper, parent: Entity, label: &str, a: Action) -> Entity {
    button(c, p, parent, label, MenuAction::Reveal(a), false)
}

fn nav(c: &mut Commands, p: &Paper, parent: Entity, action: MenuAction, mark: char, tip: Phrase) {
    let active = action == MenuAction::Reveal(Action::Options) && p.rev.options;
    let b = paper::round_button(c, p.fonts, mark, paper::button_side(p.rev.phone), active);
    c.entity(b)
        .insert((MenuButton { action }, Hint(tip.text(p.lang).into())));
    c.entity(parent).add_child(b);
}

fn views(c: &mut Commands, p: &Paper, d: &Content, parent: Entity, wide: bool) {
    let side = paper::button_side(p.rev.phone);
    let book = d.event.is_none();
    let own = !p.duel.watching
        && p.duel
            .told_statics()
            .is_some_and(|s| s.your_seat == d.player);
    let mut segment = |mark, label: Phrase, action, lit, position| {
        let b = paper::view_segment(c, p.fonts, mark, position, lit, side);
        c.entity(b).insert((
            MenuButton {
                action: MenuAction::Reveal(action),
            },
            Hint(label.text(p.lang).into()),
        ));
        c.entity(parent).add_child(b);
    };
    if !own {
        segment(
            glyph::EYE,
            Phrase::SeenBook,
            Action::Book(d.player, false),
            book && !p.rev.hand,
            Segment::Left,
        );
    }
    segment(
        glyph::HAND,
        Phrase::BrowseHand,
        Action::Book(d.player, true),
        book && p.rev.hand,
        if own { Segment::Only } else { Segment::Right },
    );
    if wide {
        segment(
            glyph::VIEW_ROWS,
            Phrase::SeenList,
            Action::Tiles(false),
            !p.rev.tiles,
            Segment::Left,
        );
        segment(
            glyph::VIEW_GRID,
            Phrase::SeenCards,
            Action::Tiles(true),
            p.rev.tiles,
            Segment::Right,
        );
    }
}

pub(super) fn zone(z: LogZone, lang: Lang) -> &'static str {
    match z {
        LogZone::Library => Phrase::EchoesRunLibrary,
        LogZone::Hand => Phrase::ReportRefHand,
        LogZone::Graveyard => Phrase::ReportRefGraveyard,
        LogZone::Command => Phrase::ReportRefCommand,
        LogZone::Stack => Phrase::ReportRefStack,
        LogZone::Exile => Phrase::ReportRefExile,
        LogZone::Battlefield => Phrase::ReportRefBattlefield,
    }
    .text(lang)
}

pub(super) fn turn(lang: Lang, n: u32) -> String {
    Phrase::ChallengeFactTurn.fill(lang, &[&n.to_string()])
}

fn caption(c: &mut Commands, p: &Paper, head: Entity, block: Entity, s: &Reveal) {
    use baylee_view::Phase;
    let lang = p.lang;
    // With a pager, or between several plates, the name column can be
    // too narrow to fit the caption in fewer than three lines.
    let below = p.compact || (!p.rev.phone && p.rev.position.1 > 1);
    let row = strip(c, if below { head } else { block }, false, 7.);
    let inset = if p.compact { 10. } else { 58. };
    c.entity(row).entry::<Node>().and_modify(move |mut n| {
        n.flex_wrap = FlexWrap::Wrap;
        n.row_gap = px(0);
        if below {
            n.padding = UiRect::new(px(inset), px(10.), px(0.), px(5.));
        }
    });
    if let Some(card) = s.cause
        && let Some(face) = p
            .texts
            .and_then(|t| crate::face::of_identity(card.index, card.face, t))
    {
        let text = words(c, p, row, &face.name, 13., palette::CANDLE);
        c.entity(text).insert((
            TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
            LogLink {
                card: Some(card),
                token: None,
            },
            Pickable::default(),
        ));
    }
    let mut parts = Vec::new();
    if let Some(first) = s.cards.first()
        && s.cards
            .iter()
            .all(|q| q.from == first.from && q.to == first.to)
    {
        let path: Vec<_> = [first.from, first.to]
            .into_iter()
            .flatten()
            .map(|z| zone(z, lang))
            .collect();
        if !path.is_empty() {
            parts.push(path.join(" → "));
        }
    }
    parts.push(turn(lang, s.turn));
    if let Some(phase) = s.phase {
        parts.push(
            match phase {
                Phase::Beginning => Phrase::LogPhaseBeginning,
                Phase::FirstMain => Phrase::LogPhaseFirstMain,
                Phase::Combat => Phrase::LogPhaseCombat,
                Phase::SecondMain => Phrase::LogPhaseSecondMain,
                Phase::Ending => Phrase::LogPhaseEnding,
            }
            .text(lang)
            .to_owned(),
        );
    }
    words(c, p, row, &parts.join("  ·  "), 13., palette::DIALOG_SOFT);
}

fn mode(mode: Display, lang: Lang) -> &'static str {
    match mode {
        Display::Large => Phrase::SeenLarge,
        Display::Small => Phrase::SeenSmall,
        Display::Book => Phrase::SeenOnly,
    }
    .text(lang)
}

fn preferences(c: &mut Commands, p: &Paper, parent: Entity) {
    let lang = p.lang;
    if p.rev.options {
        for (team, setting) in [
            (false, p.rev.preferences.others),
            (true, p.rev.preferences.teammates),
        ] {
            let mut label = mode(setting, lang).to_owned();
            if team {
                label = format!("{} · {label}", Phrase::SeenTeam.text(lang));
            }
            act(c, p, parent, &label, Action::Cycle(team));
        }
    }
}

fn controls(c: &mut Commands, p: &Paper, d: &Content, parent: Entity) {
    let lang = p.lang;
    if d.event.is_some() && p.rev.waiting > 0 {
        act(c, p, parent, Phrase::SeenFinish.text(lang), Action::Finish);
    }
    button(
        c,
        p,
        parent,
        Phrase::RevealDone.text(lang),
        MenuAction::DismissReveal,
        true,
    );
}

#[allow(clippy::too_many_lines)] // One tree in paint order, from the illustration to the thumb controls.
pub(super) fn sheet(c: &mut Commands, p: &mut Paper, band: Entity, d: &Content) {
    let lang = p.lang;
    let phone = p.rev.phone;
    let n = d.cards.len();
    let wide = d.event.is_none() || n >= 7;
    let single = if !wide && n == 1 {
        contents::face(p, &d.cards[0])
    } else {
        None
    };
    let size = if p.rev.folded {
        Vec2::new(346., 58.)
    } else if phone {
        Vec2::new(p.rev.window.x.min(1150.), p.rev.window.y)
    } else if wide {
        Vec2::new(990., 700.)
    } else if n == 1 {
        Vec2::new(
            single
                .as_ref()
                .map_or(620., |f| contents::panel_width(p, f)),
            508.,
        )
    } else {
        Vec2::new(
            (f32::from(u16::try_from(n).unwrap_or(6)) * 244. + 48.).clamp(650., 1100.),
            500.,
        )
    };
    let area = place::desk(p.rev, d.player, size);
    // The projected plates at a crowded table can leave a region
    // smaller than a phone's, even with a desktop pointer.
    let compact = !phone && !p.rev.folded && (area.width() < 560. || area.height() < 395.);
    p.compact = compact;
    let tight = phone || compact;
    let panel = c
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(area.min.x),
                top: px(area.min.y),
                width: px(area.width()),
                height: px(area.height()),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(1)),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(paper::RADIUS)),
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::DIALOG_LINE),
            palette::elevation_sheet(),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(panel).insert(super::controls::Surface(area));
    c.entity(band).add_child(panel);
    let statics = p.duel.told_statics();
    let name = seat_name(lang, statics, d.player);
    let tint = seat_colour(statics.map_or(d.player, |s| s.your_seat), statics, d.player);
    let mut title = if d.event.is_none() {
        Phrase::SeenBook.text(lang).to_owned()
    } else {
        Phrase::SeenShows.text_count(lang, n)
    };
    if p.rev.times > 1 && d.event.is_some() {
        title = format!("{title}   ×{}", p.rev.times);
    }
    if p.rev.folded {
        let row = strip(c, panel, false, 10.);
        c.entity(row).entry::<Node>().and_modify(|mut n| {
            n.height = percent(100);
            n.width = percent(100);
            n.justify_content = JustifyContent::Center;
        });
        c.entity(row).insert((
            RevealPill,
            MenuButton {
                action: MenuAction::FoldReveal,
            },
            Pickable::default(),
        ));
        if let Some(first) = d.cards.first() {
            let card = (p.card)(c, link(first), 38.);
            c.entity(row).add_child(card);
        }
        words(c, p, row, &name, 16., tint);
        words(c, p, row, &title, 14., palette::DIALOG_INK);
        return;
    }
    let (head, row) = paper::head(c, false, tight);
    if let Some(face) = &single {
        let edge = contents::edge(&d.cards[0], face);
        c.entity(head).insert(tray::looks::header_light(edge));
    }
    if tight || p.rev.position.1 > 1 {
        c.entity(row).entry::<Node>().and_modify(move |mut node| {
            node.column_gap = px(6.);
            node.padding = UiRect::axes(px(10.), px(if compact { 2. } else { 4. }));
            if compact {
                node.min_height = px(36.);
            }
        });
    }
    c.entity(panel).add_child(head);
    c.entity(head).add_child(row);
    let rule = c
        .spawn((
            Node {
                height: px(2),
                width: percent(100),
                ..default()
            },
            tray::looks::accent_line(tint),
            Pickable::IGNORE,
        ))
        .id();
    let portrait = crate::shellkit::avatar::disc(c, p.fonts, &name, if tight { 32. } else { 42. });
    c.entity(row).add_child(portrait);
    let block = strip(c, row, true, 2.);
    c.entity(block).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.;
        n.overflow = Overflow::clip();
    });
    let line = strip(c, block, false, 7.);
    words(c, p, line, &name, if tight { 16. } else { 21. }, tint);
    words(
        c,
        p,
        line,
        &title,
        if tight { 16. } else { 20. },
        palette::DIALOG_INK,
    );
    let switches = strip(c, row, false, 0.);
    let side = paper::button_side(phone);
    c.entity(switches)
        .insert(BackgroundColor(palette::DIALOG))
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.height = px(side);
            n.flex_shrink = 0.;
            n.border_radius = BorderRadius::all(px(super::super::BTN_R));
        });
    views(c, p, d, switches, wide);
    let ways = strip(c, row, false, paper::GAP);
    c.entity(ways)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_shrink = 0.);
    if let Some(event) = d.event {
        caption(c, p, head, block, event);
        let (at, total) = p.rev.position;
        if total > 1 {
            nav(
                c,
                p,
                ways,
                MenuAction::Reveal(Action::Page(false)),
                glyph::CHEVRON_LEFT,
                Phrase::ChallengePrevious,
            );
            let counter = words(
                c,
                p,
                ways,
                &Phrase::SeenOf.fill(lang, &[&at.to_string(), &total.to_string()]),
                14.,
                palette::DIALOG_INK,
            );
            c.entity(counter).insert((
                TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
                Node {
                    flex_shrink: 0.,
                    padding: UiRect::horizontal(px(3)),
                    ..default()
                },
            ));
            nav(
                c,
                p,
                ways,
                MenuAction::Reveal(Action::Page(true)),
                glyph::CHEVRON_RIGHT,
                Phrase::ChallengeNext,
            );
        }
    } else if let Some(page) = p.duel.reveals.notebook.page(d.player) {
        let label = if !p.duel.watching && statics.is_some_and(|s| s.your_seat == d.player) {
            Phrase::SeenOwn.text(lang).to_owned()
        } else if let Some(total) = page.deck_size {
            Phrase::SeenKnown.fill(lang, &[&page.cards.len().to_string(), &total.to_string()])
        } else {
            format!(
                "{}  ·  {} {}",
                page.cards.len(),
                Phrase::BrowseHand.text(lang),
                page.known_hand().count()
            )
        };
        words(c, p, block, &label, 13., palette::DIALOG_SOFT);
    }
    c.entity(head).add_child(rule);
    if d.event.is_none()
        && let Some(view) = &p.duel.view
    {
        let mut seats = view
            .seats
            .iter()
            .cycle()
            .skip_while(|s| s.player != d.player);
        if view.seats.iter().any(|s| s.player == d.player)
            && let Some(next) = seats.nth(1)
        {
            nav(
                c,
                p,
                ways,
                MenuAction::Reveal(Action::Book(next.player, p.duel.reveals.notebook.hand_only)),
                glyph::CHEVRON_RIGHT,
                Phrase::ActFocusNextSeat,
            );
        }
    }
    nav(
        c,
        p,
        ways,
        MenuAction::Reveal(Action::Options),
        glyph::MORE,
        Phrase::Settings,
    );
    if d.event.is_some() {
        nav(
            c,
            p,
            ways,
            MenuAction::FoldReveal,
            glyph::MINIMISE,
            Phrase::SeenSmall,
        );
    }
    nav(
        c,
        p,
        ways,
        MenuAction::DismissReveal,
        glyph::CLOSE,
        Phrase::ShellClose,
    );
    if p.rev.options {
        let prefs = strip(c, panel, false, 8.);
        c.entity(prefs).entry::<Node>().and_modify(|mut n| {
            n.justify_content = JustifyContent::FlexEnd;
            n.padding = UiRect::axes(px(10), px(4));
            n.flex_shrink = 0.;
        });
        preferences(c, p, prefs);
    }
    let content = strip(c, panel, false, 8.);
    c.entity(content).entry::<Node>().and_modify(move |mut n| {
        n.flex_grow = 1.;
        n.min_height = px(0);
        n.align_items = AlignItems::Stretch;
        n.padding = UiRect::all(px(if tight {
            6.
        } else if wide {
            16.
        } else {
            22.
        }));
    });
    let body = strip(c, content, false, 12.);
    c.entity(body).entry::<Node>().and_modify(move |mut n| {
        n.flex_grow = 1.;
        n.justify_content = JustifyContent::Center;
        n.align_items = AlignItems::Stretch;
        if wide {
            n.overflow = Overflow::clip();
        }
    });
    // The pager can send a translated caption onto a second line. Keep
    // both edges of the print clear even when it does.
    let extra_line = if phone && p.rev.position.1 > 1 {
        20.
    } else {
        0.
    };
    let room = area.size()
        - if phone {
            Vec2::new(
                16.,
                77. + extra_line
                    + if wide || n == 1 {
                        0.
                    } else {
                        phone::CONTROL + 6.
                    },
            )
        } else if compact {
            Vec2::new(18., 138.)
        } else {
            Vec2::new(48., 172.)
        }
        - Vec2::Y
            * if p.rev.options {
                paper::button_side(phone) + 10.
            } else {
                0.
            };
    let foot = contents::draw(c, p, d, body, room.max(Vec2::splat(1.)), wide);
    let buttons = strip(c, foot.unwrap_or(panel), false, 8.);
    c.entity(buttons)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.justify_content = JustifyContent::FlexEnd;
            node.flex_shrink = 0.;
            if phone {
                node.padding = UiRect::new(px(0), px(4), px(0), px(4));
            } else if compact {
                node.padding = UiRect::axes(px(8), px(6));
            } else {
                node.padding = UiRect::axes(px(16), px(12));
            }
        });
    controls(c, p, d, buttons);
}
