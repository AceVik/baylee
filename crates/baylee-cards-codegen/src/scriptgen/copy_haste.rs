//! How long a token copy keeps the haste its maker gives it.
//!
//! "That token gains haste" has no end (CR 611.2a), "… gains haste until end
//! of turn" ends with the turn. The effects that make copies carry a field for
//! the second only, so the first is a sentence of its own about the tokens
//! just made.

use super::Params;

/// The haste a line gives the token copies it makes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum CopyHaste {
    None,
    ThisTurn,
    Kept,
}

/// The value of the effect's own field.
impl std::fmt::Display for CopyHaste {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", *self == Self::ThisTurn)
    }
}

impl CopyHaste {
    /// Takes `PumpKeywords$` and its `PumpDuration$`; `None` refuses the line.
    pub(super) fn take(p: &mut Params) -> Option<Self> {
        match (
            p.take("PumpKeywords").as_deref(),
            p.take("PumpDuration").as_deref(),
        ) {
            (None, None) => Some(Self::None),
            (Some("Haste"), None) => Some(Self::Kept),
            (Some("Haste"), Some("EOT" | "EndOfTurn" | "UntilEndOfTurn")) => Some(Self::ThisTurn),
            _ => None,
        }
    }

    /// `copy`, an effect that makes token copies, and what they keep.
    pub(super) fn on(self, copy: &str) -> String {
        if self != Self::Kept {
            return copy.to_string();
        }
        format!(
            "Effect::Sequence(&[{copy}, Effect::RepeatEachObject {{ \
             zone: ZoneSel::Battlefield, filter: &Filter::Any, only_found: true, \
             then: &[Effect::PumpEventObject {{ power: Amount::Fixed(0), \
             toughness: Amount::Fixed(0), keywords: KeywordSet::HASTE, \
             duration: Duration::Indefinitely }}] }}])"
        )
    }
}
