//! A deck crosses the chat boundary as identities and counts. Read names
//! through the deck parser. Never copy a stored row into a message.
use super::{Attachment, Body, Lang, P, Rows};
use baylee_core::ids::CardIndex;
use std::collections::BTreeMap;

fn zone(lines: &[String]) -> Option<Vec<(u32, u16)>> {
    lines
        .iter()
        .map(|line| {
            let row = baylee_core::deckrow::parse(line).ok()?;
            let n = u16::try_from(row.count).ok()?;
            (1..=999)
                .contains(&n)
                .then_some((baylee_cards::decks::known_by_name(&row.name)?.get(), n))
        })
        .collect()
}

pub(super) fn read(rows: &Rows) -> Option<Attachment> {
    let name: String = baylee_client_core::social::text::clean(&rows.name)
        .chars()
        .filter(|c| !c.is_control())
        .take(60)
        .collect();
    Some(Attachment::Deck {
        name: (!name.trim().is_empty()).then_some(name),
        format: Some(baylee_cards::formats::canonical_format(&rows.format).to_string()),
        main: zone(&rows.cards)?,
        side: zone(&rows.sideboard)?,
        commanders: rows
            .commanders
            .iter()
            .map(|s| Some(baylee_cards::decks::known_by_name(s)?.get()))
            .collect::<Option<_>>()?,
    })
}

pub(super) fn title(snapshot: &Attachment, lang: Lang) -> String {
    let Attachment::Deck {
        name,
        format,
        main,
        side,
        ..
    } = snapshot
    else {
        return String::new();
    };
    let total = |rows: &[(u32, u16)]| rows.iter().map(|r| u32::from(r.1)).sum::<u32>();
    let title = name.as_deref().unwrap_or_else(|| P::LinkDeck.text(lang));
    let format =
        baylee_client_core::deckcheck::format_name(format.as_deref().unwrap_or("freeform"), lang);
    let add = if side.is_empty() {
        String::new()
    } else {
        format!(" + {}", total(side))
    };
    format!("{title} · {format} · {}{add}", total(main))
}

pub(super) fn body(
    deck: &Attachment,
    titled: bool,
    board: bool,
    caption: &str,
    lang: Lang,
) -> Body {
    let mut deck = deck.clone();
    if let Attachment::Deck { name, side, .. } = &mut deck {
        if !titled {
            *name = None;
        }
        if !board {
            side.clear();
        }
    }
    let mut text = title(&deck, lang);
    if !caption.trim().is_empty() {
        text.push('\n');
        text.push_str(caption.trim());
    }
    Body {
        text,
        attachment: Some(deck),
        ..Body::default()
    }
}

pub(super) fn local(deck: &Attachment, lang: Lang) -> Option<Rows> {
    let Attachment::Deck {
        name,
        format,
        main,
        side,
        commanders,
    } = deck
    else {
        return None;
    };
    let card = |id: u32| Some(baylee_cards::known(CardIndex::new(id))?.name());
    let lines = |rows: &[(u32, u16)]| {
        rows.iter()
            .map(|&(id, n)| Some(format!("{n} {}", card(id)?)))
            .collect::<Option<Vec<_>>>()
    };
    Some(Rows {
        name: name
            .clone()
            .unwrap_or_else(|| P::LinkDeck.text(lang).to_owned()),
        format: format.clone().unwrap_or_else(|| {
            if commanders.is_empty() {
                "freeform"
            } else {
                "commander"
            }
            .to_owned()
        }),
        cards: lines(main)?,
        sideboard: lines(side)?,
        commanders: commanders
            .iter()
            .map(|id| Some(card(*id)?.to_owned()))
            .collect::<Option<_>>()?,
    })
}

pub(super) fn cards(deck: &Attachment, other: Option<&Attachment>) -> Vec<(u32, String)> {
    let mut delta = BTreeMap::<(u8, u32), i32>::new();
    for (snapshot, sign) in [(Some(deck), 1), (other, -1)] {
        if let Some(Attachment::Deck {
            main,
            side,
            commanders,
            ..
        }) = snapshot
        {
            for (zone, rows) in [(0, main), (1, side)] {
                for &(id, n) in rows {
                    *delta.entry((zone, id)).or_default() += sign * i32::from(n);
                }
            }
            for &id in commanders {
                *delta.entry((0, id)).or_default() -= sign;
                *delta.entry((2, id)).or_default() += sign;
            }
        }
    }
    delta
        .into_iter()
        .filter(|(_, n)| *n != 0)
        .map(|((zone, id), n)| {
            let prefix = match zone {
                1 => "SB: ",
                2 => "CMD: ",
                _ => "",
            };
            let count = if other.is_some() {
                format!("{n:+}")
            } else {
                n.to_string()
            };
            let name = baylee_cards::known(CardIndex::new(id)).map_or("?", |d| d.name());
            (id, format!("{prefix}{count}  {name}"))
        })
        .collect()
}

pub(super) fn cover(deck: &Attachment) -> Option<u32> {
    let Attachment::Deck {
        main, commanders, ..
    } = deck
    else {
        return None;
    };
    commanders
        .first()
        .copied()
        .or_else(|| main.first().map(|r| r.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_whitelist_drops_notes_and_the_name_switch_covers_the_fallback_too() {
        let card = baylee_cards::all().next().unwrap();
        let d = Rows {
            name: "My title".into(),
            format: "modern".into(),
            cards: vec![format!("2 {} # private memo", card.name())],
            sideboard: vec![format!("1 {}", card.name())],
            commanders: Vec::new(),
        };
        let snapshot = read(&d).unwrap();
        let payload = body(&snapshot, false, false, "keep me", Lang::En);
        assert!(payload.fits_chat());
        let json = serde_json::to_string(&payload).unwrap();
        assert!(json.contains("keep me"));
        assert!(!json.contains("My title") && !json.contains("private memo"));
        assert!(
            local(payload.attachment.as_ref().unwrap(), Lang::En)
                .unwrap()
                .sideboard
                .is_empty()
        );
        assert_eq!(cards(&snapshot, payload.attachment.as_ref()).len(), 1);
        assert!(cards(&snapshot, Some(&snapshot)).is_empty());
    }
}
