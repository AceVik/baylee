//! Reconcile only the mounted window. The unmounted stretches on either
//! side have exact heights so moving the window never changes the scroll.
use super::order::{Line, Presence, View};
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::social::{fade, zoom};
use baylee_client_kit::keyed;
use std::collections::BTreeMap;

pub(super) struct Mounted {
    frame: frame::Frame,
    identity: (String, bool, Lang, zoom::Zoom),
    list: keyed::List<String, line::Painted>,
    presence: Presence,
    lines: Vec<Line>,
    stamp: Option<Stamp>,
    chunk: usize,
    idle: f64,
    over: Option<Vec2>,
    waiting: bool,
    height: f32,
    spacers: [f32; 2],
}

#[derive(PartialEq)]
struct Stamp {
    revision: u64,
    at_table: bool,
    turn: Option<u32>,
    invite: bool,
    offer: bool,
    filter: String,
    folds: BTreeMap<order::Section, bool>,
    minute: u64,
}

fn height(lines: &[Line]) -> f32 {
    lines.iter().map(|l| z(l.height())).sum()
}

/// At the top, show new requests. At the foot, follow the last row.
/// In between keep the centre row at its former screen coordinate.
fn anchored(old: &[Line], next: &[Line], scroll: f32, viewport: f32, before: f32) -> f32 {
    if scroll <= 0.5 || viewport <= 0. || old.is_empty() {
        return 0.;
    }
    let end = (height(next) - viewport).max(0.);
    if scroll + before >= height(old) - 0.5 {
        return end;
    }
    let middle = scroll + before / 2.;
    let mut at = 0.;
    let mut positions = BTreeMap::new();
    for line in next {
        positions.insert(line.key(), at);
        at += z(line.height());
    }
    let mut nearest = (f32::INFINITY, scroll);
    at = 0.;
    for line in old {
        let extent = z(line.height());
        let delta = (middle - at - extent / 2.).abs();
        if delta < nearest.0
            && let Some(y) = positions.get(&line.key())
        {
            nearest = (delta, scroll + (y - at));
        }
        at += extent;
    }
    nearest.1.clamp(0., end)
}

fn hold_order(old: &[Line], lines: &mut [Line]) {
    let order: BTreeMap<_, _> = old.iter().enumerate().map(|(i, l)| (l.key(), i)).collect();
    let mut retained: Vec<_> = lines
        .iter()
        .filter(|l| order.contains_key(&l.key()))
        .cloned()
        .collect();
    retained.sort_by_key(|l| order[&l.key()]);
    let mut items = retained.into_iter();
    for l in lines {
        if order.contains_key(&l.key()) {
            *l = items.next().expect("surviving key");
        }
    }
}

