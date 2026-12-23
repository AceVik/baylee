//! Lane "targets", December 2026: divisions whose total or verb is another
//! than "N damage". Prevention "divided as you choose" is the line of a
//! divided damage with the other verb, and a kicker may make it a greater one.

use super::{Params, Tx, activated::OptionalTriggerPrice};

const DEALS: &str = "Effect::DealDamageDivided {";
const PREVENTS: &str = "Effect::PreventDamageDivided {";

/// A line of divided prevention as the line of the same damage, for the one
/// reader of divisions.
pub(super) fn as_divided_damage(line: &str) -> Option<String> {
    let (api, p) = Params::parse(line)?;
    if api != "PreventDamage" || !p.has("DividedAsYouChoose") || p.has("NumDmg") {
        return None;
    }
    let mut parts = line.split(" | ");
    let verb = parts
        .next()?
        .trim_end()
        .strip_suffix("PreventDamage")?
        .to_string();
    let rest = parts.map(|part| match part.trim_start().strip_prefix("Amount$") {
        Some(amount) => format!("NumDmg${amount}"),
        None => part.to_string(),
    });
    Some(
        std::iter::once(format!("{verb}DealDamage"))
            .chain(rest)
            .collect::<Vec<_>>()
            .join(" | "),
    )
}

/// The damage read from such a line, prevented.
pub(super) fn prevents(effects: &mut [String]) {
    for effect in effects {
        *effect = effect.replace(DEALS, PREVENTS);
    }
}

impl Tx<'_> {
    /// A spell or an activated ability that divides a prevention.
    pub(super) fn lane_shield_ability(&mut self, damage: &str) -> Option<()> {
        let before = self.body.abilities.len();
        self.activated_or_spell(damage)?;
        prevents(&mut self.body.abilities[before..]);
        Some(())
    }

    /// The numbers of a division that a kicker changes: `p` as it reads with
    /// the spell kicked, or not. `None` where one of them has no such number.
    fn division_when(&self, p: &Params, kicked: bool) -> Option<Params> {
        let mut settled = p.clone();
        for key in ["NumDmg", "TargetMax", "DividedAsYouChoose"] {
            let raw = p.peek(key)?;
            if raw.trim().parse::<u32>().is_ok() {
                continue;
            }
            let (with, without) = self.kicked_pair(raw)?;
            let number = if kicked { with } else { without };
            for (_, value) in settled.entries.iter_mut().filter(|(name, _)| name == key) {
                *value = number.to_string();
            }
        }
        Some(settled)
    }

    /// "… 3 damage … divided as you choose. If this spell was kicked, 6 damage
    /// this way instead": one group of targets, and as many of them as there is
    /// damage. `None` leaves the line to the ordinary reader.
    pub(super) fn lane_shield_kicked_total(&mut self, p: &Params) -> Option<()> {
        if !self.on_a_spell
            || !self.has_single_kicker
            || self.kicked_branch.is_some()
            || p.has("SubAbility")
            || p.peek("TargetMax") != p.peek("DividedAsYouChoose")
        {
            return None;
        }
        self.kicked_pair(p.peek("NumDmg")?)
            .filter(|&(with, without)| with > 0 && without > 0)?;
        let branches = [true, false].map(|kicked| {
            let settled = self.division_when(p, kicked)?;
            let (effects, target, req, second) =
                self.wave28a_read_divided_damage(settled, false)?;
            let any_number = req.starts_with(&format!("TargetReq::up_to({target}, "));
            (any_number && second.is_none()).then(|| (effects.join(", "), target))
        });
        let [Some((then, target)), Some((otherwise, same))] = branches else {
            return None;
        };
        if target != same {
            return None;
        }
        self.body.abilities.push(format!(
            "spell!(&[Effect::IfKicked {{ then: &[{then}], otherwise: &[{otherwise}] }}], \
             targets = Some(TargetReq::up_to({target}, u8::MAX)))"
        ));
        Some(())
    }

    /// The kicked half of "… 5 damage to target creature. If this spell was
    /// kicked, it deals 10 damage divided as you choose among any number of
    /// targets instead": its requirement and its instruction. Nothing is
    /// divided where the spell was not kicked.
    pub(super) fn lane_shield_kicked_division(&mut self, p: &Params) -> Option<(String, String)> {
        if !p.has("DividedAsYouChoose")
            || self.division_when(p, false)?.peek("TargetMax") != Some("0")
        {
            return None;
        }
        let settled = self.division_when(p, true)?;
        let (effects, _, req, second) = self.wave28a_read_divided_damage(settled, false)?;
        second.is_none().then(|| (req, effects.join(", ")))
    }

    /// Whether a division may stand behind the "you may" or the price of a
    /// trigger (`Effect::announces`).
    pub(super) fn lane_shield_behind(price: Option<&OptionalTriggerPrice>) -> bool {
        use OptionalTriggerPrice as Price;
        matches!(
            price,
            None | Some(
                Price::Generic(_)
                    | Price::Printed(_)
                    | Price::Life(_)
                    | Price::CostPart(_)
                    | Price::SacrificeN { .. }
                    | Price::DiscardHand
                    | Price::RemoveCounterSelf { .. }
                    | Price::ExileSelfFromGraveyard { reflexive: false }
            )
        )
    }
}
