//! What a card's own `Oracle:` line says and its rules lines leave out.
//!
//! The reference plays some sentences from their prose alone: a cost whose
//! `{T}` nobody wrote down, an offer nobody marked as optional. Each reading
//! here takes one such clause from the printed sentence it belongs to, and
//! only where that sentence is the only one it can be.

use super::atoms::hybrid_pair;
use super::constants::cost_parts;
use super::{Chain, Tx};

/// One mana token of a `Cost$` as the card prints it.
fn mana_symbol(token: &str) -> Option<String> {
    let plain = token.chars().all(|c| c.is_ascii_digit())
        || matches!(token, "W" | "U" | "B" | "R" | "G" | "C" | "X");
    if plain {
        Some(format!("{{{token}}}"))
    } else {
        hybrid_pair(token)
    }
}

/// The parts of a printed activation cost: its mana, how many other parts
/// stand beside it, and where among all of them `{T}` stands.
struct PrintedCost {
    mana: String,
    others: usize,
    tap: Option<usize>,
}

impl PrintedCost {
    fn of(line: &str) -> Option<Self> {
        let (cost, _) = line.split_once(": ")?;
        if cost.contains('"') || cost.contains(" — ") {
            return None;
        }
        let mut read = Self {
            mana: String::new(),
            others: 0,
            tap: None,
        };
        for (at, part) in cost.split(", ").enumerate() {
            match part {
                "{T}" => read.tap = Some(at),
                "{Q}" => return None,
                _ if part.starts_with('{') && part.ends_with('}') => read.mana.push_str(part),
                _ => read.others += 1,
            }
        }
        Some(read)
    }
}

impl Tx<'_> {
    /// The sentences of the `Oracle:` line, one per printed paragraph.
    fn printed_lines(&self) -> impl Iterator<Item = &str> {
        self.oracle.split("\\n").map(str::trim)
    }

    /// Whether an activated ability is one sentence and that sentence an
    /// offer: "You may …", with no price, no alternative and no second step
    /// hanging on the answer. "You may cast" and its like are permissions,
    /// which nobody takes or leaves as the ability resolves.
    pub(super) fn prose_only_offers(prose: &str) -> bool {
        let prose = prose.to_ascii_lowercase();
        let sentence = prose.split(" (").next().unwrap_or_default().trim();
        let Some(offered) = sentence.strip_prefix("you may ") else {
            return false;
        };
        !["activate ", "attack ", "cast ", "look ", "play ", "spend "]
            .iter()
            .any(|permitted| offered.starts_with(permitted))
            && sentence.trim_end_matches('.').split(". ").count() == 1
            && ![" pay ", " unless ", " instead", ", then ", " or "]
                .iter()
                .any(|word| sentence.contains(word))
    }

    /// Whether an activated ability's own sentence begins by asking for its
    /// source: "{T}: If CARDNAME is on the battlefield, it …". The colon
    /// stands before the question, so it is asked as the ability resolves
    /// (CR 608.2c) and does not restrict who may activate it, or when.
    pub(super) fn asks_for_itself_as_it_resolves(prose: &str) -> bool {
        prose.starts_with("If CARDNAME is on the battlefield, ")
    }

    /// Turns the activation clause such a sentence was scripted as into a
    /// question about the source at resolution, which a source that left and
    /// came back answers with no (CR 400.7).
    pub(super) fn move_presence_to_resolution(
        &self,
        activation: &str,
        chain: &mut Chain,
    ) -> Option<String> {
        let about_source = activation.starts_with(", condition = Some(Condition::SourceMatches(&");
        if !about_source && !activation.is_empty() {
            return self.deny("a resolution-time presence beside an activation clause".to_string());
        }
        let effects = chain.effects.join(", ");
        chain.effects = vec![format!(
            "Effect::IfCondition {{ condition: Condition::ObjectMatches {{ what: \
             &TargetSpec::ThisObject, filter: &Filter::InZone(ZoneRef::Battlefield) }}, \
             then: &[{effects}], otherwise: &[] }}"
        )];
        Some(String::new())
    }

    /// Whether the card's one search is a step of its own that the player may
    /// decline: "… draw a card, then you may search your library for …".
    pub(super) fn offers_its_one_search_later(&self) -> bool {
        let oracle = self.oracle.to_ascii_lowercase();
        oracle.matches("search your library").count() == 1
            && oracle.contains(", then you may search your library for ")
    }

    /// Makes a chain's effects one decision, unless one of them already asks.
    pub(super) fn offer(chain: &mut Chain) {
        let asks = chain.target_up_to.is_some()
            || chain.effects.iter().any(|effect| {
                ["May", "optional: true", "min: 0", "min_pick: 0", "Copy"]
                    .iter()
                    .any(|asked| effect.contains(asked))
            });
        if !asks {
            let effects = chain.effects.join(", ");
            chain.effects = vec![format!("Effect::MayDo {{ effects: &[{effects}] }}")];
        }
    }

    /// Whether the card's one trigger on placed counters is about counters
    /// *you* put, a word the script's `CounterAddedOnce` may leave out.
    pub(super) fn says_you_put_counters(&self) -> bool {
        let oracle = self.oracle.to_ascii_lowercase();
        let yours = oracle.matches("whenever you put ").count();
        yours == 1
            && oracle.contains("whenever you put one or more ")
            && !oracle.contains("counters are put on")
    }

    /// Adds the `{T}` that the printed cost of this ability has and its
    /// `Cost$` does not. The two are the same cost when they ask the same
    /// mana and as many other parts, and nothing is added when a printed
    /// cost like it does without the symbol, or two have it.
    pub(super) fn with_printed_tap(&self, cost: Option<String>) -> Option<String> {
        let raw = cost?;
        let parts = cost_parts(&raw);
        let (mana, others): (Vec<_>, Vec<_>) = parts.iter().partition(|part| !part.contains('<'));
        let Some(mana_printed) = mana
            .iter()
            .map(|t| mana_symbol(t))
            .collect::<Option<String>>()
        else {
            return Some(raw);
        };
        let mut alike = self
            .printed_lines()
            .filter_map(PrintedCost::of)
            .filter(|printed| printed.mana == mana_printed && printed.others == others.len());
        let (Some(only), None) = (alike.next(), alike.next()) else {
            return Some(raw);
        };
        let Some(at) = only.tap else {
            return Some(raw);
        };
        // The mana is one printed part and one token per symbol here.
        let at = if at == 0 {
            0
        } else {
            (at - usize::from(!mana.is_empty()) + mana.len()).min(parts.len())
        };
        let mut tapped = parts;
        tapped.insert(at, "T".to_string());
        Some(tapped.join(" "))
    }
}
