//! One notice's card: its head, what it says and its buttons.

use baylee_client_core::i18n::{ChatPhrase, Lang, Phrase};
use baylee_client_core::lobby::Tone;
use baylee_client_core::manage::notices::Weight;
use baylee_client_core::notices::{About, Item, Kind};
use baylee_client_core::social::{Body, ChatToast, ConvId, Social, ToastButton};
use baylee_protocol::social::{Conv, Person};
use bevy::prelude::*;

use super::{NoticePress, What};
use crate::hud::{glyph, tf, tf_bold};
use crate::lobby::{HeaderPress, Press};
use crate::shellkit::controls::{self, Kit, Live, Weight as Heavy};
use crate::shellkit::surfaces::{NoticeHead, notice_card};
use crate::shellkit::{px_fixed, tokens};
use crate::social::rows;
use crate::ui_button::UiButton;

/// The sign of a maintenance.
pub(super) const WRENCH: char = '\u{f0ad}';

/// The tallest a card's words stand: five lines, room for a sentence around
/// an 80-character preview. Anything longer is clipped here, so neither a
/// sender nor a long name makes a taller card or pushes a request's buttons
/// out of it.
pub(super) const WORDS_MAX_HEIGHT: f32 = 96.0;

/// The same for what the lobby itself says, which may carry an administrator's
/// reason of 200 characters and has no buttons under it: twelve lines.
pub(super) const SAID_MAX_HEIGHT: f32 = 232.0;

/// What a conversation is called: the other's name, the group's, the tab's.
pub(crate) fn conversation(machine: Option<&Social>, conv: &ConvId, lang: Lang) -> String {
    let named = machine.and_then(|m| match conv {
        Conv::Dm { .. } => {
            let partner = conv.partner(&m.me().tag)?;
            Some(rows::short_name(&m.shown_name(&m.person(partner))))
        }
        Conv::Group { id } => m.contacts().group(id).map(|g| g.name.clone()),
        _ => None,
    });
    named.unwrap_or_else(|| {
        crate::social::window::tab_name(baylee_client_core::social::ChatTab::of(conv), lang)
            .to_string()
    })
}

/// A notice's glyph, its colour and its title.
fn head(machine: Option<&Social>, item: &Item<What>, lang: Lang) -> (char, Color, String) {
    let kind = |icon: char, ink: Color, kind: Kind| (icon, ink, kind.name().text(lang).to_string());
    match &item.about {
        About::Chat(conv) => (
            glyph::CHAT,
            rows::channel_ink(conv, &rows::LOBBY_INKS),
            conversation(machine, conv, lang),
        ),
        About::FriendRequest(_) => kind(glyph::USER_PLUS, tokens::GAIN, Kind::FriendRequests),
        About::GroupInvite(_) | About::TableInvite(_) => {
            kind(glyph::PLAY, tokens::GOLD, Kind::Invitations)
        }
        About::People => (
            glyph::FRIENDS,
            tokens::GAIN,
            ChatPhrase::FriendsTitle.text(lang).to_string(),
        ),
        About::Devices => (
            glyph::CHAT,
            tokens::GOLD,
            ChatPhrase::YourDevices.text(lang).to_string(),
        ),
        About::MyTable => kind(glyph::BELL, tokens::GOLD, Kind::MyTable),
        About::Ranked if item.what == What::OneHost => (
            glyph::SHIELD,
            tokens::GOLD,
            Phrase::RankedHostsTitle.text(lang).to_string(),
        ),
        About::Ranked => kind(glyph::PLAY, tokens::ACCENT, Kind::Ranked),
        About::Update => kind(glyph::DOWNLOAD, tokens::ACCENT, Kind::Updates),
        About::Answer => (
            '\u{f05a}',
            tokens::ACCENT,
            Phrase::ToastTitleInfo.text(lang).to_string(),
        ),
        About::Trouble => (
            '\u{f071}',
            tokens::DANGER,
            Phrase::ToastTitleAlert.text(lang).to_string(),
        ),
        About::Administration { .. } => {
            let (icon, ink, phrase) = match &item.what {
                What::ToTheTable(_) => (glyph::SHIELD, tokens::GOLD, Phrase::SaidToTheTable),
                What::Private(_) => (glyph::SHIELD, tokens::GOLD, Phrase::ManagePrivateNotice),
                What::Announced(Weight::Maintenance, _) => {
                    (WRENCH, tokens::GOLD, Phrase::ManageWeightMaintenance)
                }
                What::Announced(Weight::Warning, _) => {
                    ('\u{f071}', tokens::GOLD, Phrase::SaidToEverybody)
                }
                _ => ('\u{f0a1}', tokens::ACCENT, Phrase::SaidToEverybody),
            };
            (icon, ink, phrase.text(lang).to_string())
        }
    }
}

