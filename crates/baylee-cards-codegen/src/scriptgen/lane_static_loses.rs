//! "… has [ability] and loses all other abilities": a static ability that
//! takes everything and gives something in one sentence.
//!
//! The loss comes first and what the same sentence grants stands
//! (`Modifier::LoseAllOtherAbilities`, CR 613.7), and card types that replace
//! the others keep the subtypes that still belong to one
//! (`Modifier::BecomeOnly`, CR 205.1a).

use super::constants::card_type_const;
use super::protection52::join_const_union;
use super::{Params, Tx};

impl Tx<'_> {
    /// Whether the sentence is one of these, and not one the older readers
    /// say with the plain loss.
    pub(super) fn lane_loses_beside_a_grant(p: &Params) -> bool {
        matches!(p.peek("EffectZone"), None | Some("Battlefield"))
            && matches!(p.peek("AffectedZone"), None | Some("Battlefield"))
            && !p.has("CharacteristicDefining")
            && p.peek("RemoveAllAbilities") == Some("True")
            && (p.has("AddAbility")
                || p.has("AddTrigger")
                || p.has("AddStaticAbility")
                || p.has("AddKeyword") && p.has("RemoveCardTypes"))
    }

    pub(super) fn lane_loses_all_other(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        for key in [
            "EffectZone",
            "AffectedZone",
            "Secondary",
            "RemoveAllAbilities",
        ] {
            p.take(key);
        }
        let affected = self.continuous_affected(&mut p)?;
        let filter = self.filter_expr(&affected)?;
        let cond = self.condition_any_wave21(&mut p)?;
        let mut out = Vec::new();
        self.lane_only_types(&mut p, &filter, &mut out)?;
        if p.peek("SetColor") == Some("Colorless") {
            p.take("SetColor");
            out.push(Self::static_expr(
                &filter,
                "Modifier::SetColor(ColorSet::EMPTY)",
            ));
        }
        out.push(Self::static_expr(
            &filter,
            "Modifier::LoseAllOtherAbilities",
        ));
        self.type_modifiers(&mut p, &filter, &mut out)?;
        self.color_modifiers(&mut p, &filter, &mut out)?;
        self.pt_modifiers(&mut p, &filter, &mut out)?;
        self.keyword_modifiers(&mut p, &filter, &mut out)?;
        if let Some(raw_name) = p.take("SetName") {
            let Some(modifier) = Self::set_name_modifier(&raw_name) else {
                return self.deny(format!("`Continuous.SetName$ {raw_name}`"));
            };
            out.push(Self::static_expr(&filter, &modifier));
        }
        let mut self_granted = false;
        self.grant_modifiers(&mut p, &filter, false, &cond, &mut out, &mut self_granted)?;
        self.strip_ai_hint_add_svar(&mut p);
        if !p.exhausted() || self_granted {
            return self.deny("a loss of all abilities beside an unread grant".to_string());
        }
        for mut ability in out {
            if !cond.is_empty() {
                let open = ability.strip_suffix(')')?;
                ability = format!("{open}{cond})");
            }
            self.body.abilities.push(ability);
        }
        Some(())
    }

    /// The card types and subtypes that replace others: every card type
    /// (`RemoveCardTypes$`), the creature types, or the land types.
    pub(super) fn lane_only_types(
        &mut self,
        p: &mut Params,
        filter: &str,
        out: &mut Vec<String>,
    ) -> Option<()> {
        if p.peek("RemoveLandTypes") == Some("True") && !p.has("AddType") {
            p.take("RemoveLandTypes");
            out.push(Self::static_expr(filter, "Modifier::LoseLandTypes"));
        }
        if p.peek("RemoveCardTypes") != Some("True") {
            if p.peek("RemoveCreatureTypes") == Some("True") {
                self.lower_become_or_replace_types(p, filter, out)?;
            }
            return Some(());
        }
        p.take("RemoveCardTypes");
        let mut types = Vec::new();
        let mut subtypes = Vec::new();
        for word in p.take("AddType")?.split_whitespace().filter(|w| *w != "&") {
            match card_type_const(word) {
                Some(card_type) => types.push(card_type),
                None => match self.cats.const_path(word) {
                    Some(path) => subtypes.push(path),
                    None => return self.deny(format!("the type `{word}` in `AddType$`")),
                },
            }
        }
        if types.is_empty() {
            return self.deny("`RemoveCardTypes$` naming no card type".to_string());
        }
        // A named subtype replaces the others of its set without being told
        // (CR 205.1a); a set that is emptied with none named is not said here.
        for (key, set) in [
            ("RemoveCreatureTypes", "subtypes::creature::"),
            ("RemoveArtifactTypes", "subtypes::artifact::"),
        ] {
            if p.take(key).is_some() && !subtypes.iter().any(|path| path.starts_with(set)) {
                return self.deny(format!("`{key}$` naming none in their place"));
            }
        }
        out.push(Self::static_expr(
            filter,
            &format!(
                "Modifier::BecomeOnly {{ types: {}, subtypes: &[{}] }}",
                join_const_union(&types),
                subtypes.join(", ")
            ),
        ));
        Some(())
    }
}
