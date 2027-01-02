//! The list: the lines a tab admits, the unread divider, a line's arrival,
//! and what an empty tab says.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

use super::super::menu::Copyable;
use baylee_client_core::social::{ChatLine, LineKind, convs::LINES_KEPT};

#[derive(Clone, Hash, PartialEq, Eq)]
pub(super) enum Key {
    // Arrivals assigns every LineKey a unique stamp for this session.
    // Reuse it instead of copying the conversation and id twice per diff.
    Line(u64),
    Log(u64, usize),
    Day(time::Date, usize),
    Unread,
    Hidden,
    Empty(String),
    /// A file on its way out.
    Away(u64),
}

pub(super) struct Painted {
    order: usize,
    bubble: Option<Box<rows::Bubble>>,
    content: Option<(RowStyle, bool, bool, bool)>,
}

struct Entry {
    key: Key,
    group: rows::Grouping,
    stamp: u64,
    order: usize,
    index: usize,
}

fn day(at: u64) -> time::Date {
    let utc = i64::try_from(at / 1000)
        .ok()
        .and_then(|s| time::OffsetDateTime::from_unix_timestamp(s).ok())
        .unwrap_or(time::OffsetDateTime::UNIX_EPOCH);
    utc.to_offset(time::UtcOffset::local_offset_at(utc).unwrap_or(time::UtcOffset::UTC))
        .date()
}

fn join(a: &ChatLine, b: &ChatLine) -> bool {
    a.key.conv == b.key.conv
        && !a.hidden
        && !b.hidden
        && a.at.abs_diff(b.at) <= 300_000
        && matches!((&a.kind,&b.kind),(LineKind::Message{from:left,..},LineKind::Message{from:right,..}) if left.tag==right.tag)
}

