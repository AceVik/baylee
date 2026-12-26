//! "Check chat": what each step of a private message came to, in plain
//! words, and what a problem report says of it (`docs/client.md` §"Friends
//! and chat").

use baylee_client_core::i18n::Lang;
use baylee_client_core::social::{
    ChatPhrase, ChatTab, Check, CheckStep, ConvKind, Finding, LineKind, LineState, Social,
};
use bevy::prelude::*;

use super::super::SocialHost;
use super::super::window::older::when;
use super::super::zoom::zpx;
use super::{SheetPress, button, line, stretch, words, z};
use crate::hud::{UiFonts, glyph, icon_tf, palette};
use crate::shellkit::tokens;

/// How many friends may be chosen from: a row or two of the sheet.
const CHOICES: usize = 8;

/// The step's words; `name` is the chosen person.
fn step_words(step: CheckStep, name: &str, lang: Lang) -> String {
    match step {
        CheckStep::Service => ChatPhrase::CheckService.text(lang).into(),
        CheckStep::Device => ChatPhrase::CheckDevice.text(lang).into(),
        CheckStep::Inbox => ChatPhrase::CheckInbox.text(lang).into(),
        CheckStep::Keys => ChatPhrase::CheckKeys.fill(lang, &[name]),
        CheckStep::Sent => ChatPhrase::CheckSent.fill(lang, &[name]),
        CheckStep::Received => ChatPhrase::CheckReceived.fill(lang, &[name]),
        CheckStep::Sealing => ChatPhrase::CheckSealing.text(lang).into(),
        CheckStep::Table => ChatPhrase::CheckTable.text(lang).into(),
    }
}

/// What a step came to, as shown: the client's own word for what is wrong
/// with the session stands before the core's.
fn finding(host: &SocialHost, step: CheckStep, found: Finding) -> Finding {
    let trouble = match step {
        CheckStep::Service => host.account_trouble(),
        CheckStep::Table => host.trouble(ChatTab::Table),
        _ => None,
    };
    trouble.map_or(found, |trouble| Finding::Fails(trouble.phrase()))
}

/// The sheet's body.
pub(super) fn body(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    host: &SocialHost,
    machine: &Social,
) -> Vec<Entity> {
    let mut kids = vec![words(
        commands,
        fonts,
        ChatPhrase::CheckHint.text(lang).to_owned(),
        tokens::MUTED,
        11.5,
    )];
    let Some(check) = machine.check() else {
        return kids;
    };
    let with = check.with.as_deref();
    let name = with.map_or_else(String::new, |tag| machine.shown_name(&machine.person(tag)));
    for (&step, &found) in &check.findings {
        let found = finding(host, step, found);
        kids.push(step_row(commands, fonts, lang, (step, found), &name));
        if let Finding::Fails(phrase) = found {
            kids.push(words(
                commands,
                fonts,
                phrase.fill(lang, &[&name]),
                palette::DANGER,
                12.0,
            ));
        }
    }
    let friends: Vec<(String, String)> = choices(machine, with);
    if friends.len() > 1 {
        kids.push(words(
            commands,
            fonts,
            ChatPhrase::CheckWith.text(lang).to_uppercase(),
            tokens::MUTED,
            11.0,
        ));
        let row = line(commands);
        for (tag, name) in friends {
            let lit = with == Some(tag.as_str());
            let choice = button(commands, fonts, &name, SheetPress::Check(Some(tag)), lit);
            commands.entity(row).add_child(choice);
        }
        kids.push(row);
    }
    let row = line(commands);
    let again = button(
        commands,
        fonts,
        ChatPhrase::CheckAgain.text(lang),
        SheetPress::Check(check.with.clone()),
        true,
    );
    let again = stretch(commands, again);
    commands.entity(row).add_child(again);
    kids.push(row);
    kids
}

