//! Recipient chips, locally available presets and the Central assistant.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::{assistant::draw, parts};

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
    if ui.host_mode() {
        host_panel(commands, panel, state, kit, m, game);
        return;
    }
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
    let assist = &state.assist;
    let running = pending(state);
    let hint = match mode {
        Mode::Host => Phrase::HostPrompt,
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
    let off = assist.off(mode.task());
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
    if !running && mode != Mode::Host {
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
            mode.task(),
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

fn host_suggestion(
    c: &mut Commands,
    panel: Entity,
    state: &LobbyState,
    kit: Kit,
    s: &host::Suggestion,
) {
    let lang = kit.lang();
    let card = super::super::panel(
        c,
        panel,
        kit,
        if s.resolved.risk {
            tokens::GOLD
        } else {
            tokens::ACCENT
        },
    );
    label(c, card, kit, Phrase::HostPreview);
    let message = parts::line(c, kit, &s.resolved.title, kit.m.body, tokens::INK);
    c.entity(card).add_child(message);
    if let Some(game) = host_game(state) {
        teams::preview(c, card, kit, game, &s.plan);
    }
    let actions = row(c, card, kit);
    let word = if matches!(s.plan, ai::RoomPlan::Rules { .. }) {
        Phrase::StartTake
    } else {
        Phrase::HostConfirm
    };
    let apply = controls::button_with_icon(
        c,
        kit,
        crate::hud::glyph::CHECK,
        word.text(lang),
        if s.resolved.risk {
            Weight::Danger
        } else {
            Weight::Primary
        },
        if state.lobby.busy() {
            Live::No(Phrase::VeilTalking.text(lang))
        } else {
            Live::Yes
        },
        None,
        press(Action::Confirm),
    );
    let cancel = controls::button(
        c,
        kit,
        Phrase::AssistCancel.text(lang),
        Weight::Ghost,
        Live::Yes,
        None,
        press(Action::Cancel),
    );
    orders::item(c, apply, &orders::ROOM, "start-actions", 3);
    orders::item(c, cancel, &orders::ROOM, "start-actions", 4);
    c.entity(actions).add_children(&[apply, cancel]);
}

fn host_panel(
    c: &mut Commands,
    panel: Entity,
    state: &LobbyState,
    kit: Kit,
    m: Metrics,
    game: &GameSummary,
) {
    let lang = kit.lang();
    let top = row(c, panel, kit);
    let title = parts::glyph_line(
        c,
        kit,
        crate::hud::glyph::ASSIST,
        Phrase::HostAssistant.text(lang),
        tokens::GOLD,
    );
    let badge = parts::badge_with(
        c,
        kit,
        '\u{f521}',
        Phrase::HostBadge.text(lang),
        tokens::ACCENT,
    );
    let gap = parts::grow(c);
    let name = parts::caption(
        c,
        kit,
        &format!(
            "{} · {}  /  {} {}",
            Phrase::HostRoomName.text(lang),
            crate::lobby::decks::shortened(&game.name, 24),
            game.seats.len(),
            Phrase::StartTargets.text(lang)
        ),
    );
    let close = controls::button(
        c,
        kit,
        "×",
        Weight::Ghost,
        Live::Yes,
        None,
        press(Action::Close),
    );
    orders::item(c, close, &orders::ROOM, "start-options", 0);
    c.entity(top)
        .add_children(&[title, badge, gap, name, close]);
    let examples = row(c, panel, kit);
    label(c, examples, kit, Phrase::HostExamples);
    for (i, (word, example, _)) in host::examples(state, game).into_iter().enumerate() {
        let selected = state.lobby.field(Field::RoomAssist) == example;
        let button = controls::category_chip(
            c,
            kit,
            word.text(lang),
            selected,
            tokens::ACCENT,
            press(Action::Example(u8::try_from(i).unwrap_or_default())),
        );
        if !selected {
            controls::attach_tooltip(c, button, kit, &example);
        }
        orders::item(c, button, &orders::ROOM, "start-options", 1 + i);
        c.entity(examples).add_child(button);
    }
    prompt(c, panel, state, kit, m);
    let ui = &state.starts;
    if let Some(s) = &ui.suggestion {
        host_suggestion(c, panel, state, kit, s);
    } else if ui.preview.is_some() || ui.undo.is_some() {
        review(c, panel, state, kit);
    }
    if let Some(word) = ui
        .problem
        .or_else(|| state.assist.core.said(Task::Room))
        .or_else(|| {
            (!pending(state) && ui.preview.is_none() && ui.suggestion.is_none())
                .then_some(Phrase::HostHint)
        })
    {
        let note = parts::line(
            c,
            kit,
            word.text(lang),
            kit.m.small,
            if ui.problem.is_some() {
                tokens::GOLD
            } else {
                tokens::MUTED
            },
        );
        c.entity(panel).add_child(note);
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
            text.push_str(&super::super::starting_cards(seat));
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
