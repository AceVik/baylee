//! The lane "filters": wordings of filters, amounts and player rules the
//! card language gained together with this file. A function answers `None`
//! for a wording that is not its own, so the reader that called it goes on.

use super::{Params, Tx};

impl Tx<'_> {
    /// One atom of a valid-string no older reader has a filter for.
    pub(super) fn lane_filters_atom(&self, atom: &str) -> Option<String> {
        let _ = self;
        let (negated, name) = atom
            .strip_prefix('!')
            .or_else(|| atom.strip_prefix("non"))
            .map_or((false, atom), |rest| (true, rest));
        let (filter, negated) = match name {
            "IsGoaded" | "goaded" => ("Filter::Goaded", negated),
            "IsRenowned" | "renowned" => ("Filter::Renowned", negated),
            "suspended" => ("Filter::Suspended", negated),
            "Transformed" => ("Filter::Transformed", negated),
            "cmcEven" => ("Filter::EvenManaValue", negated),
            "cmcOdd" => ("Filter::EvenManaValue", !negated),
            "Teamwork" => ("Filter::CastUsingTeamwork", negated),
            _ => return None,
        };
        Some(if negated {
            format!("Filter::Not(&{filter})")
        } else {
            filter.to_string()
        })
    }

    /// An amount no older reader has words for.
    pub(super) fn lane_filters_amount(&mut self, def: &str) -> Option<String> {
        let def = def.trim();
        if def == "Count$YourSpeed" {
            return Some("Amount::YourSpeed".to_string());
        }
        let (valid, kind) = subtypes_among(def.strip_prefix("Count$Valid ")?)?;
        let expr = self.filter_expr(valid)?;
        let name = self.body.filter_static("COUNT", &expr);
        Some(subtype_count(kind, &name))
    }

    /// "If this card is suspended" (CR 702.62b), asked of a card in exile.
    #[allow(clippy::option_option)]
    pub(super) fn lane_filters_present(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<Option<String>> {
        if p.has("PresentPlayer")
            || p.has("PresentDefined")
            || p.peek("PresentZone") != Some("Exile")
            || !matches!(p.peek("PresentCompare"), None | Some("GE1" | "EQ1"))
            || !matches!(valid.trim(), "Card.Self+suspended" | "Card.suspended+Self")
        {
            return None;
        }
        p.take("PresentZone");
        p.take("PresentCompare");
        let name = self.body.filter_static("CHECK", "Filter::Suspended");
        Some(Some(format!("Condition::SourceMatches(&{name})")))
    }

    /// A power, toughness or hand size counted by a number an effect counts
    /// too, or by two counts together. Only numbers that ask for no power, no
    /// toughness and nothing a resolution alone knows: the count is made
    /// while powers are being worked out (CR 613.4a), and in every zone
    /// (CR 604.3).
    pub(super) fn lane_filters_pt_count(&mut self, count: &str) -> Option<String> {
        if let Some(valid) = count.strip_prefix("Count$ValidBattlefield,Graveyard ") {
            // A card in a graveyard has an owner and no controller
            // (CR 109.4).
            let there = self.pt_count_for_svar(&format!("Count$Valid {valid}"))?;
            let gone = valid.replace("YouCtrl", "YouOwn");
            let gone = self.pt_count_for_svar(&format!("Count$ValidGraveyard {gone}"))?;
            return Some(format!("PtCount::Sum(&{there}, &{gone})"));
        }
        let asked = count.to_ascii_lowercase();
        if asked.contains("power") || asked.contains("toughness") {
            return None;
        }
        if count.starts_with("Count$Valid ") && !count.ends_with("$CardManaCost") {
            // The older reader counts these itself.
            return None;
        }
        let of_exile = count.starts_with("Count$ValidExile ");
        let unclaimed = self.unclaimed.borrow().clone();
        let statics = self.body.statics.len();
        let amount = self.amount_or_count_ext(count).unwrap_or_default();
        let whole = [
            "Amount::Devotion {",
            "Amount::HighestOpponentHandSize",
            "Amount::CardsDrawnThisTurn(",
            "Amount::TotalManaValueInZone {",
            "Amount::DistinctCardTypesInZone {",
            "Amount::YourSpeed",
        ]
        .iter()
        .any(|known| amount.starts_with(known))
            || (of_exile && amount.starts_with("Amount::CountOf {"));
        if !whole {
            *self.unclaimed.borrow_mut() = unclaimed;
            self.body.statics.truncate(statics);
            return None;
        }
        Some(format!("PtCount::Of(&{amount})"))
    }

    /// The change a hand size line makes, for `Modifier::MaxHandSize`:
    /// `SetMaxHandSize$` with a number, `Unlimited` or a count, and
    /// `RaiseMaxHandSize$` with a signed number.
    pub(super) fn lane_filters_hand_size(
        &mut self,
        set: Option<&str>,
        raise: Option<&str>,
    ) -> Option<String> {
        match (set.map(str::trim), raise.map(str::trim)) {
            (Some("Unlimited"), None) => Some("HandSizeChange::Unlimited".to_string()),
            (Some(n), None) => {
                let count = self.pt_count_or_fixed(n)?;
                Some(format!("HandSizeChange::Set({count})"))
            }
            (None, Some(n)) => {
                let n: i16 = n.parse().ok().filter(|n| *n != 0)?;
                let by = u8::try_from(n.unsigned_abs()).ok()?;
                let way = if n > 0 { "Plus" } else { "Minus" };
                Some(format!("HandSizeChange::{way}({by})"))
            }
            _ => None,
        }
    }
}

