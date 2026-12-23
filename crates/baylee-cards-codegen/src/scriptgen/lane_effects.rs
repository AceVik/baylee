//! Wordings of effects, modes and choices the card language says and no
//! older reader knew. A function that finds a wording that is not its own
//! leaves the script as it was, so the reader that called it goes on.

use super::chains::LineFlags;
use super::{Chain, Params, Tx};

/// "You've been attacked this step", as a count of you.
const YOU_WERE_ATTACKED: &str = "PlayerCountPropertyYou$HasPropertyBeenAttackedThisCombat";

/// "Mana value of the chosen quality", after "choose odd or even".
const CHOSEN_PARITY: &str = "cmcChosenEvenOdd";

/// The range of a second or third target that is there only if the spell's
/// kicker or its optional cost was paid. No printed range is none at all.
pub(super) const IF_PAID: (u8, u8) = (0, 0);

/// A creature, and not a creature card somewhere else.
const CREATURE_THERE: &str =
    "Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::CREATURE])";

/// What the line before gave to another player.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Given {
    /// Its second target.
    Target,
    /// What this Equipment is attached to.
    Equipped,
    /// Its second targets, which the line after counts.
    Counted,
}

/// "During [a] main phase", whichever of the turn it is.
pub(super) const DURING_A_MAIN_PHASE: &str = "Condition::Any(&[Condition::DuringStep(\
     StepKind::FirstMain), Condition::DuringStep(StepKind::PostcombatMain)])";

