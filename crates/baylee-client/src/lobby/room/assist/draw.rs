//! The assistant's card: the lines of a proposal with the seats before and
//! after, the presses under way, and what came of them.

#[allow(clippy::wildcard_imports)]
use super::*;
use super::{run::Why, words};
use crate::lobby::parts;
use baylee_client_core::roomplan::{Group, Kind, Line, State as Standing, What};

fn press(what: Press) -> crate::lobby::Press {
    crate::lobby::Press::Room(RoomPress::Assist(what))
}

/// The host's words, their examples, and the proposal they led to.
pub(in crate::lobby::room) fn panel(
    c: &mut Commands,
    panel: Entity,
    state: &LobbyState,
    kit: Kit,
    m: Metrics,
) {
    let lang = kit.lang();
    let ui = &state.room_steps;
    match &ui.stage {
        Stage::Idle => {
            let hint = parts::line(
                c,
                kit,
                Phrase::RoomStepsHint.text(lang),
                kit.m.body,
                tokens::MUTED,
            );
            c.entity(panel).add_child(hint);
        }
        Stage::Review(proposal) => review(c, panel, state, kit, proposal),
        Stage::Refused(_) => {
            let said = parts::line(
                c,
                kit,
                Phrase::RoomStepsRefused.text(lang),
                kit.m.body,
                tokens::INK,
            );
            c.entity(panel).add_child(said);
        }
        Stage::Running(run) => {
            running(c, panel, kit, run, &state.room_steps.facts);
            return;
        }
        Stage::Done(done) => finished(c, panel, state, kit, done),
    }
    if !matches!(ui.stage, Stage::Review(_)) {
        chips(c, panel, state, kit);
    }
    presets::prompt(c, panel, state, kit, m);
    if let Some(problem) = state.starts.problem {
        let words = match problem {
            Phrase::RoomStepsPassword => problem.fill(lang, &[Phrase::SheetEditRules.text(lang)]),
            other => other.text(lang).to_owned(),
        };
        let note = parts::line(c, kit, &words, kit.m.small, tokens::GOLD);
        c.entity(panel).add_child(note);
    }
}

/// What the prompt's empty box says.
pub(in crate::lobby::room) fn hint(state: &LobbyState) -> Phrase {
    match state.room_steps.stage {
        Stage::Review(_) | Stage::Refused(_) => Phrase::RoomStepsMore,
        _ => Phrase::RoomStepsPrompt,
    }
}

fn chips(c: &mut Commands, panel: Entity, state: &LobbyState, kit: Kit) {
    let lang = kit.lang();
    let row = parts::row(c, kit, true);
    for (at, (word, says, _)) in examples(state).into_iter().enumerate() {
        let Ok(i) = u8::try_from(at) else { break };
        let chip = controls::chip(
            c,
            kit,
            word.text(lang),
            false,
            None,
            false,
            press(Press::Example(i)),
        );
        controls::attach_tooltip(c, chip, kit, says.text(lang));
        orders::item(c, chip, &orders::ROOM, "start-options", at);
        c.entity(row).add_child(chip);
    }
    c.entity(panel).add_child(row);
}

