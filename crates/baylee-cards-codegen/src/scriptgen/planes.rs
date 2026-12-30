//! Command-zone rules and instructions for planes. A walk can end a
//! restriction while an end-step return remains due after the plane has gone.
use super::{Params, Tx};

impl Tx<'_> {
    pub(super) fn is_plane(&self) -> bool {
        self.type_line.split_whitespace().next() == Some("Plane")
    }

    fn plane_rule(&self, name: &str, kind: &str) -> Option<Params> {
        let (api, mut args) = Params::parse(self.svars.get(name)?)?;
        args.drop_prose();
        (api == kind).then_some(args)
    }

    fn ends_itself(&self, name: &str) -> Option<()> {
        let mut end = self.plane_rule(name, "ChangeZone")?;
        (end.take("Defined").as_deref() == Some("Self")
            && end.take("Origin").as_deref() == Some("Command")
            && end.take("Destination").as_deref() == Some("Exile")
            && end.exhausted())
        .then_some(())
    }

    pub(super) fn plane_instruction(
        &self,
        api: &str,
        params: &Params,
    ) -> Option<(String, Option<String>)> {
        let mut args = params.clone();
        let target = match args.take("ValidTgts").as_deref() {
            None => None,
            Some("Player") if api == "Effect" => Some("TargetSpec::AnyPlayer".to_owned()),
            _ => return None,
        };
        let effect = match api {
            "Effect" => self.plane_effect(&mut args, target.is_some())?,
            "RepeatEach" => self.each_returns_card(&mut args)?,
            "PeekAndReveal" => self.revealed_chaos(&mut args)?,
            _ => return None,
        };
        args.exhausted().then_some((effect, target))
    }

    fn revealed_chaos(&self, args: &mut Params) -> Option<String> {
        let count = args.take("PeekAmount")?.parse::<u8>().ok()?;
        if count == 0
            || args.take("SourceZone")? != "PlanarDeck"
            || args.take("NoPeek")? != "True"
            || args.take("RememberRevealed")? != "True"
        {
            return None;
        }
        let mut fire = self.plane_rule(&args.take("SubAbility")?, "RunChaos")?;
        let mut back = self.plane_rule(&fire.take("SubAbility")?, "ChangeZone")?;
        let mut clear = self.plane_rule(&back.take("SubAbility")?, "Cleanup")?;
        if fire.take("Defined")? != "Remembered"
            || !fire.exhausted()
            || back.take("Defined")? != "Remembered"
            || back.take("Origin")? != "PlanarDeck"
            || back.take("Destination")? != "PlanarDeck"
            || back.take("LibraryPosition")? != "-1"
            || !back.exhausted()
            || clear.take("ClearRemembered")? != "True"
            || !clear.exhausted()
        {
            return None;
        }
        Some(format!(
            "Effect::ChaosOfRevealedPlanes {{ count: {count} }}"
        ))
    }

    fn plane_effect(&self, args: &mut Params, targeted: bool) -> Option<String> {
        if args.take("Duration")? != "Permanent" {
            return None;
        }
        args.take("Name");
        let event = args.take("Triggers")?;
        let effect = if let Some(rule) = args.take("StaticAbilities") {
            let mut end = self.plane_rule(&event, "PlaneswalkedTo")?;
            self.ends_itself(&end.take("Execute")?)?;
            if end.take("Static")? != "True" || !end.exhausted() {
                return None;
            }
            let modifier = match targeted {
                true if args.take("RememberObjects")? == "Targeted" => {
                    let mut ban = self.plane_rule(&rule, "CantBeCast")?;
                    if ban.take("Caster")? != "Player.IsRemembered"
                        || ban.take("ValidCard")? != "Card"
                        || !ban.exhausted()
                    {
                        return None;
                    }
                    args.take("IsCurse");
                    "Modifier::PlayersCantCast { who: PlayerRel::Chosen, filter: &Filter::Any }"
                }
                false => {
                    let mut ban = self.plane_rule(&rule, "CantAttack")?;
                    if ban.take("ValidCard")? != "Creature"
                        || ban.take("Target")? != "You"
                        || !ban.exhausted()
                    {
                        return None;
                    }
                    "Modifier::CantAttackYou"
                }
                _ => return None,
            };
            format!("Effect::continuous(&Filter::Any, {modifier}, Duration::UntilPlaneswalk)")
        } else {
            if targeted || args.take("RememberObjects")? != "TriggeredCard" {
                return None;
            }
            let mut end = self.plane_rule(&event, "Phase")?;
            let mut action = self.plane_rule(&end.take("Execute")?, "ChangeZone")?;
            if end.take("Phase")? != "End of Turn"
                || !end.exhausted()
                || action.take("Origin")? != "Graveyard"
                || action.take("Defined")? != "Remembered"
            {
                return None;
            }
            self.ends_itself(&action.take("SubAbility")?)?;
            let back = match action.take("Destination")?.as_str() {
                "Hand" => "Effect::GraveyardToHand { target: TargetSpec::EventObject }",
                "Battlefield" => {
                    "Effect::GraveyardToBattlefield { target: TargetSpec::EventObject, owner_control: true, counters: None }"
                }
                _ => return None,
            };
            if !action.exhausted() {
                return None;
            }
            format!(
                "Effect::RegisterDelayedTrigger {{ when: DelayedTriggerWhen::AtStep {{ step: DelayedStep::EndStep, whose: None, this_turn_only: false, recurring: false }}, condition: None, targets: None, remember: TriggerRemember::EventObject, effects: &[{back}] }}"
            )
        };
        Some(effect)
    }

    /// Ask in turn order, then move all the cards together (CR 101.4).
    fn each_returns_card(&self, args: &mut Params) -> Option<String> {
        if args.take("RepeatPlayers")? != "Player" {
            return None;
        }
        let mut pick = self.plane_rule(&args.take("RepeatSubAbility")?, "ChooseCard")?;
        let choices = pick.take("Choices")?;
        let color = choices.strip_prefix("Card.RememberedPlayerCtrl+")?;
        super::color_word(color)?;
        let filter = self.filter_expr(&format!("Card.{color}"))?;
        if pick.take("ChoiceZone")? != "Graveyard"
            || pick.take("Amount")? != "1"
            || pick.take("Defined")? != "Player.IsRemembered"
            || pick.take("RememberChosen")? != "True"
            || !pick.exhausted()
            || !self
                .oracle
                .to_ascii_lowercase()
                .contains("each player may return")
        {
            return None;
        }
        let mut back = self.plane_rule(&args.take("SubAbility")?, "ChangeZoneAll")?;
        let mut clear = self.plane_rule(&back.take("SubAbility")?, "Cleanup")?;
        if back.take("ChangeType")? != "Card.IsRemembered"
            || back.take("Origin")? != "Graveyard"
            || back.take("Destination")? != "Hand"
            || !back.exhausted()
            || clear.take("ClearRemembered")? != "True"
            || !clear.exhausted()
        {
            return None;
        }
        Some(format!(
            "Effect::CaptureAffected {{ first: &[Effect::ForEachPlayer {{ players: PlayerRel::EachPlayer, effects: &[Effect::ChooseCard {{ chooser: PlayerRel::EventPlayer, zone: ChooseZone::Graveyard(PlayerRel::EventPlayer), filter: &{filter}, min: 0, max: Amount::Fixed(1), movement: ChooseMove::None, then: &[] }}] }}], then: &[Effect::MoveRemembered(ChooseMove::Hand)] }}"
        ))
    }
}

