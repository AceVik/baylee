//! Wordings of effects, modes and choices the card language says and no
//! older reader knew. A function that finds a wording that is not its own
//! leaves the script as it was, so the reader that called it goes on.

use super::chains::LineFlags;
use super::{Params, Tx};

/// "You've been attacked this step", as a count of you.
const YOU_WERE_ATTACKED: &str = "PlayerCountPropertyYou$HasPropertyBeenAttackedThisCombat";

/// "Mana value of the chosen quality", after "choose odd or even".
const CHOSEN_PARITY: &str = "cmcChosenEvenOdd";
const SCRIED: &str = "Count$YouScryThisTurn";
const SURVEILLED: &str = "Count$YouSurveilThisTurn";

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
        p: &mut Params,
    ) -> Option<(String, u8)> {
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
            || matches!(amount, "Amount::X" | "Amount::TargetPower");
        (same_for_all && Self::is_single_player_rel(who))
            .then(|| format!("Effect::AsPlayer {{ who: {who}, effects: &[{effect}] }}"))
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