/// Fills the list: the Log tab from the book (only what arrived, when only
/// that changed), a chat tab from the machine, All by merging both in
/// arrival order.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one part, top to bottom
pub(super) fn fill_list(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    ui: &ChatUi,
    duel: Option<&Duel>,
    texts: Option<&crate::cardtext::CardTexts>,
    frame: Frame,
    drawn: &mut Drawn,
    list: Entity,
    lists: &mut Query<(&mut LogFollow, &mut ScrollPosition), With<LogList>>,
    nodes: &Query<&ComputedNode>,
    spacers: &mut Query<&mut Node, With<logpanel::virtual_list::LogSpacer>>,
    folds: Option<&logpanel::LogFolds>,
) {
    let inks = frame.inks();
    let tab = ui.tab();
    let filter = machine.view_filter(&ui.view);
    let log_len = duel.map_or(0, |d| d.log.len());
    let log_identity = duel.map(|d| {
        (
            d.log.rewrites(),
            d.view.as_ref().map(|v| v.seat.get()),
            texts.map_or(0, crate::cardtext::CardTexts::generation),
        )
    });
    // On the Log tab only the book matters, and it only grows. Its mounted
    // window is bounded; All remains limited to its existing 150 log rows.
    if tab == ChatTab::Log {
        let Some(duel) = duel else { return };
        let key = key_of(&(tab, log_identity, lang as u8));
        if key == drawn.list_key && log_len == 0 && drawn.log_lines == 0 {
            return;
        }
        if key == drawn.list_key && drawn.log_lines > 0 && log_len >= drawn.log_lines {
            let Ok((mut follow, mut scroll)) = lists.get_mut(list) else {
                return;
            };
            let lookup = logpanel::LogTexts(texts);
            let wording = logpanel::wording(duel, lang, &lookup);
            if log_len > drawn.log_lines {
                let from = drawn.log_lines;
                let mut run = drawn.run;
                let lines = duel.log.lines_since(from, &wording);
                drawn.rows.append(logpanel::virtual_list::append_entries(
                    &lines, from, &mut run,
                ));
                if !follow.stuck {
                    follow.unseen = true;
                }
                drawn.log_lines = log_len;
                drawn.run = run;
            }
            if let Some(folds) = folds {
                drawn.rows.fold_with(folds, scroll.y);
            }
            drawn.rows.sync(
                commands,
                list,
                fonts,
                lang,
                Some(&wording),
                &logpanel::PANEL_INKS,
                &mut follow,
                &mut scroll,
                nodes,
                spacers,
                &mut |order, line, fresh, row| {
                    row.insert(super::super::menu::Copyable::new(order, log_copy(line)));
                    if fresh && !drawn.still {
                        row.insert(Arrive::new(false));
                    }
                },
            );
            return;
        }

        // A foreign tab's rows and the empty sentence belong to the caller's
        // list, not to VirtualLog. A rewrite of this same log is different:
        // VirtualLog still knows those entities and replaces them itself.
        if drawn.shown_view.as_ref() != Some(&ui.view) || drawn.log_lines == 0 {
            drawn.rows.reset();
            commands.entity(list).despawn_children();
        }
        drawn.list_key = key;
        drawn.shown_view = Some(ui.view.clone());
        drawn.chat = default();
        let lookup = logpanel::LogTexts(texts);
        let wording = logpanel::wording(duel, lang, &lookup);
        let lines = duel.log.lines(&wording);
        if lines.is_empty() {
            drawn.rows.reset();
            commands.entity(list).despawn_children();
            drawn.rows.replace(Vec::new());
            let empty = empty_line(
                commands,
                fonts,
                baylee_client_core::i18n::Phrase::GameLogEmpty.text(lang),
                &inks,
            );
            commands.entity(list).add_child(empty);
            drawn.log_lines = 0;
            drawn.run = PhaseRun::default();
            if let Ok((mut follow, _)) = lists.get_mut(list) {
                follow.stuck = true;
            }
            return;
        }
        let (entries, run) = logpanel::virtual_list::entries(&lines);
        drawn.rows.replace(entries);
        drawn.log_lines = log_len;
        drawn.run = run;
        let Ok((mut follow, mut scroll)) = lists.get_mut(list) else {
            return;
        };
        follow.stuck = true;
        if let Some(folds) = folds {
            drawn.rows.fold_with(folds, 0.0);
        }
        drawn.rows.sync(
            commands,
            list,
            fonts,
            lang,
            Some(&wording),
            &logpanel::PANEL_INKS,
            &mut follow,
            &mut scroll,
            nodes,
            spacers,
            &mut |order, line, _, row| {
                row.insert(super::super::menu::Copyable::new(order, log_copy(line)));
            },
        );
        return;
    }
    // A search changes membership, never the identity of a surviving line.
    let query = ui.history_find.as_ref().map_or("", |q| q.text().trim());
    let older = ui.older.as_ref();
    if let Some(page @ (Older::List | Older::Talks)) = older {
        page_list(
            commands, fonts, lang, machine, ui, page, query, drawn, list, lists, &inks,
        );
        return;
    }
    // An empty query must never surface private messages on a public tab.
    let all = ui.search_all && !query.is_empty() && older.is_none();
    let filter = if all {
        TabFilter::standard(ChatTab::All)
    } else {
        filter
    };
    let with_log = query.is_empty() && tab == ChatTab::All && filter.log && duel.is_some();
    let hidden = !all && filter::hidden_channel(tab, &machine.prefs().filter(tab)).is_some();
    let marker = ui
        .marker
        .as_ref()
        .filter(|(at, _)| *at == ui.view && query.is_empty())
        .map(|(_, k)| k);
    let room = match super::super::zoom::layout() {
        _ if frame == Frame::Room => rows::Room::Tight,
        crate::settings::ChatLayout::Roomy => rows::Room::Full,
        crate::settings::ChatLayout::Compact => rows::Room::Snug,
        crate::settings::ChatLayout::Dense => rows::Room::Tight,
    };
    let compact = room == rows::Room::Tight;
    let base = key_of(&(
        &machine.me().gateway,
        &machine.me().tag,
        &ui.view,
        &filter,
        hidden,
        (room, query, all),
        with_log.then_some((log_len, log_identity)),
        lang as u8,
        (machine.table().map(|t| (&t.game, t.playing)), &older),
        marker,
        &ui.away,
    ));
    // Revision also covers in-place changes such as pending -> accepted.
    // A socket read after this frame's arrival stamps needs a second scan
    // once the line has a stamp, otherwise it would disappear until the
    // next message. The log can advance without invalidating chat tabs.
    let scan = (base, machine.revision(), ui.arrivals.chat.len());
    let same_list =
        drawn.shown_view.as_ref() == Some(&ui.view) && drawn.shown_older.as_ref() == older;
    if !same_list {
        drawn.history = CHAT_ROWS;
    } else if drawn.history < LINES_KEPT
        && drawn.chat.entities().len() >= drawn.history
        && let Ok((follow, scroll)) = lists.get(list)
        && !follow.stuck
        && let Ok(bounds) = nodes.get(list)
        && scroll.y < bounds.size().y * bounds.inverse_scale_factor() * 2.
    {
        drawn.history = (drawn.history + 50).min(LINES_KEPT);
        drawn.chat_scan = None;
    }
    if same_list && drawn.chat_scan == Some(scan) {
        return;
    }
    drawn.chat_scan = Some(scan);
    let chat = match older {
        Some(Older::Table(game)) => machine.table_lines(game, drawn.history, query),
        _ => machine.search_where(&filter, drawn.history, query),
    };
    let newest = drawn.newest;
    let style = RowStyle {
        room,
        prefix: all || tab == ChatTab::All,
        timestamps: filter.timestamps,
    };
    if !same_list {
        if drawn
            .shown_view
            .as_ref()
            .is_some_and(|v| v.tab() != ChatTab::Log)
            && drawn.shown_older.is_none()
        {
            fade::turn_page(commands, list);
        }
        drawn.rows.reset();
        drawn.chat = default();
        commands.entity(list).despawn_children();
    }
    drawn.list_key = base;
    drawn.log_lines = 0;
    drawn.shown_view = Some(ui.view.clone());
    drawn.shown_older = older.cloned();
    let mut order = Vec::with_capacity(chat.len() + ALL_LOG_ROWS);
    let mut names = std::collections::HashMap::new();
    let mut labels = std::collections::HashMap::new();
    for (i, (_, line)) in chat.iter().enumerate() {
        let Some(&stamp) = ui.arrivals.chat.get(&line.key) else {
            continue;
        };
        order.push((stamp, 1, i));
        if let LineKind::Message { from, .. } = &line.kind
            && !line.hidden
            && let std::collections::hash_map::Entry::Vacant(slot) =
                labels.entry((&from.tag, &from.handle))
        {
            let name = rows::short_name(&machine.shown_name(from));
            slot.insert(name.clone());
            let first = names.entry(name).or_insert(Some(from.tag.as_str()));
            if *first != Some(from.tag.as_str()) {
                *first = None;
            }
        }
    }
    let mut logs = Vec::new();
    let mut first_log = 0;
    if with_log && let Some(duel) = duel {
        let lookup = logpanel::LogTexts(texts);
        let wording = logpanel::wording(duel, lang, &lookup);
        let lines = duel.log.lines(&wording);
        let from = lines.len().saturating_sub(ALL_LOG_ROWS);
        first_log = from;
        for (i, line) in lines.into_iter().enumerate().skip(from) {
            order.push((ui.arrivals.log_stamp(i), 0, i));
            logs.push((logpanel::subject_ink(&wording, line.subject), line));
        }
    }
    order.sort_unstable();
    drawn.newest = order.last().map_or(0, |t| t.0);
    let grew = same_list && drawn.newest > newest;
    let mut entries = Vec::with_capacity(order.len() + 4);
    let mut previous = None;
    let mut previous_day = None;
    let mut dates = std::collections::HashMap::with_capacity(chat.len());
    let mut days = std::collections::HashMap::<_, usize>::new();
    let item = |key, stamp, index, group| Entry {
        key,
        stamp,
        index,
        group,
        order: 0,
    };
    if hidden {
        entries.push(item(Key::Hidden, 0, 0, default()));
    }
    if order.is_empty() && !hidden {
        let sentence = if query.is_empty() {
            empty_sentence(machine, ui, tab, &filter, lang)
        } else {
            ChatPhrase::NoChatMatches.text(lang).to_owned()
        };
        entries.push(item(Key::Empty(sentence), 0, 0, default()));
    }
    for (position, (stamp, kind, i)) in order.into_iter().enumerate() {
        if kind == 0 {
            entries.push(item(
                Key::Log(key_of(&log_identity), i),
                stamp,
                i - first_log,
                default(),
            ));
            previous = None;
            continue;
        }
        let line = chat[i].1;
        if !compact {
            let date = *dates.entry(line.at).or_insert_with(|| {
                drawn
                    .dates
                    .get(&line.at)
                    .copied()
                    .unwrap_or_else(|| day(line.at))
            });
            if previous_day != Some(date) {
                let serial = days.entry(date).or_default();
                entries.push(item(Key::Day(date, *serial), 0, i, default()));
                *serial += 1;
                previous_day = Some(date);
                previous = None;
            }
        }
        if position > 0 && marker == Some(&line.key) {
            entries.push(item(Key::Unread, 0, i, default()));
            previous = None;
        }
        let joined = !compact && previous.is_some_and(|l| join(l, line));
        if joined && let Some(last) = entries.last_mut() {
            last.group.next = true;
        }
        let tag = matches!(&line.kind, LineKind::Message { from, .. }
            if labels.get(&(&from.tag, &from.handle)).and_then(|name| names.get(name)) == Some(&None));
        entries.push(item(
            Key::Line(stamp),
            stamp,
            i,
            rows::Grouping {
                joined,
                next: false,
                tag,
            },
        ));
        previous = Some(line);
    }
    if older.is_none() && query.is_empty() {
        let here = machine.target_conv(machine.composer().target());
        let at = entries.len();
        for (i, (id, conv)) in ui.away.iter().enumerate() {
            if tab == ChatTab::All || here.as_ref() == Some(conv) {
                entries.push(item(Key::Away(*id), 0, i, default()));
            }
        }
        // It is the first thing that is said here.
        if entries.len() > at {
            entries.retain(|e| !matches!(e.key, Key::Empty(_)));
        }
    }
    drawn.dates = dates;
    let fresh = entries.iter().filter(|e| e.stamp > newest).count();
    if !same_list {
        drawn.recent.clear();
    }
    let at_foot = lists.get(list).is_ok_and(|(follow, _)| follow.stuck);
    let arrive = if !drawn.still && grew && at_foot && query.is_empty() {
        let now = super::super::now_ms();
        drawn.recent.retain(|at| now.saturating_sub(*at) <= 300);
        drawn.recent.extend(std::iter::repeat_n(now, fresh.min(4)));
        while drawn.recent.len() > 4 {
            drawn.recent.pop_front();
        }
        drawn.recent.len() <= 3
    } else {
        false
    };
    // The selection stores these positions. Dropping the oldest line or
    // filtering the list must not transfer a selection to its neighbour.
    // Log lines can share one receipt stamp, chat lines never do.
    for e in &mut entries {
        let rank = usize::try_from(e.stamp).unwrap_or(usize::MAX);
        let within = if matches!(e.key, Key::Log(..)) {
            e.index
        } else {
            0
        };
        e.order = rank.saturating_mul(ALL_LOG_ROWS + 1).saturating_add(within);
    }
    let signature = |line: &ChatLine| {
        (
            style,
            line.hidden,
            line.body().is_some(),
            line.body()
                .and_then(|b| b.attachment.as_ref())
                .and_then(|a| a.original(machine, &line.key.conv))
                .is_some(),
        )
    };
    let mount = |c: &mut Commands, e: &Entry| {
        let mut saved = Painted {
            order: e.order,
            bubble: None,
            content: None,
        };
        let row = match &e.key {
            Key::Line(_) => {
                let (conv, line) = chat[e.index];
                let (row, bubble) = rows::spawn_row(
                    c,
                    fonts,
                    lang,
                    machine,
                    conv,
                    line,
                    &inks,
                    style,
                    swatch_of(duel, line.from_tag()),
                    e.group,
                );
                c.entity(row).insert(Copyable::new(
                    e.order,
                    rows::plain_text(machine, conv, line),
                ));
                saved.bubble = Some(Box::new(bubble));
                saved.content = Some(signature(line));
                row
            }
            Key::Log(..) => {
                let (swatch, line) = &logs[e.index];
                let row = logpanel::spawn_line(
                    c,
                    fonts,
                    lang,
                    line,
                    &logpanel::PANEL_INKS,
                    Some(*swatch),
                );
                c.entity(row).insert(Copyable::new(e.order, log_copy(line)));
                row
            }
            Key::Unread => divider(c, fonts, ChatPhrase::UnreadMarker.text(lang), &inks, true),
            Key::Day(date, _) => {
                let text = if *date == day(super::super::now_ms()) {
                    baylee_client_core::i18n::Phrase::HistoryToday
                        .text(lang)
                        .to_owned()
                } else {
                    lang.month_day(*date)
                };
                divider(c, fonts, &text, &inks, false)
            }
            Key::Hidden => filter::hidden_notice(c, fonts, lang, tab, inks),
            Key::Empty(sentence) => empty_line(c, fonts, sentence, &inks),
            Key::Away(id) => {
                let (row, ground) = rows::own_ground(c, &inks, style.room);
                super::super::media::place_away(c, ground, *id);
                row
            }
        };
        // An own file stood here before it was a line.
        let stood = matches!(e.key, Key::Line(_))
            && chat[e.index].1.body().and_then(|b| b.media()).is_some()
            && matches!(chat[e.index].1.kind, LineKind::Message { mine: true, .. });
        if arrive && !stood && e.stamp > newest {
            let mine = matches!(e.key, Key::Line(_))
                && matches!(chat[e.index].1.kind, LineKind::Message { mine: true, .. });
            let effect = Arrive::new(mine);
            let duration = effect.duration();
            let start = effect.transform(1.);
            c.entity(row)
                .insert((effect, fade::Fade::enter(duration), start));
        }
        (row, saved)
    };
    keyed::sync(
        commands,
        list,
        &mut drawn.chat,
        entries.into_iter().map(|e| (e.key.clone(), e)),
        mount,
        |c, row, saved, e| {
            if saved.order != e.order {
                let order = e.order;
                c.entity(row)
                    .entry::<Copyable>()
                    .and_modify(move |mut copy| copy.order = order);
                saved.order = order;
            }
            if let Some(b) = &mut saved.bubble {
                let (conv, l) = chat[e.index];
                let next = signature(l);
                if saved.content == Some(next) {
                    b.patch(c, row, fonts, lang, machine, l, &inks, style, e.group);
                } else {
                    let text = rows::plain_text(machine, conv, l);
                    c.entity(row)
                        .entry::<Copyable>()
                        .and_modify(move |mut copy| copy.text = text);
                    b.refresh(
                        c,
                        row,
                        fonts,
                        lang,
                        machine,
                        l,
                        &inks,
                        style,
                        swatch_of(duel, l.from_tag()),
                        e.group,
                    );
                    saved.content = Some(next);
                }
            }
        },
        |c, row, _| {
            c.entity(row).try_despawn();
        },
    );
    if let Ok((mut follow, _)) = lists.get_mut(list) {
        if !same_list {
            drawn.below = 0;
            follow.stuck = true;
        } else if grew && !follow.stuck {
            drawn.below = drawn.below.saturating_add(fresh);
            follow.unseen = true;
        }
    }
}

