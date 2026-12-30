//! The settings attachment is an allowlist. An account's full preference
//! blob can contain private deck lists, player-entered text, and fields that
//! this build does not even understand.
use baylee_client_core::prefs::{Action, Preferences};
use baylee_client_core::shellkeys::{ShellAction, ShellChord};
use std::collections::BTreeMap;

fn known_chord(chord: &ShellChord) -> bool {
    match (chord.key.as_deref(), chord.ch.as_deref()) {
        (Some(key), None) => crate::keys::key_code(key).is_some(),
        (None, Some(ch)) => {
            let mut chars = ch.chars();
            chars.next().is_some_and(|c| !c.is_control()) && chars.next().is_none()
        }
        _ => false,
    }
}

pub(super) fn summary(
    prefs: &Preferences,
    chat: Option<&crate::social::SocialHost>,
) -> serde_json::Value {
    // Bindings can come from older or newer builds and contain arbitrary
    // strings. Emit only keys this client recognises and one-character binds.
    let keymap = Action::ALL
        .into_iter()
        .map(|action| {
            let chords: Vec<_> = prefs
                .keymap
                .chords(action)
                .iter()
                .take(4)
                .filter(|chord| crate::keys::key_code(&chord.key).is_some())
                .collect();
            (action, chords)
        })
        .collect::<BTreeMap<_, _>>();
    let shell = ShellAction::ALL
        .into_iter()
        .map(|action| {
            let chords: Vec<_> = prefs
                .shell_keys
                .chords(action)
                .iter()
                .take(4)
                .filter(|chord| known_chord(chord))
                .collect();
            (action.name(), chords)
        })
        .collect::<BTreeMap<_, _>>();
    serde_json::json!({
        "keymap": keymap,
        "shell_keys": shell,
        "orders": prefs.orders,
        "auto": prefs.auto,
        "remembered_answer_count": prefs.recall.len(),
        "accept_known_triggers": prefs.trigger_order.accept_known,
        "trigger_rule_count": prefs.trigger_order.rules.len(),
        "trigger_rules_unsaid": prefs.trigger_order.unsaid,
        "skip_indifferent_triggers": prefs.trigger_order.skip_same,
        "trigger_reach": prefs.trigger_order.reach,
        "reduce_motion": prefs.reduce_motion,
        "motion_speed": prefs.motion_speed,
        "dice": prefs.dice,
        "sky": prefs.sky,
        "atmosphere": prefs.atmosphere,
        "sound": prefs.sound,
        "chat": chat.map(|host| crate::social::check_summary(host, crate::social::now_ms())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::prefs::Chord;

    #[test]
    fn report_settings_never_serialize_the_account_blob_or_free_text() {
        let mut prefs = Preferences::default();
        prefs.favourites.push("private-deck".into());
        prefs.card_favourites.push("private-card".into());
        prefs
            .deck_card_favourites
            .insert("private-list".into(), vec!["private-pick".into()]);
        prefs.rest.insert(
            "future".into(),
            serde_json::json!({"note":"private-secret"}),
        );
        prefs.keymap.bind(
            Action::Report,
            vec![Chord::key("F8"), Chord::key("private-token")],
        );
        let summary = summary(&prefs, None);
        assert_eq!(summary["keymap"]["report"][0]["key"], "F8");
        assert!(summary.get("orders").is_some());
        assert!(summary.get("deck_variants").is_none());
        assert!(summary.get("deck_labels").is_none());
        assert!(summary.get("deck_stats").is_none());
        assert!(!summary.to_string().contains("private-"));
        assert!(!known_chord(&ShellChord::ch("private-string")));
        assert!(!known_chord(&ShellChord::code("private-string")));
        assert!(known_chord(&ShellChord::ch("ä")));
    }
}
