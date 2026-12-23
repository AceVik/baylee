//! Wordings of effects, modes and choices the card language says and no
//! older reader knew. A function that finds a wording that is not its own
//! leaves the script as it was, so the reader that called it goes on.

use super::chains::LineFlags;
use super::{Chain, Params, Tx};

/// "You've been attacked this step", as a count of you.
const YOU_WERE_ATTACKED: &str = "PlayerCountPropertyYou$HasPropertyBeenAttackedThisCombat";

/// "Mana value of the chosen quality", after "choose odd or even".
const CHOSEN_PARITY: &str = "cmcChosenEvenOdd";
const SCRIED: &str = "Count$YouScryThisTurn";
const SURVEILLED: &str = "Count$YouSurveilThisTurn";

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
}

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

    /// "Choose up to one —" on a trigger (CR 603.3c, CR 700.2b): declining is
    /// one more mode, which has no effect and no target.
    pub(super) fn lane_effects_up_to_one_mode(p: &mut Params) -> bool {
        if p.peek("MinCharmNum") != Some("0") || p.has("ChoiceRestriction") {
            return false;
        }
        p.take("MinCharmNum");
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
    ) -> Option<Vec<String>> {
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
                    "Condition::Not(&Condition::All(&[Condition::YourTurn, Condition::Any(&[\
                     Condition::DuringStep(StepKind::FirstMain), \
                     Condition::DuringStep(StepKind::PostcombatMain)])]))"
                        .to_string()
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

    /// "If you've scried or surveilled this turn", the count of both.
    pub(super) fn lane_effects_looked_ahead_condition(
        &self,
        raw: &str,
        cmp: &str,
    ) -> Option<String> {
        if !matches!(cmp.trim(), "GE1" | "GT0") {
            return None;
        }
        let (scried, surveilled) = ("Condition::ScriedThisTurn", "Condition::SurveilledThisTurn");
        match raw.trim().split_once("/Plus.") {
            None if raw.trim() == SCRIED => Some(scried.to_string()),
            None if raw.trim() == SURVEILLED => Some(surveilled.to_string()),
            Some((SCRIED, other))
                if self.svars.get(other.trim()).map(|raw| raw.trim()) == Some(SURVEILLED) =>
            {
                Some(format!("Condition::Any(&[{scried}, {surveilled}])"))
            }
            _ => None,
        }
    }
}

/// "Can't cast spells with even mana values" (*Void Winnower*). A player may
/// begin a spell with {X} in its cost as long as some X makes it legal (CR
/// 601.3a), and then no other X may be chosen. Nothing asks for an X with a
/// gap in it, so the line is not read.
pub(super) fn locks_a_parity(spec: &str) -> bool {
    Params::parse(spec).is_some_and(|(mode, line)| {
        mode == "CantBeCast"
            && line
                .peek("ValidCard")
                .is_some_and(|valid| valid.contains("cmcEven") || valid.contains("cmcOdd"))
    })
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
