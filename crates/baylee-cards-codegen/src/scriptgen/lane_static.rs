//! Lane "static": wordings of static abilities, replacement effects, costs
//! and keywords whose meaning the DSL and the engine already had.
//!
//! - A copy on entry with every copiable exception [`Tx::copy_mods`] reads,
//!   and one that chooses a card in a graveyard ([`Tx::lane_entry_copy`]).
//! - Hybrid mana in disguise and cumulative upkeep ([`mana_with_hybrids`]).
//! - "… loses all other abilities" beside a keyword the same static gives
//!   ([`Tx::lane_lost_beside_keywords`]).
//! - "Enters with your choice of a … counter" and entry counters under a
//!   counted condition ([`Tx::lane_entry_put_counter`]).

use super::{Params, Tx, counter_kind, hybrid_pair, keyword_const};

/// A cost of mana symbols only, hybrid pairs included (`2 BR BR` as
/// `{2}{B/R}{B/R}`); `None` when any part is something other than mana.
pub(super) fn mana_with_hybrids(cost: &str) -> Option<String> {
    let mut out = String::new();
    for part in super::cost_parts(cost) {
        let plain = !part.is_empty() && part.chars().all(|c| c.is_ascii_digit())
            || matches!(part.as_str(), "W" | "U" | "B" | "R" | "G" | "C");
        if plain {
            out.push('{');
            out.push_str(&part);
            out.push('}');
        } else {
            out.push_str(&hybrid_pair(&part)?);
        }
    }
    (!out.is_empty()).then_some(out)
}