fn walk(ui: &mut ChatUi, lines: &[Line], scroll: f32, viewport: f32) -> f32 {
    if ui.contacts.step == 0 {
        return scroll;
    }
    let step = std::mem::take(&mut ui.contacts.step);
    let mut at = 0.;
    let mut stops = Vec::new();
    for line in lines {
        if let Line::Row(c) = line
            && let Some(action) = &c.open
        {
            stops.push((c.key.clone(), action.clone(), at));
        }
        at += z(line.height());
    }
    if stops.is_empty() {
        return scroll;
    }
    let old = stops
        .iter()
        .position(|(key, ..)| ui.contacts.cursor.as_ref().is_some_and(|(k, _)| k == key));
    let last = stops.len() - 1;
    let index = if step > 0 {
        old.map_or(0, |i| (i + 1).min(last))
    } else {
        old.map_or(last, |i| i.saturating_sub(1))
    };
    let (key, action, y) = &stops[index];
    ui.contacts.cursor = Some((key.clone(), action.clone()));
    scroll.min(*y).max(y + z(ROW_PITCH) - viewport).max(0.)
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn sync_drawer(
    mut commands: Commands,
    host: Res<SocialHost>,
    mut ui: ResMut<ChatUi>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    phase: Option<Res<State<crate::DuelPhase>>>,
    duel: Option<Res<crate::Duel>>,
    roots: Query<Entity, With<Drawer>>,
    mut scrolls: Query<
        (&mut ScrollPosition, &ComputedNode, &RelativeCursorPosition),
        With<DrawerList>,
    >,
    mut mounted: Local<Option<Mounted>>,
    (base, scale): (Res<zoom::Zoom>, Option<Res<UiScale>>),
    shell: Option<Res<zoom::Shell>>,
    lobby: Option<Res<crate::LobbyState>>,
    time: Option<Res<Time>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
) {
    let Some(machine) = host.machine() else {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        *mounted = None;
        return;
    };
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let shell = shell.as_deref().copied().unwrap_or_default();
    let mut zoom = *base;
    if zoom.1.sheet
        && let Some(scale) = scale
    {
        zoom.0 *= crate::hud::scale::PHONE_UNIT / scale.0;
    }
    let _scope = zoom::Scope::new(zoom);
    let _kit = shell.scope(lang);
    let width = drawer_width(zoom, shell.0.frame == crate::shellkit::Frame::Phone);
    let at_table = phase.is_some_and(|p| *p.get() != crate::DuelPhase::Closed);
    let me = machine.me();
    let identity = (me.handle.clone(), me.guest, lang, zoom);
    if mounted
        .as_ref()
        .is_none_or(|m| m.identity != identity || !roots.contains(m.frame.root))
    {
        for e in &roots {
            commands.entity(e).try_despawn();
        }
        *mounted = Some(Mounted {
            frame: frame::mount(&mut commands, &fonts, lang, machine, width),
            identity,
            list: default(),
            presence: default(),
            lines: Vec::new(),
            stamp: None,
            chunk: 0,
            idle: 0.,
            over: None,
            waiting: false,
            height: 0.,
            spacers: [0.; 2],
        });
    }
    let m = mounted.as_mut().expect("mounted drawer");
    let now = time.as_ref().map_or(0., |t| t.elapsed_secs_f64());
    let invite = invites_here(lobby.as_deref(), at_table);
    m.frame.patch(&mut commands, &fonts, machine, &ui, invite);
    let (scroll, viewport, over) =
        scrolls
            .get(m.frame.list)
            .map_or((0., 0., None), |(s, n, at)| {
                (
                    s.y,
                    n.size().y * n.inverse_scale_factor(),
                    at.normalized.filter(|_| ui.drawer && at.cursor_over()),
                )
            });
    if (!ui.typing || ui.field != Field::Find || !ui.drawer) && ui.contacts.cursor.is_some() {
        ui.contacts.cursor = None;
    }
    let cursor = ui.contacts.cursor.is_some();
    if over != m.over || ui.contacts.step != 0 {
        m.over = over;
        m.idle = now + 2.;
    }
    let hold = (cursor || over.is_some()) && now < m.idle;
    let turn = duel
        .as_ref()
        .and_then(|d| d.view.as_ref())
        .map(|view| view.turn);
    let stamp = Stamp {
        turn,
        revision: machine.revision(),
        at_table,
        invite,
        offer: machine.has_a_chair_to_offer(),
        filter: ui.find.text().trim().to_owned(),
        folds: ui.contacts.folds.clone(),
        minute: crate::social::now_ms() / 60000,
    };
    let view = View {
        machine,
        lobby: lobby.as_deref(),
        table: at_table,
        turn,
        lang,
        now,
    };
    let changed_filter = m.stamp.as_ref().is_some_and(|s| s.filter != stamp.filter);
    let dirty = m.stamp.as_ref() != Some(&stamp)
        || m.presence.due(now)
        || (m.waiting && !hold)
        || lobby.as_ref().is_some_and(DetectChanges::is_changed)
            && m.lines.iter().any(|line| {
                let Line::Row(c) = line else { return false };
                if c.status.is_none() || c.status == Some(Shown::Offline) {
                    return false;
                }
                let old = match &c.actions[1] {
                    Some(order::Action(_, _, DrawerPress::Visit(visit))) => Some(visit),
                    _ => None,
                };
                Visit::offered(machine, &c.key, lobby.as_deref(), at_table).as_ref() != old
                    || machine.contacts().friend(&c.key).is_some_and(|friend| {
                        let p = &friend.presence;
                        matches!(p.place, Some(Place::Playing { game: Some(_), .. }))
                            && c.detail != view.activity(p.status, p.place.as_ref(), &c.key)
                    })
            });
    let pitch = z(ROW_PITCH);
    if !dirty
        && ui.contacts.step == 0
        && window_chunk(scroll, pitch) == m.chunk
        && (m.height - viewport).abs() < 0.5
    {
        return;
    }
    let initial = m.stamp.is_none();
    let animate =
        !initial && ui.drawer && time.is_some() && !prefs.is_some_and(|p| p.all().reduce_motion);
    let mut top = scroll;
    let mut changed = false;
    if dirty {
        let mut lines = view.lines(&stamp.filter, &stamp.folds, &mut m.presence);
        m.waiting = hold && !changed_filter && lines != m.lines;
        if m.waiting {
            hold_order(&m.lines, &mut lines);
        } else if m.presence.uncertain() {
            // The machine puts a lost friend at the end of the online
            // rows. Hold only who is here during the eight seconds.
            for section in [order::Section::Table, order::Section::Online] {
                let Some(i) = lines
                    .iter()
                    .position(|l| matches!(l, Line::Heading(s, _, false) if *s == section))
                else {
                    continue;
                };
                let here = &mut lines[i + 1..];
                let end = here
                    .iter()
                    .take_while(|l| matches!(l, Line::Row(_)))
                    .count();
                hold_order(&m.lines, &mut here[..end]);
            }
        }
        if changed_filter
            || ui.contacts.cursor.as_ref().is_some_and(|(key, press)| {
                !lines.iter().any(
                |l| matches!(l, Line::Row(c) if c.key == *key && c.open.as_ref() == Some(press)),
            )
            })
        {
            ui.contacts.cursor = None;
        }
        m.stamp = Some(stamp);
        if lines != m.lines {
            top = if changed_filter {
                0.
            } else {
                anchored(&m.lines, &lines, scroll, viewport, m.height)
            };
            m.lines = lines;
            changed = true;
        }
    }
    if !changed && (m.height - viewport).abs() >= 0.5 {
        top = anchored(&m.lines, &m.lines, scroll, viewport, m.height);
    }
    m.height = viewport;
    if ui.contacts.step != 0 {
        top = walk(&mut ui, &m.lines, top, viewport);
    }
    if (top - scroll).abs() > 0.01
        && let Ok((mut s, _, _)) = scrolls.get_mut(m.frame.list)
    {
        s.y = top;
    }
    let chunk = window_chunk(top, pitch);
    if !changed && chunk == m.chunk {
        return;
    }
    m.chunk = chunk;
    let range = row_window(m.lines.len(), chunk, 0);
    let heights: Vec<_> = m.lines.iter().map(|l| z(l.height())).collect();
    let gaps = spacers(&heights, range.clone());
    for (i, &height) in gaps.iter().enumerate() {
        if (height - m.spacers[i]).abs() > 0.01 {
            commands
                .entity(m.frame.spacers[i])
                .entry::<Node>()
                .and_modify(move |mut n| n.height = px(height));
        }
    }
    m.spacers = gaps;
    let mut y = gaps[0];
    let entries = m.lines[range].iter().map(|l| {
        let at = y;
        y += z(l.height());
        (l.key(), (l, at))
    });
    keyed::sync(
        &mut commands,
        m.frame.stack,
        &mut m.list,
        entries,
        |c, (l, at)| {
            let (root, row) = line::spawn(c, &fonts, lang, me.guest, invite, l, *at);
            c.entity(root).insert(line::Shift::default());
            if animate && changed {
                fade::appear(c, root, 0.18);
            }
            (root, row)
        },
        |c, root, painted, (l, at)| {
            let old = painted.top - scroll;
            let new = at - top;
            if animate && changed && (old - new).abs() > 0.1 {
                line::move_to(c, root, old, new);
            }
            painted.top = *at;
            line::patch(c, root, &fonts, lang, painted, l);
        },
        |c, root, _| {
            if animate && changed {
                c.entity(root).remove::<(line::Shift, line::Tools)>();
                c.entity(m.frame.list).add_child(root);
                fade::leave(c, root, 0.18);
            } else {
                c.entity(root).try_despawn();
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    fn headings() -> Vec<Line> {
        [
            order::Section::Requests,
            order::Section::Online,
            order::Section::Offline,
            order::Section::Groups,
            order::Section::Recent,
            order::Section::Blocked,
        ]
        .into_iter()
        .map(|s| Line::Heading(s, 1, false))
        .collect()
    }
    #[test]
    fn an_insert_above_the_centre_keeps_it_and_the_foot() {
        let new = headings();
        let old = &new[1..];
        assert_eq!(anchored(old, &new, 40., 80., 80.), 72.);
        assert_eq!(anchored(old, &new, 80., 80., 80.), 112.);
        assert_eq!(anchored(old, &new, 80., 60., 80.), 132.);
        assert_eq!(anchored(old, &new, 0., 80., 80.), 0.);
    }
    #[test]
    fn moving_the_pointer_keeps_the_order_but_changes_the_words() {
        let old = headings();
        let mut next = old.clone();
        next.reverse();
        next[0] = Line::Heading(order::Section::Blocked, 4, true);
        hold_order(&old, &mut next);
        assert!(matches!(
            next.last(),
            Some(Line::Heading(order::Section::Blocked, 4, true))
        ));
    }
}
