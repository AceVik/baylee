//! The builder header's save control and status.

#[allow(clippy::wildcard_imports)] // the header module's shared vocabulary
use super::*;
use crate::shellkit::prompt::Lead;

/// Save: icon-only header tool button with tooltip and dirty dot.
pub(super) fn save_button(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let m = kit.m;
    let deck = env.deck();
    let lang = env.lang();
    let pending = env.state.lobby.scoped_builder() && env.ui().save == SaveState::Saving;
    if deck.adventure() {
        let label = if pending {
            Phrase::BuildSaving
        } else {
            Phrase::WorldDeckSave
        };
        let invalid = (deck.expedition() && !pending && !deck.saveable()).then(|| {
            deck.overview(lang).problems.into_iter().next().map_or_else(
                || Phrase::WorldDeckGuide.text(lang).into(),
                |line| line.text,
            )
        });
        let live = if pending {
            Live::No(Phrase::SavingDeck.text(lang))
        } else if let Some(reason) = invalid.as_deref() {
            Live::No(reason)
        } else if !deck.saveable() {
            Live::No(Phrase::WorldDeckGuide.text(lang))
        } else {
            Live::Yes
        };
        return controls::button_compact(
            commands,
            kit,
            Some('\u{f0c7}'),
            label.text(lang),
            Weight::Primary,
            live,
            (Press::Build(BuildPress::SaveDeck), stop("save"), Lead),
        );
    }
    let live = (deck.saveable() || env.state.echoes.refit_uncertain())
        && !env.state.lobby.busy()
        && !pending;
    // An auto-save that failed has nowhere else to stand once its toast is
    // gone: the button is Retry, and says so.
    let failed = env.ui().save == SaveState::Failed && deck.dirty();
    let mut trailing = Vec::new();
    if deck.dirty() {
        let ink = if failed { tokens::DANGER } else { tokens::GOLD };
        trailing.push(glyph(commands, kit, mark::DOT, m.small * 0.55, ink));
    }
    let reason = if env.state.lobby.busy() || pending {
        Phrase::SavingDeck.text(lang).to_string()
    } else if deck.limited().is_some() && !deck.saveable() {
        deck.overview(lang).problems.first().map_or_else(
            || Phrase::EchoesRunDeckInvalid.text(lang).to_string(),
            |line| line.text.clone(),
        )
    } else {
        deck.problems(lang)
            .into_iter()
            .find(|p| p.blocking)
            .map_or_else(|| sentence(env).2, |p| p.message)
    };
    let save_base = match env.save_keys {
        Some(keys) if !keys.is_empty() => format!("{} ({keys})", Phrase::BuildSave.text(lang)),
        _ => Phrase::BuildSave.text(lang).to_string(),
    };
    let save_hint = if live && failed {
        format!("{save_base} — {}", Phrase::BuildSaveFailed.text(lang))
    } else if live {
        save_base
    } else {
        format!("{save_base} — {reason}")
    };
    super::tool_icon_button(
        commands,
        kit,
        '\u{f0c7}',
        live,
        save_hint,
        &trailing,
        (Press::Build(BuildPress::SaveDeck), stop("save"), Lead),
    )
}

/// What the save state says: its mark, its ink, its words, and whether it
/// offers Retry.
pub(super) fn sentence(env: &Env) -> (Option<char>, Color, String, bool) {
    let deck = env.deck();
    let lang = env.lang();
    match env.ui().save {
        SaveState::Saving => (
            None,
            tokens::MUTED,
            Phrase::BuildSaving.text(lang).into(),
            false,
        ),
        SaveState::Failed if deck.dirty() => (
            Some(mark::WARN),
            tokens::DANGER,
            Phrase::BuildSaveFailed.text(lang).into(),
            true,
        ),
        _ if deck.dirty() => {
            let n = deck.changes().max(1);
            let words = if n == 1 {
                Phrase::BuildUnsavedOne.text(lang).to_string()
            } else {
                Phrase::BuildUnsavedMany.fill(lang, &[&n.to_string()])
            };
            (Some(mark::DOT), tokens::GOLD, words, false)
        }
        SaveState::Saved { minutes, .. } => (
            Some(mark::CHECK),
            tokens::INK,
            if minutes == 0 {
                Phrase::BuildSavedNow.text(lang).to_string()
            } else {
                Phrase::BuildSavedAgo.fill(lang, &[&minutes.to_string()])
            },
            false,
        ),
        _ if deck.editing().is_some() => (
            Some(mark::CHECK),
            tokens::MUTED,
            Phrase::BuildSaved.text(lang).into(),
            false,
        ),
        _ => (
            None,
            tokens::MUTED,
            Phrase::BuildNotSaved.text(lang).into(),
            false,
        ),
    }
}
