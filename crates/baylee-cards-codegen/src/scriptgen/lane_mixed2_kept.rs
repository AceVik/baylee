//! Wordings of the lane "mixed2" about cards a step has put into exile and
//! what a later sentence says of them: who may play them and only while what,
//! what becomes of one nobody played, and which counter it gets. They are
//! asked last, so nothing an older reader reads can change here.

use super::lane_zones::captured;
use super::{Chain, Params, Tx};

/// How the script names the cards a permission is about.
enum About {
    /// `Card.IsRemembered`, said by the effect of the ability.
    Remembered,
    /// `Card.Self`, said by an ability the card has in exile.
    ItSelf,
}

/// "Exiled this way": each card, one at a time.
fn each(effect: &str) -> String {
    format!("Effect::ForEachRemembered {{ filter: &Filter::Any, effects: &[{effect}] }}")
}

impl Tx<'_> {
    pub(super) fn lane_mixed2_kept(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(spec)?;
        p.drop_prose();
        match api.as_str() {
            "Dig" if p.peek("DestinationZone") == Some("Exile") => {
                self.kept_playable_while(&mut p, chain)
            }
            "DelayedTrigger" if self.lane_mixed2_is_unplayed(&p) => {
                self.kept_unplayed(&mut p, chain)
            }
            "PutCounter" if self.capture_scope.is_some() => {
                self.kept_counter_of_choice(&mut p, chain)
            }
            "ChangeZone" if p.peek("Origin") == Some("Stack") && self.on_a_spell => {
                self.kept_spell_enters_turned(&mut p, chain)
            }
            _ => None,
        }
    }

    /// "Exile the top card of your library. For as long as it remains exiled,
    /// you may play it if you control a Wizard", and "it has 'You may cast this
    /// card from exile as long as …'", which says the same: the ability of a
    /// card in exile is its owner's (CR 109.5), and these cards are yours.
    fn kept_playable_while(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        let mut sub = p.take("SubAbility");
        let face_down = match (
            p.take("ExileFaceDown").as_deref(),
            p.take("WithMayLook").as_deref(),
        ) {
            (None, None) => false,
            (Some("True"), Some("True")) => self.zones_prints(&[" face down"]).then_some(true)?,
            _ => return None,
        };
        p.take("DestinationZone");
        if !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || p.take("ChangeNum").as_deref() != Some("All")
            || p.take("RememberChanged").as_deref() != Some("True")
        {
            return None;
        }
        let count = p.take("DigNum")?;
        let count = self.amount_or_count_ext(&count)?;
        let (api, mut said) = self.moved_next(&mut sub)?;
        let mut among = "Card".to_string();
        let (about, name) = match api.as_str() {
            "Effect"
                if matches!(
                    said.take("RememberObjects").as_deref(),
                    Some("Remembered" | "RememberedCard")
                ) && matches!(
                    said.take("ForgetOnMoved")
                        .or_else(|| said.take("ExileOnMoved"))
                        .as_deref(),
                    None | Some("Exile")
                ) =>
            {
                (About::Remembered, said.take("StaticAbilities")?)
            }
            "Animate" if said.take("Defined").as_deref() == Some("Remembered") => {
                (About::ItSelf, said.take("staticAbilities")?)
            }
            "RepeatEach" => {
                if said.take("UseImprinted").as_deref() != Some("True")
                    || said.take("Zone").as_deref() != Some("Exile")
                {
                    return None;
                }
                among = Self::strip_filter_attr(&said.take("RepeatCards")?, "IsRemembered")?;
                let mut step = said.take("RepeatSubAbility");
                let (api, gains) = self.moved_next(&mut step)?;
                if api != "Animate" || step.is_some() || !said.exhausted() {
                    return None;
                }
                said = gains;
                if said.take("Defined").as_deref() != Some("Imprinted") {
                    return None;
                }
                (About::ItSelf, said.take("staticAbilities")?)
            }
            _ => return None,
        };
        if !p.exhausted() || said.take("Duration").as_deref() != Some("Permanent") {
            return None;
        }
        let permission = self.kept_permission(name.trim(), &about)?;
        if !said.exhausted() || p.has("ChangeValid") {
            return None;
        }
        self.moved_forgets(&mut sub)?;
        chain.effects.push(if face_down {
            if among != "Card" {
                return None;
            }
            format!(
                "Effect::ExileTopFaceDown {{ who: PlayerRel::You, count: {count}, \
                 permission: {permission} }}"
            )
        } else {
            let filter = if among == "Card" {
                "Filter::Any".to_string()
            } else {
                let expr = self.filter_expr_in_zone(&among, true)?;
                self.body.filter_static("PLAY", &expr)
            };
            captured(
                &format!("Effect::ExileTop {{ who: PlayerRel::You, count: {count} }}"),
                &format!(
                    "Effect::GrantRememberedExilePermission {{ filter: &{filter}, \
                     permission: {permission} }}"
                ),
            )
        });
        self.chain_sub_ability(sub, chain)
    }

    /// The sentence itself. Only one with a condition is new here.
    fn kept_permission(&mut self, name: &str, about: &About) -> Option<String> {
        let (mode, mut said) = Params::parse(self.svars.get(name)?)?;
        said.drop_prose();
        let affected = said.take("Affected")?;
        let (mark, elsewhere) = match about {
            About::Remembered => ("IsRemembered", said.take("EffectZone").as_deref() == Some("Exile")),
            About::ItSelf => ("Self", said.take("EffectZone").as_deref() != Some("Exile")),
        };
        if mode != "Continuous"
            || elsewhere
            || said.take("MayPlay").as_deref() != Some("True")
            || said.take("AffectedZone").as_deref() != Some("Exile")
        {
            return None;
        }
        let casts = match Self::strip_filter_attr(&affected, mark)?.as_str() {
            "Card" => self.zones_only_casts(),
            "Card.nonLand" => true,
            _ => return None,
        };
        let condition = if let Some(var) = said.take("CheckSVar") {
            let least = said.take("SVarCompare").unwrap_or_else(|| "GE1".to_string());
            self.kept_condition(&var, &least)?
        } else {
            let valid = said.take("IsPresent")?;
            self.present_clause(&mut said, &valid)?
        };
        said.exhausted().then(|| {
            format!(
                "ExilePermission::{}(PlayWindow::WhileExiledIf(&{condition}))",
                if casts { "cast" } else { "play" }
            )
        })
    }

    fn kept_condition(&mut self, var: &str, compare: &str) -> Option<String> {
        if self.svars.get(var.trim()).map(|body| body.trim()) == Some("Count$ThisTurnCast_Card.YouCtrl")
            && compare == "GE1"
        {
            return Some(
                "Condition::AmountAtLeast(Amount::SpellsCastThisTurn(PlayerRel::You), 1)".into(),
            );
        }
        self.svar_condition_clause(var, compare)
    }

    /// Whether a step waits for a card that nobody has played by then.
    pub(super) fn lane_mixed2_is_unplayed(&self, p: &Params) -> bool {
        self.capture_scope.is_some()
            && p.peek("IsPresent") == Some("Card.IsTriggerRemembered")
            && p.peek("PresentZone") == Some("Exile")
    }

    /// "At the beginning of your next upkeep, if you haven't played it, put it
    /// into its owner's graveyard." A card that was played has left exile.
    fn kept_unplayed(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        p.take("IsPresent");
        p.take("PresentZone");
        if p.take("Mode").as_deref() != Some("Phase")
            || !matches!(
                p.take("RememberObjects").as_deref(),
                Some("Remembered" | "RememberedLKI")
            )
        {
            return None;
        }
        let step = match p.take("Phase")?.as_str() {
            "Upkeep" => "Upkeep",
            "End of Turn" | "End Of Turn" => "EndStep",
            _ => return None,
        };
        let whose = match p.take("ValidPlayer").as_deref() {
            None => "None",
            Some("You") => "Some(PlayerRel::You)",
            Some(_) => return None,
        };
        let (api, mut put) = self.named_step(p.take("Execute").as_deref())?;
        if api != "ChangeZone"
            || !matches!(
                put.take("Defined").as_deref(),
                Some("DelayTriggerRememberedLKI" | "DelayTriggerRemembered")
            )
            || put.take("Origin").as_deref() != Some("Exile")
            || put.take("Destination").as_deref() != Some("Graveyard")
            || !put.exhausted()
        {
            return None;
        }
        let sub = p.take("SubAbility");
        if !p.exhausted() {
            return None;
        }
        chain.effects.push(format!(
            "Effect::AtStepIfStillExiled {{ step: DelayedStep::{step}, whose: {whose}, \
             effects: &[Effect::ReturnDelayedExileToGraveyard] }}"
        ));
        self.chain_sub_ability(sub, chain)
    }

    /// "If this spell was cast from a graveyard, exile it, then put it onto the
    /// battlefield transformed under its owner's control with a finality
    /// counter on it." The two moves are those of a permanent that is exiled
    /// and comes back turned over.
    fn kept_spell_enters_turned(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        p.take("Origin");
        if p.take("Destination").as_deref() != Some("Exile")
            || p.take("RememberChanged").as_deref() != Some("True")
            || !matches!(p.take("Defined").as_deref(), None | Some("Self"))
            || p.take("ConditionDefined").as_deref() != Some("Self")
            || p.take("ConditionPresent").as_deref() != Some("Card.wasCastFromGraveyard")
            || !self.zones_prints(&["if this spell was cast from a graveyard, exile it, then "])
        {
            return None;
        }
        let back = p.take("SubAbility")?;
        let (api, step) = self.named_step(Some(&back))?;
        if !p.exhausted()
            || api != "ChangeZone"
            || step.peek("Defined") != Some("Remembered")
            || step.peek("Transformed") != Some("True")
        {
            return None;
        }
        let start = chain.effects.len();
        self.chain(
            &format!(
                "DB$ ChangeZone | Defined$ Self | Origin$ Battlefield | Destination$ Exile \
                 | RememberChanged$ True | SubAbility$ {}",
                back.trim()
            ),
            chain,
        )?;
        let moves = chain.effects.split_off(start);
        let [moved] = moves.as_slice() else {
            return None;
        };
        chain.effects.push(format!(
            "Effect::IfCondition {{ condition: \
             Condition::SourceCastFromZone(ZoneRef::Graveyard), then: &[{moved}], \
             otherwise: &[] }}"
        ));
        Some(())
    }

    /// "Put your choice of a first strike, vigilance, or lifelink counter on
    /// it", of the one card a step has moved.
    fn kept_counter_of_choice(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        let one = self
            .capture_scope
            .as_ref()
            .is_some_and(|scope| scope.single_object);
        if !one
            || !self.zones_prints(&["your choice of a "])
            || !matches!(
                p.take("Choices").as_deref(),
                Some("Card.IsRemembered" | "Permanent.IsRemembered" | "Creature.IsRemembered")
            )
        {
            return None;
        }
        let kinds = p.take("CounterType")?;
        let kinds: Vec<String> = kinds
            .split(',')
            .map(|kind| super::counter_kind(kind.trim()))
            .collect::<Option<_>>()?;
        let number = p.take("CounterNum").unwrap_or_else(|| "1".to_string());
        let number: u32 = number.trim().parse().ok().filter(|n| *n > 0)?;
        let sub = p.take("SubAbility");
        if kinds.len() < 2 || !p.exhausted() {
            return None;
        }
        chain.effects.push(each(&format!(
            "Effect::PutCounterChoice {{ target: TargetSpec::EventObject, choices: &[{}], \
             amount: Amount::Fixed({number}) }}",
            kinds.join(", ")
        )));
        self.chain_sub_ability(sub, chain)
    }
}