/// "Creature types among creatures you control": the creatures, and the kind
/// of subtype that is counted.
pub(super) fn subtypes_among(valid: &str) -> Option<(&str, &'static str)> {
    let (valid, kind) = valid.split_once('$')?;
    let kind = match kind {
        "CreatureType" => "SubtypeKind::Creature",
        "PlaneswalkerType" => "SubtypeKind::Planeswalker",
        _ => return None,
    };
    (!valid.contains('/')).then_some((valid.trim(), kind))
}

/// The amount [`subtypes_among`] reads, over the filter `filter` names.
pub(super) fn subtype_count(kind: &str, filter: &str) -> String {
    format!("Amount::SubtypesAmong {{ kind: {kind}, filter: &{filter} }}")
}

/// Whose hand size or shroud a line about players is about.
pub(super) fn line_players(affected: &str) -> Option<&'static str> {
    Some(match affected.trim() {
        "You" => "PlayerRel::You",
        "Player" => "PlayerRel::EachPlayer",
        "Opponent" | "Player.Opponent" => "PlayerRel::EachOpponent",
        "EnchantedPlayer" | "Player.EnchantedBy" | "Player.EnchantedPlayer" => {
            "PlayerRel::EnchantedPlayer"
        }
        _ => return None,
    })
}

/// Whether a static line forbids casting spells by the parity of their mana
/// value. A spell with {X} in its cost may be begun if some X makes it legal
/// and is asked again once X is chosen (CR 601.3a); the engine asks only
/// before, so such a ban would stop too much or too little.
pub(super) fn bans_casting_by_parity(line: &str) -> bool {
    line.contains("Mode$ CantBeCast") && (line.contains("cmcEven") || line.contains("cmcOdd"))
}

/// "Each opponent sacrifices … Each opponent who can't discards a card": the
/// opponents choose in turn order and sacrifice together, and those who
/// sacrificed nothing then discard together (CR 101.4).
pub(super) fn each_opponent_who_cannot_discards(
    domain: &str,
    filter: &str,
    fallback: &str,
) -> Option<Vec<String>> {
    (domain == "RepeatDomain::EachOpponent"
        && fallback
            == "Effect::DiscardAmountForPlayers { who: PlayerRel::EventPlayer, \
                amount: Amount::Fixed(1) }")
        .then(|| {
            vec![
                format!(
                    "Effect::SacrificeFilter {{ who: PlayerRel::EachOpponent, filter: &{filter} }}"
                ),
                "Effect::DiscardAmountForPlayers { who: PlayerRel::EachOpponent, \
                 amount: Amount::ConstantMinus { constant: 1, \
                 subtract: &Amount::ThisWayBy { what: ThisWay::SacrificedCount, \
                 who: PlayerRel::Recipient } } }"
                    .to_string(),
            ]
        })
}
