//! Policy weights of live behaviour cloning by who played a seat and how the game ended for it
//! (`convert4 --live-bc`).
//!
//! A decision's weight is the replay's own weight (idle passes are damped, `idle_pass`) times
//!
//! * the **ladder** of the seat's [`Tier`] and [`Outcome`] (`--outcome-weight`; never 0),
//! * the **class weight** of the seat's pilot class in the game's format (`--class-weight`, the
//!   only place a weight may be 0: Sol in highlander and commander),
//! * the **game factor** (`--pure-ai-factor`) of a game in which no seat was a language model or a
//!   person.
//!
//! Games that ended abnormally (no natural end reason) are dropped by [`abnormal_end`], not
//! weighted.

use std::collections::BTreeMap;

/// Who played a seat, as far as its weight ladder goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    /// A language model or a person (`llm:*`, `human`).
    Llm,
    /// The rule-based house AI.
    House,
    /// A Baylee net: a live seat that declared no mind.
    Baylee,
}

impl Tier {
    /// The tier of a ready marker's pilot class; `None` for a class this module does not know.
    #[must_use]
    pub fn of_pilot(class: &str) -> Option<Self> {
        match class {
            "house" => Some(Self::House),
            "baylee" | "unknown" => Some(Self::Baylee),
            "human" => Some(Self::Llm),
            _ if class.starts_with("llm:") => Some(Self::Llm),
            _ => None,
        }
    }

    /// Name in flags and reports.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Llm => "llm",
            Self::House => "house",
            Self::Baylee => "baylee",
        }
    }

    const ALL: [Self; 3] = [Self::Llm, Self::House, Self::Baylee];
}

/// How a game ended for one seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// The seat's side won.
    Win,
    /// A draw, or a share of one.
    Draw,
    /// The seat's side lost.
    Loss,
}

impl Outcome {
    /// The outcome of a seat's win share (`Step4::outcome`): a team win that left the seat
    /// eliminated still counts as a win (0.40), a shared draw (at most 0.5) as a draw.
    #[must_use]
    pub fn of_share(share: f32) -> Self {
        if share >= 0.75 || (share > 0.5 && share < 1.0) {
            Self::Win
        } else if share <= 1e-6 {
            Self::Loss
        } else {
            Self::Draw
        }
    }

    /// Name in flags and reports.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Win => "win",
            Self::Draw => "draw",
            Self::Loss => "loss",
        }
    }

    const ALL: [Self; 3] = [Self::Win, Self::Draw, Self::Loss];
}

/// The ladder: a factor per tier and outcome, always above 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Ladder {
    table: BTreeMap<(Tier, Outcome), f32>,
}

impl Default for Ladder {
    /// Owner order, lowest to highest: Baylee loss < Baylee win < house loss < house win <
    /// language-model or human loss < their win.
    fn default() -> Self {
        let rows = [
            (Tier::Baylee, [0.08, 0.04, 0.02]),
            (Tier::House, [0.30, 0.20, 0.15]),
            (Tier::Llm, [3.0, 1.5, 1.0]),
        ];
        let mut table = BTreeMap::new();
        for (tier, [win, draw, loss]) in rows {
            table.insert((tier, Outcome::Win), win);
            table.insert((tier, Outcome::Draw), draw);
            table.insert((tier, Outcome::Loss), loss);
        }
        Self { table }
    }
}