/// A column with a gap.
fn column(c: &mut Commands, kit: Kit, gap: f32) -> Entity {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: kit.m.px(gap),
            min_width: px(0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .id()
}

fn title(c: &mut Commands, card: Entity, kit: Kit, prompts: &[String]) {
    let head = parts::caption(c, kit, Phrase::RoomStepsTitle.text(kit.lang()));
    c.entity(card).add_child(head);
    if let Some(said) = prompts.last() {
        let said = parts::line(
            c,
            kit,
            &format!("“{}”", crate::lobby::decks::shortened(said, 160)),
            kit.m.body,
            tokens::INK,
        );
        c.entity(card).add_child(said);
    }
}

fn review(c: &mut Commands, panel: Entity, state: &LobbyState, kit: Kit, proposal: &Proposal) {
    let lang = kit.lang();
    let card = super::super::panel(c, panel, kit, tokens::ACCENT);
    title(c, card, kit, proposal.prompts());
    if state.room_steps.changed {
        let note = parts::line(
            c,
            kit,
            Phrase::RoomStepsChanged.text(lang),
            kit.m.small,
            tokens::GOLD,
        );
        c.entity(card).add_child(note);
    }
    for piece in proposal.unsure() {
        let note = Phrase::RoomStepsUnsure.fill(lang, &[piece]);
        let note = parts::line(c, kit, &note, kit.m.small, tokens::GOLD);
        c.entity(card).add_child(note);
    }
    if seats_differ(proposal.base(), proposal.after()) {
        pictures(c, card, kit, proposal);
    }
    let mut group: Option<(Group, Entity)> = None;
    for (at, line) in proposal.lines.iter().enumerate() {
        let list = match group {
            Some((of, list)) if of == line.group() => list,
            _ => {
                let list = column(c, kit, 4.);
                if matches!(line.group(), Group::Host | Group::Leaves) {
                    set_apart(c, kit, list);
                }
                let name = parts::caption(c, kit, group_name(line.group()).text(lang));
                c.entity(list).add_child(name);
                c.entity(card).add_child(list);
                group = Some((line.group(), list));
                list
            }
        };
        let row = line_row(c, kit, proposal, at, line);
        c.entity(list).add_child(row);
    }
    let count = proposal.lines.iter().filter(|line| line.counts()).count();
    let hold = hold(state);
    let actions = parts::row(c, kit, true);
    let accept = controls::button_with_icon(
        c,
        kit,
        crate::hud::glyph::CHECK,
        &Phrase::RoomStepsAccept.fill_count(lang, count, &[&count.to_string()]),
        controls::Weight::Primary,
        hold.map_or(Live::Yes, |why| Live::No(why.text(lang))),
        None,
        press(Press::Accept),
    );
    let refuse = controls::button(
        c,
        kit,
        Phrase::RoomStepsRefuse.text(lang),
        controls::Weight::Secondary,
        Live::Yes,
        None,
        press(Press::Refuse),
    );
    orders::item(c, accept, &orders::ROOM, "assist-decide", 0);
    orders::item(c, refuse, &orders::ROOM, "assist-decide", 1);
    c.entity(actions).add_children(&[accept, refuse]);
    c.entity(card).add_child(actions);
    if let Some(why) = hold {
        let note = parts::line(c, kit, why.text(lang), kit.m.small, tokens::MUTED);
        c.entity(card).add_child(note);
    }
}

/// What takes the room out of the host's hands, or a player out of the room,
/// has an edge of its own.
fn set_apart(c: &mut Commands, kit: Kit, list: Entity) {
    c.entity(list)
        .insert((
            BackgroundColor(tokens::GOLD.with_alpha(0.08)),
            BorderColor::all(tokens::GOLD.with_alpha(0.75)),
        ))
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.padding = UiRect::axes(kit.m.px(12.), kit.m.px(8.));
            node.border = UiRect::all(px_fixed(1.));
            node.border_radius = BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL));
        });
}

const fn group_name(group: Group) -> Phrase {
    match group {
        Group::Leaves => Phrase::RoomStepsGroupLeaves,
        Group::Seats => Phrase::RoomStepsGroupSeats,
        Group::Players => Phrase::RoomStepsGroupPlayers,
        Group::Rules => Phrase::RoomStepsGroupRules,
        Group::Room => Phrase::RoomStepsGroupRoom,
        Group::Host => Phrase::RoomStepsGroupHost,
    }
}

