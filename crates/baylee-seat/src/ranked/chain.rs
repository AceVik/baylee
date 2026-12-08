//! A language-model account's chain of access paths, as the ranked runner
//! plays it (`docs/llm-seat.md` §"The ranked runner"): one model at one
//! effort on every path ([`same_model`]), a path that could not answer held
//! back from new games ([`holding`]), and the declared house at the chain's
//! end ([`house_at_the_end`]), so a ranked seat never leaves its table
//! because its model is gone.

use crate::bridge::{Limit, Standby, Swap};
use crate::mind::Mind;
use baylee_ai::AIProfile;
use baylee_client_core::say;
use baylee_protocol::v1::{SeatMind, seat_mind};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long a rate-limited path stays out of new games when its provider
/// did not say when the limit lifts.
pub const LIMIT_HOLD: Duration = Duration::from_mins(30);

/// How long a path that failed (a 5xx, the network) stays
/// out of new games.
pub const FAILED_HOLD: Duration = Duration::from_mins(10);

/// The paths held back from new games, and until when.
pub type Held = Arc<Mutex<BTreeMap<String, Instant>>>;

/// What an access path claims to play, as the account's name and rating
/// read it: the model's family (`claude`, `gemini`, `gpt`, `deepseek`,
/// where it can be told), the model, and its effort.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claimed {
    /// The model's family, where it can be told from its id.
    pub family: Option<String>,
    /// The model, as its path names it.
    pub model: String,
    /// The effort it plays at: named, or [`STANDARD`] for a model this build knows no efforts for.
    pub effort: String,
}

/// The effort of a model this build knows no efforts for: its own default,
/// which an account's label calls "Standard" (`KI-DeepSeek-Flash ·
/// Standard`).
pub const STANDARD: &str = "standard";

/// What `mind` (as `declare::llm` says it) claims to play, its profile
/// naming the effort `named`, where this build knows the model's efforts
/// (`known`) or not. A model whose efforts the build knows must name one;
/// one whose efforts it does not know must name none, and plays at its
/// [`STANDARD`].
///
/// # Errors
/// No language model behind an API (a mind of kind `LlmCli` is only read
/// from old records: no seat declares it since 08.12.2026), no model named,
/// no effort where one must be named, or one where none may be.
pub fn claimed(mind: &SeatMind, named: Option<&str>, known: bool) -> Result<Claimed, String> {
    if mind.kind == seat_mind::Kind::LlmCli as i32 {
        return Err(
            "an agent CLI is no ranked path any more (no Baylee program starts one since \
             08.12.2026): use an API profile, or pair an agent over MCP"
                .into(),
        );
    }
    if mind.kind != seat_mind::Kind::LlmApi as i32 {
        return Err("an access path is a language model behind an API".into());
    }
    if mind.model.is_empty() {
        return Err(format!(
            "the {} path names no model; name it in the profile",
            mind.provider
        ));
    }
    let model = mind.model.clone();
    let mut effort = named.unwrap_or_default().to_owned();
    if known {
        if effort.is_empty() {
            return Err(format!(
                "«{model}» names no effort; give the profile its `effort`, one of the model's"
            ));
        }
    } else {
        if named.is_some() {
            return Err(format!(
                "this build knows no efforts for «{model}»; leave `effort` out, and it plays at \
                 its Standard"
            ));
        }
        STANDARD.clone_into(&mut effort);
    }
    let family = family_of(&model);
    Ok(Claimed {
        family,
        model,
        effort,
    })
}

/// The family a model id's first word names.
fn family_of(model: &str) -> Option<String> {
    let first = model.split(['-', '.', '_', '/', ':']).next()?;
    let family = match first {
        "claude" => "claude",
        "gemini" => "gemini",
        "gpt" => "gpt",
        "deepseek" => "deepseek",
        _ => return None,
    };
    Some(family.to_owned())
}

/// Whether `path` plays what `first` plays ([`claimed`]), in a sentence
/// where it does not. The same model is reached on different paths under
/// one pinned id (`claude-sonnet-5-5`). So the efforts must be equal, the families too
/// where both can be told, and the models equal: an alias (`sonnet`) is
/// never taken for the id it plays today, nor for one it played before.
///
/// # Errors
/// Why they differ.
pub fn same_model(first: &Claimed, path: &Claimed) -> Result<(), String> {
    if first.effort != path.effort {
        return Err(format!(
            "effort «{}» is not «{}»",
            path.effort, first.effort
        ));
    }
    if let (Some(a), Some(b)) = (&first.family, &path.family)
        && a != b
    {
        return Err(format!("a {b} model is not a {a} model"));
    }
    if first.model == path.model {
        Ok(())
    } else {
        Err(format!("«{}» is not «{}»", path.model, first.model))
    }
}

