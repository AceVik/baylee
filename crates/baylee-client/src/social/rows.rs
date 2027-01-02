//! Chat content, links and delivery questions. The retained layout lives in bubble.

mod bubble;
pub(super) use bubble::{Bubble, Grouping, hover, own_ground, spawn_row};

use super::zoom::{z, zpx};
use baylee_client_core::i18n::Lang;
use baylee_client_core::social::{
    self, ChatLine, ChatPhrase, ConvId, LineKey, LineKind, LineState, Social,
};
use baylee_protocol::social::{Conv, Person};
use bevy::prelude::*;

use crate::hud::logpanel::TEXT_OWN_HEIGHT;
use crate::hud::{UiFonts, glyph, icon_tf, palette, tf, tf_bold, tf_italic};
use crate::shellkit::look::Hour;
use crate::shellkit::tokens::{self, dusk};

mod links;

/// Sky cyan: the public Lobby chat for everyone online.
pub(crate) const GLOBAL_INK: Color = Color::srgb(0.52, 0.82, 0.96);
/// Sage: team chat (§7).
pub(crate) const TEAM_INK: Color = Color::srgb(0.612, 0.796, 0.561);
pub(crate) use crate::chatglass::WHISPER_INK;
/// Periwinkle: groups.
pub(crate) const GROUP_INK: Color = Color::srgb(0.663, 0.722, 0.949);

/// The inks one frame draws in: the table's warm dialog, or the lobby's
/// kit panel.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Inks {
    /// The panel's ground.
    pub ground: Color,
    /// A head's or a lit row's ground.
    pub lit: Color,
    /// Rules and borders.
    pub line: Color,
    /// The base ink (table chat, names).
    pub ink: Color,
    /// The quiet ink (times, notices).
    pub soft: Color,
    /// A card link.
    pub link: Color,
    /// The active tab's underline, the unread pill.
    pub accent: Color,
    /// A line's size.
    pub pt: f32,
    /// A field's ground, opaque: what is typed is read on it alone.
    pub field: Color,
    /// The family its glass is of.
    pub hour: Hour,
}

/// The chat over the game table: the blue hour, as the table has it.
pub(crate) const TABLE_INKS: Inks = Inks {
    ground: Color::srgba(0.035, 0.075, 0.105, 0.66),
    lit: Color::srgba(0.07, 0.13, 0.17, 0.34),
    line: dusk::BORDER,
    ink: dusk::INK,
    soft: Color::srgb(0.63, 0.68, 0.72),
    link: palette::CANDLE,
    accent: dusk::ACCENT,
    pt: crate::hud::logpanel::LOG_LINE_PT,
    field: Color::srgb(0.015, 0.036, 0.054),
    hour: Hour::Dusk,
};

/// The lobby's chat surfaces: the kit's walnut, opaque (the kit's own token
/// is a hair translucent, and over the vista a list must not show the
/// picture through it).
pub(crate) const LOBBY_GROUND: Color = tokens::OPAQUE;

/// The lobby's inks: the same window in the tavern's colours, translucent so
/// the room shines through behind the chat.
pub(crate) const LOBBY_INKS: Inks = Inks {
    ground: Color::srgba(0.106, 0.076, 0.050, 0.66),
    lit: Color::srgba(0.26, 0.19, 0.11, 0.34),
    line: GLASS_RULE,
    ink: tokens::INK,
    soft: Color::srgb(0.74, 0.69, 0.59),
    link: palette::CANDLE,
    accent: tokens::ACCENT,
    pt: crate::hud::logpanel::LOG_LINE_PT,
    field: Color::srgb(0.050, 0.034, 0.021),
    hour: Hour::Tavern,
};

