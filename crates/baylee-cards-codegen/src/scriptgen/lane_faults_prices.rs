//! What a price is made of beside mana and objects: something done first of
//! what it buys, costs printed with hybrid mana, and "remove all charge
//! counters from this" (lane "faults").

use super::{Params, Tx, cost_parts, printed_mana};

/// A cost of mana symbols only, hybrid ones among them, as it is printed.
pub(super) fn printed_mana_and_hybrid(cost: &str) -> Option<String> {
    let symbols: Vec<String> = cost_parts(cost)
        .iter()
        .map(|part| printed_mana(part).or_else(|| super::atoms::hybrid_pair(part)))
        .collect::<Option<_>>()?;
    (!symbols.is_empty()).then(|| symbols.concat())
}

/// What such an ability calls the number of counters its cost removed.
const REMOVED: &str = "SVar$CostCountersRemoved";

impl Tx<'_> {
    /// `K:Offering:<quality>` (CR 702.48a).
    pub(super) fn lane_faults_offering(&mut self, quality: &str) -> Option<()> {
        if quality.is_empty()
            || quality.contains([':', ',', '.', '+'])
            || self.body.offering.is_some()
            || self.body.emerge.is_some()
        {
            return self.deny(format!("an `Offering` of `{quality}`"));
        }
        let filter = self.filter_expr(quality)?;
        let filter = self.body.filter_static("OFFERING", &filter);
        self.body.offering = Some(format!("Some(&{filter})"));
        self.body.notes.push("offering".to_string());
        Some(())
    }

    /// "As an additional cost to cast white permanent spells, you may pay 2
    /// life. Those spells cost {W} less to cast if you paid life this way."
    pub(super) fn lane_faults_life_for_spell_mana(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        let color = match p.take("ReduceColor")?.as_str() {
            "W" => "White",
            "U" => "Blue",
            "B" => "Black",
            "R" => "Red",
            "G" => "Green",
            _ => return None,
        };
        if p.take("Cost").as_deref() != Some("PayLife<2>")
            || p.take("ValidSA").as_deref() != Some("Spell")
            || p.take("Activator").as_deref() != Some("You")
        {
            return None;
        }
        let spells = p.take("ValidCard")?;
        if !p.exhausted() || spells.contains([',', '+']) {
            return None;
        }
        // A spell is a card: a "permanent spell" is told by its types.
        let spells = self.filter_expr_in_zone(&spells, true)?;
        self.push_static_with_cond(
            &format!("Filter::And(&[{spells}, Filter::ControlledByYou])"),
            &format!("Modifier::LifeForSpellMana(Color::{color})"),
            "",
        );
        Some(())
    }

    /// An activated ability that removes all counters of one kind from its
    /// source, as one that removes X of them, and the kind.
    pub(super) fn lane_faults_removes_all_counters(spec: &str) -> Option<(String, String)> {
        const ALL: &str = "SubCounter<All/";
        let (before, rest) = spec.split_once(ALL)?;
        let (inside, after) = rest.split_once('>')?;
        let mut fields = inside.split('/');
        let kind = fields.next()?;
        if !spec.starts_with("AB$")
            || kind == "LOYALTY"
            || !matches!(fields.next(), None | Some("CARDNAME" | "NICKNAME"))
            || after.contains(ALL)
        {
            return None;
        }
        let counter = super::counter_kind(kind)?;
        Some((format!("{before}SubCounter<X/{kind}>{after}"), counter))
    }

    /// X is how many counters there are as the ability is activated, none
    /// among them, and nobody announces it (CR 107.3a, 602.2b).
    pub(super) fn lane_faults_all_counters_ability(
        &mut self,
        spec: &str,
        kind: String,
    ) -> Option<()> {
        let had_x = std::mem::replace(&mut self.has_x, true);
        let outer = self.all_counters_removed.replace(kind);
        let read = self.activated_or_spell(spec);
        self.all_counters_removed = outer;
        self.has_x = had_x;
        read
    }

    /// The number those counters are, in the words of an announced X.
    pub(super) fn lane_faults_counters_removed(&self, def: &str) -> Option<String> {
        (self.all_counters_removed.is_some() && def.contains(REMOVED))
            .then(|| def.replace(REMOVED, "Count$xPaid"))
    }

    /// "More Than Meets the Eye [cost]" (CR 702.162a): the back face carries
    /// the cost and the permission.
    pub(super) fn lane_faults_more_than_meets_the_eye(&mut self, rest: &str) -> Option<()> {
        let permanent =
            !self.type_line.is_empty() && !self.is_land_card_type() && !self.is_spell_card_type();
        if !self.is_double_faced_front || !permanent || self.body.converted.is_some() {
            return self.deny("`More Than Meets the Eye` on this face".to_string());
        }
        let (mana, _) = self.parse_alt_cost_pieces("More Than Meets the Eye", rest, false, true)?;
        self.body.converted = Some(mana);
        self.body.notes.push("more than meets the eye".to_string());
        Some(())
    }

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
                    if kind.contains("YouCtrl") {
                        return kind.to_string();
                    }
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