/// One change: what it is and under it who moves where or why it cannot be,
/// and at the end of the row whether the host wants it.
fn line_row(c: &mut Commands, kit: Kit, proposal: &Proposal, at: usize, line: &Line) -> Entity {
    let lang = kit.lang();
    let base = proposal.base();
    let row = c
        .spawn((
            Node {
                width: percent(100),
                min_height: px_fixed(kit.m.hit.max(kit.m.control)),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = column(c, kit, 1.);
    c.entity(words).entry::<Node>().and_modify(|mut node| {
        node.flex_grow = 1.;
        node.flex_basis = px(0);
    });
    let ink = if line.counts() {
        tokens::INK
    } else {
        tokens::MUTED
    };
    let said = words::line(lang, base, &line.what);
    let note = match &line.what {
        What::Host { who } => {
            let name = words::full_name(lang, base, *who);
            Some(Phrase::RoomStepsHostNote.fill(lang, &[&name]))
        }
        What::Remove { player, .. } => Some(Phrase::RoomStepsRemoveNote.fill(lang, &[player])),
        _ => None,
    };
    if let Some(note) = note.filter(|_| line.counts()) {
        let warning = parts::WARNING;
        let text = parts::marked_line(c, kit, warning, &said, kit.m.body, tokens::GOLD);
        let note = parts::line(c, kit, &note, kit.m.small, tokens::INK);
        c.entity(words).add_children(&[text, note]);
    } else {
        let text = parts::line(c, kit, &said, kit.m.body, ink);
        c.entity(words).add_child(text);
    }
    if line.counts() && matches!(line.what, What::Seats(_) | What::Spread) {
        for (seat, from, to) in proposal.moves() {
            let after = proposal.after();
            let text = Phrase::RoomStepsChange.fill(
                lang,
                &[
                    &Phrase::RoomStepsSeat.fill(lang, &[&(seat + 1).to_string()]),
                    &named(lang, base, from),
                    &named(lang, after, to),
                ],
            );
            let text = parts::line(c, kit, &text, kit.m.small, tokens::MUTED);
            c.entity(words).add_child(text);
        }
    }
    // What the words asked for and the room has not says so in its own line.
    if let Standing::No(why) = &line.state
        && !matches!(line.what, What::Cannot(_))
    {
        let why = parts::line(c, kit, &words::reason(lang, why), kit.m.small, tokens::GOLD);
        c.entity(words).add_child(why);
    }
    c.entity(row).add_child(words);
    if line.news {
        let badge = parts::badge(c, kit, Phrase::RoomStepsNews.text(lang), tokens::GOLD);
        c.entity(row).add_child(badge);
    } else if line.counts() && line.for_good() {
        let badge = parts::badge(c, kit, Phrase::RoomStepsForGood.text(lang), tokens::GOLD);
        c.entity(row).add_child(badge);
    }
    match line.state {
        Standing::Can => {
            let i = u8::try_from(at).unwrap_or(u8::MAX);
            let toggle = controls::toggle(c, kit, line.on, press(Press::Line(i)));
            orders::item(c, toggle, &orders::ROOM, "assist-lines", at);
            c.entity(row).add_child(toggle);
        }
        Standing::Already => {
            let so = parts::badge(c, kit, Phrase::RoomStepsAlready.text(lang), tokens::MUTED);
            c.entity(row).add_child(so);
        }
        Standing::No(_) => {}
    }
    row
}

/// Who `who` is on whatever chair they have in `table`.
fn named(lang: Lang, table: &Table, who: u8) -> String {
    table
        .seat_of(who)
        .map_or_else(String::new, |at| words::occupant(lang, table, at))
}

fn seats_differ(now: &Table, then: &Table) -> bool {
    now.chairs.len() != then.chairs.len()
        || now
            .chairs
            .iter()
            .zip(&then.chairs)
            .any(|(a, b)| a.who != b.who || a.team != b.team || a.kind != b.kind)
}

/// The seats now and afterwards, side by side where there is room.
fn pictures(c: &mut Commands, card: Entity, kit: Kit, proposal: &Proposal) {
    let both = c
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: kit.m.px(18.),
                row_gap: kit.m.px(12.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let (now, then) = (proposal.base(), proposal.after());
    let changed = |at: usize| match (now.chairs.get(at), then.chairs.get(at)) {
        (Some(a), Some(b)) => a.who != b.who || a.team != b.team || a.kind != b.kind,
        _ => true,
    };
    let before = picture(c, kit, now, Phrase::RoomStepsNow, &|_| false);
    let after = picture(c, kit, then, Phrase::RoomStepsThen, &changed);
    c.entity(both).add_children(&[before, after]);
    c.entity(card).add_child(both);
}

/// How many chairs stand at the bottom, the left, the top and the right of
/// a table of so many.
const fn sides(chairs: usize) -> [usize; 4] {
    match chairs {
        0 | 1 => [chairs, 0, 0, 0],
        2 => [1, 0, 1, 0],
        3 => [1, 1, 0, 1],
        4 => [1, 1, 1, 1],
        5 => [1, 1, 2, 1],
        6 => [2, 1, 2, 1],
        7 => [2, 1, 3, 1],
        _ => [3, 1, 3, 1],
    }
}

/// The table from above, the first seat at the bottom and the others in
/// turn order from there, clockwise.
fn picture(
    c: &mut Commands,
    kit: Kit,
    table: &Table,
    name: Phrase,
    marked: &dyn Fn(usize) -> bool,
) -> Entity {
    let lang = kit.lang();
    let whole = column(c, kit, 6.);
    c.entity(whole).entry::<Node>().and_modify(|mut node| {
        node.flex_grow = 1.;
        node.flex_basis = px(250);
        node.max_width = px(420);
        node.align_items = AlignItems::Center;
    });
    let caption = parts::caption(c, kit, name.text(lang));
    c.entity(whole).add_child(caption);
    let [bottom, left, top, right] = sides(table.chairs.len());
    let seats: Vec<usize> = (0..table.chairs.len()).collect();
    let band = |c: &mut Commands, seats: &[usize]| {
        let row = parts::row(c, kit, false);
        c.entity(row).entry::<Node>().and_modify(|mut node| {
            node.justify_content = JustifyContent::Center;
            node.width = percent(100);
        });
        for &at in seats {
            let pill = pill(c, kit, table, at, marked(at));
            c.entity(row).add_child(pill);
        }
        row
    };
    let mut near: Vec<usize> = seats[..bottom].to_vec();
    near.reverse();
    let far = &seats[bottom + left..bottom + left + top];
    let row = band(c, far);
    c.entity(whole).add_child(row);
    let middle = parts::row(c, kit, false);
    c.entity(middle).entry::<Node>().and_modify(|mut node| {
        node.width = percent(100);
        node.justify_content = JustifyContent::Center;
    });
    for &at in &seats[bottom..bottom + left] {
        let pill = pill(c, kit, table, at, marked(at));
        c.entity(middle).add_child(pill);
    }
    let felt = c
        .spawn((
            Node {
                flex_grow: 1.,
                min_width: px(24),
                height: kit.m.px(34.),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(tokens::PRIMARY.with_alpha(0.55)),
            BorderColor::all(tokens::PRIMARY_EDGE.with_alpha(0.5)),
            Pickable::IGNORE,
        ))
        .id();
    c.entity(middle).add_child(felt);
    for &at in &seats[bottom + left + top..bottom + left + top + right] {
        let pill = pill(c, kit, table, at, marked(at));
        c.entity(middle).add_child(pill);
    }
    let row = band(c, &near);
    c.entity(whole).add_children(&[middle, row]);
    whole
}

/// One seat: its number and who sits there, in their team's colour; ringed
/// where it is another afterwards.
fn pill(c: &mut Commands, kit: Kit, table: &Table, at: usize, marked: bool) -> Entity {
    let seat = u8::try_from(at).unwrap_or(u8::MAX);
    let chair = table.chair(seat);
    let tint = teams::tint(chair.map_or(0, |chair| chair.team));
    let empty = chair.is_none_or(|chair| chair.kind == Kind::Nobody);
    let name = words::occupant(kit.lang(), table, seat);
    let text = format!(
        "{}  {}",
        at + 1,
        super::super::seat::display_name(&name, 11)
    );
    let face = c
        .spawn((
            Role::Tag,
            Node {
                width: kit.m.px(96.),
                min_width: px(0),
                flex_shrink: 1.,
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(kit.m.px(6.), kit.m.px(4.)),
                border: UiRect::all(px_fixed(if marked { 2. } else { 1. })),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(tint.with_alpha(if marked { 0.24 } else { 0.10 })),
            BorderColor::all(tint.with_alpha(if marked { 0.95 } else { 0.45 })),
            Pickable::IGNORE,
        ))
        .id();
    let ink = if empty { tokens::MUTED } else { tokens::INK };
    let words = controls::label(c, kit, &text, kit.m.small, ink);
    c.entity(face).add_child(words);
    face
}

fn running(c: &mut Commands, panel: Entity, kit: Kit, run: &Run, names: &Facts) {
    let lang = kit.lang();
    let card = super::super::panel(c, panel, kit, tokens::ACCENT);
    let (done, count) = run.count();
    // The step under way, not the last one made.
    let step = (done + 1).min(count);
    let said = parts::line(
        c,
        kit,
        &Phrase::RoomStepsRunning.fill(lang, &[&step.to_string(), &count.to_string()]),
        kit.m.body,
        tokens::INK,
    );
    #[allow(clippy::cast_precision_loss)] // two dozen presses
    let share = done as f32 / count.max(1) as f32;
    let bar = parts::meter(c, kit, share, percent(100), tokens::ACCENT);
    c.entity(card).add_children(&[said, bar]);
    if let Some((step, table)) = run.present() {
        let now = parts::line(
            c,
            kit,
            &words::press(lang, table, step, names),
            kit.m.small,
            tokens::MUTED,
        );
        c.entity(card).add_child(now);
    }
    let actions = parts::row(c, kit, true);
    let stop = controls::button(
        c,
        kit,
        Phrase::RoomStepsStop.text(lang),
        controls::Weight::Secondary,
        if run.stopping() {
            Live::No(Phrase::RoomStepsStopping.text(lang))
        } else {
            Live::Yes
        },
        None,
        press(Press::Stop),
    );
    orders::item(c, stop, &orders::ROOM, "assist-decide", 0);
    c.entity(actions).add_child(stop);
    c.entity(card).add_child(actions);
}

fn finished(c: &mut Commands, panel: Entity, state: &LobbyState, kit: Kit, done: &Done) {
    let lang = kit.lang();
    let card = super::super::panel(
        c,
        panel,
        kit,
        if done.stopped.is_some() {
            tokens::GOLD
        } else {
            tokens::ACCENT
        },
    );
    let say = |c: &mut Commands, words: &str, size: f32, ink: Color| {
        let line = parts::line(c, kit, words, size, ink);
        c.entity(card).add_child(line);
    };
    let (made, of) = (done.made.to_string(), done.of.to_string());
    match (&done.stopped, &done.undone) {
        (Some((step, why)), _) => {
            let head = Phrase::RoomStepsStopped.fill(lang, &[&made, &of]);
            say(c, &head, kit.m.body, tokens::INK);
            if let Some(step) = step {
                let what = words::press(lang, &done.here, step, &state.room_steps.facts);
                let head = if why.open() {
                    Phrase::RoomStepsOpen
                } else {
                    Phrase::RoomStepsStoppedAt
                };
                let what = head.fill(lang, &[&what]);
                say(c, &what, kit.m.small, tokens::MUTED);
            }
            let why = match why {
                Why::Refused(said) if !said.is_empty() => said,
                Why::Refused(_) => Phrase::RoomStepsStopRefused.text(lang),
                Why::Lost => Phrase::RoomStepsStopLost.text(lang),
                Why::Unseen => Phrase::RoomStepsStopUnseen.text(lang),
                Why::Draft => Phrase::RoomStepsDraft.text(lang),
                Why::Changed => Phrase::RoomStepsStopChanged.text(lang),
                Why::Host => Phrase::RoomStepsStopHost.text(lang),
            };
            say(c, why, kit.m.small, tokens::GOLD);
        }
        (None, Some(stay)) if stay.is_empty() => {
            say(
                c,
                Phrase::RoomStepsUndone.text(lang),
                kit.m.body,
                tokens::INK,
            );
        }
        (None, Some(stay)) => {
            say(
                c,
                Phrase::RoomStepsUndonePart.text(lang),
                kit.m.body,
                tokens::INK,
            );
            for what in stay {
                say(c, words::stay(*what).text(lang), kit.m.small, tokens::MUTED);
            }
        }
        (None, None) => {
            let lines = done.lines;
            let head = Phrase::RoomStepsDone.fill_count(lang, lines, &[&lines.to_string()]);
            say(c, &head, kit.m.body, tokens::INK);
        }
    }
    let actions = parts::row(c, kit, true);
    let mut at = 0;
    if done.can_go_back(state) {
        let undo = controls::button(
            c,
            kit,
            Phrase::AssistUndo.text(lang),
            controls::Weight::Secondary,
            if state.lobby.busy() {
                Live::No(Phrase::VeilTalking.text(lang))
            } else {
                Live::Yes
            },
            None,
            press(Press::Undo),
        );
        orders::item(c, undo, &orders::ROOM, "assist-decide", at);
        c.entity(actions).add_child(undo);
        at += 1;
    }
    let away = controls::button(
        c,
        kit,
        Phrase::ConfirmOk.text(lang),
        controls::Weight::Ghost,
        Live::Yes,
        None,
        press(Press::Away),
    );
    orders::item(c, away, &orders::ROOM, "assist-decide", at);
    c.entity(actions).add_child(away);
    c.entity(card).add_child(actions);
}