/// The edge of the chat's pills, and of the light rules inside its surfaces:
/// the kit's sheet edge. The surfaces themselves (the window, the contacts
/// drawer, the chat's sheets) wear the client's glass and its rim
/// (`shellkit::glass`).
pub(crate) const GLASS_EDGE: Color = tokens::SHEET_EDGE;
/// The rule between a chat surface's bands, and round its fields: the kit's
/// own hairline, the one under a sheet's head and over its foot.
pub(crate) const GLASS_RULE: Color = tokens::BORDER;
/// Smoked-glass fill for interactive pills (`chat_pill`, `FriendsDoor`) whose
/// hover lift animates [`BackgroundColor`] directly without a second quad.
pub(crate) const PILL_GLASS: Color = Color::srgba(0.110, 0.079, 0.051, 0.89);

/// The light on the head of the chat's own sheets, lit from above. The chat
/// window and the drawer have a sheet's head: no ground, one rule under it.
pub(crate) fn head_glass() -> BackgroundGradient {
    BackgroundGradient::from(LinearGradient::to_bottom(vec![
        Color::srgba(0.30, 0.215, 0.125, 0.56).into(),
        Color::srgba(0.15, 0.105, 0.062, 0.24).into(),
    ]))
}

/// The ink a conversation's lines are drawn in (the channel's colour).
pub(crate) fn channel_ink(conv: &ConvId, inks: &Inks) -> Color {
    match conv {
        Conv::Global => GLOBAL_INK,
        Conv::Table { .. } => inks.ink,
        Conv::Team { .. } => TEAM_INK,
        Conv::Dm { .. } => WHISPER_INK,
        Conv::Group { .. } => GROUP_INK,
    }
}

/// A card link in a chat line: hovering it previews the card where the
/// table can (§12.3).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub(crate) struct ChatCardLink {
    /// The registry index.
    pub card: u32,
    /// The face.
    pub face: u8,
    /// The printing named by the sender, when there was one.
    pub print: Option<social::BodyPrint>,
}

/// A name in a chat line: a press whispers them (§5).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub(crate) struct ChatName {
    /// Their handle.
    pub handle: String,
    /// Their tag.
    pub tag: String,
    /// Whether they are a guest, whom no whisper reaches.
    pub guest: bool,
}

/// All chat faces and names use the same card target.
pub(super) fn person_link(c: &mut Commands, entity: Entity, handle: &str, guest: bool, row: bool) {
    use crate::shellkit::avatar::PersonLink;
    let link = if row {
        PersonLink::row(handle, guest)
    } else {
        PersonLink::named(handle, guest)
    };
    c.entity(entity).insert(link);
}

/// A chat line's row: a right-press opens its menu.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub(crate) struct ChatRow {
    /// The line.
    pub key: LineKey,
}

/// How much room a row is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Room {
    Full,
    /// Smaller portraits and closer bubbles.
    Snug,
    /// A single line with the time and the name before the words.
    Tight,
}

impl Room {
    fn tight(self) -> bool {
        self == Self::Tight
    }

    /// The measure for this room, from the most to the least.
    fn of(self, sizes: [f32; 3]) -> f32 {
        sizes[self as usize]
    }

    /// The air over a message, and over the next one of the same hand.
    fn gap(self, joined: bool) -> f32 {
        self.of(if joined { [2., 1., 1.] } else { [12., 6., 1.] })
    }
}

/// How the row is drawn on the tab it is drawn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RowStyle {
    /// How much room it has.
    pub room: Room,
    /// Prefix the channel (`[Table]`, `[Friday crew]`): the All tab.
    pub prefix: bool,
    /// The time column.
    pub timestamps: bool,
}

/// Only show text that still exists in the visible local history.
pub(super) fn excerpt(machine: &Social, line: &ChatLine) -> Option<String> {
    let (from, words) = quoted(line)?;
    let name = short_name(&machine.shown_name(from));
    Some(format!("{name}  ·  {words}"))
}

