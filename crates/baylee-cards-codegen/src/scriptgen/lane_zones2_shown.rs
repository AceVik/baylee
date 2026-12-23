//! What a card shows to everybody, held against what it prints.
//!
//! "Look at the top seven cards" shows them to one player (CR 701.20e). The
//! reference writes `Reveal$ True` for the cards picked from among them, and
//! read as "reveal all" that line tells every opponent what stays hidden.
use super::Tx;

/// The effects that show cards out of a library or a hand to every player.
const PUBLIC: [&str; 4] = [
    "reveal_all: true",
    "Effect::RevealTop {",
    "Effect::RevealHand {",
    "Effect::RevealRandomFromHand {",
];

fn said(oracle: &str) -> String {
    crate::lines::without_reminder(oracle).to_ascii_lowercase()
}

/// Whether a player is told to look at cards.
fn looks(said: &str) -> bool {
    said.contains("look at ") || said.contains("looks at ")
}

/// How often the card says that a hand or the top of a library is revealed.
/// Cards revealed "from among them" were looked at before.
fn shows(said: &str) -> usize {
    let public = |rest: &str| {
        let end = [" and ", ", ", " then ", ".", ":", "\n", "\\n"]
            .iter()
            .filter_map(|stop| rest.find(stop))
            .min()
            .unwrap_or(rest.len());
        let what = &rest[..end];
        !what.contains("from among")
            && (what.contains("librar")
                || what
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|word| matches!(word, "top" | "hand" | "hands")))
    };
    ["reveal ", "reveals "]
        .iter()
        .flat_map(|verb| said.split(verb).skip(1))
        .filter(|rest| public(rest))
        .count()
}

impl Tx<'_> {
    /// Whether a card that says "look at" was read as showing more to
    /// everybody than it prints.
    pub(super) fn zones2_shows_too_much(&self) -> bool {
        let said = said(self.oracle);
        looks(&said) && {
            let read: usize = self
                .body
                .abilities
                .iter()
                .map(String::as_str)
                .chain([self.body.statics.as_str()])
                .map(|text| {
                    PUBLIC
                        .iter()
                        .map(|shown| text.matches(shown).count())
                        .sum::<usize>()
                })
                .sum();
            read > shows(&said)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{looks, said, shows};

    #[test]
    fn a_reminder_says_nothing() {
        let text = said("Scry 2. (To scry 2, look at the top two cards.) Draw a card.");
        assert!(!looks(&text), "{text}");
    }

    #[test]
    fn only_a_hand_or_a_library_shown_counts() {
        for (text, count) in [
            (
                "Look at the top five cards of your library. You may reveal a land card from among them and put it into your hand.",
                0,
            ),
            (
                "Look at the top card of your library. If it's a land card, you may reveal it and put it into your hand.",
                0,
            ),
            (
                "Look at the top card of your library. You may reveal that card, then put it into your hand.",
                0,
            ),
            ("Reveal the top card of your library.", 1),
            (
                "Target player reveals the top two cards of their library.",
                1,
            ),
            (
                "Target opponent reveals their hand. Reveal the top card of your library.",
                2,
            ),
            (
                "Each player reveals cards from the top of their library until they reveal a land card.",
                1,
            ),
            ("Reveal a card at random from your hand.", 1),
        ] {
            assert_eq!(shows(&said(text)), count, "{text}");
        }
    }
}
