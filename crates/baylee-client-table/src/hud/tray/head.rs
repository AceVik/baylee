//! The head of the dialog: which pile it shows, what the game asks and which
//! card asks it, what is left of the clock, and the ways out.
//!
//! A drag takes hold of the whole band. Every control on it is a button, and
//! a press on a button is no drag (`input::tray_drag`).

use super::looks::accent;
use super::rows::zone_label;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::hud::LogLink;
use crate::hud::tray::bar::{WaitingClock, zone_mark};
use baylee_client_core::browser::frame::{Frame, Rail};
use baylee_client_core::decisionclock::ClockText;
use bevy::text::LineBreak;

/// The question in its own words, and the card that asks it.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Asked {
    /// What the shelf would say.
    pub question: Option<String>,
    /// "by ‹card›", and the card for a look at it.
    pub by: Option<(String, Option<LogLink>)>,
}

impl Asked {
    /// The question `duel` waits with.
    pub fn of(duel: &crate::Duel, lang: Lang, texts: &crate::cardtext::CardTexts) -> Self {
        let (Some(asked), Some(view)) = (duel.interaction.as_ref(), duel.view.as_ref()) else {
            return Self::default();
        };
        let offer = asked.token_offer(lang, &|token| {
            crate::face::offered_token_name(token, texts, lang)
        });
        let by = asked
            .note()
            .and_then(|note| note.source)
            .or_else(|| view.targeting.as_ref().map(|context| context.source.id))
            .and_then(|id| view.object(id))
            .map(|card| {
                let words = Phrase::GuardBy.fill(lang, &[&crate::face::name_of(card, view, texts)]);
                let link = (card.card.is_some() || card.token.is_some()).then_some(LogLink {
                    card: card.card,
                    token: card.token,
                });
                (words, link)
            });
        Self {
            question: offer.or_else(|| duel.headline(lang, texts)),
            by,
        }
    }
}

/// The pile's name and its mark, when the list shows one pile alone.
fn title(d: &Drawing<'_>) -> Option<String> {
    if d.compact() {
        return None;
    }
    let alone = d.browser.alone();
    match alone {
        Some(zone) => Some(zone_label(
            d.lang,
            zone,
            d.view,
            d.statics,
            d.browser,
            d.interaction,
        )),
        None if d.asked.question.is_some() && d.answering().is_some() => None,
        None => Some(Phrase::ShelfZones.text(d.lang).to_owned()),
    }
}