/// A list in the place of the tab, of the older tables or of every
/// conversation: drawn again when a row joins, leaves or changes, or a delete
/// button is pressed.
#[allow(clippy::too_many_arguments)] // the list's place and what it shows
fn page_list(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    ui: &ChatUi,
    page: &Older,
    query: &str,
    drawn: &mut Drawn,
    list: Entity,
    lists: &mut Query<(&mut LogFollow, &mut ScrollPosition), With<LogList>>,
    inks: &Inks,
) {
    let same =
        drawn.shown_older.as_ref() == Some(page) && drawn.shown_view.as_ref() == Some(&ui.view);
    let scan = (
        key_of(&(page, query, &ui.older_armed, ui.at_table, lang as u8)),
        machine.revision(),
        0,
    );
    if same && drawn.chat_scan == Some(scan) {
        return;
    }
    drawn.chat_scan = Some(scan);
    let (tables, talks) = if *page == Older::Talks {
        (Vec::new(), older::talks(machine, ui, query, lang))
    } else {
        (older::listed(machine, query, lang), Vec::new())
    };
    let key = key_of(&(&tables, &talks, scan.0, machine.prefs().history_days));
    if same && key == drawn.list_key {
        return;
    }
    drawn.list_key = key;
    drawn.shown_view = Some(ui.view.clone());
    drawn.shown_older = Some(page.clone());
    drawn.chat = default();

    drawn.log_lines = 0;
    drawn.rows.reset();
    if !same {
        drawn.page = default();
        commands.entity(list).despawn_children();
    }
    older::sync(
        commands,
        list,
        &mut drawn.page,
        fonts,
        lang,
        machine,
        ui,
        &tables,
        &talks,
        inks,
    );
    // What the player looks for is among the first rows: it opens at its top.
    if !same && let Ok((mut follow, mut scroll)) = lists.get_mut(list) {
        follow.stuck = false;
        follow.unseen = false;
        scroll.y = 0.0;
    }
}