/// One step: its mark, its words and what it came to.
fn step_row(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    (step, found): (CheckStep, Finding),
    name: &str,
) -> Entity {
    let (mark, ink, state) = match found {
        Finding::Asking => (
            glyph::CLOCK,
            tokens::MUTED,
            ChatPhrase::CheckAsking.text(lang).into(),
        ),
        Finding::Works => (
            glyph::CHECK,
            tokens::ACCENT,
            ChatPhrase::CheckWorks.text(lang).into(),
        ),
        Finding::At(at) => (glyph::CHECK, tokens::ACCENT, when(at, lang)),
        Finding::Never => (
            glyph::MINUS,
            tokens::MUTED,
            ChatPhrase::CheckNever.text(lang).into(),
        ),
        Finding::Fails(_) => (glyph::CLOSE, palette::DANGER, String::new()),
    };
    let row = line(commands);
    let mark = commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(fonts, z(13.0)),
            TextColor(ink),
            Node {
                width: zpx(18.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let label = words(
        commands,
        fonts,
        step_words(step, name, lang),
        tokens::INK,
        12.5,
    );
    commands.entity(label).insert(Node {
        flex_grow: 1.0,
        flex_basis: zpx(0.0),
        min_width: zpx(140.0),
        ..default()
    });
    let state = words(commands, fonts, state, ink, 12.0);
    commands.entity(row).add_children(&[mark, label, state]);
    row
}

/// The friends to choose from, by tag and shown name: the chosen one, then
/// those talked with last, then the others.
fn choices(machine: &Social, with: Option<&str>) -> Vec<(String, String)> {
    let mut tags: Vec<&str> = with.into_iter().collect();
    let friends = || {
        machine
            .contacts()
            .friends
            .iter()
            .map(|f| f.person.tag.as_str())
    };
    let mut spoken: Vec<(u64, &str)> = friends()
        .map(|tag| {
            let conv = baylee_protocol::social::Conv::dm(&machine.me().tag, tag);
            let last = conv
                .and_then(|id| machine.conversation(&id))
                .and_then(|conv| conv.lines.last());
            (last.map_or(0, |line| line.at), tag)
        })
        .collect();
    spoken.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    for (_, tag) in spoken {
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    tags.truncate(CHOICES);
    tags.into_iter()
        .map(|tag| (tag.to_owned(), machine.shown_name(&machine.person(tag))))
        .collect()
}

/// What a problem report says of the chat: what is wrong with the session,
/// how much waits and what the last check found. No name, no tag, no text.
pub(crate) fn summary(host: &SocialHost, now_ms: u64) -> serde_json::Value {
    let Some(machine) = host.machine() else {
        return serde_json::json!({ "active": false });
    };
    let lines = || machine.conversations().iter().flat_map(|conv| &conv.lines);
    let own = |state: LineState| {
        lines()
            .filter(|line| line.state == state)
            .filter(|line| matches!(line.kind, LineKind::Message { mine: true, .. }))
            .count()
    };
    let unopened = lines()
        .filter(|line| matches!(line.kind, LineKind::Unopened { .. }))
        .count();
    let people = machine
        .conversations()
        .iter()
        .filter(|conv| conv.kind() == ConvKind::Whisper)
        .count();
    let trouble = host
        .trouble(ChatTab::All)
        .map(|trouble| format!("{trouble:?}"));
    serde_json::json!({
        "active": true,
        "trouble": trouble,
        "people": people,
        "waiting": own(LineState::Pending),
        "not_sent": own(LineState::Failed),
        "not_opened": unopened,
        "check": machine.check().map(|check| found(host, check, now_ms)),
    })
}

fn found(host: &SocialHost, check: &Check, now_ms: u64) -> serde_json::Value {
    let steps = check.findings.iter().map(|(&step, &found)| {
        let said = match finding(host, step, found) {
            Finding::Asking => "asking".to_owned(),
            Finding::Works => "works".to_owned(),
            Finding::Never => "never".to_owned(),
            Finding::At(at) => format!("{} min ago", now_ms.saturating_sub(at) / 60_000),
            Finding::Fails(phrase) => format!("fails: {phrase:?}"),
        };
        (step.name().to_owned(), serde_json::Value::String(said))
    });
    serde_json::Value::Object(steps.collect())
}
