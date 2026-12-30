//! The first line written by the seat's `reports/body.rs`. This is a display
//! convention only. The warning, the observation and the rest are plain text.

use super::{Act, Answer, Answered, AtCentral, Block, Cell, Cx, Detail, Phrase, Report, Wanted};
use crate::manage::desk::wanted::Slot;

const ONE: &str = "Untrusted: a report written by a language model while it ";
const MANY: &str = "Untrusted: reports written by a language model while it ";
const CHECK: &str = " the model's own claim of a rules or engine error: check it against the Comprehensive Rules, the card's Oracle text and the game's record.";

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_alphanumeric() || "-_./:@+".contains(c))
}

fn mind(text: &str) -> bool {
    let Some(model) = text.strip_prefix("model ") else {
        return false;
    };
    match model.split_once(", profile ") {
        Some((model, profile)) => identifier(model) && identifier(profile),
        None => identifier(model),
    }
}

/// Split only after a complete warning, keeping every character in the detail.
pub(super) fn split(text: &str) -> Option<(&str, &str)> {
    let (warning, body) = text.split_at(text.find('\n')?);
    if body.trim().is_empty() {
        return None;
    }
    let line = warning.strip_suffix(CHECK)?;
    let (who, one) = if let Some(after) = line.strip_prefix(ONE) {
        (after.strip_suffix("). It is")?, true)
    } else {
        (
            line.strip_prefix(MANY)?.strip_suffix("). Each one is")?,
            false,
        )
    };
    let who = who
        .strip_prefix("played P")
        .or_else(|| who.strip_prefix("watched the trained AI play P"))?;
    let (seat, minds) = who.split_once(" (")?;
    let n = seat.parse::<u16>().ok()?;
    if !(1..=256).contains(&n) || seat != n.to_string() {
        return None;
    }
    let valid = if one {
        mind(minds)
    } else {
        minds.split("; then ").all(mind)
    };
    valid.then_some((warning, body))
}

/// Log attachments and the question number come before the observation.
fn observation(body: &str) -> Option<&str> {
    let (header, observed) = body.split_once("\n   Observed: ")?;
    let question = header.lines().last()?;
    let question = question.strip_prefix("1. ").unwrap_or(question);
    let (number, turn) = question.strip_prefix('q')?.split_once(", turn ")?;
    number.parse::<u64>().ok()?;
    let (turn, _) = turn.split_once(": ")?;
    turn.split(',').next()?.parse::<u32>().ok()?;
    observed.lines().next().filter(|s| !s.trim().is_empty())
}

pub(super) fn preview(cx: &Cx<'_>, report: &Report) -> Cell {
    let excerpt = report.excerpt.as_str();
    let wanted = Wanted::Central(AtCentral::Report(report.id));
    let full = cx.desk.answers.of(&wanted).and_then(Slot::answer);
    let text = match full {
        Some(Answered::Central(answer)) if !excerpt.is_empty() => match &**answer {
            Answer::Report { report: page }
                if page.report.id == report.id && page.text.starts_with(excerpt) =>
            {
                &page.text
            }
            _ => excerpt,
        },
        _ => excerpt,
    };
    let Some((_, body)) = split(text) else {
        return Cell::text(excerpt);
    };
    let Some(words) = observation(body) else {
        return Cell::text(excerpt);
    };
    // The cut may leave just the first letter of an observation. Keep the
    // excerpt until the visible row has its complete first line.
    if full.is_none()
        && body.ends_with(words)
        && excerpt.chars().count() == central_api::reports::EXCERPT
    {
        return Cell::text(excerpt);
    }
    Cell {
        caption: Some(cx.text(Phrase::ManageAiModel)),
        ..Cell::text(
            words
                .chars()
                .take(central_api::reports::EXCERPT)
                .collect::<String>(),
        )
    }
}

/// Central's excerpt may end in the warning or the log note. Only ask for
/// details of visible candidates, after sorting and pagination.
pub(in crate::manage::desk) fn request_previews(cx: &Cx<'_>, blocks: &[Block]) {
    for block in blocks {
        let Block::Table(table) = block else { continue };
        for row in &table.rows {
            let Some(Act::Open(Detail::Report(id))) = row.opens else {
                continue;
            };
            let Some(cell) = row.cells.get(table.about) else {
                continue;
            };
            let text = &cell.text;
            if (text.starts_with(ONE) || text.starts_with(MANY))
                && text.chars().count() == central_api::reports::EXCERPT
            {
                cx.wants(&Wanted::Central(AtCentral::Report(id)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bundle_can_name_the_trainer_and_a_second_model() {
        let warning = format!(
            "{MANY}watched the trained AI play P2 (model a/b:1, profile test; then model b). Each one is{CHECK}"
        );
        let body = "\n\n1. q12, turn 8, after log line 22: wrong_outcome\n   Observed: One extra draw.\n   Expected: None.";
        let text = format!("{warning}{body}");
        assert_eq!(split(&text), Some((warning.as_str(), body)));
        assert_eq!(observation(body), Some("One extra draw."));
        for invalid in [
            text.replace("P2", "P0"),
            text.replace("P2", "P02"),
            text.replace("P2", "P257"),
            text.replace("Each one is", "It is"),
            text.replace("model b", "model "),
            text.replace("played", "playing").replace("watched", "saw"),
            text.replace("record.", "record!"),
            format!(" {text}"),
            format!("{warning}\n"),
        ] {
            assert!(split(&invalid).is_none());
        }
    }
}