/// The "New" divider (`ChatPhrase::UnreadMarker`): a rule each side of the
/// word, in the accent, above the first line that was unread.
fn divider(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    inks: &Inks,
    unread: bool,
) -> Entity {
    let colour = if unread { inks.accent } else { inks.soft };
    let rule = |commands: &mut Commands| {
        commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    height: zpx(1.0),
                    ..default()
                },
                BackgroundColor(colour.with_alpha(0.35)),
                Pickable::IGNORE,
            ))
            .id()
    };
    let left = rule(commands);
    let right = rule(commands);
    let word = commands
        .spawn((
            Text::new(label),
            tf_bold(fonts, z(inks.pt - 2.0)),
            TextColor(colour),
            Pickable::IGNORE,
        ))
        .id();
    let e = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: zpx(8.0),
                margin: UiRect::top(zpx(12.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[left, word, right])
        .id();
    if unread {
        commands
            .entity(e)
            .insert((UnreadDivider, fade::Reading::default()));
    }
    e
}

/// The divider [`divider`] draws.
#[derive(Component)]
pub(crate) struct UnreadDivider;

/// The row is always laid out at its destination. On the first frame
/// the measured distance from the composer replaces the default rise.
#[derive(Component)]
pub(crate) struct Arrive {
    pub(crate) progress: f32,
    pub(crate) rise: f32,
    pub(super) mine: bool,
}