impl Tx<'_> {
    /// Where an "enters as a copy" choice looks, and what the copy then
    /// changes: the target spec and the copiable exceptions (CR 707.9).
    ///
    /// `ChoiceZone$ Graveyard` is "any creature card in a graveyard", and
    /// with `YouOwn` "in your graveyard" (CR 404.2: a graveyard holds its
    /// owner's cards). A script that then does something with the copied
    /// object (`SubAbility$`, `RememberCloneOrigin$`) says more than a copy
    /// and stays refused by the caller's exhaustion check.
    pub(super) fn lane_entry_copy(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<(String, Vec<String>)> {
        // An ability that keeps itself is the exception of an activated or
        // triggered copy; as a permanent enters nothing is resolving.
        if p.has("GainThisAbility") {
            return self.deny("unsupported copy-on-entry modification".into());
        }
        let target = match p.take("ChoiceZone").as_deref() {
            None | Some("Battlefield") => {
                let expr = self.filter_expr(valid)?;
                let filter = self.body.filter_static("CHOICE", &expr);
                format!("TargetSpec::Object(&{filter})")
            }
            Some("Graveyard") => {
                let (base, atoms) = valid.split_once('.').unwrap_or((valid, ""));
                let (own, kept): (Vec<&str>, Vec<&str>) = atoms
                    .split('+')
                    .filter(|atom| !atom.is_empty())
                    .partition(|atom| matches!(*atom, "YouOwn" | "YouCtrl"));
                if valid.contains(',') || base.is_empty() {
                    return self.deny(format!("a copied card named by `{valid}`"));
                }
                let card = if kept.is_empty() {
                    base.to_string()
                } else {
                    format!("{base}.{}", kept.join("+"))
                };
                let expr = self.filter_expr_in_zone(&card, true)?;
                let filter = self.body.filter_static("CHOICE", &expr);
                let whose = if own.is_empty() {
                    "PlayerRel::EachPlayer"
                } else {
                    "PlayerRel::You"
                };
                format!("TargetSpec::CardInGraveyard(&{filter}, {whose})")
            }
            Some(zone) => return self.deny(format!("a copy chosen from `{zone}`")),
        };
        let tapped = match p.take("IntoPlayTapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`Clone.IntoPlayTapped$ {other}`")),
        };
        let before = self.body.abilities.len();
        let Some(mut mods) = self.copy_mods(p, false) else {
            self.body.abilities.truncate(before);
            return self.deny("unsupported copy-on-entry modification".into());
        };
        if tapped {
            mods.push("CopyMod::EnterTapped".to_string());
        }
        Some((target, mods))
    }

    /// "… has defender and loses all other abilities": the loss first, then
    /// the keyword, so that the keyword stands (CR 613.7, both in layer 6
    /// with their source's one timestamp and applied in printed order).
    ///
    /// Only keywords that are bits. A granted ability with the timestamp of
    /// the loss is read as lost with the others, so an `AddAbility$` beside
    /// it is refused where the caller looks for one.
    pub(super) fn lane_lost_beside_keywords(p: &Params, filter: &str) -> Option<String> {
        let keywords = p.peek("AddKeyword")?;
        (["AddAbility", "AddTrigger", "AddStaticAbility"]
            .iter()
            .all(|key| !p.has(key))
            && keywords
                .split(" & ")
                .all(|word| keyword_const(word).is_some()))
        .then(|| Self::static_expr(filter, "Modifier::LoseAllAbilities"))
    }

    /// `ETBReplacement:Other` naming a `DB$ PutCounter` on the entering
    /// permanent itself (CR 614.1c).
    ///
    /// - `CounterType$ A,B[,C]`: "enters with your choice of a … counter or
    ///   a … counter on it", one entry form per answer; `ChooseDifferent$ N`
    ///   offers every set of N different kinds.
    /// - one kind under `ConditionCheckSVar$`: "if you control five or more
    ///   …, it enters with two +1/+1 counters and a lifelink counter on it",
    ///   each link of the chain with its own condition.
    pub(super) fn lane_entry_put_counter(&mut self, p: Params) -> Option<()> {
        let mut link = Some(p);
        let mut modifiers = Vec::new();
        let mut seen = 0;
        while let Some(mut p) = link.take() {
            p.drop_prose();
            seen += 1;
            if seen > 4
                || p.take("ETB").as_deref() != Some("True")
                || !matches!(p.take("Defined").as_deref(), None | Some("Self"))
            {
                return self.deny("as-enters effect `PutCounter`".into());
            }
            let kinds = p.take("CounterType").unwrap_or_default();
            let kinds: Option<Vec<String>> = kinds
                .split(',')
                .map(|kind| counter_kind(kind.trim()))
                .collect();
            let Some(kinds) = kinds.filter(|kinds| !kinds.is_empty()) else {
                return self.deny("as-enters effect `PutCounter`".into());
            };
            if kinds.len() > 1 {
                let picks = match p.take("ChooseDifferent").as_deref() {
                    None => 1,
                    Some("2") => 2,
                    Some(n) => return self.deny(format!("a choice of `{n}` entry counters")),
                };
                if seen > 1 || picks >= kinds.len() || !p.exhausted() {
                    return self.deny("as-enters effect `PutCounter`".into());
                }
                self.body.enter_modifiers.push(format!(
                    "EnterModifier::ChooseShape(&[{}])",
                    counter_choices(&kinds, picks).join(", ")
                ));
                return Some(());
            }
            let count = match p.take("CounterNum") {
                None => 1,
                Some(n) => match n.trim().parse::<u16>() {
                    Ok(n) if n > 0 => n,
                    _ => return self.deny(format!("`{n}` entry counters")),
                },
            };
            let Some(var) = p.take("ConditionCheckSVar") else {
                return self.deny("as-enters effect `PutCounter`".into());
            };
            let compare = p
                .take("ConditionSVarCompare")
                .unwrap_or_else(|| "GE1".to_string());
            let condition = self.static_svar_condition(&var, &compare)?;
            modifiers.push(format!(
                "EnterModifier::WithCountersIf {{ kind: {}, count: Amount::Fixed({count}), \
                 condition: {condition} }}",
                kinds[0]
            ));
            if let Some(next) = p.take("SubAbility") {
                match self.svars.get(next.trim()).and_then(|s| Params::parse(s)) {
                    Some((api, body)) if api == "PutCounter" => link = Some(body),
                    _ => return self.deny("as-enters effect `PutCounter`".into()),
                }
            }
            if !p.exhausted() {
                let key = p.first_key().unwrap_or_default();
                return self.deny(format!("unclaimed parameter `PutCounter.{key}`"));
            }
        }
        self.body.enter_modifiers.extend(modifiers);
        Some(())
    }
}

/// Every set of `picks` different kinds, in printed order, as entry shapes.
fn counter_choices(kinds: &[String], picks: usize) -> Vec<String> {
    let one = |kind: &String| format!("CopyMod::AddCounter({kind}, 1)");
    if picks == 1 {
        return kinds.iter().map(|k| format!("&[{}]", one(k))).collect();
    }
    let mut out = Vec::new();
    for (at, first) in kinds.iter().enumerate() {
        for second in &kinds[at + 1..] {
            out.push(format!("&[{}, {}]", one(first), one(second)));
        }
    }
    out
}
