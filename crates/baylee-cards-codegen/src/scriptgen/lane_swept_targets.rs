//! Lane "targets", December 2026: a sweep over the targets and what hangs on
//! them: "exile target attacking creature and all Equipment attached to it",
//! "destroy any of them that are Walls".

use super::{Chain, Params, Tx};

/// The sweep another reader has.
const TARGETS_AND_AURAS: &str = "Card.IsRemembered,Aura.AttachedTo Targeted";

impl Tx<'_> {
    /// Whether the line only keeps its targets for a sweep behind it. "Exile
    /// any number of target creatures and all Auras attached to them" is read
    /// by an older reader (`can_target_only_group_followup`).
    pub(super) fn lane_swept_targets(&self, api: &str, p: &Params) -> bool {
        matches!(api, "TargetOnly" | "Pump")
            && p.has("ValidTgts")
            && p.peek("RememberTargets") == Some("True")
            && self
                .swept(p.peek("SubAbility"))
                .and_then(|(sweep, _)| sweep)
                .is_some_and(|(_, kinds)| kinds != TARGETS_AND_AURAS)
    }

    /// The sweep behind such a line, with the filter still in the reference's
    /// words, and the line behind it.
    fn swept(&self, name: Option<&str>) -> Option<(Option<(bool, String)>, Option<String>)> {
        let (api, mut line) = Params::parse(self.svars.get(name?.trim())?)?;
        line.drop_prose();
        let next = line.take("SubAbility");
        let (exiled, kinds) = match api.as_str() {
            "DestroyAll" => (false, line.take("ValidCards")?),
            "ChangeZoneAll" => {
                line.take("UseAllOriginZones");
                let moved = line.take("Origin").as_deref() == Some("Battlefield")
                    && line.take("Destination").as_deref() == Some("Exile");
                (true, moved.then(|| line.take("ChangeType"))??)
            }
            "Cleanup" => {
                let forgets = line.take("ClearRemembered").as_deref() == Some("True");
                return (forgets && line.exhausted()).then_some((None, next));
            }
            _ => return None,
        };
        line.exhausted().then_some((Some((exiled, kinds)), next))
    }

    /// Reads the line itself first, when it does something, and the sweep as
    /// one instruction over the targets it remembers.
    pub(super) fn lane_sweep_targets(
        &mut self,
        api: &str,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        p.take("RememberTargets");
        let (sweep, next) = self.swept(p.take("SubAbility").as_deref())?;
        let (exiled, kinds) = sweep?;
        let Some((None, next)) = self.swept(next.as_deref()) else {
            return self.deny("remembered targets with more behind them".to_string());
        };
        if !chain.effects.is_empty() || chain.target.is_some() {
            return self.deny("a sweep over the targets of a second line".to_string());
        }
        let mut parts = Vec::new();
        for kind in kinds.split(',').map(str::trim) {
            parts.push(if kind == "Card.IsRemembered" {
                "Filter::IsRemembered".to_string()
            } else if let Some(noun) = kind.strip_suffix(".IsRemembered") {
                let noun = self.filter_expr(noun)?;
                format!("Filter::And(&[{noun}, Filter::IsRemembered])")
            } else if let Some(noun) = kind.strip_suffix(".AttachedTo Targeted") {
                let noun = self.filter_expr(noun)?;
                format!("Filter::And(&[{noun}, Filter::AttachedTo(&Filter::IsRemembered)])")
            } else {
                return self.deny(format!("a sweep over `{kind}`"));
            });
        }
        self.chain(&super::lane_exchanged::line(api, &p), chain)?;
        let expr = match parts.as_slice() {
            [one] => one.clone(),
            several => format!("Filter::Or(&[{}])", several.join(", ")),
        };
        let name = self.body.filter_static("SWEPT", &expr);
        let sweep = if exiled {
            format!("Effect::ExileAll {{ filter: &{name}, linked: false }}")
        } else {
            format!("Effect::DestroyAll {{ filter: &{name}, no_regen: false }}")
        };
        chain.effects.push(format!(
            "Effect::RememberTargetsThen {{ then: &[{sweep}] }}"
        ));
        self.chain_sub_ability(next, chain)
    }
}