impl Arrive {
    fn new(mine: bool) -> Self {
        Self {
            progress: 0.,
            rise: ARRIVE_FROM,
            mine,
        }
    }

    fn duration(&self) -> f32 {
        if self.mine { 0.24 } else { ARRIVE_SECS }
    }

    fn transform(&self, left: f32) -> UiTransform {
        // Shrinking around the centre moves each edge inward by 2%.
        // Restore the edge on the sender's side while the row rises.
        let side = if self.mine { 2. } else { -2. };
        UiTransform {
            scale: Vec2::splat(1. - 0.04 * left),
            translation: Val2::new(percent(side * left), px(self.rise * left)),
            ..default()
        }
    }
}

/// How long a row takes to arrive.
pub(crate) const ARRIVE_SECS: f32 = 0.18;

/// How far below its place a row starts, in logical pixels.
const ARRIVE_FROM: f32 = 8.0;

/// Moves each arriving row a frame on and lets it go at its place
/// (`reduce_motion`: there at once).
pub(crate) fn arrive(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut rows: Query<(Entity, &mut Arrive, &mut UiTransform)>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (row, mut arrive, mut transform) in &mut rows {
        arrive.progress =
            crate::hud::motion::step(arrive.progress, arrive.duration(), time.delta_secs(), still);
        if arrive.progress >= 1.0 {
            transform.translation = Val2::ZERO;
            transform.scale = Vec2::ONE;
            commands.entity(row).try_remove::<Arrive>();
            continue;
        }
        // Ease-out cubic: most of the way at once, settling.
        let left = baylee_client_kit::glide::remaining(arrive.progress);
        *transform = arrive.transform(left);
    }
}