pub(super) fn spawn_head(commands: &mut Commands, d: &Drawing<'_>) -> Entity {
    let phone = FINGER.get().phone;
    let head = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                border: UiRect::bottom(px(1)),
                border_radius: BorderRadius::top(px(TRAY_HEAD_R)),
                flex_shrink: 0.0,
                ..default()
            },
            // The picture behind it is the head's own ground.
            BackgroundColor(if d.picture.is_some() {
                Color::NONE
            } else {
                palette::DIALOG_LIT
            }),
            BorderColor::all(Color::NONE),
            Pickable::IGNORE,
        ))
        .id();
    let row = commands
        .spawn((
            TrayGrip,
            Node {
                width: percent(100),
                min_height: px(if phone {
                    crate::shellkit::phone::CONTROL + 2.0
                } else {
                    Frame::HEAD - 1.0
                }),
                align_items: AlignItems::Center,
                column_gap: px(air(12.0)),
                padding: UiRect::horizontal(px(air(TRAY_SIDE))),
                ..default()
            },
        ))
        .id();
    let mark = spawn_mark(commands, d, phone);
    let words = spawn_words(commands, d, phone);
    let left = spawn_clock(commands, d);
    let ways = spawn_ways_out(commands, d);
    commands.entity(row).add_children(&[mark, words]);
    commands.entity(row).add_children(left.as_slice());
    commands.entity(row).add_child(ways);
    commands.entity(head).add_child(row);
    for line in rules_of_the_target(d) {
        let line = target_context_line(commands, d.fonts, &line);
        let band = commands
            .spawn((
                Node {
                    width: percent(100),
                    padding: UiRect::new(
                        px(air(TRAY_SIDE)),
                        px(air(TRAY_SIDE)),
                        px(0),
                        px(air(8.0)),
                    ),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(line)
            .id();
        commands.entity(head).add_child(band);
    }
    // The pile's own colour under all of it.
    let line = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(-1),
                height: px(2),
                ..default()
            },
            looks::accent_line(accent(shown_pile(d))),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_child(line);
    head
}

/// The pile the head is about.
fn shown_pile(d: &Drawing<'_>) -> Option<BrowseZone> {
    d.browser.alone().or_else(|| d.browser.locked())
}

/// The size of the rules of the spell that asks for targets.
const RULES: f32 = 11.0;

/// How much higher those rules make the head of a dialog `width` wide: an
/// estimate of its lines, which are wrapped where it is drawn.
pub(super) fn rules_high(
    duel: &crate::Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    width: f32,
) -> f32 {
    let (Some(asked), Some(view)) = (duel.interaction.as_ref(), duel.view.as_ref()) else {
        return 0.0;
    };
    if !duel.browser.answers_here(Some(asked)) {
        return 0.0;
    }
    let room = (width - 2.0 * air(TRAY_SIDE)).max(1.0);
    crate::choices::target_question(asked, view, lang, texts, duel.told_statics())
        .iter()
        .map(|line| {
            let wide = crate::hud::text_width(line, letters(RULES), false) * 1.08;
            (wide / room).ceil() * letters(RULES) * 1.3 + air(8.0)
        })
        .sum()
}

/// What the spell or ability that asks for targets says.
fn rules_of_the_target(d: &Drawing<'_>) -> Vec<String> {
    let Some(asked) = d.answering() else {
        return Vec::new();
    };
    let mut lines =
        crate::choices::target_question(asked, d.view, d.lang, d.faces.texts, Some(d.statics));
    let retarget = matches!(
        asked.pending(),
        baylee_engine::choice::Pending::ChooseTargets {
            reason: baylee_engine::choice::TargetPrompt::Retarget { .. },
            ..
        }
    );
    if d.compact() && !retarget {
        // The card's own preview has the rest.
        lines.truncate(1);
    }
    lines
}

/// The pile's mark on a plate of its own.
fn spawn_mark(commands: &mut Commands, d: &Drawing<'_>, phone: bool) -> Entity {
    let (side, size) = if phone { (24.0, 12.0) } else { (42.0, 19.0) };
    let zone = shown_pile(d);
    let tint = accent(zone);
    commands
        .spawn((
            Node {
                width: px(side),
                height: px(side),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            looks::emblem_light(tint),
            BorderColor::all(tint.with_alpha(0.8)),
            looks::halo(tint, if phone { 6.0 } else { 12.0 }),
            Pickable::IGNORE,
            children![(
                Text::new(zone_mark(zone).to_string()),
                icon_tf(d.fonts, size),
                TextColor(tint),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

/// A line of the head.
fn spawn_line(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                min_width: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The pile over the question, or the question over the card that asks. In a
/// narrow dialog the question has two lines and the card stands beside the
/// pile.
fn spawn_words(commands: &mut Commands, d: &Drawing<'_>, phone: bool) -> Entity {
    let narrow = !phone && d.frame().rail == Rail::Marks && !d.compact();
    let words = commands
        .spawn((
            Node {
                flex_direction: if phone {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                justify_content: if phone {
                    JustifyContent::FlexStart
                } else {
                    JustifyContent::Center
                },
                align_items: if phone {
                    AlignItems::Center
                } else {
                    AlignItems::Stretch
                },
                column_gap: px(10),
                row_gap: px(1),
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let (large, small) = if phone {
        (letters(12.5), letters(12.0))
    } else {
        (17.0, 13.0)
    };
    let title = title(d);
    let question = d
        .asked
        .question
        .as_deref()
        .filter(|_| d.answering().is_some());
    let upper = spawn_line(commands);
    let headline = title.as_deref().or(question).unwrap_or_default();
    let text = elided(
        commands,
        tf_bold(d.fonts, large),
        headline,
        palette::DIALOG_INK,
    );
    commands.entity(upper).add_child(text);
    if d.browser.peek().is_some() {
        let note = spawn_way_back(commands, d, small);
        commands.entity(upper).add_child(note);
    }
    commands.entity(words).add_child(upper);
    let below = question.filter(|_| title.is_some());
    let by = d.asked.by.as_ref().filter(|_| question.is_some());
    if below.is_none() && by.is_none() {
        return words;
    }
    let lower = spawn_line(commands);
    if let Some(question) = below {
        let text = if narrow {
            let text = dialog_text(commands, d.fonts, question, small, palette::DIALOG_INK);
            commands
                .entity(text)
                .insert(TextLayout::linebreak(LineBreak::WordBoundary));
            text
        } else {
            elided(commands, tf(d.fonts, small), question, palette::DIALOG_INK)
        };
        commands.entity(lower).add_child(text);
    }
    if let Some((by, link)) = by {
        // Who asks gives way before what is asked.
        let text = elided(commands, tf(d.fonts, small), by, palette::DIALOG_SOFT);
        commands
            .entity(text)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_shrink = 4.0);
        if let Some(link) = *link {
            // The pointer on it shows the card.
            commands.entity(text).insert((link, Pickable::default()));
        }
        let beside = if narrow && d.browser.peek().is_none() {
            upper
        } else {
            lower
        };
        commands.entity(beside).add_child(text);
    }
    commands.entity(words).add_child(lower);
    words
}

/// Beside another pile's name while a question is about its own: that this
/// one is only to be looked at, and the way back.
fn spawn_way_back(commands: &mut Commands, d: &Drawing<'_>, size: f32) -> Entity {
    let note = dialog_text(
        commands,
        d.fonts,
        Phrase::BrowsePeek.text(d.lang),
        size,
        palette::DIALOG_SOFT,
    );
    let back = dialog_label(
        commands,
        d.fonts,
        Phrase::GuardBack.text(d.lang),
        size,
        palette::CANDLE,
    );
    let button = commands
        .spawn((
            TrayPile {
                zone: d.browser.locked(),
            },
            UiButton,
            Node {
                // The head keeps its height: a finger has all of it.
                height: px(tall(22.0).min(32.0)),
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(px(8)),
                border_radius: btn_radius(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::rising_to(Color::NONE, palette::DIALOG),
        ))
        .add_child(back)
        .id();
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[note, button])
        .id()
}

/// What is left of the clock, written in place by `bar::sync_the_bar`.
fn spawn_clock(commands: &mut Commands, d: &Drawing<'_>) -> Option<Entity> {
    let left = d.look.clock.filter(|_| d.answering().is_some())?;
    let words = ClockText::of(left);
    let size = if FINGER.get().phone { 13.0 } else { 17.0 };
    Some(
        commands
            .spawn((
                WaitingClock,
                Text::new(words.as_str().to_owned()),
                tf_bold(d.fonts, size),
                TextColor(palette::DIALOG_INK),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id(),
    )
}

/// Down and out to the whole table. A sheet of the player's own closes, a
/// question's is put aside: there is no cross on a question.
fn spawn_ways_out(commands: &mut Commands, d: &Drawing<'_>) -> Entity {
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(HEAD_BTN_GAP),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if !FINGER.get().phone && !d.compact() {
        let (mark, tip) = if d.look.maximised {
            (glyph::RESTORE, Phrase::BrowseShrink)
        } else {
            (glyph::MAXIMISE, Phrase::BrowseGrow)
        };
        let out = head_button(commands, d.fonts, mark);
        commands
            .entity(out)
            .insert((TrayMaximise, crate::hud::Hint(tip.text(d.lang).into())));
        commands.entity(row).add_child(out);
    }
    let (mark, tip) = if d.browser.answering() {
        (glyph::MINIMISE, Phrase::GuardAsideTip)
    } else {
        (glyph::CLOSE, Phrase::ShellClose)
    };
    let down = head_button(commands, d.fonts, mark);
    commands
        .entity(down)
        .insert((TrayMinimise, crate::hud::Hint(tip.text(d.lang).into())));
    commands.entity(row).add_child(down);
    row
}