/// Whom an answered line is from, and how it begins.
fn quoted(line: &ChatLine) -> Option<(&Person, String)> {
    let LineKind::Message { from, body, .. } = &line.kind else {
        return None;
    };
    if line.hidden || line.state != LineState::Final {
        return None;
    }
    let mut chars = body.text.chars();
    let preview: String = chars.by_ref().take(46).collect();
    let tail = if chars.next().is_some() { "…" } else { "" };
    Some((from, format!("{preview}{tail}")))
}

/// A line's time on the device's clock, `HH:MM`.
pub(crate) fn clock(at_ms: u64) -> String {
    let offset = i64::try_from(at_ms / 1000)
        .ok()
        .and_then(|secs| time::OffsetDateTime::from_unix_timestamp(secs).ok())
        .and_then(|utc| time::UtcOffset::local_offset_at(utc).ok())
        .map_or(0, time::UtcOffset::whole_seconds);
    let local = (i64::try_from(at_ms / 1000).unwrap_or(0) + i64::from(offset)).rem_euclid(86_400);
    format!("{:02}:{:02}", local / 3600, (local % 3600) / 60)
}

/// The prefix a line carries on the All tab, or Private's arrow form.
pub(crate) fn prefix(
    machine: &Social,
    conv: &ConvId,
    line: &ChatLine,
    lang: Lang,
) -> Option<String> {
    match conv {
        Conv::Global => Some(format!("[{}]", ChatPhrase::TabGlobal.text(lang))),
        Conv::Table { .. } => Some(format!("[{}]", ChatPhrase::TabTable.text(lang))),
        Conv::Team { .. } => Some(format!("[{}]", ChatPhrase::TabTeam.text(lang))),
        Conv::Group { id } => machine
            .contacts()
            .group(id)
            .map(|g| format!("[{}]", g.name)),
        Conv::Dm { .. } => {
            let partner = conv.partner(&machine.me().tag)?;
            let name = short_name(&machine.shown_name(&machine.person(partner)));
            let mine = matches!(&line.kind, LineKind::Message { mine: true, .. });
            let phrase = if mine {
                ChatPhrase::WhisperTo
            } else {
                ChatPhrase::WhisperFrom
            };
            // WoW's compact whisper labels (owner, 13.10.): "To Bob:",
            // "From Bob:"; the handle's tag is on the name's hover.
            Some(phrase.fill(lang, &[&name]))
        }
    }
}

/// A handle without its tag (`Bob#0012` → `Bob`); a nickname as it is.
pub(crate) fn short_name(name: &str) -> String {
    match name.rsplit_once('#') {
        Some((base, tag)) if !base.is_empty() && baylee_protocol::social::valid_tag(tag) => {
            base.to_string()
        }
        _ => name.to_string(),
    }
}

/// What a notice line says.
fn notice_text(phrase: ChatPhrase, args: &[String], lang: Lang) -> String {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    phrase.fill(lang, &args)
}

/// A line as plain text: what Copy puts on the clipboard and `/state.chat`
/// reads (§6): `HH:MM [Table] Bob: text`.
pub(crate) fn plain_text(machine: &Social, conv: &ConvId, line: &ChatLine) -> String {
    let lang = Lang::En;
    let time = clock(line.at);
    if line.hidden {
        return format!("{time} {}", ChatPhrase::HiddenLine.text(lang));
    }
    match &line.kind {
        LineKind::Message { from, body, .. } => {
            let name = machine.shown_name(from);
            let prefix = prefix(machine, conv, line, lang).unwrap_or_default();
            if matches!(conv, Conv::Dm { .. }) {
                format!("{time} {prefix} {}", body.text)
            } else if body.emote {
                format!("{time} {prefix} * {name} {}", body.text)
            } else {
                format!("{time} {prefix} {name}: {}", body.text)
            }
        }
        LineKind::Unopened { from, phrase } => {
            let name = short_name(&machine.shown_name(from));
            format!("{time} {}", phrase.fill(lang, &[&name]))
        }
        LineKind::Notice { phrase, args } | LineKind::Server { phrase, args } => {
            format!("{time} {}", notice_text(*phrase, args, lang))
        }
    }
}