/// Notes, as a tab comes into view (or the window back into focus), the
/// first line it had not been read to, before [`mark_read`] reads it: the
/// "New" divider stands above it until the tab goes (§3.3).
pub(super) fn note_the_marker(
    host: Res<SocialHost>,
    mut ui: ResMut<ChatUi>,
    windows: Query<&Window>,
    mut shown: Local<Option<ChatView>>,
    mut was_focused: Local<bool>,
) {
    let focused = super::window_focused(&windows);
    let regained = focused && !*was_focused;
    *was_focused = focused;
    let now = (ui.shown() && ui.tab() != ChatTab::Log).then(|| ui.view.clone());
    if *shown == now && !regained {
        return;
    }
    let came = *shown != now;
    shown.clone_from(&now);
    let Some(view) = now else {
        if ui.marker.is_some() {
            ui.marker = None;
        }
        return;
    };
    let found = host.machine().and_then(|m| first_unread(m, &ui, &view));
    // Focus coming back adds a divider for what arrived meanwhile; a tab
    // that came into view keeps the one `select` noted before the
    // machine read it, and drops one of another tab's.
    if found.is_some() {
        if ui.marker != found {
            ui.marker = found;
        }
    } else if came && ui.marker.as_ref().is_some_and(|(at, _)| *at != view) {
        ui.marker = None;
    }
}