mod face;
pub(crate) use face::disc;
pub(super) use face::{Card, draw, fold, patch, show_reply, tick};

fn sentence(
    commands: &mut Commands,
    kit: Kit,
    machine: Option<&Social>,
    item: &Item<What>,
) -> Entity {
    let lang = kit.language;
    if kit.m.on_a_phones_glass() {
        let preview = match &item.what {
            What::Social(toast) => {
                let body = machine
                    .filter(|m| m.prefs().toast_text)
                    .and_then(|m| m.toast_line(toast, lang))
                    .map(|(_, b)| b.text);
                body.unwrap_or_else(|| {
                    let args: Vec<_> = toast.args.iter().map(String::as_str).collect();
                    toast.phrase.fill(lang, &args)
                })
            }
            What::Table(news) => news.sentence(lang),
            What::Ranked => Phrase::RankedOpponentWaiting.text(lang).into(),
            What::OneHost => Phrase::RankedSingleHost.text(lang).into(),
            What::Said(_, said)
            | What::Announced(_, said)
            | What::ToTheTable(said)
            | What::Private(said) => said.clone(),
        }
        .replace(['\n', '\r'], " ");
        let text = words(commands, kit, &preview);
        commands.entity(text).insert((
            TextLayout::no_wrap(),
            baylee_client_kit::elide::ElideText::new(preview),
        ));
        return text;
    }
    match &item.what {
        What::Social(toast) => {
            if let Some((_, body)) = machine
                .filter(|m| m.prefs().toast_text)
                .and_then(|m| m.toast_line(toast, lang))
            {
                let sentence = words(commands, kit, "");
                commands.entity(sentence).insert(Pickable {
                    should_block_lower: false,
                    is_hoverable: true,
                });
                quote(commands, kit, sentence, &body);
                sentence
            } else {
                social(commands, kit, machine, toast)
            }
        }
        What::Table(news) => words(commands, kit, &news.sentence(lang)),
        What::Ranked => words(commands, kit, Phrase::RankedOpponentWaiting.text(lang)),
        What::OneHost => words(commands, kit, Phrase::RankedSingleHost.text(lang)),
        What::Said(Tone::Note | Tone::Refusal, said)
        | What::Announced(_, said)
        | What::Private(said)
        | What::ToTheTable(said) => words(commands, kit, said),
    }
}

/// The Decks screen's Undo, which stands first with its action.
pub(super) fn undo(commands: &mut Commands, kit: Kit, said: &str) -> Entity {
    let lang = kit.language;
    let body = words(commands, kit, said);
    let action = controls::button_compact(
        commands,
        kit,
        None,
        Phrase::ShellUndo.text(lang),
        Heavy::Ghost,
        Live::Yes,
        Press::Decks(crate::lobby::DecksPress::Undo),
    );
    notice_card(
        commands,
        kit,
        &NoticeHead {
            icon: '\u{f05a}',
            accent: tokens::ACCENT,
            title: Phrase::ToastTitleInfo.text(lang),
            count: 1,
        },
        body,
        (UiButton, NoticePress::CloseUndo),
        Some(action),
    )
}

fn buttons(commands: &mut Commands, kit: Kit, id: u64, toast: &ChatToast) -> Entity {
    let row = commands
        .spawn(Node {
            column_gap: px_fixed(kit.m.gap),
            ..default()
        })
        .id();
    for (index, (button, _)) in toast.actions.iter().take(2).enumerate() {
        let phrase = match button {
            ToastButton::Accept => ChatPhrase::Accept,
            ToastButton::Decline => ChatPhrase::Decline,
            ToastButton::Join => ChatPhrase::JoinButton,
            ToastButton::Watch => ChatPhrase::WatchButton,
            ToastButton::NotNow => ChatPhrase::NotNow,
        };
        let weight = if index == 0 {
            Heavy::Secondary
        } else {
            Heavy::Ghost
        };
        let control = controls::button_compact_wide(
            commands,
            kit,
            None,
            phrase.text(kit.language),
            weight,
            Live::Yes,
            (UiButton, NoticePress::Button(id, index)),
        );
        commands
            .entity(control)
            .entry::<Node>()
            .and_modify(|mut n| {
                n.min_width = Val::ZERO;
                n.flex_grow = 1.;
                n.flex_basis = Val::ZERO;
            });
        commands.entity(row).add_child(control);
    }
    row
}