impl Ladder {
    /// Reads `[tier.]outcome=weight,...` on top of the defaults: `win=2` sets the outcome for every
    /// tier, `house.loss=0.1` one cell.
    ///
    /// # Errors
    /// An unknown tier or outcome, or a weight that is not finite and above 0.
    pub fn parse(spec: &str) -> Result<Self, String> {
        let mut ladder = Self::default();
        for item in spec.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let (key, value) = item.split_once('=').ok_or(format!("{item}: want key=weight"))?;
            let weight: f32 = value.parse().map_err(|_| format!("{item}: weight is not a number"))?;
            if !weight.is_finite() || weight <= 0.0 {
                return Err(format!("{item}: an outcome weight must be finite and above 0"));
            }
            let (tier, outcome) = match key.split_once('.') {
                Some((tier, outcome)) => (Some(tier), outcome),
                None => (None, key),
            };
            let outcome = Outcome::ALL
                .into_iter()
                .find(|o| o.name() == outcome)
                .ok_or(format!("{item}: outcome must be win, draw or loss"))?;
            let tiers: Vec<Tier> = match tier {
                None => Tier::ALL.to_vec(),
                Some(name) => vec![
                    Tier::ALL
                        .into_iter()
                        .find(|t| t.name() == name)
                        .ok_or(format!("{item}: tier must be llm, house or baylee"))?,
                ],
            };
            for tier in tiers {
                ladder.table.insert((tier, outcome), weight);
            }
        }
        Ok(ladder)
    }

    /// The factor of a seat of `tier` that ended with `outcome`.
    #[must_use]
    pub fn factor(&self, tier: Tier, outcome: Outcome) -> f32 {
        self.table[&(tier, outcome)]
    }

    /// The ladder for the dataset metadata.
    #[must_use]
    pub fn to_json(&self) -> serde_json::Value {
        let mut out = serde_json::Map::new();
        for ((tier, outcome), w) in &self.table {
            out.insert(format!("{}.{}", tier.name(), outcome.name()), serde_json::json!(w));
        }
        serde_json::Value::Object(out)
    }
}

/// Weights of pilot classes per format: `[format/]class=weight`, a trailing `*` in the class
/// matches any suffix. The first matching rule wins; no rule means 1. Unlike the ladder a class
/// weight may be 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClassWeights {
    rules: Vec<(Option<String>, String, f32)>,
}

impl ClassWeights {
    /// Reads the rules.
    ///
    /// # Errors
    /// A weight that is not finite and at least 0.
    pub fn parse(items: &[String]) -> Result<Self, String> {
        let mut rules = Vec::new();
        for item in items {
            let (key, value) = item.rsplit_once('=').ok_or(format!("{item}: want class=weight"))?;
            let weight: f32 = value.parse().map_err(|_| format!("{item}: weight is not a number"))?;
            if !weight.is_finite() || weight < 0.0 {
                return Err(format!("{item}: a class weight must be finite and not negative"));
            }
            let (format, class) = match key.split_once('/') {
                Some((format, class)) => (Some(format.to_owned()), class.to_owned()),
                None => (None, key.to_owned()),
            };
            rules.push((format, class, weight));
        }
        Ok(Self { rules })
    }

    /// The weight of `class` in `format`.
    #[must_use]
    pub fn factor(&self, format: &str, class: &str) -> f32 {
        self.rules
            .iter()
            .find(|(f, pattern, _)| {
                f.as_deref().is_none_or(|f| f == format)
                    && pattern.strip_suffix('*').map_or(pattern == class, |p| class.starts_with(p))
            })
            .map_or(1.0, |rule| rule.2)
    }

    /// The rules for the dataset metadata.
    #[must_use]
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!(self.rules.iter().map(|(f, c, w)| serde_json::json!({
            "format": f, "class": c, "weight": w})).collect::<Vec<_>>())
    }
}

/// What kind of game a table was: whether any seat was a language model or a person.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GameType {
    /// At least one seat was a language model.
    WithLlm,
    /// No language model, at least one person.
    WithHuman,
    /// House and Baylee seats only.
    PureAi,
}

impl GameType {
    /// The type of a game by its seats' pilot classes.
    #[must_use]
    pub fn of_pilots(pilots: &[String]) -> Self {
        if pilots.iter().any(|p| p.starts_with("llm:")) {
            Self::WithLlm
        } else if pilots.iter().any(|p| p == "human") {
            Self::WithHuman
        } else {
            Self::PureAi
        }
    }

    /// Name in markers and reports.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::WithLlm => "with_llm",
            Self::WithHuman => "with_human",
            Self::PureAi => "pure_ai",
        }
    }
}

