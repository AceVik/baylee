//! A candidate selection belongs to the input method, even if it is
//! confirmed or cancelled with one of the lobby's own shortcuts.
use super::SoftKey;

pub(super) mod strokes;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Action {
    #[default]
    None,
    Submit,
    Dismiss,
}

impl Action {
    /// Return true only if the page should suppress the browser's default
    /// behaviour. Key code 229 covers the edges of a composition when a
    /// browser delivers the last keydown after compositionend.
    pub(super) fn listen(&mut self, key: &str, composing: bool, code: u32, repeat: bool) -> bool {
        if composing || code == 229 {
            return false;
        }
        let next = match key {
            "Enter" => Self::Submit,
            "Escape" => Self::Dismiss,
            _ => return false,
        };
        // A held key must not submit the next field or close another dialog.
        // Cancellation also wins over a submit queued in this same frame.
        if !repeat && *self != Self::Dismiss {
            *self = next;
        }
        true
    }

    pub(super) fn event(self) -> Option<SoftKey> {
        match self {
            Self::None => None,
            Self::Submit => Some(SoftKey::Submit),
            Self::Dismiss => Some(SoftKey::Dismiss),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choosing_or_dismissing_an_ime_candidate_leaves_the_form_alone() {
        for key in ["Enter", "Escape"] {
            let mut action = Action::default();
            assert!(!action.listen(key, true, 13, false));
            assert!(!action.listen(key, false, 229, false));
            assert!(action.listen(key, false, 13, true));
            assert_eq!(action.event(), None);
        }
    }

    #[test]
    fn only_a_fresh_action_reaches_the_editor_and_cancellation_wins() {
        let mut action = Action::default();
        assert!(!action.listen("a", false, 65, false));
        assert!(action.listen("Enter", false, 13, false));
        assert_eq!(action.event(), Some(SoftKey::Submit));
        assert!(action.listen("Escape", false, 27, false));
        assert!(action.listen("Enter", false, 13, false));
        assert_eq!(action.event(), Some(SoftKey::Dismiss));
    }
}
