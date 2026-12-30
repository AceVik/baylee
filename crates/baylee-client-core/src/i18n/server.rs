//! Localized, known server messages. Unknown diagnostics remain intact.
use super::{Lang, ServerPhrase};

/// Translate server-owned status keys without changing card or player names.
///
/// The words are in `locales/<lang>/server/`: a message there is matched by
/// its English text exactly, and one the client does not know is shown as
/// it came, so a newer server stays diagnosable by an older client.
#[must_use]
pub fn server_message(lang: Lang, message: &str) -> String {
    if lang == Lang::En {
        return message.to_owned();
    }
    known_server_message(lang, message).unwrap_or_else(|| message.to_owned())
}

/// `message` in the player's language, if this client knows it: `None` for
/// words only the server chose, which are shown as a server's.
#[must_use]
pub fn known_server_message(lang: Lang, message: &str) -> Option<String> {
    if message == super::Phrase::EmperorNoPlanes.text(Lang::En) {
        return Some(super::Phrase::EmperorNoPlanes.text(lang).to_owned());
    }
    if let Some(name) = message.strip_prefix("Unavailable in Emperor: ") {
        return Some(super::Phrase::EmperorUnavailable.fill(lang, &[name]));
    }
    let detail = message.strip_prefix("casting: ").unwrap_or(message);
    let detail = detail.strip_prefix("illegal action: ").unwrap_or(detail);
    known(detail).map(|phrase| phrase.text(lang).to_owned())
}

/// The server message whose English is `detail`.
fn known(detail: &str) -> Option<ServerPhrase> {
    ServerPhrase::ALL
        .iter()
        .copied()
        .find(|phrase| phrase.text(Lang::En) == detail)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn emperor_refusals_preserve_the_card_name() {
        assert_eq!(
            known_server_message(
                Lang::De,
                "Planechase needs wide range because planes ignore range limits."
            ),
            Some(
                "Welten wirken unabhängig von der Reichweite. Wähle für Planechase „Unbegrenzt“."
                    .to_owned()
            )
        );
        assert_eq!(
            server_message(Lang::De, "Unavailable in Emperor: Karn, the Great Creator"),
            "Mit offizieller Reichweite nicht spielbar: Karn, the Great Creator"
        );
    }
    /// The reason a held-back answer gives stands beside the button, so each
    /// one the engine can state has its words here. The match makes a new
    /// fault stop the build until it is in the list.
    #[test]
    fn every_reason_an_answer_is_held_back_for_is_translated() {
        use baylee_engine::choice::AnswerFault as F;
        const ALL: [F; 18] = [
            F::WrongKind,
            F::NotOffered,
            F::Repeated,
            F::SameManaValue,
            F::TooFew,
            F::TooMany,
            F::OutOfRange,
            F::TotalTooLow,
            F::TotalTooHigh,
            F::OverCapacity,
            F::TooFewBlockers,
            F::TooManyBlockers,
            F::MustAttack,
            F::MustBlock,
            F::NoFurtherMulligan,
            F::Misarranged("not one pile per destination"),
            F::Misarranged("a pile outside its bounds"),
            F::Misarranged("not every offered card exactly once"),
        ];
        for fault in ALL {
            match fault {
                F::WrongKind
                | F::NotOffered
                | F::Repeated
                | F::SameManaValue
                | F::TooFew
                | F::TooMany
                | F::OutOfRange
                | F::TotalTooLow
                | F::TotalTooHigh
                | F::OverCapacity
                | F::TooFewBlockers
                | F::TooManyBlockers
                | F::MustAttack
                | F::MustBlock
                | F::NoFurtherMulligan
                | F::Misarranged(_) => {}
            }
            assert!(
                known_server_message(Lang::De, fault.reason()).is_some(),
                "no words for {fault:?}: {}",
                fault.reason()
            );
        }
    }

    #[test]
    fn known_errors_translate_without_dropping_unknown_diagnostics() {
        for phrase in ServerPhrase::ALL {
            let english = phrase.text(Lang::En);
            let german = phrase.text(Lang::De);
            assert!(!german.is_empty());
            assert_ne!(english, german, "{phrase:?} has no German");
            assert_eq!(server_message(Lang::En, english), english);
            assert_eq!(server_message(Lang::De, english), german);
        }
        assert_eq!(
            server_message(Lang::De, "casting: illegal action: not enough mana"),
            "Es ist nicht genug Mana vorhanden."
        );
        assert_eq!(
            server_message(Lang::De, "unrecognized server diagnostic 42"),
            "unrecognized server diagnostic 42"
        );
    }
}
