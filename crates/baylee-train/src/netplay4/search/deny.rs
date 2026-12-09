//! Classes of override a search may not make (`eval4 --search-deny`): an
//! ablation that measures which kinds of changed answer carry a search's
//! gain. A denied alternative is no candidate at all, so no rollout is
//! spent on it and its slot goes to the next permitted one.

use std::str::FromStr;

use serde_json::{Value, json};

use super::PlayerAction;

/// The classes of alternative a search leaves out of its candidates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "Each is one of the independent classes the option names"
)]
pub struct Deny4 {
    /// `pass`: the policy's own non-pass answer replaced by a pass.
    pass: bool,
    /// `act`: the policy's own pass replaced by any other answer.
    act: bool,
    /// `non-pass`: every alternative that is not a pass (the search may
    /// only change an answer to a pass), another target of the policy's own
    /// answer included.
    non_pass: bool,
}

impl Deny4 {
    /// Whether no class is denied.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        !(self.pass || self.act || self.non_pass)
    }

    /// Whether `alternative` may not stand against the policy's answer `own`.
    #[must_use]
    pub fn denies(&self, own: &PlayerAction, alternative: &PlayerAction) -> bool {
        let own_pass = matches!(own, PlayerAction::PassPriority);
        let alternative_pass = matches!(alternative, PlayerAction::PassPriority);
        (self.pass && alternative_pass && !own_pass)
            || (self.act && own_pass && !alternative_pass)
            || (self.non_pass && !alternative_pass)
    }

    /// The denied classes by their option names, as `--search-deny` gives them.
    #[must_use]
    pub fn names(&self) -> Vec<&'static str> {
        [
            (self.pass, "pass"),
            (self.act, "act"),
            (self.non_pass, "non-pass"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect()
    }

    /// For a run's metadata: the classes, `None` where nothing is denied.
    #[must_use]
    pub fn metadata(&self) -> Option<Value> {
        (!self.is_empty()).then(|| json!(self.names()))
    }
}

impl FromStr for Deny4 {
    type Err = anyhow::Error;

    /// Comma-separated class names; empty is nothing denied.
    fn from_str(text: &str) -> anyhow::Result<Self> {
        let mut deny = Self::default();
        for name in text.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            match name {
                "pass" => deny.pass = true,
                "act" => deny.act = true,
                "non-pass" => deny.non_pass = true,
                other => {
                    anyhow::bail!("unknown --search-deny class {other:?} (pass, act, non-pass)")
                }
            }
        }
        Ok(deny)
    }
}

impl std::fmt::Display for Deny4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_empty() {
            write!(f, "none")
        } else {
            write!(f, "{}", self.names().join(","))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::ObjectId;

    #[test]
    fn classes_parse_and_deny_what_they_name() {
        let pass = PlayerAction::PassPriority;
        let land = PlayerAction::PlayLand {
            card: ObjectId::new(1, 0),
        };
        let cast = PlayerAction::CastSpell {
            card: ObjectId::new(2, 0),
        };
        let deny = |text: &str| text.parse::<Deny4>().unwrap();
        assert!(deny("").is_empty());
        assert!(deny(" ,").is_empty());
        assert!("pas".parse::<Deny4>().is_err());
        assert_eq!(deny("pass,act").names(), ["pass", "act"]);

        let d = deny("pass");
        assert!(d.denies(&land, &pass) && !d.denies(&pass, &land) && !d.denies(&land, &cast));
        let d = deny("act");
        assert!(d.denies(&pass, &land) && !d.denies(&land, &pass) && !d.denies(&land, &cast));
        let d = deny("non-pass");
        assert!(d.denies(&land, &cast) && d.denies(&pass, &land) && d.denies(&land, &land));
        assert!(!d.denies(&land, &pass));
        assert!(!Deny4::default().denies(&land, &pass));
    }
}