/// What stands in words behind a line: why it was not sent, what it waits
/// for, or that its key was not compared. `None` for a line on its way or
/// done: its mark says enough.
pub(crate) fn status_words(
    machine: &Social,
    line: &ChatLine,
    lang: Lang,
) -> Option<(String, Color)> {
    let (phrase, args) = machine.line_status(line);
    let words = notice_text(phrase, &args, lang);
    match phrase {
        // What is asked stands under the line, with its answers.
        ChatPhrase::MessageAccepted
        | ChatPhrase::MessagePending
        | ChatPhrase::ChatAwaitKeys
        | ChatPhrase::ChatVerifyKeys => None,
        _ if line.state == LineState::Failed => Some((words, palette::DANGER)),
        _ => Some((words, palette::CANDLE)),
    }
}

/// A question, if there is one, and its two answers.
type Asked = (Option<String>, [(ChatPhrase, LineAct); 2]);

/// What a line asks of the player, right under it.
fn asked(machine: &Social, conv: &ConvId, line: &ChatLine, lang: Lang) -> Option<Asked> {
    if line.state == LineState::Failed {
        return Some((
            status_words(machine, line, lang).map(|p| p.0),
            [
                (ChatPhrase::SendAgain, LineAct::Again),
                (ChatPhrase::RemoveButton, LineAct::Remove),
            ],
        ));
    }
    let ask = question(machine, conv, line)?;
    let name = short_name(&ask.name);
    Some((
        Some(ChatPhrase::NewKeyAsk.fill(lang, &[&name])),
        [
            (
                ChatPhrase::UseNewKey,
                LineAct::UseNewKeys(ask.tag.clone(), ask.expected),
            ),
            (ChatPhrase::CompareKeys, LineAct::Compare(ask.tag)),
        ],
    ))
}

/// Whose new keys `line` asks about. Several lines may wait for that: the
/// last of them asks for all.
pub(crate) fn question(machine: &Social, conv: &ConvId, line: &ChatLine) -> Option<social::KeyAsk> {
    if line.state != LineState::Pending {
        return None;
    }
    let ask = machine.key_ask(conv)?;
    let waits = |line: &&ChatLine| {
        line.state == LineState::Pending
            && machine.line_status(line).0 == ChatPhrase::ChatVerifyKeys
    };
    let last = machine.conversation(conv)?.lines.iter().rev().find(waits)?;
    (last.key == line.key).then_some(ask)
}

