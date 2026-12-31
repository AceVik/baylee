//! A fault the model noticed, as Central takes it (baylee-central
//! `central:docs/play/ai-setup.md` §14): from the `report` of an answer
//! ([`crate::reports`]) or from the MCP worker's `report_bug`. The model's
//! words stay data: they are cut to what Central keeps and never read.

use crate::ranked::mcp::Claim;
use crate::reports::{Filed, Kind as Said};
use baylee_account::gateway::shown_char;
use baylee_account::ranked::Id;
use baylee_account::ranked::ai::fault::{Fault, Kind, MAX_CARDS, MAX_TEXT};
use baylee_account::ranked::ai::list::valid_card_name;
use baylee_cards_dsl::Coverage;

/// What stands where the model named nothing.
const UNSAID: &str = "(not said)";

/// `text` as Central keeps it.
fn kept(text: &str) -> String {
    let clean: String = text
        .chars()
        .map(|c| if c == '\n' || shown_char(c) { c } else { ' ' })
        .take(MAX_TEXT)
        .collect();
    let clean = clean.trim();
    if clean.is_empty() {
        UNSAID.to_owned()
    } else {
        clean.to_owned()
    }
}

/// `word` as a key: what a log line may hold of it.
fn key(word: &str) -> String {
    let word: String = word
        .chars()
        .filter(char::is_ascii_graphic)
        .take(64)
        .collect();
    if word.is_empty() {
        "unknown".to_owned()
    } else {
        word
    }
}

/// The names of `cards` that are cards, each once, and whether one of them
/// was read by the card generator and never played in a test.
fn named<'a>(cards: impl IntoIterator<Item = &'a str>) -> (Vec<String>, bool) {
    let mut names: Vec<String> = Vec::new();
    let mut untested = false;
    for card in cards {
        let name = card.trim();
        if !valid_card_name(name) || names.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            continue;
        }
        if names.len() == MAX_CARDS {
            break;
        }
        untested |= is_untested(name);
        names.push(name.to_owned());
    }
    (names, untested)
}

/// Whether the card this build plays by `name` was only generated.
#[must_use]
pub fn is_untested(name: &str) -> bool {
    baylee_cards::decks::by_name(name)
        .and_then(baylee_cards::by_index)
        .is_some_and(|def| matches!(def.coverage, Coverage::Generated))
}

/// The report a model filed beside an answer.
#[must_use]
pub fn of_report(match_id: Id, filed: &Filed) -> Fault {
    let report = &filed.report;
    let (cards, untested) = named(report.cards.iter().map(|card| card.name.as_str()));
    let mut rule: Vec<String> = report.rules.clone();
    rule.extend(report.cards.iter().filter_map(|card| {
        card.oracle_quote
            .as_ref()
            .map(|quote| format!("{}: \"{quote}\"", card.name))
    }));
    rule.extend(report.evidence.clone());
    Fault {
        match_id,
        turn: filed.moment.turn,
        kind: match report.kind {
            Said::RulesError | Said::CardTextMismatch | Said::WrongOutcome => Kind::Rules,
            Said::MissingOption => Kind::NotOffered,
            Said::IllegalOption => Kind::WronglyOffered,
            Said::DisplayText => Kind::Wording,
            Said::Other | Said::Unverified => Kind::Other,
        },
        question: key(&filed.moment.pending),
        cards,
        expected: kept(report.expected.as_deref().unwrap_or_default()),
        rule: kept(&rule.join("\n")),
        happened: kept(&report.observed),
        untested,
        model: key(&filed.model),
        version: key(baylee_build::short()),
    }
}

/// The report a model filed over MCP, played by `model`.
#[must_use]
pub fn of_claim(match_id: Id, claim: &Claim, model: &str) -> Fault {
    let (cards, untested) = named(claim.cards.iter().map(String::as_str));
    let rule: Vec<&str> = [&claim.rule, &claim.citation]
        .into_iter()
        .filter_map(Option::as_deref)
        .collect();
    Fault {
        match_id,
        turn: claim.turn,
        kind: match claim.kind.as_deref() {
            Some("rules") => Kind::Rules,
            Some("not_offered") => Kind::NotOffered,
            Some("wrongly_offered") => Kind::WronglyOffered,
            Some("wording") => Kind::Wording,
            _ => Kind::Other,
        },
        question: key(&claim.question),
        cards,
        expected: kept(&claim.expected),
        rule: kept(&rule.join("\n")),
        happened: kept(&claim.observed),
        untested,
        model: key(model),
        version: key(baylee_build::short()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim() -> Claim {
        Claim {
            turn: 4,
            question: "Priority".into(),
            kind: Some("not_offered".into()),
            cards: vec!["Shock".into(), "shock".into(), " ".into()],
            observed: "Shock was\u{0} not offered".into(),
            expected: "\u{200b}".into(),
            rule: Some("117.1a".into()),
            citation: Some("A player may cast an instant spell any time".into()),
        }
    }

    #[test]
    fn a_claim_becomes_a_report_central_takes() {
        let fault = of_claim([7; 16], &claim(), "claude-sonnet-5-6");
        assert!(fault.valid(), "{fault:?}");
        assert_eq!(fault.kind, Kind::NotOffered);
        assert_eq!(fault.cards, ["Shock"]);
        assert_eq!(fault.expected, UNSAID);
        assert!(fault.rule.starts_with("117.1a\nA player"));
        assert_eq!((fault.turn, fault.model.as_str()), (4, "claude-sonnet-5-6"));
        let long = of_claim(
            [7; 16],
            &Claim {
                observed: "ä".repeat(5000),
                kind: Some("more".into()),
                question: "a b\n".into(),
                ..claim()
            },
            "",
        );
        assert!(long.valid());
        assert_eq!(long.happened.chars().count(), MAX_TEXT);
        assert_eq!((long.question.as_str(), long.kind), ("ab", Kind::Other));
    }
}
