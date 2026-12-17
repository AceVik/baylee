//! Central supplies the name, quantity, section, set and number. Finishes
//! are deliberately recovered from the player's source, not invented by a model.
use super::{DeckPlan, deck_read};
use crate::deckbuilder::{DeckBuilder, Named, without_flavor_printing};
use baylee_core::preset::Finish;
use baylee_deckio::{Card, Import, Read};

/// Carry over printing choices only when the text identifies this row
/// unambiguously. Keep distinct printings of the same card separate.
#[must_use]
pub fn read_with_prints(plan: &DeckPlan, source: &str, builder: &DeckBuilder) -> Read {
    let mut read = deck_read(plan);
    let parsed = match baylee_deckio::import(source) {
        Ok(Import::Read { read, .. }) => read.document.cards,
        _ => Vec::new(),
    };
    let parsed: Vec<_> = parsed
        .iter()
        .map(|row| (row, builder.named(&row.name)))
        .collect();
    let lower = source.to_lowercase();
    for card in &mut read.document.cards {
        let slot = builder.slot_of(&card.name);
        let mut candidates = parsed.iter().filter_map(|&(other, named)| {
            ((card.name.eq_ignore_ascii_case(&other.name)
                || (slot.is_some() && slot == named.slot()))
                && same_row(card, other))
            .then_some(other)
        });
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
            let known = slot.and_then(|i| builder.card(i));
            let mut names = vec![card.name.to_lowercase()];
            if let Some(known) = known {
                names.push(known.english_name.to_lowercase());
                names.extend(known.foreign_names.iter().map(|s| s.to_lowercase()));
            }
            names.sort_unstable();
            names.dedup();
            let mut mentioned = names
                .iter()
                .filter(|name| !name.is_empty() && lower.contains(*name));
            if let Some(name) = mentioned.next()
                && mentioned.next().is_none()
            {
                card.finish = explicit_finish(&lower, card, name);
            }
        }
        // The plan may have copied the print off a line that named this
        // card by a flavor name (Central reads `4 Volcano of Roku's Island
        // (TLE) 61` as Valakut, TLE 61): that set and number are the flavor
        // print's, and go as they would for the line itself.
        if slot.is_some()
            && parsed.iter().any(|&(other, named)| {
                matches!(named, Named::Flavor(_)) && named.slot() == slot && same_print(card, other)
            })
        {
            drop_flavor_print(card);
        }
    }
    read
}

/// Drops the printing a flavor name was read off, as the builder does for a
/// line that names its card by one ([`without_flavor_printing`]).
fn drop_flavor_print(card: &mut Card) {
    let print = without_flavor_printing(card.row().print);
    card.set = print.set;
    card.collector_number = print.collector_number;
    card.scryfall_id = print.scryfall_id;
}

/// Whether a planned row names the printing a source line gave: its id, or
/// its set (and number, where the line gave one).
fn same_print(card: &Card, line: &Card) -> bool {
    let id = line.scryfall_id.is_some() && line.scryfall_id == card.scryfall_id;
    let set = match (&line.set, &card.set) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        _ => false,
    };
    id || (set
        && line
            .collector_number
            .as_ref()
            .is_none_or(|n| card.collector_number.as_ref() == Some(n)))
}

fn same_row(card: &Card, other: &Card) -> bool {
    card.zone == other.zone
        && card.count == other.count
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
fn explicit_finish(source: &str, card: &Card, name: &str) -> Option<Finish> {
    let mut hits = source.match_indices(name);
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
        .split(", dazu ")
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
        let builder = DeckBuilder::new();
        let card = |source: &str| {
            read_with_prints(&input, source, &builder)
                .document
                .cards
                .remove(0)
        };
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
        let chosen = read_with_prints(
            &input,
            "1 Forest (M11) 247 *F*\n1 Forest (M12) 247 *E*",
            &builder,
        );
        assert_eq!(chosen.document.cards[0].finish, Some(Finish::Foil));
        input.rows[0].number = Some("247".into());
        let listed = read_with_prints(
            &input,
            "Bitte einen Forest aus M11, Nummer 247, in Foil und einen Sol Ring.",
            &builder,
        );
        assert_eq!(listed.document.cards[0].finish, Some(Finish::Foil));
        let other = read_with_prints(&input, "Forest und Sol Ring als Foil.", &builder);
        assert_eq!(other.document.cards[0].finish, None);
    }

    /// Central reads `4 Volcano of Roku's Island (TLE) 61 *F*` as Valakut,
    /// TLE 61. That printing is the flavor print the line named, so the row
    /// keeps the card and the finish and drops the set, number and id, as a
    /// pasted line does; a line naming Valakut by its own name keeps its
    /// set. A fixture pool.
    #[test]
    fn a_print_read_off_a_flavor_name_is_not_carried() {
        const VALAKUT: &str = "Valakut, the Molten Pinnacle";
        let mut builder = DeckBuilder::new();
        builder.set_pool(
            vec![crate::deckbuilder::PoolCard {
                index: 1,
                name: VALAKUT.into(),
                english_name: VALAKUT.into(),
                kinds: vec!["Land".into()],
                flavor_names: vec!["Volcano of Roku's Island".into()],
                ..crate::deckbuilder::PoolCard::default()
            }],
            true,
        );
        let planned = |set: Option<&str>, number: Option<&str>| DeckPlan {
            name: None,
            rows: vec![DeckRow {
                name: VALAKUT.into(),
                count: 4,
                set: set.map(Into::into),
                number: number.map(Into::into),
                section: Section::Main,
            }],
        };
        let source = "4 Volcano of Roku's Island (TLE) 61 *F*";
        for (at, plan) in [planned(None, None), planned(Some("TLE"), Some("61"))]
            .into_iter()
            .enumerate()
        {
            let card = read_with_prints(&plan, source, &builder)
                .document
                .cards
                .remove(0);
            assert_eq!(card.name, VALAKUT);
            assert_eq!(
                (card.set, card.collector_number, card.scryfall_id),
                (None, None, None),
                "plan {at}"
            );
            assert_eq!(card.finish, Some(Finish::Foil), "the finish stays");
        }
        let own = read_with_prints(
            &planned(None, None),
            &format!("4 {VALAKUT} (ZEN) 219 *F*"),
            &builder,
        )
        .document
        .cards
        .remove(0);
        assert_eq!(
            (own.set.as_deref(), own.collector_number.as_deref()),
            (Some("ZEN"), Some("219"))
        );
    }
}