/// What one game's decisions are multiplied by, per seat and outcome.
#[derive(Clone, Debug)]
pub struct GameWeights {
    tiers: Vec<Option<Tier>>,
    classes: Vec<String>,
    format: String,
    game_factor: f32,
    ladder: Ladder,
    class_weights: ClassWeights,
}

impl GameWeights {
    /// The weights of a game of `format` whose seats were played as `pilots`; `pure_ai_factor`
    /// multiplies every decision of a game with no model and no person at the table.
    #[must_use]
    pub fn new(
        pilots: &[String],
        format: &str,
        ladder: &Ladder,
        class_weights: &ClassWeights,
        pure_ai_factor: f32,
    ) -> Self {
        Self {
            tiers: pilots.iter().map(|p| Tier::of_pilot(p)).collect(),
            classes: pilots.to_vec(),
            format: format.to_owned(),
            game_factor: if GameType::of_pilots(pilots) == GameType::PureAi { pure_ai_factor } else { 1.0 },
            ladder: ladder.clone(),
            class_weights: class_weights.clone(),
        }
    }

    /// The factor of a decision of `seat` whose win share at the end of the game is `share`.
    #[must_use]
    pub fn factor(&self, seat: u8, share: f32) -> f32 {
        let seat = usize::from(seat);
        let ladder = self.tiers.get(seat).copied().flatten().map_or(1.0, |tier| {
            self.ladder.factor(tier, Outcome::of_share(share))
        });
        let class = self.classes.get(seat).map_or(1.0, |c| self.class_weights.factor(&self.format, c));
        ladder * class * self.game_factor
    }
}

/// The reasons a game ends naturally (`baylee_engine::win::EndReason`).
const NATURAL_ENDS: [&str; 4] = ["LastPlayerStanding", "LastTeamStanding", "EffectWin", "Draw"];