/// Holds `profile` back from new games for `hold`, saying why.
pub fn hold_back(held: &Held, profile: &str, hold: Duration, why: &str) {
    say!(
        "the access path {profile} is held back from new games for {} min: {why}",
        hold.as_secs().div_ceil(60)
    );
    let until = Instant::now() + hold;
    let mut held = held.lock().unwrap_or_else(PoisonError::into_inner);
    let at = held.entry(profile.to_owned()).or_insert(until);
    *at = (*at).max(until);
}

/// How long `limit` holds back the path that could not answer.
#[must_use]
pub fn held_for(limit: &Limit) -> Duration {
    if limit.failed {
        FAILED_HOLD
    } else {
        limit
            .lifts_in
            .unwrap_or(LIMIT_HOLD)
            .max(Duration::from_mins(1))
    }
}

/// `standby`, which on taking over first holds back the path that could
/// not answer: `limit.by`, or the game's first path, `first`.
#[must_use]
pub fn holding(standby: Standby, first: String, held: Held) -> Standby {
    let arm = standby.arm;
    Standby {
        label: standby.label,
        arm: Box::new(move |limit: &Limit| {
            let who = limit.by.clone().unwrap_or(first);
            hold_back(&held, &who, held_for(limit), &limit.said());
            arm(limit)
        }),
    }
}

/// The house at `level` as the chain's last link: declared as the house
/// from the question it takes over, playing the rest of the game.
#[must_use]
pub fn house_at_the_end(level: String, house: AIProfile) -> Standby {
    Standby {
        label: format!("house:{level}"),
        arm: Box::new(move |limit: &Limit| {
            say!(
                "the house ({level}) answers from turn {}: no access path is left ({})",
                limit.turn,
                limit.said()
            );
            Ok(Swap {
                mind: Arc::new(crate::HouseMind::new(house)) as Arc<dyn Mind>,
                think: None,
                taken: None,
                declared: Some(crate::declare::house(&level)),
            })
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(kind: seat_mind::Kind, tool: &str, model: &str) -> SeatMind {
        SeatMind {
            kind: kind as i32,
            provider: tool.into(),
            model: model.into(),
            effort: String::new(),
            level: String::new(),
        }
    }

    #[test]
    fn a_paired_mcp_controller_is_ineligible_as_a_ranked_model_path() {
        let mind = on(seat_mind::Kind::Mcp, "", "");
        assert!(baylee_protocol::mind::fault(&mind).is_none());
        assert!(claimed(&mind, None, false).is_err());
    }

    /// An agent CLI is no ranked path any more: a mind of kind `LlmCli`,
    /// which only old records hold, is refused with the reason.
    #[test]
    fn an_agent_cli_is_no_ranked_path() {
        for tool in ["claude", "codex", "agy", "opencode", "junie"] {
            let why = claimed(
                &on(seat_mind::Kind::LlmCli, tool, "claude-sonnet-5-5"),
                Some("low"),
                true,
            )
            .unwrap_err();
            assert!(why.contains("no ranked path any more"), "{why}");
        }
        let api = claimed(
            &on(seat_mind::Kind::LlmApi, "anthropic", "claude-sonnet-5-5"),
            Some("low"),
            true,
        )
        .unwrap();
        assert_eq!(api.family.as_deref(), Some("claude"));
    }

    /// An alias is never one model with a pinned id, neither the one it
    /// plays today nor one it played before (`fable` plays Fable 5.2, a
    /// path pinned to 5.1 is another model).
    #[test]
    fn same_model_never_equates_an_alias_with_a_pinned_id() {
        let at = |model: &str| Claimed {
            family: Some("claude".into()),
            model: model.into(),
            effort: "low".into(),
        };
        for (alias, pinned) in [
            ("fable", "claude-fable-5-1"),
            ("fable", "claude-fable-5-2"),
            ("sonnet", "claude-sonnet-5-5"),
            ("opus", "claude-opus-4-8"),
        ] {
            assert!(
                same_model(&at(alias), &at(pinned)).is_err(),
                "{alias} {pinned}"
            );
            assert!(
                same_model(&at(pinned), &at(alias)).is_err(),
                "{pinned} {alias}"
            );
        }
    }
}
