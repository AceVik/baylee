//! What a price is made of beside mana and objects: something done first of
//! what it buys, and costs printed with hybrid mana (lane "faults").

use super::{Tx, cost_parts, printed_mana};

/// A cost of mana symbols only, hybrid ones among them, as it is printed.
pub(super) fn printed_mana_and_hybrid(cost: &str) -> Option<String> {
    let symbols: Vec<String> = cost_parts(cost)
        .iter()
        .map(|part| printed_mana(part).or_else(|| super::atoms::hybrid_pair(part)))
        .collect::<Option<_>>()?;
    (!symbols.is_empty()).then(|| symbols.concat())
}

impl Tx<'_> {
    /// The part of a price that is no cost of the DSL but something its payer
    /// has happen: the card the event put into a graveyard is exiled, the one
    /// that dealt the damage is sacrificed, cards are drawn, a counter of any
    /// kind is removed.
    pub(super) fn lane_faults_done_first(&mut self, token: &str) -> Option<String> {
        if token.starts_with("ExileAnyGrave<1/Card.TriggeredNewCard") {
            return Some("Effect::ExileEventCardFromGraveyard".to_string());
        }
        let inside = token.strip_suffix('>')?;
        if let Some(rest) = inside.strip_prefix("Sac<1/Card.TriggeredSource") {
            let one_creature = (rest.is_empty() || rest.starts_with('/'))
                && self.damage_trigger_binds_source
                && self.trigger_mode.as_deref() == Some("DamageDone");
            return one_creature.then(|| "Effect::SacrificeEvent".to_string());
        }
        if let Some(count) = inside
            .strip_prefix("Draw<")
            .and_then(|rest| rest.strip_suffix("/You"))
        {
            let count: u8 = count.parse().ok()?;
            return Some(format!("Effect::draw({count})"));
        }
        let from = inside.strip_prefix("RemoveAnyCounter<1/Any/")?;
        let from = from.split_once('/').map_or(from, |(from, _said)| from);
        let subject = if matches!(from, "CARDNAME" | "NICKNAME") {
            "RemoveCounterSubject::Source".to_string()
        } else {
            let mine: Vec<String> = from
                .split(';')
                .map(|kind| {
                    let joint = if kind.contains('.') { '+' } else { '.' };
                    format!("{kind}{joint}YouCtrl")
                })
                .collect();
            let filter = self.filter_expr(&mine.join(","))?;
            let filter = self.body.filter_static("COUNTED", &filter);
            format!("RemoveCounterSubject::Choice(&{filter})")
        };
        Some(format!(
            "Effect::RemoveCounters {{ subject: {subject}, kind: None, \
             count: RemoveCounterCount::Exact(Amount::Fixed(1)) }}"
        ))
    }
}
