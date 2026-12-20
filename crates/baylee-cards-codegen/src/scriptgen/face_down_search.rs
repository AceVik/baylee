//! "Search your library for a card, exile it face down, then shuffle"
//! (CR 406.3), with the sentences that go on to speak of that card.
//!
//! A search of an opponent's library can instead grant the searcher a
//! lasting permission on the face-down card, independent of the source.
//! In the linked form the found card is linked to the source (`Find::EXILE_FACE_DOWN`), so "the
//! exiled card" needs no remembered object: playing it plays the linked card,
//! and "if it wasn't cast this way" is whatever the link still holds.

use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// Whether a line searches a library for cards to exile
    /// face down.
    pub(super) fn is_face_down_search(api: &str, p: &Params) -> bool {
        api == "ChangeZone"
            && p.peek("Origin") == Some("Library")
            && p.peek("Destination") == Some("Exile")
            && p.peek("ExileFaceDown") == Some("True")
            && p.has("ChangeType")
            && matches!(p.peek("ValidTgts"), None | Some("Opponent"))
            && !p.has("Defined")
            && !p.has("DefinedPlayer")
    }

    /// The search and every line of its chain.
    pub(super) fn face_down_search_chain(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        for key in ["Origin", "Destination", "ExileFaceDown"] {
            p.take(key);
        }
        p.claim_label("ChangeTypeDesc", "ChangeType");
        let valid = p.take("ChangeType")?;
        let opponent = p.take("ValidTgts").is_some();
        if opponent {
            p.take("IsCurse");
            if chain.target.is_some() {
                return self.deny("two targets for a library search".into());
            }
            chain.target = Some("TargetSpec::AnyOpponent".into());
        }
        match p.take("ChangeNum").as_deref() {
            None | Some("1") => {}
            Some(n) => return self.deny(format!("`ChangeZone` finding {n} cards face down")),
        }
        // "A card" is always there to be found; with a filter the searcher may
        // fail to find (CR 701.23b), which the search effect asks by itself.
        let optional = match (
            p.take("Mandatory").as_deref(),
            p.take("Optional").as_deref(),
        ) {
            (None, None) if opponent => false,
            (Some("True"), None) => false,
            (None, Some("True")) => true,
            _ => return self.deny("a face-down search neither mandatory nor optional".to_string()),
        };
        let speaks_of_it = match p.take("RememberChanged").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`RememberChanged$ {other}`")),
        };
        let next = p.take("SubAbility");
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `ChangeZone.{key}`"));
        }
        let filter = if valid == "Card" {
            "Filter::Any".to_string()
        } else {
            let expr = self.filter_expr_in_zone(&valid, true)?;
            self.body.filter_static("FIND", &expr)
        };
        let search = if opponent {
            "SearchLibraryOf { library: PlayerRel::Chosen, owner_searches: false, mana_value: None,"
        } else {
            "SearchLibrary {"
        };
        chain.effects.push(format!(
            "Effect::{search} filter: &{filter}, finds: &[Find::EXILE_FACE_DOWN], \
             optional: {optional} }}"
        ));
        if speaks_of_it {
            return self.found_face_down_steps(next, chain);
        }
        self.chain_sub_ability(next, chain)
    }

    /// The lines after the search, each about the card it exiled.
    fn found_face_down_steps(&mut self, mut next: Option<String>, chain: &mut Chain) -> Option<()> {
        while let Some(name) = next {
            let Some((api, mut step)) = self.named_step(Some(&name)) else {
                return self.deny(format!("`SubAbility$ {name}` names no SVar"));
            };
            next = step.take("SubAbility");
            let effect = match api.as_str() {
                "Play" => Some(self.play_found_card(&mut step)?),
                "ChangeZone" => Some(self.unplayed_card_to_hand(&mut step)?),
                "Effect" => {
                    let Some(permission) = self.found_card_permission(&mut step) else {
                        return self
                            .deny("an `Effect` on a card found face down in exile".to_string());
                    };
                    Some(format!(
                        "Effect::GrantLinkedExilePermission {{ permission: {permission} }}"
                    ))
                }
                "Cleanup" => {
                    step.take("ClearRemembered");
                    step.take("ClearImprinted");
                    None
                }
                other => {
                    return self.deny(format!("effect `{other}` on a card found face down"));
                }
            };
            if let Some(key) = step.first_key() {
                return self.deny(format!("unclaimed parameter `{api}.{key}`"));
            }
            chain.effects.extend(effect);
        }
        Some(())
    }

    /// "[If …,] you may cast the exiled card without paying its mana cost [if
    /// that spell's mana value is N or less]."
    ///
    /// The cap is asked of the spell, not of the card: a face-down card has
    /// no characteristics (CR 406.3a), and each half of a split card has its
    /// own mana value.
    fn play_found_card(&mut self, step: &mut Params) -> Option<String> {
        let condition = match step.take("Condition") {
            None => None,
            Some(raw) => {
                let Some(cond) =
                    Self::named_condition(&raw).or_else(|| Self::wave7_named_condition(&raw))
                else {
                    return self.deny(format!("a play behind `Condition$ {raw}`"));
                };
                Some(cond)
            }
        };
        if step.take("Defined").as_deref() != Some("Remembered")
            || !matches!(step.take("Controller").as_deref(), None | Some("You"))
            || !matches!(step.take("Amount").as_deref(), None | Some("All" | "1"))
            || !matches!(step.take("ImprintPlayed").as_deref(), None | Some("True"))
        {
            return self.deny("a play of other than the card found face down".to_string());
        }
        let optional = match step.take("Optional").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`Play` with `Optional$ {other}`")),
        };
        let free = match step.take("WithoutManaCost").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`Play` with `WithoutManaCost$ {other}`")),
        };
        let kind = step.take("ValidSA");
        let (cost, cast_only) = match (free, kind.as_deref()) {
            (false, None) => ("PlayCostMode::Normal".to_string(), false),
            (false, Some("Spell")) => ("PlayCostMode::Normal".to_string(), true),
            (true, None) => ("PlayCostMode::WithoutPayingManaCost".to_string(), false),
            (true, Some("Spell")) => ("PlayCostMode::WithoutPayingManaCost".to_string(), true),
            (true, Some(raw)) => {
                let Some(cap) = raw
                    .strip_prefix("Spell.cmcLE")
                    .and_then(|n| n.parse::<u8>().ok())
                else {
                    return self.deny(format!("a play of `ValidSA$ {raw}`"));
                };
                (
                    format!("PlayCostMode::WithoutPayingIfManaValueAtMost({cap})"),
                    true,
                )
            }
            (false, Some(raw)) => return self.deny(format!("a play of `ValidSA$ {raw}`")),
        };
        let play = format!(
            "Effect::Play {{ source: PlaySource::LinkedExile, filter: &Filter::Any, \
             controller: PlayerRel::You, count: PlayCount::One, cost: {cost}, \
             cast_only: {cast_only}, copy: false, exile_instead_of_graveyard: false, \
             optional: {optional} }}"
        );
        Some(match condition {
            None => play,
            Some(condition) => format!(
                "Effect::IfCondition {{ condition: {condition}, then: &[{play}], otherwise: &[] }}"
            ),
        })
    }

    /// "Put the exiled card into your hand if it wasn't cast this way."
    fn unplayed_card_to_hand(&self, step: &mut Params) -> Option<String> {
        let unplayed = step.take("Origin").as_deref() == Some("Exile")
            && step.take("Destination").as_deref() == Some("Hand")
            && step.take("Defined").as_deref() == Some("Remembered")
            && matches!(step.take("Hidden").as_deref(), None | Some("True"))
            && step.take("ConditionDefined").as_deref() == Some("Imprinted")
            && matches!(
                step.take("ConditionPresent").as_deref(),
                None | Some("Card")
            )
            && step.take("ConditionCompare").as_deref() == Some("EQ0");
        if !unplayed {
            return self.deny("a `ChangeZone` of a card found face down".to_string());
        }
        Some("Effect::ReturnLinkedExile { to: ZoneRef::Hand }".to_string())
    }
}
