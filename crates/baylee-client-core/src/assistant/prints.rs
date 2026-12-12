//! Central supplies the name, quantity, section, set and number. Finishes
//! are deliberately recovered from the player's source, not invented by a model.
use super::{DeckPlan, deck_read};
use baylee_core::preset::Finish;
use baylee_deckio::{Card, Import, Read};

/// Carry over printing choices only when the text identifies this row
/// unambiguously. Keep distinct printings of the same card separate.
#[must_use]
pub fn read_with_prints(plan: &DeckPlan, source: &str) -> Read {
    let mut read = deck_read(plan);
    let parsed = match baylee_deckio::import(source) {
        Ok(Import::Read { read, .. }) => read.document.cards,
        _ => Vec::new(),
    };
    let lower = source.to_lowercase();
    for card in &mut read.document.cards {
        let mut candidates = parsed.iter().filter(|other| same_row(card, other));
        if let Some(found) = candidates.next() {
            if candidates.next().is_none() {
                let mut print = found.row().print;
                card.set = card.set.take().or(print.set.take());
                card.collector_number = card
                    .collector_number
                    .take()
                    .or(print.collector_number.take());
                card.finish = print.finish;
                card.lang = print.lang;
                card.scryfall_id = print.scryfall_id;
            }
        } else {
            card.finish = explicit_finish(&lower, card);
        }
    }
    read
}

fn same_row(card: &Card, other: &Card) -> bool {
    card.zone == other.zone
        && card.count == other.count
        && card.name.eq_ignore_ascii_case(&other.name)
        && card
            .set
            .as_ref()
            .is_none_or(|s| other.set.as_ref() == Some(s))
        && card
            .collector_number
            .as_ref()
            .is_none_or(|n| other.collector_number.as_ref() == Some(n))
}

/// A free-form line may end with "as foil", "in Foil" or a marker.
/// Never apply one marker across several mentions or inside a note.
fn explicit_finish(source: &str, card: &Card) -> Option<Finish> {
    let name = card.name.to_lowercase();
    if name.is_empty() {
        return None;
    }
    let mut hits = source.match_indices(&name);
    let (at, _) = hits.next()?;
    if hits.next().is_some() {
        return None;
    }
    let before = source[..at].rsplit('\n').next()?;
    if before.contains('#') || before.ends_with(|c: char| c.is_alphanumeric() || c == '-') {
        return None;
    }
    let tail = source[at + name.len()..]
        .lines()
        .next()?
        .split(['#', ';'])
        .next()?
        .split(" und ")
        .next()?
        .split(" and ")
        .next()?
        .trim()
        .trim_end_matches(['.', ',', '!']);
    let mut finish = None;
    for token in tail.split_whitespace() {
        let word = token.trim_matches([',', '(', ')', '[', ']', ':']);
        let next = match word {
            "foil" if finish == Some(Finish::Etched) => continue,
            "foil" | "*f*" | "*foil*" => Finish::Foil,
            "etched" | "*e*" | "*etched*" => Finish::Etched,
            "nonfoil" | "non-foil" | "*n*" => Finish::Normal,
            "" | "aus" | "from" | "set" | "nr." | "nummer" | "number" | "in" | "as" | "als"
                if finish.is_none() =>
            {
                continue;
            }
            _ if finish.is_none()
                && [card.set.as_ref(), card.collector_number.as_ref()]
                    .into_iter()
                    .flatten()
                    .any(|field| field.eq_ignore_ascii_case(word)) =>
            {
                continue;
            }
            _ => return None,
        };
        if finish.replace(next).is_some() {
            return None;
        }
    }
    finish
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assistant::{DeckRow, Section};
    fn plan() -> DeckPlan {
        DeckPlan {
            name: None,
            rows: vec![DeckRow {
                name: "Forest".into(),
                count: 1,
                set: None,
                number: None,
                section: Section::Main,
            }],
        }
    }
    #[test]
    fn exact_prints_survive_and_mixed_finishes_are_never_guessed() {
        let mut input = plan();
        let card = |source: &str| read_with_prints(&input, source).document.cards.remove(0);
        let explicit = card("1 Forest (M11) 247 *F*");
        assert_eq!(explicit.finish, Some(Finish::Foil));
        assert_eq!(explicit.set.as_deref(), Some("M11"));
        assert_eq!(explicit.collector_number.as_deref(), Some("247"));
        assert_eq!(
            card("Bitte einmal Forest als Etched Foil.").finish,
            Some(Finish::Etched)
        );
        assert_eq!(card("1 Forest *F*\n1 Forest *E*").finish, None);
        assert_eq!(card("1 Forest # *E*").finish, None);
        input.rows[0].set = Some("M11".into());
        let chosen = read_with_prints(&input, "1 Forest (M11) 247 *F*\n1 Forest (M12) 247 *E*");
        assert_eq!(chosen.document.cards[0].finish, Some(Finish::Foil));
        input.rows[0].number = Some("247".into());
        let listed = read_with_prints(
            &input,
            "Bitte einen Forest aus M11, Nummer 247, in Foil und einen Sol Ring.",
        );
        assert_eq!(listed.document.cards[0].finish, Some(Finish::Foil));
        let other = read_with_prints(&input, "Forest und Sol Ring als Foil.");
        assert_eq!(other.document.cards[0].finish, None);
    }
}