/// Why a record's end is not a natural one (so the game is dropped, not weighted): no end line,
/// or an end reason the engine does not name as a way a game is won or drawn.
#[must_use]
pub fn abnormal_end(record: &[u8]) -> Option<String> {
    let last = record.split(|&b| b == b'\n').rfind(|l| !l.is_empty())?;
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(last) else {
        return Some("last line unreadable".to_owned());
    };
    if value["kind"] != "end" {
        return Some("no end line".to_owned());
    }
    match value["reason"].as_str() {
        Some(reason) if NATURAL_ENDS.contains(&reason) => None,
        other => Some(format!("abnormal end: {}", other.unwrap_or("no reason"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn the_default_ladder_follows_the_owner_order() {
        let l = Ladder::default();
        let order = [
            (Tier::Baylee, Outcome::Loss),
            (Tier::Baylee, Outcome::Win),
            (Tier::House, Outcome::Loss),
            (Tier::House, Outcome::Win),
            (Tier::Llm, Outcome::Loss),
            (Tier::Llm, Outcome::Win),
        ];
        for pair in order.windows(2) {
            assert!(l.factor(pair[0].0, pair[0].1) < l.factor(pair[1].0, pair[1].1));
        }
        assert_eq!(l.factor(Tier::Llm, Outcome::Draw), 1.5);
        assert_eq!(l.factor(Tier::House, Outcome::Draw), 0.2);
        assert_eq!(l.factor(Tier::Baylee, Outcome::Draw), 0.04);
    }

    #[test]
    fn a_flag_changes_cells_and_never_allows_zero() {
        let l = Ladder::parse("win=2,house.loss=0.1").unwrap();
        assert_eq!(l.factor(Tier::Llm, Outcome::Win), 2.0);
        assert_eq!(l.factor(Tier::Baylee, Outcome::Win), 2.0);
        assert_eq!(l.factor(Tier::House, Outcome::Loss), 0.1);
        assert_eq!(l.factor(Tier::Llm, Outcome::Loss), 1.0);
        for bad in ["win=0", "loss=-1", "loss=nan", "llm.win=0.0", "x=1", "bat.win=1", "win"] {
            assert!(Ladder::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_weight_multiplies_the_existing_sample_weight() {
        // The replay's weight (an idle pass damped to 0.2, say) times the ladder, class and game
        // factors, as convert4 applies them.
        let base = 0.2_f32;
        let l = Ladder::default();
        let classes = ClassWeights::parse(&strings(&["highlander/llm:gpt-6.1-sol@*=0"])).unwrap();
        let w = base
            * l.factor(Tier::Llm, Outcome::of_share(1.0))
            * classes.factor("standard", "llm:gpt-6.1-sol@medium");
        assert!((w - 0.6).abs() < 1e-6);
        let sol_hl = base
            * l.factor(Tier::Llm, Outcome::Win)
            * classes.factor("highlander", "llm:gpt-6.1-sol@medium");
        assert_eq!(sol_hl, 0.0, "only a class rule may zero a decision");
        for tier in Tier::ALL {
            for outcome in Outcome::ALL {
                assert!(base * l.factor(tier, outcome) > 0.0);
            }
        }
    }

    #[test]
    fn outcomes_by_win_share() {
        assert_eq!(Outcome::of_share(1.0), Outcome::Win);
        assert_eq!(Outcome::of_share(0.0), Outcome::Loss);
        assert_eq!(Outcome::of_share(0.5), Outcome::Draw);
        assert_eq!(Outcome::of_share(0.25), Outcome::Draw);
        assert_eq!(Outcome::of_share(0.4), Outcome::Draw);
    }

    #[test]
    fn tiers_and_game_types() {
        assert_eq!(Tier::of_pilot("house"), Some(Tier::House));
        assert_eq!(Tier::of_pilot("unknown"), Some(Tier::Baylee));
        assert_eq!(Tier::of_pilot("human"), Some(Tier::Llm));
        assert_eq!(Tier::of_pilot("llm:mcp-unknown"), Some(Tier::Llm));
        assert_eq!(GameType::of_pilots(&strings(&["house", "unknown"])), GameType::PureAi);
        assert_eq!(GameType::of_pilots(&strings(&["human", "unknown"])), GameType::WithHuman);
        assert_eq!(GameType::of_pilots(&strings(&["human", "llm:x@"])), GameType::WithLlm);
    }

    #[test]
    fn game_weights_combine_ladder_class_and_game_factor() {
        let pilots = strings(&["llm:gpt-6.1-sol@medium", "unknown"]);
        let classes = ClassWeights::parse(&strings(&["highlander/llm:gpt-6.1-sol@*=0"])).unwrap();
        let hl = GameWeights::new(&pilots, "highlander", &Ladder::default(), &classes, 0.25);
        let std = GameWeights::new(&pilots, "standard", &Ladder::default(), &classes, 0.25);
        assert_eq!(hl.factor(0, 1.0), 0.0);
        assert_eq!(std.factor(0, 1.0), 3.0);
        assert_eq!(std.factor(1, 0.0), 0.02);
        let ai = GameWeights::new(&strings(&["house", "unknown"]), "standard", &Ladder::default(), &classes, 0.25);
        assert!((ai.factor(0, 1.0) - 0.075).abs() < 1e-6);
        assert!((ai.factor(1, 0.5) - 0.01).abs() < 1e-6);
    }

    #[test]
    fn class_rules_match_by_format_and_prefix() {
        let c = ClassWeights::parse(&strings(&["commander/llm:mcp-unknown=0.5", "llm:a@*=2"])).unwrap();
        assert_eq!(c.factor("commander", "llm:mcp-unknown"), 0.5);
        assert_eq!(c.factor("standard", "llm:mcp-unknown"), 1.0);
        assert_eq!(c.factor("standard", "llm:a@low"), 2.0);
        assert!(ClassWeights::parse(&strings(&["x=-1"])).is_err());
    }

    #[test]
    fn abnormal_ends_are_named() {
        let ok = br#"{"kind":"input"}
{"kind":"end","reason":"LastPlayerStanding","turn":3,"winners":[0]}
"#;
        assert_eq!(abnormal_end(ok), None);
        let odd = br#"{"kind":"end","reason":"AnswerCap","winners":[]}"#;
        assert!(abnormal_end(odd).unwrap().contains("AnswerCap"));
        assert!(abnormal_end(br#"{"kind":"input"}"#).is_some());
    }
}
