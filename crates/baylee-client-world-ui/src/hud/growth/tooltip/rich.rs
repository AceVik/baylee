//! Colour the translated labels and their values without introducing markup
//! into Fluent or interpreting any player-supplied strings.
use super::{Kit, Phrase, tf, tf_bold, tokens};
use bevy::prelude::*;

#[derive(Clone, Copy)]
pub(super) enum Style {
    Effect,
    Preview,
    Cost,
}

pub(super) fn line(
    cmd: &mut Commands,
    kit: Kit,
    parent: Entity,
    text: &str,
    size: f32,
    style: Style,
) {
    let (label, value) = match style {
        Style::Effect => (tokens::INK, tokens::GAIN),
        Style::Preview => (tokens::SILVER, tokens::GAIN.mix(&tokens::SILVER, 0.30)),
        Style::Cost => (tokens::SILVER, tokens::GOLD),
    };
    let root = cmd
        .spawn((
            Text::default(),
            tf(kit.fonts, size),
            TextColor(label),
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    // Match translated labels, not whitespace: a header can have several
    // words or run directly into a number in different languages.
    let keywords: &[Phrase] = match style {
        Style::Preview => &[Phrase::TalentTipNext, Phrase::GrowthResonance],
        Style::Cost => &[
            Phrase::GrowthFocus,
            Phrase::GrowthRunes,
            Phrase::GrowthPassive,
            Phrase::TalentTipPath,
        ],
        Style::Effect => &[],
    };
    let mut body = text;
    for key in keywords {
        let word = key.text(kit.lang());
        if let Some(tail) = body.strip_prefix(word) {
            cmd.spawn((
                TextSpan::new(word),
                tf_bold(kit.fonts, size),
                TextColor(tokens::ACCENT.mix(&tokens::INK, 0.4)),
                Pickable::IGNORE,
                ChildOf(root),
            ));
            body = tail;
            break;
        }
    }
    for (number, part) in runs(body) {
        let (font, tint) = if number {
            (tf_bold(kit.fonts, size), value)
        } else if matches!(style, Style::Effect) {
            (tf_bold(kit.fonts, size), tokens::ACCENT.mix(&label, 0.6))
        } else {
            (tf(kit.fonts, size), label)
        };
        cmd.spawn((
            TextSpan::new(part),
            font,
            TextColor(tint),
            Pickable::IGNORE,
            ChildOf(root),
        ));
    }
}

// Include the sign, fractions like 1/1 and both decimal conventions. A
// punctuation mark at the end of a sentence remains part of the prose.
pub(super) fn runs(mut text: &str) -> impl Iterator<Item = (bool, &str)> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let Some(digit) = text.find(|c: char| c.is_ascii_digit()) else {
            return Some((false, std::mem::take(&mut text)));
        };
        let start = text[..digit].trim_end_matches(['+', '-', '−']).len();
        if start > 0 {
            let (label, rest) = text.split_at(start);
            text = rest;
            return Some((false, label));
        }
        let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
        let mut end = digit + digits(&text[digit..]);
        if text[end..].starts_with(['.', ',', '/']) {
            let tail = digits(&text[end + 1..]);
            if tail > 0 {
                end += tail + 1;
            }
        }
        if let Some(after) = text[end..]
            .trim_start_matches([' ', '\u{a0}', '\u{202f}'])
            .strip_prefix('%')
        {
            end = text.len() - after.len();
        }
        let (number, rest) = text.split_at(end);
        text = rest;
        Some((true, number))
    })
}