impl Tx<'_> {
    /// "Cast this spell only … if you've been attacked this step" (CR 601.3,
    /// CR 508.6): the clause of a `CheckSVar$` on a spell, with the keys it
    /// claimed.
    pub(super) fn lane_effects_spell_check_svar(
        &self,
        probe: &mut Params,
        name: &str,
        clauses: &mut Vec<String>,
        claimed: &mut Vec<&'static str>,
    ) -> bool {
        if self.svars.get(name.trim()).map(|raw| raw.trim()) != Some(YOU_WERE_ATTACKED)
            || !matches!(probe.peek("SVarCompare"), None | Some("GE1"))
        {
            return false;
        }
        if probe.take("SVarCompare").is_some() {
            claimed.push("SVarCompare$");
        }
        clauses.push("Condition::YouWereAttackedThisCombat".to_string());
        claimed.push("CheckSVar$");
        true
    }

    /// `Announce$ X` on a modal spell whose X is the one in its mana cost:
    /// the value is announced with the cost (CR 601.2b), before the targets
    /// its modes measure by it, which is what every {X} spell does.
    pub(super) fn lane_effects_announced_x(&self, p: &mut Params) {
        if p.peek("Announce") == Some("X")
            && self.svars.get("X").map(|raw| raw.trim()) == Some("Count$xPaid")
        {
            p.take("Announce");
        }
    }

    /// Wordings that take the next line of the chain with them. `p` and
    /// `sub` change only where one is read.
    pub(super) fn lane_effects_chain(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_here: bool,
        exactly: Option<usize>,
    ) -> Option<Vec<String>> {
        if api == "ChooseCard" && targets_here {
            return self.lane_effects_choose_the_targets(p, sub.as_deref(), exactly);
        }
        let ours = match api {
            "ChooseEvenOdd" => true,
            "Surveil" => p.peek("RememberMoved") == Some("True"),
            "Token" => {
                p.peek("RememberTokens") == Some("True")
                    && self.sub_is_api(sub.as_deref(), "Attach")
            }
            _ => false,
        };
        if !ours || targets_here {
            return None;
        }
        let unclaimed = self.unclaimed.borrow().clone();
        let statics = self.body.statics.len();
        let (mut line, mut next) = (p.clone(), sub.clone());
        let read = match api {
            "ChooseEvenOdd" => self.lane_effects_odd_or_even(&mut line, &mut next, target),
            "Surveil" => self.lane_effects_surveil_then_hand(&mut line, &mut next),
            _ => self.lane_effects_token_attached_to_self(&mut line, &mut next, target),
        };
        if let Some(effects) = read.filter(|_| line.exhausted()) {
            *p = line;
            *sub = next;
            return Some(effects);
        }
        *self.unclaimed.borrow_mut() = unclaimed;
        self.body.statics.truncate(statics);
        None
    }

    /// "Choose two target creatures", and later lines say "the chosen
    /// creatures": all the targets are chosen, so the choice is no question.
    fn lane_effects_choose_the_targets(
        &mut self,
        p: &mut Params,
        sub: Option<&str>,
        exactly: Option<usize>,
    ) -> Option<Vec<String>> {
        let mut line = p.clone();
        let all = exactly?.to_string();
        if sub.is_none()
            || line.take("DefinedCards").as_deref() != Some("Targeted")
            || line.take("Mandatory").as_deref() != Some("True")
            || !matches!(line.take("Defined").as_deref(), None | Some("You"))
            || line.take("Amount")? != all
            || !line.exhausted()
        {
            return None;
        }
        *p = line;
        self.chosen_are_the_targets = true;
        Some(Vec::new())
    }

    /// `AddPhase` of something other than a plain combat phase after this
    /// one, or of one with words about "that combat" (CR 500.8 to 500.10).
    /// `None` where it is a plain one, which has its own effect.
    pub(super) fn lane_effects_added_phases(
        &mut self,
        p: &mut Params,
    ) -> Option<Option<Vec<String>>> {
        let plain = p.peek("ExtraPhase") == Some("Combat")
            && p.peek("AfterPhase") != Some("Main2")
            && !p.has("ExtraPhaseDelayedTrigger");
        (!plain).then(|| self.lane_effects_read_added_phases(p))
    }

    fn lane_effects_read_added_phases(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let extra = p.take("ExtraPhase")?;
        let after = p.take("AfterPhase");
        let mut conds: Vec<String> = Vec::new();
        match p.take("ConditionPhases").as_deref() {
            None => {}
            Some("Main1,Main2" | "Main2,Main1") => conds.push(DURING_A_MAIN_PHASE.to_string()),
            Some(_) => return None,
        }
        match p.take("ConditionPlayerTurn").as_deref() {
            None => {}
            Some("True") => conds.push("Condition::YourTurn".to_string()),
            Some(_) => return None,
        }
        let first = p.peek("ConditionCheckSVar").and_then(|var| {
            self.svars
                .get(var.trim())
                .filter(|raw| raw.trim() == "Count$FinishedEndOfTurnsThisTurn")
        });
        if first.is_some() {
            p.take("ConditionCheckSVar");
            if p.take("ConditionSVarCompare").as_deref() != Some("LT1") || extra != "End of Turn" {
                return None;
            }
            conds.push("Condition::FirstOfThisStep".to_string());
        }
        let effect = match (extra.as_str(), after.as_deref()) {
            ("End of Turn", Some("End of Turn")) => {
                "Effect::AdditionalStep(StepKind::End)".to_string()
            }
            // With no phase named the script means this very step.
            ("Upkeep", None) => "Effect::AdditionalStep(StepKind::Upkeep)".to_string(),
            _ => {
                let (phase, after) = match (extra.as_str(), after.as_deref()) {
                    ("Combat", Some("Main2")) => {
                        if p.take("BeforeFirstPostCombatMainEnd").as_deref() != Some("True") {
                            return None;
                        }
                        ("Combat", "SecondMain")
                    }
                    ("Combat", None | Some("EndCombat")) => ("Combat", "ThisPhase"),
                    ("Beginning", None) => ("Beginning", "ThisPhase"),
                    ("Upkeep", Some("EndCombat")) => ("Upkeep", "ThisPhase"),
                    _ => return None,
                };
                let main = match p.take("FollowedBy").as_deref() {
                    None => "",
                    Some("Main2") => ", AddedPhase::Main",
                    Some(_) => return None,
                };
                let times =
                    self.amount_or_count_ext(p.take("NumPhases").as_deref().unwrap_or("1"))?;
                let that_combat = self.lane_effects_that_combat(p)?;
                format!(
                    "Effect::AddPhases(&PhasesAdded {{ phases: &[AddedPhase::{phase}{main}], \
                     times: {times}, after: PhasesAfter::{after}, \
                     that_combat: ThatCombat::{that_combat} }})"
                )
            }
        };
        let condition = match conds.as_slice() {
            [] => return Some(vec![effect]),
            [one] => one.clone(),
            many => format!("Condition::All(&[{}])", many.join(", ")),
        };
        Some(vec![format!(
            "Effect::IfCondition {{ condition: {condition}, then: &[{effect}], otherwise: &[] }}"
        )])
    }

    /// What "the player who has the most" of a script counts.
    fn lane_effects_most_of(&mut self, who: &str) -> Option<String> {
        let what = who.strip_prefix("Player.withMost")?;
        if what == "CardsInHand" {
            return Some("MostOf::CardsInHand".to_string());
        }
        // Without the "Only" the script takes everybody who is tied.
        let valid = what.strip_prefix("Type")?.strip_suffix("Only")?;
        let filter = self.filter_expr(valid)?;
        let counted = self.body.filter_static("MOST", &filter);
        Some(format!("MostOf::Controlled(&{counted})"))
    }

    /// "If a player has more cards in hand than each other player", "if a
    /// player controls more Wizards than each other player" of a trigger.
    pub(super) fn lane_effects_a_player_has_the_most(&mut self, p: &mut Params) -> Option<String> {
        match p.peek("CheckDefinedPlayer") {
            Some("You.withMostLife") => {
                p.take("CheckDefinedPlayer");
                return Some(
                    "Condition::AmountCompare { left: &Amount::LifeTotal(PlayerRel::You), \
                     op: AmountCmp::AtLeast, \
                     right: &Amount::LifeTotal(PlayerRel::MostLifeOrTied) }"
                        .to_string(),
                );
            }
            Some("TriggeredDefender.withMostLife") if self.trigger_about_self_attacking => {
                p.take("CheckDefinedPlayer");
                return Some(
                    "Condition::SourceMatches(&Filter::AttackingPlayer(\
                     PlayerRel::MostLifeOrTied))"
                        .to_string(),
                );
            }
            _ => {}
        }
        let of = if p.peek("APlayerHasMostCardsInHand") == Some("True") {
            p.take("APlayerHasMostCardsInHand");
            "MostOf::CardsInHand".to_string()
        } else {
            let who = p.peek("CheckDefinedPlayer")?.to_string();
            let of = self.lane_effects_most_of(&who)?;
            p.take("CheckDefinedPlayer");
            of
        };
        Some(format!("Condition::APlayerHasTheMost({of})"))
    }

    /// "Each player who controls the most lands", ties included.
    pub(super) fn lane_effects_everybody_with_the_most(who: &str) -> Option<&'static str> {
        Some(match who {
            "Player.withMostTypeCreature" => {
                "PlayerRel::HasTheMostOrTied(MostOf::Controlled(&Filter::CREATURE))"
            }
            "Player.withMostTypeLand" => {
                "PlayerRel::HasTheMostOrTied(MostOf::Controlled(&Filter::LAND))"
            }
            _ => return None,
        })
    }

    /// Instructions a script spreads over several lines that only together
    /// say what the card says.
    pub(super) fn lane_effects_several_lines(
        &mut self,
        api: &str,
        p: &Params,
        targets_here: bool,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        match api {
            "Draw" if self.given_away == Some(Given::Counted) => {
                self.given_away = None;
                let (then, _) = self.named_step(sub)?;
                (then == "Cleanup").then(|| {
                    vec![
                        "Effect::DrawCards { amount: Amount::ThisWay(ThisWay::ControlChanged) }"
                            .to_string(),
                    ]
                })
            }
            "GainControl" if targets_here && p.has("AllValid") => {
                self.lane_effects_trade_all(p.clone(), sub, chain)
            }
            "Clash" => self.lane_effects_clash(p.clone(), targets_here, sub, chain),
            "Effect"
                if targets_here
                    && chain.effects.is_empty()
                    && p.peek("Duration") == Some("Permanent") =>
            {
                self.lane_effects_kinds_stay_tapped(p.clone(), sub, chain)
            }
            "ControlSpell" if p.peek("Mode") == Some("Exchange") => {
                self.lane_effects_exchange_with_spell(p.clone(), sub, chain)
            }
            "ChangeZone" if self.in_delayed && p.peek("RememberChanged") == Some("True") => {
                self.lane_effects_back_until_this_is_lost(p.clone(), sub, chain)
            }
            "ChooseColor" => self.lane_effects_mana_of_a_chosen_color(p.clone(), sub, chain),
            "Fog" if chain.effects.is_empty() && !targets_here => {
                self.lane_effects_fog_and_look(p.clone(), sub)
            }
            "ChangeZone" if p.peek("AtRandom") == Some("True") && !targets_here => {
                self.lane_effects_random_card_copied(p.clone(), sub)
            }
            "ChooseCard" if p.has("WithTotalPower") && !targets_here => {
                self.lane_effects_keep_within_power(p.clone(), sub)
            }
            "TargetOnly" if p.peek("RememberObjects") == Some("ThisTargetedCard") => {
                self.lane_effects_borrowed_attachment(p.clone(), targets_here, sub, chain)
            }
            "Effect" if targets_here && p.peek("ImprintCards") == Some("Targeted") => {
                self.lane_effects_while_the_monarch(p.clone(), sub, chain)
            }
            _ => None,
        }
    }

    /// "Choose a color. Add an amount of mana of that color equal to your
    /// devotion to that color": one choice, made with the mana.
    fn lane_effects_mana_of_a_chosen_color(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        p.drop_prose();
        p.take("SubAbility");
        if !matches!(p.take("Defined").as_deref(), None | Some("You")) || !p.exhausted() {
            return None;
        }
        let (api, mut mana) = self.named_step(sub)?;
        mana.drop_prose();
        let devotion = mana
            .take("Amount")
            .and_then(|name| self.svars.get(name.trim()).cloned());
        let after = mana.take("SubAbility");
        if api != "Mana"
            || devotion.as_deref() != Some("Count$Devotion.Chosen")
            || !Self::lane_effects_says(mana, &[("Produced", "Chosen")])
        {
            return None;
        }
        self.lane_effects_forgets(after.as_deref(), "ClearChosenColor")?;
        chain.could_add_mana = true;
        Some(vec![
            "Effect::AddMana { source: ManaSource::Choice(&[ManaColor::White, ManaColor::Blue, \
             ManaColor::Black, ManaColor::Red, ManaColor::Green]), amount: Amount::DevotionToManaColor, \
             distribution: ManaDistribution::OneColor, restriction: None }"
                .to_string(),
        ])
    }

    /// "Whenever you tap an untapped creature an opponent controls."
    pub(super) fn lane_effects_player_taps(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<String> {
        let who = match p.take("ValidPlayer").as_deref() {
            Some("You") => "PlayerRel::You",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some("Player") => "PlayerRel::EachPlayer",
            other => return self.deny(format!("something tapped by `{other:?}`")),
        };
        let expr = self.filter_expr(valid)?;
        let filter = self.body.filter_static("TRIGGER", &expr);
        Some(format!("Trigger::Taps {{ who: {who}, filter: &{filter} }}"))
    }

    /// "Each player chooses any number of creatures they control with total
    /// power N or less, then sacrifices all other creatures they control."
    fn lane_effects_keep_within_power(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
    ) -> Option<Vec<String>> {
        p.drop_prose();
        p.take("SubAbility");
        let at_most: u8 = p.take("WithTotalPower")?.parse().ok()?;
        if !Self::lane_effects_says(p, &[("Defined", "Player"), ("Reveal", "True")]) {
            return None;
        }
        let (api, rest) = self.named_step(sub)?;
        if api != "SacrificeAll"
            || !Self::lane_effects_says(rest, &[("ValidCards", "Creature.!ChosenCard")])
        {
            return None;
        }
        Some(vec![format!(
            "Effect::KeepTotalPowerAndSacrificeRest {{ filter: &Filter::CREATURE, \
             at_most: {at_most} }}"
        )])
    }

    /// "Prevent all combat damage that would be dealt this turn. You may look
    /// at each face-down creature that's attacking or blocking."
    fn lane_effects_fog_and_look(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
    ) -> Option<Vec<String>> {
        p.drop_prose();
        p.take("SubAbility");
        if !p.exhausted() {
            return None;
        }
        let (api, mut again) = self.named_step(sub)?;
        let pass = again.take("RepeatSubAbility");
        let after = again.take("SubAbility");
        if api != "Repeat"
            || !Self::lane_effects_says(
                again,
                &[("RepeatDefined", "Remembered"), ("RepeatPresent", "Card")],
            )
        {
            return None;
        }
        self.lane_effects_forgets(after.as_deref(), "ClearRemembered")?;
        let (api, mut fresh) = self.named_step(pass.as_deref())?;
        let choose = fresh.take("SubAbility");
        if api != "Cleanup" || !Self::lane_effects_says(fresh, &[("ClearRemembered", "True")]) {
            return None;
        }
        let (api, mut choose) = self.named_step(choose.as_deref())?;
        let among = choose.take("Choices")?;
        let look = choose.take("SubAbility");
        if api != "ChooseCard"
            || !among.split(',').all(|kind| kind.contains("faceDown"))
            || !Self::lane_effects_says(choose, &[("RememberChosen", "True")])
        {
            return None;
        }
        let (api, look) = self.named_step(look.as_deref())?;
        if api != "LookAt" || !Self::lane_effects_says(look, &[("Defined", "Remembered")]) {
            return None;
        }
        let expr = self.filter_expr(&among)?;
        let filter = self.body.filter_static("LOOK", &expr);
        Some(vec![
            "Effect::PreventAllCombatDamageThisTurn".to_string(),
            format!(
                "Effect::ForEachMatching {{ filter: &{filter}, effects: &[Effect::AddTempModifier {{ \
                 target: TargetSpec::EventObject, modifier: Modifier::MayLookAtFaceDown, \
                 duration: Duration::Indefinitely }}] }}"
            ),
        ])
    }

    /// What "you may look at face-down creatures you don't control any time"
    /// is said of, where the line says nothing more.
    pub(super) fn lane_effects_face_down_filter(&mut self, p: &mut Params) -> Option<String> {
        p.drop_prose();
        let of = p.take("Affected")?;
        if p.take("MayLookAt").as_deref() != Some("You")
            || !matches!(
                p.take("AffectedZone").as_deref(),
                None | Some("Battlefield")
            )
            || !matches!(p.take("EffectZone").as_deref(), None | Some("Battlefield"))
            || !of.split(',').all(|kind| kind.contains("faceDown"))
            || !p.exhausted()
        {
            return None;
        }
        let expr = self.filter_expr(&of)?;
        Some(self.body.filter_static("LOOK", &expr))
    }

    /// "You may look at (the top card of your library and at) face-down
    /// creatures you don't control any time."
    pub(super) fn lane_effects_face_down_shown(&mut self, mut p: Params) -> Option<()> {
        let of = p.peek("Affected").unwrap_or_default().to_string();
        let mut top = false;
        if p.peek("AffectedZone") == Some("Library,Battlefield") {
            let (first, rest) = of.split_once(',')?;
            if first != "Card.TopLibrary+YouCtrl" {
                return self.deny(format!("looking at `{of}`"));
            }
            top = true;
            p.take("AffectedZone");
            for (key, value) in &mut p.entries {
                if key == "Affected" {
                    *value = rest.to_string();
                }
            }
        }
        let Some(filter) = self.lane_effects_face_down_filter(&mut p) else {
            return self.deny(format!("looking at `{of}`"));
        };
        if top {
            self.body.abilities.push(
                "static_ability!(Filter::Any, Modifier::MayLookAtTopOfLibrary { \
                 who: PlayerRel::You })"
                    .to_string(),
            );
        }
        self.body.abilities.push(format!(
            "static_ability!({filter}, Modifier::MayLookAtFaceDown)"
        ));
        Some(())
    }

    /// "Whenever you play a land from exile", "… a legendary land": a land
    /// told by where it was played from or by what it is.
    pub(super) fn lane_effects_land_played(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<String> {
        let kinds: Vec<&str> = valid.strip_prefix("Land")?.split(['.', '+']).collect();
        let (whose, kinds): (Vec<&str>, Vec<&str>) = kinds
            .into_iter()
            .filter(|kind| !kind.is_empty())
            .partition(|kind| matches!(*kind, "YouCtrl" | "OppCtrl"));
        let who = match whose.as_slice() {
            [] => "PlayerRel::EachPlayer",
            ["YouCtrl"] => "PlayerRel::You",
            ["OppCtrl"] => "PlayerRel::EachOpponent",
            _ => return None,
        };
        if valid.contains(',') || (p.peek("Origin").is_none() && kinds.is_empty()) {
            return None;
        }
        if kinds == ["Other"] {
            return None;
        }
        if let Some(by) = p.peek("ValidActivatingPlayer")
            && (by != "You" || who != "PlayerRel::You")
        {
            return None;
        }
        let mut from = Vec::new();
        for zone in p.peek("Origin").unwrap_or_default().split(',') {
            match zone.trim() {
                // No card is ever anted here (CR 407.1).
                "" | "Ante" => {}
                "Exile" => from.push("ZoneRef::Exile"),
                "Graveyard" => from.push("ZoneRef::Graveyard"),
                "Library" => from.push("ZoneRef::Library"),
                "Hand" => from.push("ZoneRef::Hand"),
                "Command" => from.push("ZoneRef::Command"),
                _ => return None,
            }
        }
        let filter = if kinds.is_empty() {
            "&Filter::LAND".to_string()
        } else {
            let expr = self.filter_expr(&format!("Land.{}", kinds.join("+")))?;
            format!("&{}", self.body.filter_static("TRIGGER", &expr))
        };
        p.take("Origin");
        p.take("ValidActivatingPlayer");
        Some(format!(
            "Trigger::PlaysLandFrom {{ who: {who}, from: &[{}], filter: {filter} }}",
            from.join(", ")
        ))
    }

    /// "Exile a permanent card from your graveyard at random, then create a
    /// (tapped) token that's a copy of that card."
    fn lane_effects_random_card_copied(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
    ) -> Option<Vec<String>> {
        p.drop_prose();
        let valid = p.take("ChangeType")?;
        let mine = valid.strip_suffix("YouOwn")?.trim_end_matches(['+', '.']);
        p.take("ForgetOtherRemembered");
        p.take("SubAbility");
        if !Self::lane_effects_says(
            p,
            &[
                ("Origin", "Graveyard"),
                ("Destination", "Exile"),
                ("AtRandom", "True"),
                ("ChangeNum", "1"),
                ("RememberChanged", "True"),
                ("Hidden", "True"),
            ],
        ) {
            return None;
        }
        let (api, mut copy) = self.named_step(sub)?;
        let tapped = match copy.take("TokenTapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        copy.drop_prose();
        if api != "CopyPermanent" || !Self::lane_effects_says(copy, &[("Defined", "Remembered")]) {
            return None;
        }
        let expr = self.filter_expr_in_zone(mine, true)?;
        let filter = self.body.filter_static("AT_RANDOM", &expr);
        Some(vec![format!(
            "Effect::ChooseCardConstrained {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Graveyard(PlayerRel::You), filter: &{filter}, min: 1, \
             max: Amount::Fixed(1), at_random: true, distinct_names: false, reveal_chosen: false, \
             movement: ChooseMove::Exile, then: &[Effect::CreateTokenCopy {{ \
             target: TargetSpec::EventObject, controller: PlayerRel::You, amount: Amount::Fixed(1), \
             mods: &[], tapped: {tapped}, attacking: false, haste_until_eot: false, \
             cleanup: CopyCleanup::None }}] }}"
        )])
    }

    /// Only these parameters, with these values, and nothing else.
    fn lane_effects_says(mut line: Params, says: &[(&str, &str)]) -> bool {
        line.take("TgtPrompt");
        says.iter()
            .all(|(key, value)| line.take(key).as_deref() == Some(*value))
            && line.exhausted()
    }

    /// The next step, when it is of this kind and says exactly this; what
    /// comes after it.
    fn lane_effects_next_step(
        &self,
        name: Option<&str>,
        expected: &str,
        says: &[(&str, &str)],
    ) -> Option<Option<String>> {
        let (api, mut line) = self.named_step(name)?;
        let after = line.take("SubAbility");
        (api == expected && Self::lane_effects_says(line, says)).then_some(after)
    }

    /// The end of a chain: nothing, or the line that forgets.
    fn lane_effects_forgets(&self, name: Option<&str>, what: &str) -> Option<()> {
        match name {
            None => Some(()),
            Some(_) => self
                .lane_effects_next_step(name, "Cleanup", &[(what, "True")])?
                .is_none()
                .then_some(()),
        }
    }

    /// A clash with a player the card names, or about whom it goes on; one
    /// that says "target"; and *Whirlpool Whelm*'s "instead". Every other
    /// clash is `clash_effect`'s.
    fn lane_effects_clash(
        &mut self,
        mut p: Params,
        targets_here: bool,
        sub: Option<&str>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        p.take("TgtPrompt");
        let (win, loss) = (p.take("WinSubAbility"), p.take("OtherwiseSubAbility"));
        let (with, remembers) = (p.take("Defined"), p.take("RememberClasher"));
        if !p.exhausted() {
            return None;
        }
        let names = [win.as_deref(), loss.as_deref()];
        let clash = |who: &str, [on_win, on_loss]: [String; 2]| {
            format!("Effect::Clash{who} on_win: &[{on_win}], on_loss: &[{on_loss}] }}")
        };
        let mut read = |tx: &mut Self| {
            names
                .map(|name| match name {
                    None => Some(String::new()),
                    Some(name) => tx
                        .parse_branch_svar_with_prior(
                            name,
                            chain.target.as_deref(),
                            targets_here || !chain.effects.is_empty(),
                        )
                        .map(|effects| effects.join(", ")),
                })
                .into_iter()
                .collect::<Option<Vec<_>>>()?
                .try_into()
                .ok()
        };
        match (with.as_deref(), remembers.as_deref()) {
            (Some("TriggeredDefendingPlayer"), None)
                if !targets_here
                    && sub.is_none()
                    && self.trigger_mode.as_deref() == Some("Attacks") =>
            {
                Some(vec![clash(
                    "With { who: PlayerRel::DefendingPlayer,",
                    read(self)?,
                )])
            }
            (None, Some("True")) if !targets_here => {
                self.lane_effects_forgets(sub, "ClearRemembered")?;
                let mut said = [String::new(), String::new()];
                for (name, said) in names.into_iter().zip(&mut said) {
                    if name.is_some() {
                        *said = self.lane_effects_about_the_clasher(name)?;
                    }
                }
                Some(vec![
                    "Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }".to_string(),
                    clash("With { who: PlayerRel::Chosen,", said),
                ])
            }
            (None, None) if targets_here && chain.effects.is_empty() => match (sub, loss.is_some())
            {
                (None, _) => Some(vec![clash(" {", read(self)?)]),
                (Some(_), false) => self.lane_effects_on_top_instead(win.as_deref(), sub, chain),
                (Some(_), true) => None,
            },
            _ => None,
        }
    }

    /// What follows a clash about "that player", the opponent clashed with.
    fn lane_effects_about_the_clasher(&mut self, name: Option<&str>) -> Option<String> {
        let (api, line) = self.named_step(name)?;
        match api.as_str() {
            "GainControl" => {
                let who = match line.peek("NewController")? {
                    "You" => "You",
                    "Remembered" => "Chosen",
                    _ => return None,
                };
                let to = line.peek("NewController")?.to_string();
                Self::lane_effects_says(line, &[("Defined", "Enchanted"), ("NewController", &to)])
                    .then(|| {
                        format!(
                            "Effect::AttachedGainControlBy {{ new_controller: PlayerRel::{who} }}"
                        )
                    })
            }
            "Effect" => self.lane_effects_stays_tapped(line, "Remembered"),
            _ => None,
        }
    }

    /// "Creatures and lands target opponent controls don't untap during their
    /// next untap step." Creatures alone are `wave28c_effect_misstep_dont_untap`'s.
    fn lane_effects_kinds_stay_tapped(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if !matches!(
            chain.target.as_deref(),
            Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
        ) {
            return None;
        }
        self.lane_effects_forgets(sub, "ClearRemembered")?;
        p.take("IsCurse");
        let effect = self.lane_effects_stays_tapped(p, "Targeted")?;
        (!effect.contains("&Filter::YOUR_CREATURE ")).then(|| vec![effect])
    }

    /// The rule that what a player controls does not untap in their next untap
    /// step, for the player the script calls `whom`.
    fn lane_effects_stays_tapped(&mut self, mut p: Params, whom: &str) -> Option<String> {
        let (rule, end) = (p.take("StaticAbilities")?, p.take("Triggers")?);
        if !Self::lane_effects_says(p, &[("Duration", "Permanent"), ("RememberObjects", whom)]) {
            return None;
        }
        let (mode, mut end) = self.named_step(Some(&end))?;
        let ends = end.take("Execute")?;
        if mode != "Phase"
            || !self.exiles_itself(ends.trim())
            || !Self::lane_effects_says(
                end,
                &[
                    ("Phase", "Untap"),
                    ("ValidPlayer", "Player.IsRemembered"),
                    ("TriggerZones", "Command"),
                    ("Static", "True"),
                ],
            )
        {
            return None;
        }
        let (mode, mut rule) = self.named_step(Some(&rule))?;
        let affected = rule.take("Affected")?;
        if mode != "Continuous"
            || !Self::lane_effects_says(
                rule,
                &[
                    ("AffectedZone", "Battlefield"),
                    (
                        "AddHiddenKeyword",
                        "This card doesn't untap during your next untap step.",
                    ),
                ],
            )
        {
            return None;
        }
        let kinds = affected
            .split(',')
            .map(|kind| {
                let kind = kind.trim().strip_suffix(".RememberedPlayerCtrl")?;
                kind.chars()
                    .all(char::is_alphabetic)
                    .then(|| format!("{kind}.YouCtrl"))
            })
            .collect::<Option<Vec<_>>>()?;
        let filter = self.filter_expr(&kinds.join(","))?;
        let filter = if filter.starts_with("Filter::YOUR_") {
            filter
        } else {
            self.body.filter_static("STAYS_TAPPED", &filter)
        };
        Some(format!(
            "Effect::DontUntapNextUntap {{ who: PlayerRel::Chosen, filter: &{filter} }}"
        ))
    }

    /// "Clash with an opponent, then return target creature to its owner's
    /// hand. If you win, you may put that creature on top of its owner's
    /// library instead." Once it is on top, there is nothing left to return.
    fn lane_effects_on_top_instead(
        &self,
        win: Option<&str>,
        sub: Option<&str>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        let target = chain
            .target
            .as_deref()
            .filter(|target| target.starts_with("TargetSpec::Object("))?;
        let (api, on_top) = self.named_step(win)?;
        if api != "ChangeZone"
            || !Self::lane_effects_says(
                on_top,
                &[
                    ("DefinedPlayer", "TargetedController"),
                    ("Origin", "Battlefield"),
                    ("Destination", "Library"),
                    ("LibraryPosition", "0"),
                    ("RememberChanged", "True"),
                    ("ChangeType", "Card.targetedBy"),
                    ("Hidden", "True"),
                    ("Chooser", "You"),
                ],
            )
        {
            return None;
        }
        let (api, mut declined) = self.named_step(sub)?;
        let count = declined.take("ConditionCheckSVar")?;
        let after = declined.take("SubAbility");
        if api != "ChangeZone"
            || self.svars.get(count.trim())?.trim() != "Remembered$Amount"
            || !Self::lane_effects_says(
                declined,
                &[
                    ("Defined", "Targeted"),
                    ("Origin", "Battlefield"),
                    ("Destination", "Hand"),
                    ("ConditionSVarCompare", "EQ0"),
                ],
            )
        {
            return None;
        }
        self.lane_effects_forgets(after.as_deref(), "ClearRemembered")?;
        Some(vec![
            "Effect::Clash { on_win: &[Effect::MayDo { effects: \
             &[Effect::PutTargetOnTopOfLibrary] }], on_loss: &[] }"
                .to_string(),
            format!("Effect::bounce({target})"),
        ])
    }

    /// "…, then clash with an opponent. If you win, repeat this process": the
    /// script keeps who won in a number of its own.
    pub(super) fn lane_effects_until_a_clash_is_lost(
        &mut self,
        body: &str,
        won: Option<&str>,
        compare: Option<&str>,
        pass: &mut Chain,
    ) -> Option<String> {
        let won = won?.trim();
        if compare != Some("GT0") || self.svars.get(won)?.trim() != "Number$0" {
            return None;
        }
        let mut steps = Vec::new();
        let mut line = body.to_string();
        let mut clash = loop {
            let (api, step) = Params::parse(&line)?;
            let Some(next) = step.peek("SubAbility").map(str::to_string) else {
                break (api == "Clash").then_some(step)?;
            };
            steps.push(line.replace(&format!(" | SubAbility$ {next}"), ""));
            if steps.len() > 8 {
                return None;
            }
            line = self.svars.get(next.trim())?.clone();
        };
        let (win, loss) = (
            clash.take("WinSubAbility"),
            clash.take("OtherwiseSubAbility"),
        );
        clash.drop_prose();
        if !clash.exhausted() {
            return None;
        }
        for (name, value) in [(win, "1"), (loss, "0")] {
            self.lane_effects_next_step(
                name.as_deref(),
                "StoreSVar",
                &[("SVar", won), ("Type", "Number"), ("Expression", value)],
            )?
            .is_none()
            .then_some(())?;
        }
        for step in steps {
            self.chain(&step, pass)?;
        }
        pass.effects
            .push("Effect::Clash { on_win: &[], on_loss: &[] }".to_string());
        Some("Condition::AmountAtLeast(Amount::ThisWay(ThisWay::ClashesWon), 1)".to_string())
    }

    /// "You and target opponent each gain control of all creatures the other
    /// controls until end of turn. Untap those creatures. Those creatures gain
    /// haste until end of turn."
    fn lane_effects_trade_all(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if !chain.effects.is_empty() || chain.target.as_deref() != Some("TargetSpec::AnyOpponent") {
            return None;
        }
        let kind = p
            .take("AllValid")?
            .strip_suffix(".TargetedPlayerCtrl")?
            .to_string();
        if !Self::lane_effects_says(
            p,
            &[
                ("NewController", "You"),
                ("LoseControl", "EOT"),
                ("RememberControlled", "True"),
            ],
        ) {
            return None;
        }
        let back = format!("{kind}.!IsRemembered+YouCtrl");
        let next = self.lane_effects_next_step(
            sub,
            "GainControl",
            &[
                ("AllValid", back.as_str()),
                ("NewController", "Targeted"),
                ("LoseControl", "EOT"),
                ("RememberControlled", "True"),
            ],
        )?;
        let those = format!("{kind}.IsRemembered");
        let next = self.lane_effects_next_step(
            next.as_deref(),
            "UntapAll",
            &[("ValidCards", those.as_str())],
        )?;
        let next = self.lane_effects_next_step(
            next.as_deref(),
            "PumpAll",
            &[("ValidCards", those.as_str()), ("KW", "Haste")],
        )?;
        self.lane_effects_forgets(next.as_deref(), "ClearRemembered")?;
        let filter = self.filter_expr(&kind)?;
        let traded = self.body.filter_static("TRADED", &filter);
        Some(vec![format!(
            "Effect::TradeAll(&TradedPermanents {{ with: PlayerRel::Chosen, filter: &{traded}, \
             duration: Duration::UntilEndOfTurn, untap: true, haste_until_eot: true }})"
        )])
    }

    /// "Exchange control of this and that spell. If you do, you may choose
    /// new targets for the spell."
    fn lane_effects_exchange_with_spell(
        &self,
        p: Params,
        sub: Option<&str>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || chain.target.is_some()
            || self.trigger_mode.as_deref() != Some("SpellCast")
            || !Self::lane_effects_says(
                p,
                &[
                    ("Defined", "TriggeredSpellAbility"),
                    ("Mode", "Exchange"),
                    ("Remember", "True"),
                ],
            )
        {
            return None;
        }
        let next = self.lane_effects_next_step(
            sub,
            "ChangeTargets",
            &[
                ("Defined", "TriggeredSpellAbility"),
                ("Optional", "True"),
                ("ConditionDefined", "Remembered"),
                ("ConditionPresent", "Card"),
                ("ConditionCompare", "GE2"),
            ],
        )?;
        self.lane_effects_forgets(next.as_deref(), "ClearRemembered")?;
        Some(vec![
            "Effect::ExchangeControlWithSpell { spell: TargetSpec::EventObject }".to_string(),
            "Effect::IfCondition { condition: Condition::AmountCompare { \
             left: &Amount::ThisWay(ThisWay::ControlChanged), op: AmountCmp::AtLeast, \
             right: &Amount::Fixed(1) }, then: &[Effect::ChooseNewTargetsOfEvent], \
             otherwise: &[] }"
                .to_string(),
        ])
    }

    /// "Put that card onto the battlefield under your control …. Sacrifice
    /// the creature when you lose control of this": the script says "when
    /// this leaves the battlefield" and "when its controller changes" as two
    /// triggers, and losing control of it is both.
    fn lane_effects_back_until_this_is_lost(
        &self,
        p: Params,
        sub: Option<&str>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || !chain.effects.is_empty()
            || !Self::lane_effects_says(
                p,
                &[
                    ("Defined", "DelayTriggerRememberedLKI"),
                    ("Origin", "Graveyard"),
                    ("Destination", "Battlefield"),
                    ("GainControl", "True"),
                    ("RememberChanged", "True"),
                ],
            )
        {
            return None;
        }
        let (api, mut left) = self.named_step(sub)?;
        let (then, second) = (left.take("Execute")?, left.take("SubAbility"));
        let (other_api, mut lost) = self.named_step(second.as_deref())?;
        let after = lost.take("SubAbility");
        if api != "DelayedTrigger"
            || other_api != "DelayedTrigger"
            || lost.take("Execute").as_deref() != Some(then.as_str())
            || !Self::lane_effects_says(
                left,
                &[
                    ("Mode", "ChangesZone"),
                    ("Origin", "Battlefield"),
                    ("Destination", "Any"),
                    ("ValidCard", "Card.StrictlySelf"),
                    ("RememberObjects", "RememberedLKI"),
                ],
            )
            || !Self::lane_effects_says(
                lost,
                &[
                    ("Mode", "ChangesController"),
                    ("ValidCard", "Card.StrictlySelf"),
                    ("ValidOriginalController", "You"),
                    ("RememberObjects", "RememberedLKI"),
                ],
            )
        {
            return None;
        }
        self.lane_effects_forgets(after.as_deref(), "ClearRemembered")?;
        let done = self.lane_effects_next_step(
            Some(&then),
            "SacrificeAll",
            &[
                ("Defined", "DelayTriggerRememberedLKI"),
                ("Controller", "You"),
            ],
        )?;
        self.lane_effects_forgets(done.as_deref(), "ClearTriggered")?;
        Some(vec![
            "Effect::GraveyardToBattlefield { target: TargetSpec::EventObject, \
             owner_control: false, counters: None }"
                .to_string(),
            "Effect::CreateDelayedObserver { watch: TargetSpec::ThisObject, \
             when: DelayedObservation::YouLoseControl, about: TargetSpec::EventObject, \
             effects: &[Effect::SacrificeEvent] }"
                .to_string(),
        ])
    }

    /// "Choose target creature you control and target Equipment. Gain control
    /// of that Equipment until end of turn. Attach it to the chosen creature.
    /// When you lose control of that Equipment this turn, if it's attached to
    /// a creature you control, unattach it."
    fn lane_effects_borrowed_attachment(
        &mut self,
        p: Params,
        targets_here: bool,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if !targets_here
            || !chain.effects.is_empty()
            || !chain
                .target
                .as_deref()
                .is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || chain.target_exact.is_some()
            || chain.target_up_to.is_some()
            || chain.target_is_x
            || chain.target_up_to_x
            || !Self::lane_effects_says(p, &[("RememberObjects", "ThisTargetedCard")])
        {
            return None;
        }
        let (api, mut gain) = self.named_step(sub)?;
        let (valid, next) = (gain.take("ValidTgts")?, gain.take("SubAbility"));
        if api != "GainControl" || !Self::lane_effects_says(gain, &[("LoseControl", "EOT")]) {
            return None;
        }
        let next = self.lane_effects_next_step(
            next.as_deref(),
            "Attach",
            &[("Object", "ParentTarget"), ("Defined", "Remembered")],
        )?;
        let (api, mut lost) = self.named_step(next.as_deref())?;
        let (then, host, after) = (
            lost.take("Execute")?,
            lost.take("IsPresent")?,
            lost.take("SubAbility"),
        );
        if api != "DelayedTrigger"
            || !Self::lane_effects_says(
                lost,
                &[
                    ("Mode", "ChangesController"),
                    ("ValidCard", "Card.IsTriggerRemembered"),
                    ("ValidOriginalController", "You"),
                    ("RememberObjects", "ParentTarget"),
                    ("ThisTurn", "True"),
                ],
            )
        {
            return None;
        }
        self.lane_effects_forgets(after.as_deref(), "ClearRemembered")?;
        if self
            .lane_effects_next_step(
                Some(&then),
                "Unattach",
                &[("Defined", "DelayTriggerRememberedLKI")],
            )?
            .is_some()
        {
            return None;
        }
        let host = self.filter_expr(host.strip_prefix("Card.IsTriggerRemembered+AttachedTo ")?)?;
        let host = self.body.filter_static("HOST", &host);
        let worn = self
            .body
            .filter_static("WORN", &format!("Filter::AttachedTo(&{host})"));
        let lent = self.filter_expr(&valid)?;
        let lent = self.body.filter_static("LENT", &lent);
        chain.second_target = Some(format!("TargetSpec::Object(&{lent})"));
        Some(vec![
            format!(
                "Effect::WithSecondTarget(&[Effect::GainControlEx {{ \
                 target: TargetSpec::Object(&{lent}), to: PlayerRel::You, \
                 duration: Duration::UntilEndOfTurn, untap: false, haste_until_eot: false }}])"
            ),
            "Effect::AttachSlot { object: TargetSlot::Second, to: TargetSlot::First, \
             optional: false }"
                .to_string(),
            format!(
                "Effect::WithSecondTarget(&[Effect::RegisterDelayedTrigger {{ \
                 when: DelayedTriggerWhen::OnObservation {{ watch: TriggerRemember::FirstTarget, \
                 observation: DelayedObservation::YouLoseControl, this_turn_only: true }}, \
                 condition: Some(&Condition::ObjectMatches {{ what: &TargetSpec::EventObject, \
                 filter: &{worn} }}), targets: None, remember: TriggerRemember::FirstTarget, \
                 effects: &[Effect::Unattach {{ target: TargetSpec::EventObject }}] }}])"
            ),
        ])
    }

    /// "Gain control of target creature that player controls for as long as
    /// they're the monarch", of the player who just became it. If they no
    /// longer are, the effect never begins (CR 611.2b).
    fn lane_effects_while_the_monarch(
        &self,
        mut p: Params,
        sub: Option<&str>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        let target = chain
            .target
            .as_deref()
            .filter(|t| t.starts_with("TargetSpec::Object("))?;
        let (gains, ends) = (p.take("StaticAbilities")?, p.take("Triggers")?);
        if sub.is_some()
            || !chain.effects.is_empty()
            || !Self::lane_effects_says(
                p,
                &[
                    ("ImprintCards", "Targeted"),
                    ("RememberObjects", "TriggeredPlayer"),
                    ("Duration", "Permanent"),
                ],
            )
        {
            return None;
        }
        let (mode, mut gains) = Params::parse(self.svars.get(gains.trim())?)?;
        gains.drop_prose();
        let (ends_mode, mut ends) = Params::parse(self.svars.get(ends.trim())?)?;
        ends.drop_prose();
        let counted = gains.peek("CheckSVar")?.to_string();
        let exile = ends.take("Execute")?;
        let holds = mode == "Continuous"
            && ends_mode == "Always"
            && self.svars.get(counted.trim())?.trim()
                == "PlayerCountRememberedPlayer$HasPropertyisMonarch"
            && Self::lane_effects_says(
                gains,
                &[
                    ("Affected", "Card.IsImprinted"),
                    ("CheckSVar", counted.as_str()),
                    ("SVarCompare", "EQ1"),
                    ("GainControl", "You"),
                ],
            )
            && Self::lane_effects_says(
                ends,
                &[
                    ("Static", "True"),
                    ("CheckSVar", counted.as_str()),
                    ("SVarCompare", "EQ0"),
                ],
            )
            && self
                .lane_effects_next_step(
                    Some(&exile),
                    "ChangeZone",
                    &[
                        ("Defined", "Self"),
                        ("Origin", "Command"),
                        ("Destination", "Exile"),
                    ],
                )?
                .is_none();
        holds.then(|| {
            vec![format!(
                "Effect::IfCondition {{ condition: Condition::IsMonarch(PlayerRel::EventPlayer), \
                 then: &[Effect::GainControlEx {{ target: {target}, to: PlayerRel::You, \
                 duration: Duration::UntilTheMonarchChanges, untap: false, \
                 haste_until_eot: false }}], otherwise: &[] }}"
            )]
        })
    }

    /// "The player who has the most … gains control of [this]".
    pub(super) fn lane_effects_the_most_gains_control(
        &mut self,
        p: &mut Params,
    ) -> Option<Vec<String>> {
        if self.on_a_spell || p.peek("Defined") != Some("Self") {
            return None;
        }
        let mut line = p.clone();
        line.take("Defined");
        let who = line.take("NewController")?;
        if !who.starts_with("Player.withMost") || !line.exhausted() {
            return None;
        }
        let of = self.lane_effects_most_of(&who)?;
        *p = line;
        Some(vec![format!(
            "Effect::ChangeController {{ new_controller: PlayerRel::HasTheMost({of}) }}"
        )])
    }

    /// "At the beginning of that combat, …" and "Only [some creatures] can
    /// attack during that combat phase".
    fn lane_effects_that_combat(&mut self, p: &mut Params) -> Option<String> {
        let Some(trigger) = p.take("ExtraPhaseDelayedTrigger") else {
            return Some("Plain".to_string());
        };
        let body = p.take("ExtraPhaseDelayedTriggerExecute")?;
        let body = self.svars.get(body.trim())?.clone();
        let (mode, mut trigger) = Params::parse(self.svars.get(trigger.trim())?)?;
        trigger.drop_prose();
        let limits = trigger.take("Static").as_deref() == Some("True");
        // That combat is in the turn it was added to, which is the turn of
        // the player whose main phase it was.
        if mode != "Phase"
            || trigger.take("Phase").as_deref() != Some("BeginCombat")
            || !matches!(trigger.take("ValidPlayer").as_deref(), None | Some("You"))
            || !trigger.exhausted()
        {
            return None;
        }
        if !limits {
            let (effects, targets) = self.parse_delayed_body_str(&body, None, false)?;
            return targets.is_none().then(|| format!("Begins(&[{effects}])"));
        }
        let (api, mut effect) = Params::parse(&body)?;
        effect.drop_prose();
        let rule = effect.take("StaticAbilities")?;
        if api != "Effect"
            || effect.take("Duration").as_deref() != Some("UntilEndOfCombat")
            || !effect.exhausted()
        {
            return None;
        }
        let (mode, mut rule) = Params::parse(self.svars.get(rule.trim())?)?;
        rule.drop_prose();
        let barred = rule.take("ValidCard")?;
        if mode != "CantAttack" || !rule.exhausted() {
            return None;
        }
        if barred == "Creature.nonChosenCard" {
            return std::mem::take(&mut self.chosen_are_the_targets)
                .then(|| "OnlyTargets".to_string());
        }
        // The script says who may not, the card says who may.
        let barred = self.filter_expr(&barred)?;
        let allowed = self
            .body
            .filter_static("ATTACKERS", &format!("Filter::Not(&{barred})"));
        Some(format!("OnlyMatching(&{allowed})"))
    }

    /// "Choose odd or even. [Do something to] each … with mana value of the
    /// chosen quality" (*Extinction Event*, CR 608.2d): a choice between the
    /// two sentences the next line can mean.
    fn lane_effects_odd_or_even(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        p.take("AILogic");
        if target.is_some() || !matches!(p.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        let body = self.svars.get(sub.take()?.trim())?.clone();
        if !body.contains(CHOSEN_PARITY) {
            return None;
        }
        let mut after = None;
        let mut choices = Vec::new();
        for parity in ["cmcOdd", "cmcEven"] {
            let (api, mut line) = Params::parse(&body.replace(CHOSEN_PARITY, parity))?;
            line.drop_prose();
            if !matches!(api.as_str(), "DestroyAll" | "ChangeZoneAll") {
                return None;
            }
            after = line.take("SubAbility");
            let flags = LineFlags {
                targets_here: false,
                targets_a_player: false,
                single_target: false,
                prior_target_used: false,
            };
            let mut effects = self.effect_of_with_prior(&api, &mut line, None, flags)?;
            if !line.exhausted() || effects.len() != 1 {
                return None;
            }
            choices.append(&mut effects);
        }
        // The quality is remembered by nothing after the sentence it is in.
        if after
            .as_deref()
            .and_then(|name| self.svars.get(name.trim()))
            .is_some_and(|line| line.contains(CHOSEN_PARITY))
        {
            return None;
        }
        *sub = after;
        Some(vec![format!(
            "Effect::ChooseOne {{ choices: &[{}] }}",
            choices.join(", ")
        )])
    }

    /// "Surveil N. If you put a [filter] card into your graveyard this way,
    /// put that card into your hand" (CR 701.25).
    fn lane_effects_surveil_then_hand(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        p.take("RememberMoved");
        if !matches!(p.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        // One card at most: "a card … that card" of two would be a choice.
        if !matches!(p.take("Amount").as_deref(), None | Some("1")) {
            return None;
        }
        let (api, mut line) = Params::parse(self.svars.get(sub.take()?.trim())?)?;
        line.drop_prose();
        if api != "ChangeZoneAll"
            || line.take("Origin").as_deref() != Some("Graveyard")
            || line.take("Destination").as_deref() != Some("Hand")
        {
            return None;
        }
        let which = line.take("ChangeType")?;
        let which = without_atom(&which, "IsRemembered")?;
        let which = self.filter_expr_in_zone(&which, true)?;
        let cleanup = line.take("SubAbility");
        if !line.exhausted() {
            return None;
        }
        if let Some(name) = cleanup {
            self.consume_optional_remember_cleanup(name, sub)?;
        }
        let which = self.body.filter_static(
            "SURVEILLED",
            &format!("Filter::And(&[Filter::IsRemembered, {which}])"),
        );
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::surveil(1)], \
             then: &[Effect::GraveyardAllToHand {{ filter: &{which} }}] }}"
        )])
    }

    /// "Create [an Equipment token]. Attach it to [this permanent]". The
    /// token comes all the same when this permanent has gone.
    fn lane_effects_token_attached_to_self(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        p.take("RememberTokens");
        if self.on_a_spell
            || target.is_some()
            || !matches!(p.take("TokenOwner").as_deref(), None | Some("You"))
            || !matches!(p.take("TokenAmount").as_deref(), None | Some("1"))
        {
            return None;
        }
        let stem = p.take("TokenScript")?;
        let (_, mut line) = Params::parse(self.svars.get(sub.take()?.trim())?)?;
        line.drop_prose();
        if line.take("Object").as_deref() != Some("Remembered")
            || line.take("Defined").as_deref() != Some("Self")
        {
            return None;
        }
        let cleanup = line.take("SubAbility");
        if !line.exhausted() {
            return None;
        }
        if let Some(name) = cleanup {
            self.consume_optional_remember_cleanup(name, sub)?;
        }
        let body = self.tokens?.body_fixed(&stem, self.cats)?;
        Some(vec![format!(
            "Effect::CreateTokenAttached {{ token: &generated_tokens::{}, \
             amount: Amount::Fixed(1), host: AttachHost::Spec(TargetSpec::ThisObject) }}",
            body.constant
        )])
    }

    /// "End the turn" (CR 725.1), "if it's your turn, end the turn", and "the
    /// player whose turn it is may end the turn".
    pub(super) fn lane_effects_end_turn(p: &mut Params, targets_here: bool) -> Option<Vec<String>> {
        if targets_here {
            return None;
        }
        let end = "Effect::EndTheTurn";
        let who = p.take("Defined");
        let optional = p.take("Optional");
        let end = match (who.as_deref(), optional.as_deref()) {
            (None, None) => end.to_string(),
            (Some("ActivePlayer"), Some("True")) => {
                format!("Effect::MayDoFor {{ player: PlayerRel::ActivePlayer, effects: &[{end}] }}")
            }
            _ => return None,
        };
        Some(vec![match p.take("ConditionPlayerTurn").as_deref() {
            None => end,
            Some("True") => format!(
                "Effect::IfCondition {{ condition: Condition::YourTurn, then: &[{end}], otherwise: &[] }}"
            ),
            Some(_) => return None,
        }])
    }

    /// "End the combat phase" (CR 725.2), and "if it's a combat phase, you
    /// may end the combat phase".
    pub(super) fn lane_effects_end_combat_phase(
        p: &mut Params,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if targets_here || p.has("Defined") {
            return None;
        }
        let end = match p.take("Optional").as_deref() {
            None => "Effect::EndCombatPhase".to_string(),
            Some("True") => "Effect::MayDo { effects: &[Effect::EndCombatPhase] }".to_string(),
            Some(_) => return None,
        };
        Some(vec![match p.take("ConditionPhases").as_deref() {
            None => end,
            Some("BeginCombat->EndCombat") => format!(
                "Effect::IfCondition {{ condition: Condition::DuringCombat, then: &[{end}], otherwise: &[] }}"
            ),
            Some(_) => return None,
        }])
    }

    /// "Each player gains control of all [permanents] they own".
    pub(super) fn lane_effects_to_owners(
        &mut self,
        p: &mut Params,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if targets_here || p.take("ChangeController").as_deref() != Some("CardOwner") {
            return None;
        }
        p.take("AILogic");
        let which = p.take("AllValid")?;
        if which == "Creature" {
            return Some(vec!["Effect::AllCreaturesToOwner".to_string()]);
        }
        let filter = self.filter_expr(&which)?;
        let filter = self.body.filter_static("GOING_HOME", &filter);
        Some(vec![format!(
            "Effect::PermanentsToOwners {{ filter: &{filter} }}"
        )])
    }

    /// "Assimilate target creature card from a graveyard" (CR 701.72b). A
    /// permanent on the battlefield changes hands instead (CR 701.72a) and is
    /// not read here.
    pub(super) fn lane_effects_assimilate(
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        let target = target.filter(|spec| {
            targets_here && !p.has("Defined") && spec.starts_with("TargetSpec::CardInGraveyard(")
        })?;
        Some(vec![format!("Effect::Assimilate {{ target: {target} }}")])
    }

    /// "Choose one. If [condition] as you cast this spell, you may choose both
    /// instead": `CharmNum$` as a comparison with the higher count for true
    /// and one for false. The `FaceDef::modes_instead` expression, and that
    /// count.
    ///
    /// Read only beside `MinCharmNum$ 1`, which is what makes the higher
    /// count a "may": without it both modes would be chosen, or none.
    pub(super) fn lane_effects_modes_instead(
        &mut self,
        raw: &str,
        printed: usize,
        p: &mut Params,
    ) -> Option<(String, u8)> {
        if let Some(read) = self.lane_effects_modes_if_kicked(raw, printed, p) {
            return Some(read);
        }
        if p.peek("MinCharmNum") != Some("1") {
            return None;
        }
        let mut raw = raw.trim().to_string();
        if let Some(named) = self.svars.get(raw.as_str()) {
            raw = named.trim().to_string();
        }
        let (condition, higher) = if let Some(rest) = raw.strip_prefix("Count$Compare ") {
            let (count, outcomes) = rest.split_once(' ')?;
            let (cmp, outcomes) = outcomes.split_once('.')?;
            let higher = outcomes.strip_suffix(".1")?;
            (
                self.activation_svar_condition_clause(count, cmp)?,
                higher.to_string(),
            )
        } else {
            let higher = raw.strip_prefix("Count$Delirium.")?.strip_suffix(".1")?;
            (
                "Condition::GraveyardTypesAtLeast(4)".to_string(),
                higher.to_string(),
            )
        };
        let higher: u8 = higher.parse().ok().filter(|&n| n > 1)?;
        // What the header says is the comparison in words.
        if p.peek("AdditionalDescription").is_some_and(|said| {
            let said = said.to_ascii_lowercase();
            let said = said.trim_start_matches(['.', ' ']);
            said.starts_with("if ")
                && (said.contains("you may choose both")
                    || said.contains("you may choose two instead")
                    || said.contains("choose one or more instead"))
        }) {
            p.take("AdditionalDescription");
        }
        Some((
            format!(
                "Some(ModesInstead {{ condition: {condition}, \
                 choose: ModeCount {{ min: 1, max: {higher} }} }})"
            ),
            higher,
        ))
    }

    /// "Choose one. If this spell was kicked, choose any number instead":
    /// `Count$Kicked.<every mode>.1` at most and `Count$Kicked.0.1` at least.
    fn lane_effects_modes_if_kicked(
        &self,
        raw: &str,
        printed: usize,
        p: &mut Params,
    ) -> Option<(String, u8)> {
        let named = |name: &str| self.svars.get(name.trim()).map(|raw| raw.trim());
        let most = named(raw)?
            .strip_prefix("Count$Kicked.")?
            .strip_suffix(".1")?;
        if most.parse() != Ok(printed)
            || named(p.peek("MinCharmNum")?) != Some("Count$Kicked.0.1")
            || !p.peek("AdditionalDescription").is_some_and(|said| {
                said.trim_start_matches(['.', ' '])
                    .starts_with("If this spell was kicked, choose any number instead")
            })
        {
            return None;
        }
        p.take("AdditionalDescription");
        p.take("MinCharmNum");
        Some((
            "Some(ModesInstead { condition: Condition::KickedWith(0), \
             choose: ModeCount { min: 0, max: u8::MAX } })"
                .to_string(),
            most.parse().ok()?,
        ))
    }

    /// "You may reselect which player or permanent \[it\] is attacking" (CR
    /// 508.7). `Optional$` says "you may", which keeping what the creature
    /// attacks answers already.
    pub(super) fn lane_effects_reselect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        let players_only = match p.take("Attacking")?.as_str() {
            "True" => false,
            "Player.OpponentOf CardController" => true,
            _ => return None,
        };
        if !matches!(p.take("Optional").as_deref(), None | Some("True")) {
            return None;
        }
        p.take("AILogic");
        let creatures = if targets_here {
            target.filter(|spec| spec.starts_with("TargetSpec::Object(") && !p.has("Defined"))?;
            "ReselectedAttackers::Targets".to_string()
        } else {
            match p.take("Defined")?.trim() {
                "Self" if !self.on_a_spell => "ReselectedAttackers::This".to_string(),
                defined => {
                    let expr = self.filter_expr(defined.strip_prefix("Valid ")?)?;
                    let filter = self.body.filter_static("RESELECTED", &expr);
                    format!("ReselectedAttackers::All(&{filter})")
                }
            }
        };
        Some(vec![format!(
            "Effect::ReselectAttacked {{ creatures: {creatures}, players_only: {players_only} }}"
        )])
    }

    /// "Airbend [these]" (CR 701.65a): the targets, the permanent the trigger
    /// is about, or everything on the battlefield that matches.
    pub(super) fn lane_effects_airbend(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        let what = if targets_here {
            let spec = target
                .filter(|spec| spec.starts_with("TargetSpec::Object(") && !p.has("Defined"))?;
            format!("MoveSubject::Target({spec})")
        } else {
            let defined = p.take("Defined")?;
            if self.is_event_object_defined(&defined) {
                "MoveSubject::Target(TargetSpec::EventObject)".to_string()
            } else {
                let expr = self.filter_expr(defined.strip_prefix("Valid ")?)?;
                let filter = self.body.filter_static("AIRBENT", &expr);
                format!(
                    "MoveSubject::AllInZone {{ zone: ZoneSel::Battlefield, filter: &{filter} }}"
                )
            }
        };
        Some(vec![format!("Effect::Airbend {{ what: {what} }}")])
    }

    /// "You may have it connive", "it connives" of the permanent the trigger
    /// is about, and "enchanted creature connives" (CR 701.50).
    pub(super) fn lane_effects_connive_named(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if target.is_some() || targets_here || self.on_a_spell {
            return None;
        }
        let named = match p.peek("Defined")? {
            "Enchanted" | "Equipped" => "TargetSpec::Object(&Filter::AttachedToBySource)",
            defined if self.is_event_object_defined(defined) => "TargetSpec::EventObject",
            _ => return None,
        };
        let amount = match p.peek("ConniveNum").map(str::to_string) {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => self.amount_or_count_ext(&raw)?,
        };
        p.take("Defined");
        p.take("ConniveNum");
        Some(vec![format!(
            "Effect::ConniveObject {{ target: {named}, amount: {amount} }}"
        )])
    }

    /// `effect` carried out by `who`, one player. Its amount is worked out
    /// while that player is "you", so only one that says nothing about "you"
    /// will do.
    pub(super) fn lane_effects_as_player(who: &str, amount: &str, effect: &str) -> Option<String> {
        let same_for_all = amount.starts_with("Amount::Fixed(")
            || matches!(
                amount,
                "Amount::X" | "Amount::TargetPower" | "Amount::TargetCmc"
            );
        (same_for_all && Self::is_single_player_rel(who))
            .then(|| format!("Effect::AsPlayer {{ who: {who}, effects: &[{effect}] }}"))
    }

    /// "Each opponent sacrifices a creature with the greatest power among
    /// creatures that player controls" (*Crackling Doom*): the script has
    /// every opponent choose first and all of the chosen sacrificed then,
    /// which is what [`Effect::SacrificeFilter`] does (CR 101.4). Gives the
    /// effects and what the chain goes on with.
    ///
    /// [`Effect::SacrificeFilter`]: baylee_cards_dsl::Effect::SacrificeFilter
    pub(super) fn lane_effects_greatest_power_sacrifice(
        &mut self,
        p: &Params,
        sub: Option<&str>,
    ) -> Option<(Vec<String>, Option<String>)> {
        let mut p = p.clone();
        p.drop_prose();
        let who = match p.take("RepeatPlayers")?.as_str() {
            "Player.Opponent" | "Opponent" => "PlayerRel::EachOpponent",
            "Player" => "PlayerRel::EachPlayer",
            _ => return None,
        };
        let line = |name: &str| {
            let (api, mut line) = Params::parse(self.svars.get(name.trim())?)?;
            line.drop_prose();
            Some((api, line))
        };
        let (api, mut choose) = line(&p.take("RepeatSubAbility")?)?;
        if !p.exhausted()
            || api != "ChooseCard"
            || choose.take("Defined").as_deref() != Some("Player.IsRemembered")
            || choose.take("Choices").as_deref()
                != Some("Creature.greatestPowerControlledByRemembered")
            || choose.take("Mandatory").as_deref() != Some("True")
            || choose.take("RememberChosen").as_deref() != Some("True")
        {
            return None;
        }
        choose.take("Reveal");
        choose.take("AILogic");
        let (api, mut sacrifice) = line(sub?)?;
        if !choose.exhausted()
            || api != "SacrificeAll"
            || sacrifice.take("ValidCards").as_deref() != Some("Card.IsRemembered")
        {
            return None;
        }
        let next = sacrifice.take("SubAbility");
        if !sacrifice.exhausted() {
            return None;
        }
        Some((
            vec![format!(
                "Effect::SacrificeFilter {{ who: {who}, \
                 filter: &Filter::GreatestPowerOfItsController(&Filter::CREATURE) }}"
            )],
            next,
        ))
    }

    /// "Change a target of target spell or ability to this creature"
    /// (*Spellskite*), "if target spell has only one target and that target
    /// is a creature, change that spell's target to another creature"
    /// (*Meddle*) and "you may choose new targets for that spell"
    /// (*Speedball, New Warrior*). `target` is what this line targets.
    pub(super) fn lane_effects_change_one_target(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let mut rest = p.clone();
        let Some(target) = target else {
            let of_the_event = self.trigger_mode.as_deref() == Some("SpellCast")
                && rest.take("Defined").as_deref() == Some("TriggeredSpellAbility")
                && rest.take("Optional").as_deref() == Some("True")
                && rest.exhausted();
            return of_the_event.then(|| {
                *p = rest;
                vec!["Effect::ChooseNewTargetsOfEvent".to_string()]
            });
        };
        // "Target spell with a single target" is `Effect::ChangeTarget`.
        if !target.starts_with("TargetSpec::Spell")
            || p.peek("TargetType")
                .is_some_and(|kind| kind.contains("singleTarget"))
        {
            return None;
        }
        rest.take("TargetType");
        let effect = if rest.take("DefinedMagnet").as_deref() == Some("Self") {
            if self.on_a_spell || rest.take("ChangeSingleTarget").as_deref() != Some("True") {
                return None;
            }
            "Effect::ChangeOneTarget { from: &Filter::Any, to: &Filter::This, sole: false }"
                .to_string()
        } else {
            if rest.take("ConditionTargetsSingleTarget").as_deref() != Some("True")
                || rest.take("TargetRestriction").as_deref() != Some("Creature.Other")
            {
                return None;
            }
            let from = match rest.take("ConditionTargetValidTargeting")?.as_str() {
                "Card.Self" => "Filter::This".to_string(),
                "Creature.inZoneBattlefield" | "Creature.inRealZoneBattlefield" => {
                    CREATURE_THERE.to_string()
                }
                _ => return None,
            };
            format!(
                "Effect::ChangeOneTarget {{ from: &{from}, to: &{CREATURE_THERE}, sole: true }}"
            )
        };
        rest.exhausted().then(|| {
            *p = rest;
            vec![effect]
        })
    }

    /// The prices "any player may" pay beside those `wave18c` reads: life,
    /// where paying does something, cards of any kind discarded and
    /// permanents tapped.
    pub(super) fn lane_effects_any_player_cost(parts: &[String]) -> Option<String> {
        let first = parts.first()?;
        let count = u8::try_from(parts.len()).ok()?;
        if parts.iter().any(|part| part != first) {
            return None;
        }
        let inside = |name: &str| first.strip_prefix(name)?.strip_suffix(')');
        if let Some(life) = inside("PayLife(").and_then(|life| life.parse::<u16>().ok()) {
            return (count == 1).then(|| format!("AnyPlayerCost::PayLife({life})"));
        }
        if first == "Discard(&Filter::Any)" {
            return Some(format!("AnyPlayerCost::Discard({count})"));
        }
        let filter = inside("TapOther(")?;
        Some(format!(
            "AnyPlayerCost::Tap {{ filter: {filter}, count: {count} }}"
        ))
    }

    /// "Any opponent may \[pay\]. If a player does, …" (*Vexing Devil*): what
    /// any player may do, offered to the opponents.
    pub(super) fn lane_effects_any_opponent_unless(
        &mut self,
        raw_cost: &str,
        list: &str,
        switched: bool,
    ) -> Option<String> {
        let read = self.wave18c_any_player_unless(raw_cost, list, switched)?;
        let (cost, rest) = read
            .strip_prefix("Effect::AnyPlayerMayPayCost { cost: ")?
            .split_once(", on_payment: ")?;
        Some(format!(
            "Effect::AnyPlayerMayPayCost {{ cost: AnyPlayerCost::OfOpponents(&{cost}), on_payment: {rest}"
        ))
    }

    /// Whether this line's target, after another one, is chosen only if the
    /// spell's one kicker (CR 702.33g) or its optional cost was paid, in the
    /// words that say no more than that. Takes the count it says it in.
    ///
    /// Gives the constraint of "another target" with it, or none. It is asked
    /// of every target together: whether there is another one decides whether
    /// the cost is offered at all.
    #[allow(clippy::option_option)] // No such target, or one with or without the constraint.
    pub(super) fn lane_effects_target_if_paid(
        &self,
        p: &mut Params,
        chain: &Chain,
    ) -> Option<Option<&'static str>> {
        if !self.on_a_spell || chain.target.is_none() || p.has("DividedAsYouChoose") {
            return None;
        }
        let kicked = self.has_single_kicker && p.peek("Condition") == Some("Kicked");
        let optional = !self.has_single_kicker
            && self.body.optional_cost.is_some()
            && p.peek("Condition") == Some("OptionalCost")
            && p.peek("ConditionOptionalPaid") == Some("True");
        if !kicked && !optional {
            return None;
        }
        match (p.peek("TargetMin"), p.peek("TargetMax")) {
            (None, None) => {}
            (Some(min), Some(max))
                if kicked && min == max && self.kicked_pair(min) == Some((1, 0)) => {}
            _ => return None,
        }
        p.take("TargetMin");
        p.take("TargetMax");
        let another = p.peek("TargetUnique") == Some("True");
        if another {
            p.take("TargetUnique");
        }
        Some(another.then_some("TargetConstraint::DistinctFromPriorTargetGroups"))
    }

    /// What happens later to several targets happens to all of them in one
    /// delayed trigger, not in one for each with a chance to respond between
    /// them (CR 603.7a).
    pub(super) fn lane_effects_about_all_together(
        remember: &'static str,
        effects: String,
    ) -> (&'static str, String) {
        const EACH: &str = "TargetSpec::EventObject";
        let one_of = |form: &str| effects == form.replace('_', EACH);
        if remember != "TriggerRemember::EachTarget"
            || ![
                "Effect::PhaseOut { target: Some(_) }",
                "Effect::exile(_)",
                "Effect::destroy(_)",
                "Effect::bounce(_)",
            ]
            .into_iter()
            .any(one_of)
        {
            return (remember, effects);
        }
        let all = effects.replace(EACH, "TargetSpec::Object(&Filter::Any)");
        (
            "TriggerRemember::TargetsTogether",
            format!("Effect::WithRememberedObjects(&[{all}])"),
        )
    }

    /// "Sacrifice this artifact" is not a choice among permanents that happen
    /// to be only this one: nobody is asked, and an object that came back is
    /// another one (CR 400.7).
    pub(super) fn lane_effects_sacrifices_itself(mode: &str) -> String {
        mode.replace(
            "Effect::SacrificeFilter { who: PlayerRel::You, filter: &Filter::This }",
            "Effect::SacrificeSelf",
        )
    }

    /// Marks the target [`Self::lane_effects_target_if_paid`] let through,
    /// which has to have become exactly one second or third target.
    pub(super) fn lane_effects_mark_if_paid(
        &self,
        chain: &mut Chain,
        another: Option<&'static str>,
    ) -> Option<()> {
        let (up_to, range) = if chain.third_target.is_some() {
            chain.third_target_constraint = another.or(chain.third_target_constraint);
            (&chain.third_target_up_to, &mut chain.third_target_range)
        } else if chain.second_target.is_some() && !chain.second_target_is_x {
            chain.second_target_constraint = another.or(chain.second_target_constraint);
            (&chain.second_target_up_to, &mut chain.second_target_range)
        } else {
            return self.deny("a target of a paid cost that is not a second one".to_string());
        };
        if up_to.is_some() || range.is_some() {
            return self.deny("several targets of a paid cost".to_string());
        }
        *range = Some(IF_PAID);
        Some(())
    }

    /// "Target creature on the battlefield or creature card in a graveyard",
    /// where one kind says it all: whose it is would mean its controller in
    /// one zone and its owner in the other.
    pub(super) fn lane_effects_permanent_or_graveyard_card(
        &mut self,
        valid: &str,
    ) -> Option<String> {
        if !valid.bytes().all(|b| b.is_ascii_alphabetic()) {
            return None;
        }
        let filter = self.filter_expr(valid)?;
        let either = self.body.filter_static("TARGET", &filter);
        Some(format!("TargetSpec::ObjectOrCardInAnyGraveyard(&{either})"))
    }

    /// Whether the modes of a spell only say what they target, and one
    /// sentence before them does the same to all of it: "Choose up to two.
    /// Return those cards from your graveyard to your hand." With two modes
    /// at most, which is what [`Effect::WithAllTargets`] reaches.
    ///
    /// [`Effect::WithAllTargets`]: baylee_cards_dsl::Effect::WithAllTargets
    pub(super) fn lane_effects_modes_done_together(
        &self,
        p: &mut Params,
        choices: &str,
        max: u8,
    ) -> bool {
        let shared = |name: &str| -> Option<String> {
            let (api, mut mode) = Params::parse(self.svars.get(name.trim())?)?;
            let then = mode.take("SubAbility")?;
            let (_, done) = Params::parse(self.svars.get(then.trim())?)?;
            (api == "TargetOnly" && done.peek("Defined") == Some("Targeted")).then_some(then)
        };
        let mut all = choices.split(',').map(shared);
        let together = max == 2
            && p.peek("AdditionalDescription").is_some_and(|said| {
                said.strip_prefix('.')
                    .is_some_and(|sentence| sentence.contains("those cards"))
            })
            && all
                .next()
                .flatten()
                .is_some_and(|first| all.all(|other| other.as_ref() == Some(&first)));
        if together {
            p.take("AdditionalDescription");
        }
        together
    }

    /// One mode of [`Self::lane_effects_modes_done_together`]: what it does
    /// is done to the targets of every chosen mode at once. The mode after
    /// it finds nothing left to do.
    pub(super) fn lane_effects_for_every_mode(mode: &str) -> Option<String> {
        let (effects, targets) = mode
            .strip_prefix("mode!(&[")?
            .split_once("], targets = Some(")?;
        Some(format!(
            "mode!(&[Effect::WithAllTargets(&[{effects}])], targets = Some({targets}"
        ))
    }

    /// The condition a line of a chain has of its own, where it is one of
    /// these and nothing else is left to read on the line.
    pub(super) fn lane_effects_line_condition(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<String> {
        let mut rest = p.clone();
        rest.take("ConditionDescription");
        let cond = if rest.peek("Condition") == Some("Foretold") {
            rest.take("Condition");
            "Condition::WasForetold".to_string()
        } else if let Some(var) = rest.take("ConditionCheckSVar") {
            let compare = rest.take("ConditionSVarCompare");
            match (
                self.svars.get(var.trim()).map(|raw| raw.trim()),
                compare.as_deref(),
            ) {
                (Some("Count$InOwnMainPhase.0.1"), None | Some("GE1")) => {
                    format!(
                        "Condition::Not(&Condition::All(&[Condition::YourTurn, \
                         {DURING_A_MAIN_PHASE}]))"
                    )
                }
                (Some(count), Some(least)) if count.starts_with("Count$MostCardName ") => {
                    let (count, least) = (count.to_string(), least.to_string());
                    self.lane_effects_namesakes_condition(&count, &least)?
                }
                _ => return None,
            }
        } else {
            let of_what = rest.take("ConditionDefined")?;
            let valid = rest.take("ConditionPresent")?;
            if !matches!(
                rest.take("ConditionCompare").as_deref(),
                None | Some("GE1" | "EQ1")
            ) {
                return None;
            }
            match of_what.as_str() {
                // "If they do", of the permanent just given away.
                "Remembered" if self.given_away.take().is_some() => {
                    "Condition::AmountCompare { left: &Amount::ThisWay(ThisWay::ControlChanged), \
                     op: AmountCmp::AtLeast, right: &Amount::Fixed(1) }"
                        .to_string()
                }
                // One card, discarded to pay for the ability.
                "Discarded" => {
                    let filter = self.filter_expr_in_zone(&valid, true)?;
                    let paid = self.body.filter_static("DISCARDED", &filter);
                    format!("Condition::DiscardedForCost(&{paid})")
                }
                // "If it was a legendary spell", of the spell just countered.
                "Targeted" if target.is_some_and(|t| t.starts_with("TargetSpec::Spell")) => {
                    let valid = format!("Card.{}", valid.strip_prefix("Spell.")?);
                    let filter = self.filter_expr_in_zone(&valid, true)?;
                    let was = self.body.filter_static("SPELL", &filter);
                    format!(
                        "Condition::ObjectMatches {{ what: &TargetSpec::Object(&Filter::Any), \
                         filter: &{was} }}"
                    )
                }
                _ => return None,
            }
        };
        if !rest.exhausted() {
            return None;
        }
        *p = rest;
        Some(cond)
    }

    /// "… gains control of it. If they do, …", where the permanent is the
    /// second target or the one this is attached to. A permanent this is
    /// attached to is untapped after either way: the player was given control
    /// of it, also of one they controlled already.
    pub(super) fn lane_effects_if_it_changed_hands(
        &mut self,
        api: &str,
        p: &mut Params,
        after_a_target: bool,
    ) {
        if api != "GainControl" || p.peek("RememberControlled") != Some("True") {
            return;
        }
        let given = if p.peek("Defined") == Some("Equipped") {
            Given::Equipped
        } else if after_a_target && p.has("ValidTgts") {
            Given::Target
        } else {
            return;
        };
        let Some((_, next)) = self.named_step(p.peek("SubAbility")) else {
            return;
        };
        let of_it = |value: &str| value.contains("Remembered") && value != "ClearRemembered";
        // "Draw a card for each one they gained control of this way."
        if given == Given::Target
            && let Some((draws, mut line)) = self.named_step(p.peek("SubAbility"))
            && draws == "Draw"
            && let Some(number) = line.take("NumCards")
            && self.svars.get(number.trim()).map(|raw| raw.trim()) == Some("Remembered$Amount")
            && let Some(then) = line.take("SubAbility")
            && line.exhausted()
            && self
                .lane_effects_forgets(Some(&then), "ClearRemembered")
                .is_some()
        {
            p.take("RememberControlled");
            self.given_away = Some(Given::Counted);
            return;
        }
        let asks = next.peek("ConditionDefined") == Some("Remembered")
            && matches!(
                next.peek("ConditionPresent"),
                Some("Card" | "Creature" | "Permanent")
            )
            && matches!(next.peek("ConditionCompare"), None | Some("GE1"))
            && next
                .entries
                .iter()
                .all(|(key, value)| key == "ConditionDefined" || !of_it(value));
        let mut later = next.peek("SubAbility").map(str::to_string);
        while let Some((_, step)) = self.named_step(later.as_deref()) {
            if step.entries.iter().any(|(_, value)| of_it(value)) {
                return;
            }
            later = step.peek("SubAbility").map(str::to_string);
        }
        if asks {
            p.take("RememberControlled");
            self.given_away = Some(given);
        }
    }

    /// "…, then for each of them": the instruction said of every object the
    /// line before exiled, destroyed or brought back, in the words of each
    /// (its last power, its last controller).
    pub(super) fn lane_effects_each_of_the_moved(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        let mut rest = p.clone();
        rest.drop_prose();
        if !matches!(
            rest.take("DefinedCards").as_deref(),
            Some("Targeted" | "TriggeredNewCardLKICopy")
        ) || !matches!(rest.take("ChangeZoneTable").as_deref(), None | Some("True"))
            || chain.second_target.is_some()
        {
            return None;
        }
        let each = rest.take("RepeatSubAbility")?;
        let (api, mut one) = self.named_step(Some(&each))?;
        let moved = chain.effects.last()?.clone();
        if !rest.exhausted() {
            return None;
        }
        let then = match api.as_str() {
            // "For each permanent put into a graveyard this way, its
            // controller creates …": one that was not destroyed, or went
            // elsewhere, is none of them.
            "Token" if one.peek("ConditionPresent") == Some("Card.inRealZoneGraveyard") => {
                one.take("ConditionPresent");
                let destroyed = moved.to_ascii_lowercase().starts_with("effect::destroy");
                if !destroyed
                    || one.take("ConditionDefined").as_deref() != Some("Remembered")
                    || one.take("TokenOwner").as_deref() != Some("RememberedController")
                {
                    return None;
                }
                let stem = one.take("TokenScript")?;
                if !one.exhausted() {
                    return None;
                }
                let token = self.tokens?.body_fixed(&stem, self.cats)?.constant;
                chain.effects.push(format!(
                    "Effect::CreateTokensFor {{ player: PlayerRel::EachPlayer, \
                     token: &generated_tokens::{token}, amount: Amount::ThisWayBy {{ \
                     what: ThisWay::Died(&Filter::Any), who: PlayerRel::Recipient }} }}"
                ));
                return self.chain_sub_ability(sub.map(str::to_string), chain);
            }
            "Token" if matches!(one.peek("AttachedTo"), Some("RememberedLast")) => (
                "Filter::CREATURE",
                self.wave28d_repeat_token_attached(&mut one)?,
            ),
            "GainLife" if one.take("Defined").as_deref() == Some("RememberedController") => {
                let amount = one.take("LifeAmount")?;
                if self.svars.get(amount.trim())?.trim() != "RememberedLKI$CardPower" {
                    return None;
                }
                (
                    "Filter::Any",
                    "Effect::GainLifeFor { amount: Amount::EventPower, \
                     who: PlayerRel::EventPlayer }"
                        .to_string(),
                )
            }
            _ => return None,
        };
        if !one.exhausted() {
            return None;
        }
        chain.effects.pop();
        let (which, then) = then;
        chain.effects.push(format!(
            "Effect::CaptureAffected {{ first: &[{moved}], then: &[Effect::ForEachRemembered {{ \
             filter: &{which}, effects: &[{then}] }}] }}"
        ));
        self.chain_sub_ability(sub.map(str::to_string), chain)
    }

    /// "Conjure a card named …" onto the battlefield, into a hand or a
    /// library, or attached to each of some permanents; one of several at
    /// random where the line lists them.
    pub(super) fn lane_effects_conjure(&mut self, p: &mut Params) -> Option<String> {
        let true_or_none = |value: Option<String>| match value.as_deref() {
            None => Some(false),
            Some("True") => Some(true),
            Some(_) => None,
        };
        // A card made for a moment and put nowhere is how a script gets hold
        // of a card to copy; no card says so.
        if !true_or_none(p.take("Conjure"))? {
            return None;
        }
        let random = true_or_none(p.take("AtRandom"))?;
        let names: Vec<String> = match (p.take("Name"), p.take("Choices")) {
            (Some(name), None) if !random => vec![name],
            (None, Some(names)) if random => names
                .split(',')
                .map(|name| name.trim().replace(';', ","))
                .collect(),
            _ => return None,
        };
        if names
            .iter()
            .any(|name| !name.is_ascii() || name.starts_with("Chosen"))
        {
            return None;
        }
        let reveal = true_or_none(p.take("Reveal"))?;
        let count = self.amount_or_count_ext(p.take("Amount").as_deref().unwrap_or("1"))?;
        let to = if let Some(hosts) = p.take("AttachedTo") {
            if !matches!(p.take("Zone").as_deref(), None | Some("Battlefield")) {
                return None;
            }
            let filter = self.filter_expr(&hosts)?;
            let hosts = self.body.filter_static("HOSTS", &filter);
            format!("AttachedToEach(&{hosts})")
        } else {
            match p.take("Zone")?.as_str() {
                zone @ ("Battlefield" | "Hand" | "Library") => zone.to_string(),
                _ => return None,
            }
        };
        let cards: Vec<String> = names
            .iter()
            .map(|name| format!("index::{}", crate::catalog::const_name(name)))
            .collect();
        Some(format!(
            "Effect::Conjure(&Conjure {{ cards: &[{}], count: {count}, to: ConjureTo::{to}, \
             reveal: {reveal} }})",
            cards.join(", ")
        ))
    }

    /// "Choose a card type" while something resolves: what follows is read
    /// once for every type it can be, with the type written where the lines
    /// say "the chosen type".
    pub(super) fn lane_effects_choose_card_type(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        // CR 205.2a, the types a card in a game can have.
        const TYPES: [(&str, &str); 9] = [
            ("Artifact", "TypeSet::ARTIFACT"),
            ("Battle", "TypeSet::BATTLE"),
            ("Creature", "TypeSet::CREATURE"),
            ("Enchantment", "TypeSet::ENCHANTMENT"),
            ("Instant", "TypeSet::INSTANT"),
            ("Kindred", "TypeSet::KINDRED"),
            ("Land", "TypeSet::LAND"),
            ("Planeswalker", "TypeSet::PLANESWALKER"),
            ("Sorcery", "TypeSet::SORCERY"),
        ];
        p.take("Type");
        let named = |raw: Option<String>| -> Option<Vec<&'static (&'static str, &'static str)>> {
            raw.map_or_else(
                || Some(Vec::new()),
                |raw| {
                    raw.split(',')
                        .map(|name| TYPES.iter().find(|(known, _)| *known == name.trim()))
                        .collect()
                },
            )
        };
        let only = p.take("ValidTypes");
        let all = only.is_none();
        let only = named(only)?;
        let never = named(p.take("InvalidTypes"))?;
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `ChooseType.{key}`"));
        }
        let body = self.svars.get(sub?.trim())?.clone();
        let mut types = Vec::new();
        let mut choices = Vec::new();
        let mut read: Option<Chain> = None;
        for kind @ (_, path) in &TYPES {
            if never.contains(&kind) || !(all || only.contains(&kind)) {
                continue;
            }
            let mut branch = Chain {
                target: chain.target.clone(),
                ..Chain::default()
            };
            let outer = self.chosen_card_type.replace(path);
            let done = self.chain(&body, &mut branch);
            self.chosen_card_type = outer;
            done?;
            if branch.effects.is_empty()
                || branch
                    .effects
                    .iter()
                    .any(|effect| effect.contains("ChosenType"))
                || branch.second_target.is_some()
                || read.as_ref().is_some_and(|first| {
                    first.target != branch.target || first.target_up_to != branch.target_up_to
                })
            {
                return self.deny("`ChooseType` of `Card` before an unsupported line".to_string());
            }
            types.push(*path);
            choices.push(match branch.effects.as_slice() {
                [only] => only.clone(),
                many => format!("Effect::Sequence(&[{}])", many.join(", ")),
            });
            read = Some(branch);
        }
        let read = read?;
        chain.target.clone_from(&read.target);
        chain.target_up_to = read.target_up_to;
        chain.could_add_mana |= read.could_add_mana;
        chain.moves_library |= read.moves_library;
        chain.effects.push(format!(
            "Effect::ChooseCardType {{ types: &[{}], choices: &[{}] }}",
            types.join(", "),
            choices.join(", ")
        ));
        Some(())
    }

    /// The pass of a `Repeat` without the line that forgets what the pass
    /// before remembered: every pass counts only its own. A comparison of a
    /// variable that is not named says nothing, unless it could have meant
    /// something else than "at least one" of the cards of one pass.
    pub(super) fn lane_effects_repeat_pass(
        &self,
        body: String,
        checks_a_variable: bool,
        compares: bool,
        svar_compare: Option<String>,
    ) -> (String, Option<String>) {
        let mut body = body;
        if let Some(rest) = body.strip_prefix("DB$ Cleanup | ClearRemembered$ True | SubAbility$ ")
            && !rest.contains('|')
            && let Some(next) = self.svars.get(rest.trim())
        {
            body.clone_from(next);
        }
        let svar_compare = svar_compare
            .filter(|raw| checks_a_variable || compares || !matches!(raw.as_str(), "EQ1" | "GE1"));
        (body, svar_compare)
    }

    /// A pass of several instructions that goes on while the card the last
    /// of them moved is one of these: "if you do, draw a card and repeat this
    /// process". The pass is written into `pass`; says what to ask after it.
    pub(super) fn lane_effects_steps_of_a_pass(
        &mut self,
        body: &str,
        present: Option<&str>,
        compare: Option<&str>,
        outer: &Chain,
        pass: &mut Chain,
    ) -> Option<String> {
        if !matches!(compare, None | Some("EQ1" | "GE1")) {
            return None;
        }
        let mut moved = None;
        let mut steps = 0;
        let mut line = Some(body.to_string());
        while let Some(raw) = line {
            let (api, p) = Params::parse(&raw)?;
            steps += 1;
            if steps > 8 || p.has("ValidTgts") {
                return None;
            }
            if p.peek("RememberChanged") == Some("True") {
                moved = Some(
                    match (api.as_str(), p.peek("Origin"), p.peek("Destination")) {
                        ("Dig", ..) if p.peek("DigNum") == Some("1") => (
                            p.peek("DestinationZone").map(str::to_string),
                            p.peek("ChangeValid").map(str::to_string),
                            p.peek("Reveal") == Some("True"),
                        ),
                        ("ChangeZone", Some("Hand" | "Exile"), Some("Battlefield"))
                            if matches!(p.peek("ChangeNum"), None | Some("1")) =>
                        {
                            (Some("Battlefield".to_string()), None, false)
                        }
                        ("ChangeZone", Some("Graveyard"), Some("Exile"))
                            if p.peek("ChangeNum") == Some("1") =>
                        {
                            (Some("Graveyard to exile".to_string()), None, false)
                        }
                        _ => return None,
                    },
                );
            } else if p
                .entries
                .iter()
                .any(|(key, _)| key.starts_with("Remember") || key.starts_with("Imprint"))
            {
                return None;
            }
            line = match p.peek("SubAbility") {
                Some(next) => Some(self.svars.get(next.trim())?.clone()),
                None => None,
            };
        }
        let (to, sorted, revealed) = moved?;
        let present = present?;
        let (count, valid) = match to.as_deref()? {
            "Battlefield" if steps > 1 => ("PutOntoBattlefield", present.to_string()),
            "Graveyard to exile" if steps > 1 => ("ExiledFromGraveyard", present.to_string()),
            // "Reveal the top card. If it's a land card, put it into your
            // graveyard and repeat": the card that was moved is the one that
            // was revealed and matched.
            "Graveyard" if steps == 1 && revealed && present == "Card" => ("Revealed", sorted?),
            _ => return None,
        };
        let filter = if valid == "Card" {
            "&Filter::Any".to_string()
        } else {
            let expr = self.filter_expr_in_zone(&valid, count != "PutOntoBattlefield")?;
            format!("&{}", self.body.filter_static("REPEATS", &expr))
        };
        // What the one line of such a pass remembers is asked for here and
        // nowhere else.
        let alone = body.replace(" | RememberChanged$ True", "");
        self.chain(if steps == 1 { &alone } else { body }, pass)?;
        (!pass.effects.is_empty() && pass.target == outer.target && pass.second_target.is_none())
            .then(|| {
                format!("Condition::AmountAtLeast(Amount::ThisWay(ThisWay::{count}({filter})), 1)")
            })
    }

    /// `MaxRepeat$` as large as the library a pass takes cards from: a bound
    /// that ends nothing the empty library does not end.
    pub(super) fn lane_effects_library_bound(&self, raw: &str) -> bool {
        self.svars.get(raw.trim()).map(|raw| raw.trim()) == Some("TargetedPlayer$CardsInLibrary")
    }

    /// Of the cards one pass moved, those that share a color with another of
    /// them; both have to be the cards the sentence is about.
    pub(super) fn lane_effects_alike_amount(
        &mut self,
        head: &str,
        kind: super::effects::RememberedThisWay,
    ) -> Option<String> {
        let valid = head.strip_prefix("Remembered$Valid ")?.trim();
        let rest = valid
            .strip_suffix("SharesColorWithOther Remembered")?
            .trim_end_matches(['+', '.']);
        let of = self.this_way_amount_for_filter(kind, Some(rest))?;
        let of = of
            .strip_prefix("Amount::ThisWay(")?
            .strip_suffix(')')
            .filter(|of| {
                of.starts_with("ThisWay::Milled(") || of.starts_with("ThisWay::Exiled(")
            })?;
        Some(format!(
            "Amount::ThisWay(ThisWay::Alike {{ of: &{of}, by: Likeness::Color }})"
        ))
    }

    /// The second of exactly two targets, where it is one permanent.
    pub(super) fn lane_effects_second_object(chain: &Chain) -> Option<String> {
        let second = chain.second_target.as_ref()?;
        (chain.third_target.is_none()
            && !chain.second_target_is_x
            && chain.second_target_up_to.is_none()
            && chain.second_target_range.is_none()
            && second.starts_with("TargetSpec::Object("))
        .then(|| second.clone())
    }

    /// The life totals a life total becomes: the highest or the lowest
    /// "among all players", the same player's starting life total halved,
    /// and the same player's doubled. `None` leaves the amount to the other
    /// readers.
    pub(super) fn lane_effects_life_total(
        &self,
        raw: &str,
        who: &str,
        defined: Option<&str>,
    ) -> Option<String> {
        let count = self
            .svars
            .get(raw.trim())
            .map_or(raw, String::as_str)
            .trim();
        match count {
            "PlayerCountPlayers$HighestLifeTotal" => {
                return Some("Amount::LifeTotal(PlayerRel::MostLifeOrTied)".to_string());
            }
            "PlayerCountPlayers$LowestLifeTotal" => {
                return Some("Amount::LifeTotal(PlayerRel::LeastLifeOrTied)".to_string());
            }
            "TargetedPlayer$StartingLife/HalfDown" if who == "PlayerRel::Chosen" => {
                return Some(format!(
                    "Amount::Half {{ base: &Amount::StartingLifeTotal({who}), round_up: false }}"
                ));
            }
            _ => {}
        }
        let same = count
            .strip_prefix("PlayerCountDefined")?
            .strip_suffix("$LifeTotal/Twice")?;
        (defined == Some(same) && Self::is_single_player_rel(who))
            .then(|| format!("Amount::Times {{ base: &Amount::LifeTotal({who}), factor: 2 }}"))
    }

    /// "Gain control of target spell" (*Commandeer*); what comes of new
    /// targets is the next line's.
    pub(super) fn lane_effects_control_spell(
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        let named = p.take("Defined");
        if targets_here {
            p.take("TargetType");
        }
        let ours = target.filter(|spec| spec.starts_with("TargetSpec::Spell("))?;
        (p.take("Mode").as_deref() == Some("Gain")
            && (targets_here || named.as_deref() == Some("Targeted")))
        .then(|| vec![format!("Effect::GainControlOfSpell {{ target: {ours} }}")])
    }

    /// "Exchange \[your or their\] life total with this creature's power" or
    /// toughness (CR 701.12g).
    pub(super) fn lane_effects_exchange_life(
        &self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<Vec<String>> {
        let toughness = match p.take("Mode")?.as_str() {
            "Power" => false,
            "Toughness" => true,
            _ => return None,
        };
        let who =
            self.wave11_player_of_line(p.take("Defined").as_deref(), target, targets_a_player)?;
        (!self.on_a_spell && Self::is_single_player_rel(who)).then(|| {
            vec![format!(
                "Effect::ExchangeLifeWithSource {{ player: {who}, toughness: {toughness} }}"
            )]
        })
    }

    /// "Put a \[kind\] counter on this or remove one from it", which the
    /// ability's controller chooses, or another player for whom the whole
    /// instruction then is, "may" with it. With no counter there is nothing
    /// to remove and so nothing to choose (CR 608.2d).
    pub(super) fn lane_effects_put_or_remove(
        &mut self,
        p: &mut Params,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        if flags.targets_here || p.take("Defined").as_deref() != Some("Self") {
            return None;
        }
        let who = self.wave11_player_of_line(p.take("DefinedPlayer").as_deref(), None, false)?;
        let may = p.take("Optional").is_some_and(|v| v == "True");
        let kind = p.take("CounterType")?;
        if p.take("CounterNum").is_some_and(|n| n != "1") {
            return None;
        }
        let mut line = |api: &str| {
            let (api, mut line) = Params::parse(&format!(
                "DB$ {api} | Defined$ Self | CounterType$ {kind} | CounterNum$ 1"
            ))?;
            let effects = self.effect_of_with_prior(&api, &mut line, None, flags)?;
            (line.exhausted() && effects.len() == 1).then(|| effects.concat())
        };
        let (put, remove) = (line("PutCounter")?, line("RemoveCounter")?);
        let kind = super::constants::counter_kind(&kind)?;
        let mut effect = format!(
            "Effect::IfCondition {{ condition: Condition::CountersOnSelf({kind}, 1), \
             then: &[Effect::ChooseOne {{ choices: &[{put}, {remove}] }}], otherwise: &[{put}] }}"
        );
        if may {
            effect = format!("Effect::MayDo {{ effects: &[{effect}] }}");
        }
        if who == "PlayerRel::You" {
            return Some(vec![effect]);
        }
        Self::lane_effects_as_player(who, "Amount::Fixed(1)", &effect).map(|effect| vec![effect])
    }

    /// `cmcOdd` and `cmcEven`.
    pub(super) fn lane_effects_parity_atom(atom: &str) -> Option<String> {
        let odd = match atom {
            "cmcOdd" => true,
            "cmcEven" => false,
            _ => return None,
        };
        Some(format!("Filter::ManaValueParity {{ odd: {odd} }}"))
    }

    /// "You may activate loyalty abilities of \[these planeswalkers\] on any
    /// player's turn any time you could cast an instant" for a while. It
    /// changes a rule and no characteristic, so a planeswalker that matches
    /// later is one of them too (CR 611.2c).
    pub(super) fn lane_effects_loyalty_any_time(
        &mut self,
        st: &mut Params,
        duration: &str,
    ) -> Option<Vec<String>> {
        if st.take("ValidSA").as_deref() != Some("Activated.Loyalty")
            || st.take("Caster").as_deref() != Some("You")
        {
            return None;
        }
        let valid = st.take("ValidCard")?;
        st.exhausted().then_some(())?;
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("LOYALTY_ANY_TIME", &expr);
        Some(vec![format!(
            "Effect::continuous(&{filter}, \
             Modifier::MayActivateLoyaltyAsInstant {{ who: PlayerRel::You }}, {duration})"
        )])
    }

    /// "If you control three or more lands with the same name".
    pub(super) fn lane_effects_namesakes_condition(
        &mut self,
        raw: &str,
        cmp: &str,
    ) -> Option<String> {
        let valid = raw.trim().strip_prefix("Count$MostCardName ")?;
        let least: u8 = cmp.trim().strip_prefix("GE")?.parse().ok()?;
        let filter = self.filter_expr(&without_atom(valid, "YouCtrl")?)?;
        let of_a_name = self.body.filter_static("NAMESAKES", &filter);
        Some(format!("Condition::ControlSameName(&{of_a_name}, {least})"))
    }
}

