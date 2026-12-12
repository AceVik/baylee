//! Recipient chips, locally available presets and the Central assistant.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::{assistant::draw, parts};
use std::fmt::Write as _;

fn press(a: Action) -> Press {
    Press::Room(RoomPress::Preset(a))
}

fn row(commands: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    let line = parts::row(commands, kit, true);
    commands.entity(parent).add_child(line);
    line
}

fn label(commands: &mut Commands, parent: Entity, kit: Kit, phrase: Phrase) {
    let caption = parts::caption(commands, kit, phrase.text(kit.lang()));
    commands.entity(parent).add_child(caption);
}

#[allow(clippy::too_many_lines)] // keep the shared tab order in visual order
pub(in crate::lobby::room) fn editor(
    commands: &mut Commands,
    parent: Entity,
    state: &LobbyState,
    kit: Kit,
    m: Metrics,
    game: &GameSummary,
) {
    let ui = &state.starts;
    let lang = kit.lang();
    let panel = super::super::panel(commands, parent, kit, tokens::GOLD);
    let mut at = 0;
    let mut chip = |commands: &mut Commands, line: Entity, text: &str, on: bool, a: Action| {
        let e = match a {
            Action::Team(t) => {
                controls::category_chip(commands, kit, text, on, teams::tint(t), press(a))
            }
            _ => controls::chip(commands, kit, text, on, None, false, press(a)),
        };
        orders::item(commands, e, &orders::ROOM, "start-options", at);
        at += 1;
        commands.entity(line).add_child(e);
    };
    let picks = row(commands, panel, kit);
    label(commands, picks, kit, Phrase::StartTargets);
    let all = everyone(game.seats.len());
    chip(
        commands,
        picks,
        Phrase::StartAll.text(lang),
        ui.mask == all,
        Action::All,
    );
    for seat in &game.seats {
        let Ok(i @ 0..=7) = u8::try_from(seat.seat) else {
            continue;
        };
        chip(
            commands,
            picks,
            &format!("P{}", i + 1),
            ui.mask != all && ui.mask & (1 << i) != 0,
            Action::Target(i),
        );
    }
    for t in 1..=8 {
        let members = game
            .seats
            .iter()
            .filter(|s| s.seat < 8 && s.team == Some(t))
            .fold(0u8, |bits, s| bits | (1 << s.seat));
        if members != 0 {
            chip(
                commands,
                picks,
                &Phrase::SeatSide.fill(lang, &[&t.to_string()]),
                ui.mask == members,
                Action::Team(t),
            );
        }
    }
    let gap = parts::grow(commands);
    let close = parts::icon_button(commands, kit, '\u{f00d}', press(Action::Close));
    orders::item(commands, close, &orders::ROOM, "start-actions", 15);
    commands.entity(picks).add_children(&[gap, close]);
    let quick = row(commands, panel, kit);
    label(commands, quick, kit, Phrase::StartQuick);
    for n in [20, 30, 40] {
        chip(
            commands,
            quick,
            &Phrase::RulesLife.fill(lang, &[&n.to_string()]),
            false,
            Action::Life(n),
        );
    }
    chip(
        commands,
        quick,
        Phrase::StartLands.text(lang),
        false,
        Action::Lands,
    );
    chip(
        commands,
        quick,
        Phrase::StartReset.text(lang),
        false,
        Action::Reset,
    );
    if let Some(d) = state.lobby.room_draft() {
        let mut copy = None;
        for (i, s) in d.setup.seats.iter().take(8).enumerate() {
            if s.life.is_none() && s.permanents.is_empty() {
                continue;
            }
            let source = *copy.get_or_insert_with(|| {
                let r = row(commands, panel, kit);
                label(commands, r, kit, Phrase::StartCopy);
                r
            });
            chip(
                commands,
                source,
                &format!("P{}", i + 1),
                false,
                Action::Copy(u8::try_from(i).unwrap_or_default()),
            );
        }
    }
    let modes = row(commands, panel, kit);
    let wand = parts::glyph_line(
        commands,
        kit,
        crate::hud::glyph::ASSIST,
        Phrase::StartAssistant.text(lang),
        tokens::GOLD,
    );
    commands.entity(modes).add_child(wand);
    for (mode, word) in [
        (Mode::Rules, Phrase::StartValues),
        (Mode::Cards, Phrase::StartList),
        (Mode::Find, Phrase::StartFind),
    ] {
        chip(
            commands,
            modes,
            word.text(lang),
            ui.mode == mode,
            Action::Mode(mode),
        );
    }
    prompt(commands, panel, state, kit, m);
    if let Some(problem) = ui.problem {
        let note = parts::line(commands, kit, problem.text(lang), kit.m.small, tokens::GOLD);
        commands.entity(panel).add_child(note);
    }
    if !ui.found.is_empty() {
        let found = row(commands, panel, kit);
        for (i, (_, name)) in ui.found.iter().enumerate() {
            chip(commands, found, name, false, Action::Find(i));
        }
    }
    review(commands, panel, state, kit);
}

