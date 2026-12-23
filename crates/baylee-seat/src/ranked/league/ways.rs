//! The ways through a match, in the order they are gone: the AI's own model
//! by its paths, then each substitute by its own, and after them the house.

use baylee_account::ranked::ai::league::{Mind, Path, Seat};

/// One model by one path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    /// The model and how hard it thinks.
    pub mind: Mind,
    /// How it is reached.
    pub path: Path,
    /// Whether it is the AI's own model.
    pub own: bool,
}

impl Way {
    /// What it is called in a transcript and on the operator's page.
    #[must_use]
    pub fn label(&self) -> String {
        format!(
            "{}/{} ({})",
            self.mind.provider.as_str(),
            self.mind.model,
            self.path.as_str()
        )
    }
}

/// Every way of `seat`, in order. A substitute that is the AI's own model
/// adds none.
#[must_use]
pub fn ways(seat: &Seat) -> Vec<Way> {
    std::iter::once((&seat.mind, true))
        .chain(
            seat.substitutes
                .iter()
                .filter(|mind| {
                    (mind.provider, &mind.model) != (seat.mind.provider, &seat.mind.model)
                })
                .map(|mind| (mind, false)),
        )
        .flat_map(|(mind, own)| {
            mind.paths.iter().map(move |path| Way {
                mind: mind.clone(),
                path: *path,
                own,
            })
        })
        .collect()
}

/// `ways` cut into stretches a program plays in one go: every subscription
/// alone, the paths by key that follow each other together.
#[must_use]
pub fn stretches(ways: &[Way]) -> Vec<&[Way]> {
    ways.chunk_by(|one, next| one.path == Path::Key && next.path == Path::Key)
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use baylee_account::ranked::League;
    use baylee_account::ranked::ai::league::{Effort, Provider};

    pub(crate) fn mind(provider: Provider, model: &str, paths: &[Path]) -> Mind {
        Mind {
            provider,
            model: model.into(),
            effort: Effort::Low,
            paths: paths.to_vec(),
        }
    }

    #[test]
    fn the_own_model_comes_first_by_its_paths_then_each_substitute() {
        let own = mind(
            Provider::Openai,
            "gpt-6.1-terra",
            &[Path::Subscription, Path::Key],
        );
        let seat = Seat {
            league: League::Platinum,
            mind: own.clone(),
            substitutes: vec![
                own,
                mind(Provider::Google, "gemini-3-flash", &[Path::Key]),
                mind(
                    Provider::Anthropic,
                    "claude-haiku-5-5",
                    &[Path::Subscription],
                ),
                mind(Provider::Deepseek, "deepseek-flash", &[Path::Key]),
            ],
            limits: vec![],
        };
        let ways = ways(&seat);
        let said: Vec<(String, bool)> = ways.iter().map(|w| (w.label(), w.own)).collect();
        assert_eq!(
            said,
            [
                ("openai/gpt-6.1-terra (subscription)".to_owned(), true),
                ("openai/gpt-6.1-terra (key)".to_owned(), true),
                ("google/gemini-3-flash (key)".to_owned(), false),
                (
                    "anthropic/claude-haiku-5-5 (subscription)".to_owned(),
                    false
                ),
                ("deepseek/deepseek-flash (key)".to_owned(), false),
            ]
        );
        let lengths: Vec<usize> = stretches(&ways).iter().map(|s| s.len()).collect();
        assert_eq!(lengths, [1, 2, 1, 1]);
    }
}