/// A script line now and then forgets a space beside the bar between two
/// parameters (`DigUntil |Valid$ Card`, `True| NumDmg$ X`). A bar with `Key$`
/// behind it separates them all the same, so it gets its spaces here, before
/// anything takes the line apart.
pub(super) fn bars_apart(line: &str) -> String {
    let mut apart = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find('|') {
        let (before, after) = (&rest[..at], &rest[at + 1..]);
        let names_a_key = after.split_once('$').is_some_and(|(key, _)| {
            let key = key.trim_start();
            !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphanumeric())
        });
        apart.push_str(before);
        if names_a_key && !before.ends_with(' ') {
            apart.push(' ');
        }
        apart.push('|');
        if names_a_key && !after.starts_with(' ') {
            apart.push(' ');
        }
        rest = after;
    }
    apart.push_str(rest);
    apart
}

/// `valid` without `atom`, where every alternative carries it.
fn without_atom(valid: &str, atom: &str) -> Option<String> {
    let mut alternatives = Vec::new();
    for alternative in valid.split(',') {
        let (base, atoms) = alternative.trim().split_once('.')?;
        let (with, kept): (Vec<&str>, Vec<&str>) = atoms.split('+').partition(|&said| said == atom);
        if with.is_empty() {
            return None;
        }
        alternatives.push(if kept.is_empty() {
            base.to_string()
        } else {
            format!("{base}.{}", kept.join("+"))
        });
    }
    Some(alternatives.join(","))
}