fn prompt(commands: &mut Commands, panel: Entity, state: &LobbyState, kit: Kit, m: Metrics) {
    let lang = kit.lang();
    let mode = state.starts.mode;
    let task = mode.task();
    let assist = &state.assist;
    let running = pending(state);
    let hint = match mode {
        Mode::Rules => Phrase::StartExample,
        Mode::Cards => Phrase::StartCardsExample,
        Mode::Find => Phrase::StartFindExample,
    };
    let buffer = state.lobby.buffer(Field::RoomAssist);
    let edit = text_field(
        commands,
        kit.fonts,
        m,
        "",
        &FieldLook {
            buffer,
            focused: state.lobby.focus() == Field::RoomAssist && !state.lobby.caret_parked(),
            mask: None,
            press: Press::Shared(SharedPress::Focus(Field::RoomAssist)),
            lead: Some(crate::hud::glyph::ASSIST),
            hint: Some(hint.text(lang)),
            tail: None,
        },
    );
    let line = parts::row(commands, kit, true);
    commands.entity(edit).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.;
        n.flex_basis = px(0);
        n.min_width = px(160);
    });
    orders::field(commands, edit, &orders::ROOM, "start-prompt");
    let off = assist.off(task);
    let (word, action, live) = if running {
        (Phrase::AssistCancel, Action::Cancel, Live::Yes)
    } else {
        (
            Phrase::StartAsk,
            Action::Send,
            if let Some(why) = off {
                Live::No(why.text(lang))
            } else if buffer.text().trim().is_empty() {
                Live::No(hint.text(lang))
            } else {
                Live::Yes
            },
        )
    };
    let send = controls::button(
        commands,
        kit,
        word.text(lang),
        Weight::Secondary,
        live,
        None,
        press(action),
    );
    orders::item(commands, send, &orders::ROOM, "start-actions", 0);
    commands.entity(line).add_child(edit);
    if !running {
        let local = controls::button(
            commands,
            kit,
            Phrase::StartLocal.text(lang),
            Weight::Ghost,
            if buffer.text().trim().is_empty() {
                Live::No(Phrase::StartLocalHint.text(lang))
            } else {
                Live::Yes
            },
            None,
            press(Action::Local),
        );
        if !buffer.text().trim().is_empty() {
            controls::attach_tooltip(commands, local, kit, Phrase::StartLocalHint.text(lang));
        }
        orders::item(commands, local, &orders::ROOM, "start-actions", 4);
        commands.entity(line).add_child(local);
    }
    commands.entity(line).add_child(send);
    commands.entity(panel).add_child(line);
    if off.is_none() {
        let meta = draw::meta_row(
            commands,
            kit,
            assist,
            lang,
            task,
            Some((orders::ROOM.name, "start-tiers")),
        );
        commands.entity(panel).add_child(meta);
    }
    if let Some(info) = off
        .map(|p| p.text(lang).to_owned())
        .or_else(|| assist.privacy(lang))
    {
        let note = draw::wrapped(commands, kit, &info);
        commands.entity(panel).add_child(note);
    }
}

fn review(commands: &mut Commands, panel: Entity, state: &LobbyState, kit: Kit) {
    let lang = kit.lang();
    let ui = &state.starts;
    if let Some(p) = &ui.preview {
        let changes = super::super::panel(commands, panel, kit, tokens::ACCENT);
        label(commands, changes, kit, Phrase::StartReview);
        if p.before.free_mulligans != p.after.free_mulligans {
            let text = format!(
                "{}   {} → {}",
                Phrase::CreateMulligans.text(lang),
                p.before.free_mulligans,
                p.after.free_mulligans
            );
            let line = parts::line(commands, kit, &text, kit.m.small, tokens::INK);
            commands.entity(changes).add_child(line);
        }
        let mut groups = Vec::<(String, Vec<String>)>::new();
        for (i, seat) in p.after.seats.iter().enumerate() {
            if p.mask & (1 << i) == 0 {
                continue;
            }
            let life = seat.life.unwrap_or(p.after.starting_life);
            let mut text = Phrase::RulesLife.fill(lang, &[&life.to_string()]);
            if seat.permanents.is_empty() {
                text.push_str("  ·  ");
                text.push_str(Phrase::RoomStartingCards.fill(lang, &["0"]).as_str());
            }
            for (at, card) in seat.permanents.iter().enumerate() {
                text.push_str("  ·  ");
                text.push_str(card);
                if let Some(counters) = seat.counters.get(at) {
                    for c in counters {
                        let _ = write!(text, " ({} ×{})", c.kind, c.amount);
                    }
                }
            }
            let name = format!("P{}", i + 1);
            if let Some((_, targets)) = groups.iter_mut().find(|(t, _)| *t == text) {
                targets.push(name);
            } else {
                groups.push((text, vec![name]));
            }
        }
        for (text, targets) in groups {
            let line = parts::line(
                commands,
                kit,
                &format!("{}   ·   {text}", targets.join(" + ")),
                kit.m.small,
                tokens::INK,
            );
            commands.entity(changes).add_child(line);
        }
    }
    if ui.preview.is_none() && (ui.undo.is_none() || !state.lobby.room_dirty()) {
        return;
    }
    let buttons = row(commands, panel, kit);
    let add = |c: &mut Commands, word: Phrase, a: Press, weight: Weight, i: usize| {
        let e = controls::button(c, kit, word.text(lang), weight, Live::Yes, None, a);
        orders::item(c, e, &orders::ROOM, "start-actions", i);
        c.entity(buttons).add_child(e);
    };
    if ui.preview.is_some() {
        add(
            commands,
            Phrase::StartTake,
            press(Action::Take),
            Weight::Primary,
            1,
        );
        add(
            commands,
            Phrase::SheetCancel,
            press(Action::Cancel),
            Weight::Ghost,
            2,
        );
    } else if ui.undo.is_some() && state.lobby.room_dirty() {
        add(
            commands,
            Phrase::AssistUndo,
            press(Action::Undo),
            Weight::Ghost,
            3,
        );
    }
}