fn answers(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    line: &ChatLine,
    inks: &Inks,
    style: RowStyle,
    asked: Asked,
) -> Entity {
    let (question, answers) = asked;
    let bar = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: zpx(6.0),
                row_gap: zpx(2.0),
                margin: UiRect::left(zpx(if style.room.tight() { 6.0 } else { 36.0 })),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(question) = question {
        let words = commands
            .spawn((
                Text::new(question),
                tf(fonts, z(inks.pt)),
                TextColor(palette::CANDLE),
                Node {
                    flex_shrink: 1.0,
                    overflow: TEXT_OWN_HEIGHT,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(bar).add_child(words);
    }
    for (label, act) in answers {
        let press = super::window::ChatPress::Line(line.key.clone(), act);
        let button = super::window::line_button(commands, fonts, label.text(lang), press, inks);
        commands.entity(bar).add_child(button);
    }
    bar
}

/// An answer under a line ([`super::window::ChatPress::Line`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LineAct {
    /// Send it again.
    Again,
    /// Take it away.
    Remove,
    /// Send to somebody's new keys, exactly these, without comparing them.
    UseNewKeys(String, Vec<([u8; 32], [u8; 32])>),
    /// Compare somebody's safety number first.
    Compare(String),
}

/// Distinct speaker colour so the sender's name and left message bar stand out
/// clearly for each user.
pub(crate) fn sender_colour(tag: &str, mine: bool, swatch: Option<Color>, inks: &Inks) -> Color {
    const PALETTE: [Color; 8] = [
        Color::srgb(0.95, 0.78, 0.42),
        Color::srgb(0.54, 0.88, 0.64),
        Color::srgb(0.95, 0.60, 0.55),
        Color::srgb(0.68, 0.75, 0.98),
        Color::srgb(0.96, 0.68, 0.44),
        Color::srgb(0.86, 0.64, 0.94),
        Color::srgb(0.48, 0.86, 0.84),
        Color::srgb(0.94, 0.62, 0.78),
    ];
    if let Some(seat) = swatch {
        return seat;
    }
    if mine {
        return inks.accent;
    }
    let hash = tag.bytes().fold(0usize, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(b as usize)
    });
    PALETTE[hash % PALETTE.len()]
}

#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
fn content(
    commands: &mut Commands,
    row: Entity,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    conv: &ConvId,
    line: &ChatLine,
    inks: &Inks,
    style: RowStyle,
    swatch: Option<Color>,
) {
    let ink = channel_ink(conv, inks);
    let sentence = commands
        .spawn((
            Text::default(),
            tf(fonts, z(inks.pt)),
            TextColor(ink),
            TextLayout::new(Justify::Left, LineBreak::WordOrCharacter),
            Node {
                flex_shrink: 1.0,
                overflow: TEXT_OWN_HEIGHT,
                ..default()
            },
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ))
        .id();
    commands.entity(row).add_child(sentence);
    let span = |commands: &mut Commands, text: String, font: TextFont, colour: Color| {
        let id = commands
            .spawn((TextSpan::new(text), font, TextColor(colour)))
            .id();
        commands.entity(sentence).add_child(id);
        id
    };
    if style.timestamps && style.room.tight() {
        span(
            commands,
            format!("{}   ", clock(line.at)),
            tf(fonts, z(inks.pt * 0.78)),
            inks.soft.with_alpha(0.78),
        );
    }
    match &line.kind {
        LineKind::Unopened { from, phrase } => {
            span(
                commands,
                glyph::LOCK.to_string(),
                icon_tf(fonts, z(inks.pt * 0.8)),
                palette::CANDLE,
            );
            let name = short_name(&machine.shown_name(from));
            let words = if line.hidden {
                ChatPhrase::HiddenLine.text(lang).to_owned()
            } else {
                phrase.fill(lang, &[&name])
            };
            span(
                commands,
                format!("  {words}"),
                tf_italic(fonts, z(inks.pt)),
                inks.soft,
            );
        }
        LineKind::Notice { phrase, args } | LineKind::Server { phrase, args } => {
            let colour = if is_error(*phrase) {
                palette::DANGER
            } else {
                inks.soft
            };
            span(
                commands,
                notice_text(*phrase, args, lang),
                tf_italic(fonts, z(inks.pt)),
                colour,
            );
        }
        LineKind::Message { from, body, mine } => {
            if line.hidden {
                span(
                    commands,
                    ChatPhrase::HiddenLine.text(lang).to_string(),
                    tf_italic(fonts, z(inks.pt)),
                    inks.soft,
                );
                return;
            }
            let roomy = !style.room.tight();
            super::attach::view::lay(
                commands, row, sentence, body, &line.key, *mine, fonts, inks, roomy,
            );
            let faded = 1.;
            let private = matches!(conv, Conv::Dm { .. });
            let body_col = inks.ink;
            let name_col = sender_colour(&from.tag, *mine, swatch, inks);
            if style.room.tight() {
                let label = style
                    .prefix
                    .then(|| prefix(machine, conv, line, lang))
                    .flatten();
                // A whisper among other lines names its person once: "From
                // Bob:" stands for the channel and the name.
                let partner = label.as_ref().and(conv.partner(&machine.me().tag));
                if let Some((label, tag)) = label.as_ref().zip(partner) {
                    let id = span(
                        commands,
                        format!("{label} "),
                        tf_bold(fonts, z(inks.pt)),
                        ink,
                    );
                    let person = machine.person(tag);
                    commands.entity(id).insert((
                        Pickable::default(),
                        ChatName {
                            handle: person.handle.clone(),
                            tag: person.tag.clone(),
                            guest: person.guest,
                        },
                    ));
                    person_link(commands, id, &person.handle, person.guest, false);
                } else {
                    if let Some(label) = label {
                        span(
                            commands,
                            format!("{label} "),
                            tf(fonts, z(inks.pt * 0.8)),
                            ink,
                        );
                    }
                    let name = short_name(&machine.shown_name(from));
                    let id = span(
                        commands,
                        format!("{name}: "),
                        tf_bold(fonts, z(inks.pt)),
                        name_col,
                    );
                    if *mine {
                        person_link(commands, id, &from.handle, from.guest, false);
                    } else {
                        commands.entity(id).insert((
                            Pickable::default(),
                            ChatName {
                                handle: from.handle.clone(),
                                tag: from.tag.clone(),
                                guest: from.guest,
                            },
                        ));
                        person_link(commands, id, &from.handle, from.guest, false);
                    }
                }
            }
            if let Some(context) = body
                .attachment
                .as_ref()
                .and_then(|a| a.original(machine, conv))
                .and_then(quoted)
            {
                let (whom, context) = context;
                span(
                    commands,
                    glyph::QUOTE.to_string(),
                    icon_tf(fonts, z(inks.pt * 0.68)),
                    name_col,
                );
                let name = short_name(&machine.shown_name(whom));
                let id = span(
                    commands,
                    format!("  {name}"),
                    tf_bold(fonts, z(inks.pt * 0.88)),
                    inks.soft,
                );
                commands.entity(id).insert(Pickable::default());
                person_link(commands, id, &whom.handle, whom.guest, false);
                span(
                    commands,
                    format!("  ·  {context}\n"),
                    tf_italic(fonts, z(inks.pt * 0.88)),
                    inks.soft,
                );
            }
            if let Some(social::Attachment::Media(_)) = &body.attachment {
                // The word before it is for a reader without the file.
                let own = super::media::caption(&body.text).to_owned();
                if !own.is_empty() {
                    span(commands, own, tf(fonts, z(inks.pt)), body_col);
                }
            } else if let Some(social::Attachment::Sticker { id }) = &body.attachment
                && super::attach::stickers::known(*id)
            {
                // The word in the text is for a reader without the picture.
            } else if let Some(
                social::Attachment::Deck { .. } | social::Attachment::Replay { .. },
            ) = &body.attachment
            {
                // The name, what it is, and a line of the sender's own.
                let (first, own) = body.text.split_once('\n').unwrap_or((&body.text, ""));
                let (title, rest) = first.split_once(" · ").unwrap_or((first, ""));
                let (title, rest) = (title.to_owned(), rest.to_owned());
                span(commands, title, tf_bold(fonts, z(inks.pt)), body_col);
                if !rest.is_empty() {
                    let gap = if roomy { "\n" } else { "  ·  " };
                    let font = tf(fonts, z(inks.pt * 0.88));
                    span(commands, format!("{gap}{rest}"), font, inks.soft);
                }
                if let Some(social::Attachment::Deck { commanders, .. }) = &body.attachment {
                    for &card in commanders {
                        let id = baylee_core::ids::CardIndex::new(card);
                        let Some(def) = baylee_cards::by_index(id) else {
                            continue;
                        };
                        let gap = if roomy { "\n" } else { "  " };
                        let words = format!("{gap}[{}]", def.name());
                        let id = span(commands, words, tf(fonts, z(inks.pt)), inks.link);
                        commands.entity(id).insert((
                            Pickable::default(),
                            ChatCardLink {
                                card,
                                face: 0,
                                print: None,
                            },
                        ));
                    }
                }
                if !own.is_empty() {
                    let words = format!("\n{own}");
                    span(commands, words, tf(fonts, z(inks.pt)), body_col);
                }
            } else if let Some(to) = body.invitation() {
                let icon = if to.offer == social::Offer::Watch {
                    glyph::EYE
                } else {
                    glyph::PLAY
                };
                span(
                    commands,
                    icon.to_string(),
                    icon_tf(fonts, z(inks.pt)),
                    inks.accent,
                );
                let words = machine.invitation_line(to, lang);
                span(
                    commands,
                    format!("  {words}"),
                    tf_bold(fonts, z(inks.pt)),
                    body_col,
                );
            } else if let Some(film) = body.missed_call() {
                // Its sign stands beside it and calls back (`attach::view`).
                let words = social::missed::said(film, *mine).text(lang);
                span(
                    commands,
                    words.to_owned(),
                    tf_bold(fonts, z(inks.pt)),
                    body_col,
                );
            } else if let Some(social::Attachment::Reaction { mark, .. }) = &body.attachment
                && body.text == mark.text()
            {
                let (icon, ink) = super::menu::reaction_ink(*mark);
                if matches!(mark, social::Reaction::Face { .. }) {
                    span(commands, mark.text(), tf(fonts, z(inks.pt * 1.6)), ink);
                } else {
                    span(commands, icon.to_string(), icon_tf(fonts, z(inks.pt)), ink);
                }
                if *mark == social::Reaction::GoodGame {
                    span(commands, "  GG".to_owned(), tf_bold(fonts, z(inks.pt)), ink);
                }
            } else if social::compose::faces::large(&body.text) {
                span(
                    commands,
                    body.text.clone(),
                    tf(fonts, z(inks.pt * 1.85)),
                    body_col,
                );
            } else {
                for (text, piece) in pieces(body) {
                    match piece {
                        Piece::Words => {
                            let font = if body.emote {
                                tf_italic(fonts, z(inks.pt))
                            } else {
                                tf(fonts, z(inks.pt))
                            };
                            span(commands, text, font, body_col);
                        }
                        Piece::Mention(_) => {
                            let shown = text
                                .strip_prefix("[@")
                                .and_then(|s| s.strip_suffix(']'))
                                .map_or_else(|| text.clone(), |s| format!("@{s}"));
                            let mention_col = if private {
                                palette::CANDLE.with_alpha(faded)
                            } else {
                                WHISPER_INK.with_alpha(faded)
                            };
                            let id = span(commands, shown, tf_bold(fonts, z(inks.pt)), mention_col);
                            super::attach::players::mention(commands, id, machine, body, &text);
                        }
                        Piece::Link(link) => {
                            let font = TextFont {
                                font: bevy::text::FontSource::Handle(fonts.medium.clone()),
                                ..tf(fonts, z(inks.pt))
                            };
                            let id = span(commands, text, font, inks.link.with_alpha(faded));
                            commands.entity(id).insert((Pickable::default(), link));
                        }
                    }
                }
            }
            let marks = span(commands, String::new(), tf(fonts, z(inks.pt)), inks.accent);
            commands
                .entity(marks)
                .insert(super::attach::faces::Marks(line.key.clone()));
        }
    }
}

fn is_error(phrase: ChatPhrase) -> bool {
    matches!(
        phrase,
        ChatPhrase::UnknownCommand
            | ChatPhrase::MissingName
            | ChatPhrase::MissingText
            | ChatPhrase::NoTable
            | ChatPhrase::NoTeam
            | ChatPhrase::NoGroup
            | ChatPhrase::NoGroupNumber
            | ChatPhrase::NoReply
            | ChatPhrase::NoSuchPlayer
            | ChatPhrase::AmbiguousName
            | ChatPhrase::GuestsCannot
            | ChatPhrase::SendNotAllowed
            | ChatPhrase::SendTooLarge
            | ChatPhrase::SendRefused
            | ChatPhrase::SendStale
            | ChatPhrase::ChatOff
            | ChatPhrase::RosterMismatch
            | ChatPhrase::MisaddressedDropped
    )
}

/// A piece of a body's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Piece {
    /// Its words.
    Words,
    /// A player by tag, bold: pointing at the name shows their card.
    Mention(String),
    /// A card link, with the printing the line named.
    Link(ChatCardLink),
}