/// A log line as copy takes it (§6): `HH:MM text`, a heading as its words.
fn log_copy(line: &baylee_client_core::gamelog::LogLine) -> String {
    match logpanel::local_clock(line) {
        Some(clock) if !line.header => format!("{clock} {}", line.text),
        _ => line.text.clone(),
    }
}

/// What an empty tab says (§11).
fn empty_sentence(
    machine: &Social,
    ui: &ChatUi,
    tab: ChatTab,
    filter: &TabFilter,
    lang: Lang,
) -> String {
    if filter.is_empty() {
        return ChatPhrase::EmptyFiltered.text(lang).to_string();
    }
    match tab {
        // A guest does not write here, so it is not asked to say hello.
        ChatTab::Global if machine.me().guest => {
            ChatPhrase::EmptyGlobalGuest.text(lang).to_string()
        }
        ChatTab::Global => ChatPhrase::EmptyGlobal.text(lang).to_string(),
        ChatTab::Table => {
            if machine.table().is_some_and(|t| t.playing) {
                ChatPhrase::EmptyTable.text(lang).to_string()
            } else {
                ChatPhrase::EmptyRoom.text(lang).to_string()
            }
        }
        ChatTab::Team => ChatPhrase::EmptyTeam.text(lang).to_string(),
        ChatTab::Private => {
            ChatPhrase::EmptyPerson.fill(lang, &[&view_name(machine, &ui.view, lang)])
        }
        ChatTab::Group => ChatPhrase::EmptyGroup.fill(lang, &[&view_name(machine, &ui.view, lang)]),
        ChatTab::All | ChatTab::Log => ChatPhrase::EmptyAll.text(lang).to_string(),
    }
}

fn empty_line(commands: &mut Commands, fonts: &UiFonts, text: &str, inks: &Inks) -> Entity {
    commands
        .spawn((
            Text::new(text.to_string()),
            tf(fonts, z(inks.pt)),
            TextLayout::new(Justify::Center, LineBreak::WordOrCharacter),
            TextColor(inks.soft),
            Node {
                margin: UiRect::all(Val::Auto),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}
