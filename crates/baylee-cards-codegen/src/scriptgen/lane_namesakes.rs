//! Lane "targets", December 2026: "target creature and all other creatures
//! with the same name as that creature": one instruction about the target and
//! its namesakes.

use super::{Chain, Params, Tx};

/// "Each other creature with the same name as that creature".
const NAMESAKES: &[&str] = &[
    "Targeted.sameName+Other",
    "Targeted.Creature+Other+sameName",
    "Remembered.sameName+Other+Creature",
];

/// The two instructions the reference writes for the one sentence, and what
/// both must say alike.
const PAIRS: &[(&str, &str, &[&str])] = &[
    ("Pump", "PumpAll", &["NumAtt", "NumDef", "KW"]),
    ("DealDamage", "DamageAll", &["NumDmg"]),
];

impl Tx<'_> {
    /// Whether a line and the one behind it say one thing of a target and of
    /// its namesakes.
    pub(super) fn lane_namesakes(&self, api: &str, p: &Params) -> bool {
        let Some((_, all, alike)) = PAIRS.iter().find(|(one, ..)| *one == api) else {
            return false;
        };
        p.peek("ValidTgts") == Some("Creature")
            && self.step(p.peek("SubAbility")).is_some_and(|(api, line)| {
                api == *all
                    && line
                        .peek("ValidCards")
                        .is_some_and(|valid| NAMESAKES.contains(&valid))
                    && alike.iter().all(|key| p.peek(key) == line.peek(key))
            })
    }

    fn step(&self, name: Option<&str>) -> Option<(String, Params)> {
        let (api, mut line) = Params::parse(self.svars.get(name?.trim())?)?;
        line.drop_prose();
        Some((api, line))
    }

    /// Reads both lines as one instruction about all of them: damage is dealt
    /// at once (CR 120.4), and the name is the one the target has then. A
    /// nameless target is still one of them, and no other nameless creature is
    /// (CR 201.2a).
    pub(super) fn lane_namesakes_share(
        &mut self,
        api: &str,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let (_, mut all) = self.step(p.take("SubAbility").as_deref())?;
        let remembers = p.take("RememberTargets");
        let gathers = p.take("DamageMap");
        let valid = all.take("ValidCards")?;
        let by_memory = valid.starts_with("Remembered.");
        let mut next = all.take("SubAbility");
        for key in PAIRS.iter().flat_map(|(.., alike)| *alike) {
            all.take(key);
        }
        all.take("ValidDescription");
        all.take("IsCurse");
        let mut closes = |api: &str, key: Option<&str>| {
            let Some((last, mut line)) = self.step(next.as_deref()) else {
                return false;
            };
            let closed = last == api
                && key.is_none_or(|key| line.take(key).as_deref() == Some("True"))
                && line.exhausted();
            next = None;
            closed
        };
        let whole = all.exhausted()
            && chain.effects.is_empty()
            && chain.target.is_none()
            && match gathers.as_deref() {
                None => api != "DealDamage",
                Some("True") => closes("DamageResolve", None),
                Some(_) => false,
            }
            && match remembers.as_deref() {
                None => !by_memory,
                Some("True") => by_memory && closes("Cleanup", Some("ClearRemembered")),
                Some(_) => false,
            };
        let oracle = self.oracle.to_ascii_lowercase();
        let said = ["and all other creatures ", "and each other creature "]
            .iter()
            .any(|words| {
                oracle.contains(&format!(
                    "target creature {words}with the same name as that creature"
                ))
            });
        if !whole || next.is_some() || !said {
            return self.deny("a target and its namesakes with more behind them".to_string());
        }
        self.chain(&super::lane_exchanged::line(api, &p), chain)?;
        let name = self.body.filter_static(
            "NAMESAKES",
            "Filter::Or(&[Filter::IsRemembered, \
             Filter::And(&[Filter::CREATURE, Filter::SharesNameWithRemembered])])",
        );
        let [one] = chain.effects.as_slice() else {
            return self.deny("a target and its namesakes in several effects".to_string());
        };
        let every = if let Some(rest) = one.strip_prefix("Effect::PumpTarget { ") {
            format!("Effect::PumpFilter {{ filter: &{name}, controlled_by: None, {rest}")
        } else {
            let (amount, _) = one
                .strip_prefix("Effect::DealDamage { ")?
                .split_once(", target: ")?;
            format!("Effect::DealDamageEach {{ {amount}, filter: &{name} }}")
        };
        chain.effects = vec![format!(
            "Effect::RememberTargetsThen {{ then: &[{every}] }}"
        )];
        Some(())
    }
}