/// A body cut at its links and mentions (spans in characters).
pub(crate) fn pieces(body: &social::Body) -> Vec<(String, Piece)> {
    if body.links.is_empty() && body.mentions.is_empty() {
        return links::plain(&body.text);
    }
    let chars: Vec<char> = body.text.chars().collect();
    let mut marks: Vec<([usize; 2], Piece)> = body
        .links
        .iter()
        .map(|l| {
            (
                l.at,
                Piece::Link(ChatCardLink {
                    card: l.card,
                    face: l.face,
                    print: l.print.clone(),
                }),
            )
        })
        .chain(
            body.mentions
                .iter()
                .map(|m| (m.at, Piece::Mention(m.tag.clone()))),
        )
        .collect();
    marks.sort_by_key(|(at, _)| at[0]);
    let mut out = Vec::new();
    let mut at = 0;
    for (span, piece) in marks {
        if span[0] < at || span[1] > chars.len() || span[0] >= span[1] {
            continue;
        }
        if span[0] > at {
            out.push((chars[at..span[0]].iter().collect(), Piece::Words));
        }
        out.push((chars[span[0]..span[1]].iter().collect(), piece));
        at = span[1];
    }
    if at < chars.len() {
        out.push((chars[at..].iter().collect(), Piece::Words));
    }
    out
}

