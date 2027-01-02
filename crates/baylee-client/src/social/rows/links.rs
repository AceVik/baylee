//! Card names pasted as ordinary text by older or third-party clients.
//! Keep explicit authenticated spans intact. The fallback reads only public
//! registry names, never the hands or libraries of a player in the game.

use super::{ChatCardLink, Piece};
use std::collections::HashMap;
use std::sync::OnceLock;

fn named(name: &str) -> Option<Piece> {
    static INDEX: OnceLock<HashMap<&'static str, u32>> = OnceLock::new();
    let index = INDEX.get_or_init(|| {
        baylee_cards::unbuilt::all()
            .iter()
            .map(|card| (card.def.name(), card.def.index.get()))
            .chain(baylee_cards::all().map(|card| (card.name(), card.index.get())))
            .collect()
    });
    index.get(name).map(|&card| {
        Piece::Link(ChatCardLink {
            card,
            face: 0,
            print: None,
        })
    })
}

/// Only recognize canonical names. Single words such as "Forest" are too
/// ambiguous in ordinary sentences, so they require brackets or their own line.
pub(super) fn plain(text: &str) -> Vec<(String, Piece)> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0;
    let mut budget = 8;
    for (i, c) in text.char_indices() {
        if i < start || budget == 0 {
            continue;
        }
        let next = if c == '[' {
            let Some(end) = text[i + 1..].find(']').map(|n| i + n + 2) else {
                continue;
            };
            let name = &text[i + 1..end - 1];
            if name.starts_with('@') || name.len() > 180 {
                continue;
            }
            named(name).map(|piece| (end, piece))
        } else if c.is_uppercase() && (i == 0 || text[..i].ends_with(char::is_whitespace)) {
            let mut last = None;
            for (offset, delimiter) in text[i..]
                .char_indices()
                .take(180)
                .chain(std::iter::once((text.len() - i, ' ')))
                .filter(|(_, ch)| ch.is_whitespace() || ".!?,;:".contains(*ch))
                .take(10)
            {
                let part = &text[i..i + offset];
                if part.len() > 180 || part.contains(['[', ']', '\n']) {
                    break;
                }
                if (part.contains(' ') || text.trim() == part)
                    && let Some(link) = named(part)
                {
                    last = Some((i + offset, link));
                }
                if matches!(delimiter, '!' | '?' | '\n') {
                    break;
                }
            }
            last
        } else {
            None
        };
        if let Some((end, piece)) = next {
            if i > start {
                out.push((text[start..i].to_owned(), Piece::Words));
            }
            out.push((text[i..end].to_owned(), piece));
            budget -= 1;
            start = end;
        }
    }
    if start < text.len() {
        out.push((text[start..].to_owned(), Piece::Words));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_names_in_plain_chat_keep_all_punctuation_and_unicode() {
        let sentence = "風 · I cast Lightning Bolt on [Ajani's Pridemate]!";
        let pieces = plain(sentence);
        assert_eq!(
            pieces.iter().map(|p| p.0.as_str()).collect::<String>(),
            sentence
        );
        let names = pieces
            .iter()
            .filter(|(_, kind)| matches!(kind, Piece::Link(_)))
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, ["Lightning Bolt", "[Ajani's Pridemate]"]);
        assert!(matches!(plain("Counterspell")[0].1, Piece::Link(_)));
        assert!(matches!(plain("Forest is green")[0].1, Piece::Words));
        assert!(matches!(plain("[unknown card]")[0].1, Piece::Words));
    }
}
