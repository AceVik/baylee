//! What the seat tells the table answers it (`v1::SeatMind`), for the
//! game's record (#315): the kind of mind, and for a language model its
//! provider, exact model and effort. Never how the model is reached: no
//! address, no key, no profile name, no prompt (`docs/protocol/seats.md`
//! §"Who answers a seat, as it says"). The engine refuses a declaration
//! by `baylee_protocol::mind::fault`, so each one built here is held to
//! it.

use crate::llm::Settings;
use baylee_protocol::v1::{SeatMind, seat_mind::Kind};

/// The house heuristic at `level` (`--level`).
#[must_use]
pub fn house(level: &str) -> SeatMind {
    SeatMind {
        kind: Kind::House as i32,
        level: level.to_owned(),
        ..SeatMind::default()
    }
}

/// The script that gives the least answer.
#[must_use]
pub fn scripted() -> SeatMind {
    SeatMind {
        kind: Kind::Scripted as i32,
        ..SeatMind::default()
    }
}

/// A language model as `settings` plays it: an API's provider (`anthropic`,
/// `openai`) and model id, with the effort asked for.
#[must_use]
pub fn llm(settings: &Settings) -> SeatMind {
    SeatMind {
        kind: Kind::LlmApi as i32,
        provider: settings.provider.name().to_owned(),
        model: settings.model.clone(),
        effort: settings.effort.clone().unwrap_or_default(),
        level: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, house, llm, scripted};
    use crate::llm::{Settings, Spec};
    use baylee_protocol::mind::fault;

    fn settings(mind: &str, effort: Option<&str>) -> Settings {
        let spec = Spec::parse(mind).expect("a model").expect("a valid one");
        let mut settings = Settings::new(&spec);
        settings.effort = effort.map(str::to_owned);
        settings
    }

    /// Each mind the bridge plays declares itself in a shape the engine
    /// takes, naming the exact model and its effort.
    #[test]
    fn every_mind_declares_what_it_is_in_a_shape_the_engine_takes() {
        let api = llm(&settings("anthropic:claude-opus-5-5", Some("high")));
        assert_eq!(api.kind, Kind::LlmApi as i32);
        assert_eq!(
            (
                api.provider.as_str(),
                api.model.as_str(),
                api.effort.as_str()
            ),
            ("anthropic", "claude-opus-5-5", "high")
        );
        let open = llm(&settings("openai:deepseek-chat", None));
        assert_eq!(
            (open.provider.as_str(), open.model.as_str()),
            ("openai", "deepseek-chat")
        );
        for declared in [api, open, house("steady"), scripted()] {
            assert_eq!(fault(&declared), None, "{declared:?}");
        }
    }
}
