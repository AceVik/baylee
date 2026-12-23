//! Counters other permanents enter with ("each other creature you control
//! enters with …"), as many as an amount says, and the kinds of source mana
//! is asked to have come from.

use super::Tx;

impl Tx<'_> {
    /// Counters another permanent enters with, as many as an amount says:
    /// one the source could name, one asked about the permanent that enters,
    /// or one of two by its mana value.
    pub(super) fn lane_faults_counters_on_entry(
        &mut self,
        affected: &str,
        kind: &str,
        number: &str,
        extra: &str,
    ) -> Option<()> {
        let def = self
            .svars
            .get(number)
            .map_or(number, String::as_str)
            .trim()
            .to_string();
        let filter = self.filter_expr(affected)?;
        let said = |filter: &str, amount: &str, of_it: bool| {
            let modifier = format!(
                "Modifier::AdditionalCounterOnEntryByAmount {{ kind: {kind}, amount: &{amount}, \
                 of_it: {of_it} }}"
            );
            let expr = Self::static_expr(filter, &modifier);
            Some(format!("{}{extra})", expr.strip_suffix(')')?))
        };
        if let Some(from) = def.strip_prefix("ReplacedCard$CastTotalManaSpent ") {
            let from = spent_mana_source(from.trim())?;
            let expr = said(&filter, &format!("Amount::ManaSpentFrom({from})"), true)?;
            self.body.abilities.push(expr);
            return Some(());
        }
        if let Some(rest) = def.strip_prefix("Count$Compare ReplacedCard$CardManaCost LE") {
            let mut parts = rest.split('.').map(|n| n.trim().parse::<u8>().ok());
            let (bound, low, high) = (parts.next()??, parts.next()??, parts.next()??);
            if parts.next().is_some() || low == 0 || high == 0 {
                return None;
            }
            let less = super::protection52::conjoin_filter_expr(
                &filter,
                &format!("Filter::CmcAtMost({bound})"),
            );
            let more = super::protection52::conjoin_filter_expr(
                &filter,
                &format!("Filter::CmcAtLeast({})", bound.checked_add(1)?),
            );
            let less = said(&less, &format!("Amount::Fixed({low})"), false)?;
            let more = said(&more, &format!("Amount::Fixed({high})"), false)?;
            self.body.abilities.extend([less, more]);
            return Some(());
        }
        let amount = self.static_count_expr(&def)?;
        let expr = said(&filter, &amount, false)?;
        self.body.abilities.push(expr);
        Some(())
    }
}

/// The kind of source mana is asked to have come from, as the DSL writes it.
pub(super) fn spent_mana_source(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "Creature" => "SpentManaSource::Creature",
        "Treasure" => "SpentManaSource::Treasure",
        "Artifact" => "SpentManaSource::Artifact",
        "Cave" => "SpentManaSource::Cave",
        "Desert" => "SpentManaSource::Desert",
        _ => return None,
    })
}