#[cfg(test)]
mod glass_tests {
    use bevy::prelude::*;

    // The glass is the kit's; the inks the chat writes on it are the
    // chat's, so the test that holds the two together stands here.
    /// The reading glass lets the room through, so what comes through must
    /// not take the lines: over the tavern fire's orange, blended in linear
    /// light as the UI is, the quietest inks the lobby writes on it keep
    /// WCAG's 4.5 : 1 at every stop. The flat 0.66 the chat once had gave
    /// 2.5 : 1, which the last assertion holds on to.
    #[test]
    fn the_reading_glass_keeps_quiet_ink_over_the_fire() {
        let fire = Color::srgb(0.90, 0.50, 0.15).to_linear();
        let luminance = |c: LinearRgba| 0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue;
        let contrast = |ink: Color, glass: Color| {
            let over = glass.to_linear();
            let share = over.alpha;
            let under = LinearRgba::rgb(
                over.red * share + fire.red * (1.0 - share),
                over.green * share + fire.green * (1.0 - share),
                over.blue * share + fire.blue * (1.0 - share),
            );
            (luminance(ink.to_linear()) + 0.05) / (luminance(under) + 0.05)
        };
        let quiet = [crate::shellkit::tokens::MUTED, super::LOBBY_INKS.soft];
        for density in [
            crate::shellkit::glass::Density::Reading,
            crate::shellkit::glass::Density::Solid,
        ] {
            for glass in crate::shellkit::glass::tints(density) {
                for ink in quiet {
                    let ratio = contrast(ink, glass);
                    assert!(ratio >= 4.5, "{density:?} {glass:?} {ink:?}: {ratio}");
                }
            }
        }
        // Glass, not a slab: the room still comes through the reading glass.
        assert!(
            crate::shellkit::glass::tints(crate::shellkit::glass::Density::Reading)
                .iter()
                .all(|glass| glass.alpha() < crate::shellkit::tokens::PANEL.alpha())
        );
        let flat = super::LOBBY_INKS.ground;
        assert!(contrast(super::LOBBY_INKS.soft, flat) < 3.0);
    }
}