fn words(commands: &mut Commands, kit: Kit, said: &str) -> Entity {
    commands
        .spawn((
            Text::new(said),
            bevy::text::LineHeight::Px(kit.m.scaled(20.)),
            tf(kit.fonts, kit.m.small),
            TextColor(tokens::INK),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            Pickable::IGNORE,
        ))
        .id()
}

/// What a notice of the chat's says. A message is quoted, its card links and
/// mentions as in the chat, behind its writer's name where the title does
/// not say it; without quoting, and for everything that is no message, it is
/// the notice's own sentence with the name in the writer's colour.
pub(super) fn social(
    commands: &mut Commands,
    kit: Kit,
    machine: Option<&Social>,
    toast: &ChatToast,
) -> Entity {
    let sentence = words(commands, kit, "");
    // Its spans answer: names and card links.
    commands.entity(sentence).insert(Pickable {
        should_block_lower: false,
        is_hoverable: true,
    });
    if let Some((machine, (from, body))) = machine
        .filter(|m| m.prefs().toast_text)
        .and_then(|m| m.toast_line(toast, kit.language).map(|line| (m, line)))
    {
        if !matches!(toast.about, About::Chat(Conv::Dm { .. })) {
            let shown = rows::short_name(&machine.shown_name(&from));
            name(commands, kit, sentence, &shown, Some(&from));
            span(
                commands,
                sentence,
                ": ",
                tf(kit.fonts, kit.m.small),
                tokens::MUTED,
            );
        }
        quote(commands, kit, sentence, &body);
        return sentence;
    }
    let args: Vec<&str> = toast.args.iter().map(String::as_str).collect();
    let said = toast.phrase.fill(kit.language, &args);
    let person = machine.and_then(|m| match &toast.about {
        About::FriendRequest(tag) => Some(m.person(tag)),
        About::TableInvite(id) => m
            .contacts()
            .invites
            .iter()
            .find(|i| i.id == *id)
            .map(|i| i.from.clone()),
        _ => m.toast_line(toast, kit.language).map(|(from, _)| from),
    });
    let plain = tf(kit.fonts, kit.m.small);
    match toast
        .args
        .first()
        .filter(|_| person.is_some())
        .and_then(|who| said.split_once(who.as_str()).map(|cut| (who, cut)))
    {
        Some((who, (before, after))) => {
            span(commands, sentence, before, plain.clone(), tokens::INK);
            name(commands, kit, sentence, who, person.as_ref());
            span(commands, sentence, after, plain, tokens::INK);
        }
        None => span(commands, sentence, &said, plain, tokens::INK),
    }
    sentence
}

fn span(commands: &mut Commands, to: Entity, said: &str, font: TextFont, ink: Color) {
    if said.is_empty() {
        return;
    }
    let span = commands
        .spawn((TextSpan::new(said), font, TextColor(ink)))
        .id();
    commands.entity(to).add_child(span);
}

/// Somebody's name, in the colour the chat gives them.
fn name(commands: &mut Commands, kit: Kit, to: Entity, shown: &str, who: Option<&Person>) {
    let ink = who.map_or(rows::WHISPER_INK, |p| {
        rows::sender_colour(&p.tag, false, None, &rows::LOBBY_INKS)
    });
    let span = commands
        .spawn((
            TextSpan::new(shown),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(ink),
        ))
        .id();
    if let Some(person) = who {
        commands.entity(span).insert(Pickable::default());
        commands.entity(span).insert(rows::ChatName {
            handle: person.handle.clone(),
            tag: person.tag.clone(),
            guest: person.guest,
        });
    }
    commands.entity(to).add_child(span);
}

/// A message's words, its mentions bold, its card links links.
fn quote(commands: &mut Commands, kit: Kit, to: Entity, body: &Body) {
    let plain = tf(kit.fonts, kit.m.small);
    for (part, piece) in rows::pieces(body) {
        match piece {
            rows::Piece::Words => span(commands, to, &part, plain.clone(), tokens::INK),
            rows::Piece::Mention(_) => {
                let shown = part
                    .strip_prefix("[@")
                    .and_then(|s| s.strip_suffix(']'))
                    .map_or_else(|| part.clone(), |s| format!("@{s}"));
                span(
                    commands,
                    to,
                    &shown,
                    tf_bold(kit.fonts, kit.m.small),
                    crate::hud::palette::CANDLE,
                );
            }
            rows::Piece::Link(link) => {
                let span = commands
                    .spawn((
                        TextSpan::new(part),
                        TextFont {
                            font: bevy::text::FontSource::Handle(kit.fonts.medium.clone()),
                            ..plain.clone()
                        },
                        TextColor(rows::LOBBY_INKS.link),
                        link,
                    ))
                    .id();
                commands.entity(to).add_child(span);
            }
        }
    }
}