impl Tx<'_> {
    pub(super) fn library_top_rule(&mut self, mode: &str, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.take("EffectZone")? != "Command" {
            return None;
        }
        let modifier = match mode {
            "Continuous"
                if p.take("Affected")? == "Card.TopLibrary"
                    && p.take("AffectedZone")? == "Library"
                    && p.take("MayLookAt")? == "Player" =>
            {
                "RevealAllLibraryTops"
            }
            "CantBeCast" if p.take("ValidCard")? == "Card.sharesCardTypeWith EachTopLibrary" => {
                "CantCastSharingLibraryTop"
            }
            _ => return None,
        };
        if !p.exhausted() {
            return None;
        }
        self.body.abilities.push(format!(
            "static_ability!(Filter::Any, Modifier::{modifier}, zone = ZoneRef::Command)"
        ));
        Some(())
    }

    /// The draw is unchanged. Show exactly the card drawn by the player who
    /// drew it, with no second draw and no replacement of the draw event.
    pub(super) fn reveal_each_draw(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        let mut draw = self.plane_rule(&p.take("ReplaceWith")?, "Draw")?;
        let mut reveal = self.plane_rule(&draw.take("SubAbility")?, "Reveal")?;
        let mut clear = self.plane_rule(&reveal.take("SubAbility")?, "Cleanup")?;
        if p.take("ActiveZones")? != "Command"
            || p.take("ValidPlayer")? != "Player"
            || !p.exhausted()
            || draw.take("Defined")? != "ReplacedPlayer"
            || draw.take("NumCards")? != "1"
            || draw.take("RememberDrawn")? != "True"
            || !draw.exhausted()
            || reveal.take("Defined")? != "ReplacedPlayer"
            || reveal.take("RevealValid")? != "Card.IsRemembered"
            || !reveal.exhausted()
            || clear.take("ClearRemembered")? != "True"
            || !clear.exhausted()
        {
            return None;
        }
        self.body.abilities.push(
            "static_ability!(Filter::Any, Modifier::RevealsEveryDraw, zone = ZoneRef::Command)"
                .to_owned(),
        );
        Some(())
    }

    pub(super) fn revealed_draw_life(&mut self, mut p: Params) -> Option<()> {
        if !self
            .body
            .abilities
            .iter()
            .any(|a| a.contains("Modifier::RevealsEveryDraw"))
        {
            return None;
        }
        p.drop_prose();
        let filter = match p.take("ValidCard")?.as_str() {
            "Card.Land" => "&Filter::LAND",
            "Card.nonLand" => "&Filter::NONLAND",
            _ => return None,
        };
        let (api, mut action) = Params::parse(self.svars.get(&p.take("Execute")?)?)?;
        action.drop_prose();
        let n = action.take("LifeAmount")?.parse::<u8>().ok()?;
        if p.take("TriggerZones")? != "Command"
            || !p.exhausted()
            || action.take("Defined")? != "TriggeredCardController"
            || !action.exhausted()
        {
            return None;
        }
        let effect = match api.as_str() {
            "GainLife" => format!(
                "Effect::GainLifeFor {{ amount: Amount::Fixed({n}), who: PlayerRel::EventPlayer }}"
            ),
            "LoseLife" => format!(
                "Effect::LoseLife {{ amount: Amount::Fixed({n}), target: PlayerRel::EventPlayer }}"
            ),
            _ => return None,
        };
        self.body.abilities.push(format!(
            "triggered!(Trigger::DrawRevealed({filter}), &[{effect}], zone = TriggerZone::Command)"
        ));
        Some(())
    }
}
