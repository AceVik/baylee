//! Replacements, restrictions and costs the older readers refused. A
//! function answers `None` for a line that is not its own, so the reader
//! that called it goes on; where the answer is an `Option` inside an
//! `Option`, the inner `None` refuses.
#![allow(clippy::option_option)]

use super::activated::OptionalTriggerPrice;
use super::{Params, Price, Tx, asks_for_an_object, cost_parts};

/// The mana a script names by its letter.
fn mana_letter(raw: &str) -> Option<&'static str> {
    Some(match raw.trim() {
        "W" => "ManaColor::White",
        "U" => "ManaColor::Blue",
        "B" => "ManaColor::Black",
        "R" => "ManaColor::Red",
        "G" => "ManaColor::Green",
        "C" => "ManaColor::Colorless",
        _ => return None,
    })
}

/// The mana a script names by its word.
fn mana_word(raw: &str) -> Option<&'static str> {
    mana_letter(match raw.trim().to_ascii_lowercase().as_str() {
        "white" => "W",
        "blue" => "U",
        "black" => "B",
        "red" => "R",
        "green" => "G",
        "colorless" => "C",
        _ => return None,
    })
}

impl Tx<'_> {
    /// The body a replacement line names, when it is a call of `api`.
    pub(super) fn lane_faults_body(&self, p: &mut Params, api: &str) -> Option<Params> {
        let name = p.take("ReplaceWith")?;
        let (found, mut body) = Params::parse(self.svars.get(name.trim())?)?;
        body.drop_prose();
        (found == api).then_some(body)
    }

    /// The replacement lines this file reads, before the older readers see
    /// them.
    pub(super) fn lane_faults_replacement(
        &mut self,
        event: &str,
        p: &Params,
    ) -> Option<Option<()>> {
        let mut p = p.clone();
        p.drop_prose();
        if !matches!(p.take("ActiveZones").as_deref(), None | Some("Battlefield")) {
            return None;
        }
        match event {
            "CreateToken" => self.lane_faults_tokens_become_each(p).map(Some),
            "LoseMana" => Some(self.lane_faults_lost_mana(p)),
            "ProduceMana" => Some(self.lane_faults_tapped_mana(p)),
            "TurnFaceUp" => self.lane_faults_turned_face_up(p).map(Some),
            "Untap" => self.lane_faults_cant_become_untapped(p).map(Some),
            "Destroy" => self.lane_faults_instead_of_destruction(p).map(Some),
            "Connive" => Some(self.lane_faults_draw_before_conniving(p)),
            "Moved" => self.lane_faults_enters_attacking(p).map(Some),
            "Draw" => self.lane_faults_draw_instead(p).map(Some),
            "GameLoss" => self.lane_faults_instead_of_losing(p).map(Some),
            "BeginTurn" | "BeginPhase" | "LifeReduced" | "Explore" | "Proliferate"
            | "CopySpell" | "Scry" => self.lane_faults_does_instead(event, p).map(Some),
            _ => None,
        }
    }

    /// "If you would lose the game, instead exile [this] and your life total
    /// becomes 1", "… shuffle your hand, your graveyard, and all permanents
    /// you own into your library, then draw seven cards and your life total
    /// becomes 20".
    fn lane_faults_instead_of_losing(&mut self, mut p: Params) -> Option<()> {
        if p.take("ValidPlayer").as_deref() != Some("You") {
            return None;
        }
        let first = p.take("ReplaceWith")?;
        if !p.exhausted() {
            return None;
        }
        let (api, mut body) = self.lane_faults_step(&first)?;
        let mut says = |words: &[(&str, &str)]| {
            words
                .iter()
                .all(|(key, value)| body.take(key).as_deref() == Some(*value))
        };
        let instead = if api == "ChangeZone" {
            if !says(&[
                ("Origin", "Battlefield"),
                ("Destination", "Exile"),
                ("Defined", "Self"),
            ]) {
                return None;
            }
            let next = body.take("SubAbility")?;
            let life = match self.lane_faults_life_becomes(&next)?.as_str() {
                "X" if self.svars.get("X").map(|x| x.trim()) == Some("Count$YourStartingLife") => {
                    "None".to_string()
                }
                life => format!("Some({})", life.parse::<u16>().ok()?),
            };
            format!("ExileSource {{ life: {life} }}")
        } else {
            let mut next = first;
            for zone in ["Battlefield", "Hand", "Graveyard"] {
                let (api, mut body) = self.lane_faults_step(&next)?;
                let words = [
                    ("ChangeType", "Card.YouOwn"),
                    ("Origin", zone),
                    ("Destination", "Library"),
                    ("Shuffle", "True"),
                ];
                next = body.take("SubAbility")?;
                if api != "ChangeZoneAll"
                    || !words
                        .iter()
                        .all(|(key, value)| body.take(key).as_deref() == Some(*value))
                    || !body.exhausted()
                {
                    return None;
                }
            }
            let (api, mut body) = self.lane_faults_step(&next)?;
            let draw: u8 = body.take("NumCards")?.parse().ok()?;
            if api != "Draw" || body.take("Defined").as_deref() != Some("You") {
                return None;
            }
            let next = body.take("SubAbility")?;
            let life: u16 = self.lane_faults_life_becomes(&next)?.parse().ok()?;
            if !body.exhausted() {
                return None;
            }
            self.push_static_with_cond(
                "Filter::Any",
                &format!(
                    "Modifier::InsteadOfLosing(LossInstead::StartOver {{ draw: {draw}, life: {life} }})"
                ),
                "",
            );
            return Some(());
        };
        if !body.exhausted() {
            return None;
        }
        self.push_static_with_cond(
            "Filter::Any",
            &format!("Modifier::InsteadOfLosing(LossInstead::{instead})"),
            "",
        );
        Some(())
    }

    /// The line an `SVar` holds, without its prose.
    pub(super) fn lane_faults_step(&self, name: &str) -> Option<(String, Params)> {
        let (api, mut body) = Params::parse(self.svars.get(name.trim())?)?;
        body.drop_prose();
        Some((api, body))
    }

    /// "Your life total becomes" what this `SVar` says, at the end of a chain.
    fn lane_faults_life_becomes(&self, name: &str) -> Option<String> {
        let (api, mut body) = self.lane_faults_step(name)?;
        let yours = api == "SetLife" && body.take("Defined").as_deref() == Some("You");
        let life = body.take("LifeAmount")?;
        (yours && body.exhausted()).then(|| life.trim().to_string())
    }

    /// "If you would draw a card, (you may) ... instead."
    fn lane_faults_draw_instead(&mut self, mut p: Params) -> Option<()> {
        let optional = match p.take("Optional").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if p.take("ValidPlayer").as_deref() != Some("You") {
            return None;
        }
        let name = p.take("ReplaceWith")?;
        if !p.exhausted() {
            return None;
        }
        let (api, mut body) = Params::parse(self.svars.get(name.trim())?)?;
        body.drop_prose();
        let instead = match api.as_str() {
            "PutCounter" => {
                if body.take("Defined").as_deref() != Some("Self")
                    || !matches!(body.take("CounterNum").as_deref(), None | Some("1"))
                {
                    return None;
                }
                let kind = super::counter_kind(body.take("CounterType")?.trim())?;
                format!("Counter({kind})")
            }
            "GenericChoice" => {
                if body.take("Defined").as_deref() != Some("You") {
                    return None;
                }
                let choices = body.take("Choices")?;
                let (land, nonland) = choices.split_once(',')?;
                let random = self.lane_faults_reveal_until(land, "Card.Land")?;
                if self.lane_faults_reveal_until(nonland, "Card.nonLand")? != random {
                    return None;
                }
                format!("RevealUntilKind {{ random_order: {random} }}")
            }
            "ChangeZone" => {
                if body.take("Defined").as_deref() != Some("TopOfLibrary")
                    || body.take("Origin").as_deref() != Some("Library")
                    || body.take("Destination").as_deref() != Some("Exile")
                    || body.take("ExileFaceDown").as_deref() != Some("True")
                {
                    return None;
                }
                "ExileTopFaceDown".to_string()
            }
            "LosesGame" => {
                let count = body.take("ConditionCheckSVar")?;
                if body.take("Defined").as_deref() != Some("You")
                    || self.svars.get(count.trim())?.trim() != "Count$ValidGraveyard Card.YouOwn"
                    || body.take("ConditionSVarCompare").as_deref() != Some("EQ0")
                    || !self.lane_faults_returns_from_graveyard(&body.take("SubAbility")?)
                {
                    return None;
                }
                "ReturnFromGraveyardOrLose".to_string()
            }
            _ => return None,
        };
        if !body.exhausted() {
            return None;
        }
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::DrawInstead {{ \
             optional: {optional}, instead: DrawInstead::{instead} }})"
        ));
        Some(())
    }

    /// "Reveal cards from the top of your library until you reveal a `kind`
    /// card. Put it into your hand and the others on the bottom": whether in a
    /// random order.
    fn lane_faults_reveal_until(&self, name: &str, kind: &str) -> Option<bool> {
        let (api, mut p) = Params::parse(self.svars.get(name.trim())?)?;
        p.drop_prose();
        p.claim_label("ValidDescription", "Valid");
        let random = p.take("RevealRandomOrder").as_deref() == Some("True");
        (api == "DigUntil"
            && p.take("Valid").as_deref() == Some(kind)
            && p.take("FoundDestination").as_deref() == Some("Hand")
            && p.take("RevealedDestination").as_deref() == Some("Library")
            && p.take("RevealedLibraryPosition").as_deref() == Some("-1")
            && p.exhausted())
        .then_some(random)
    }

    /// "Return a card from your graveyard to your hand."
    fn lane_faults_returns_from_graveyard(&self, name: &str) -> bool {
        let Some((api, mut p)) = self.svars.get(name.trim()).and_then(|s| Params::parse(s)) else {
            return false;
        };
        p.drop_prose();
        api == "ChangeZone"
            && p.take("Origin").as_deref() == Some("Graveyard")
            && p.take("Destination").as_deref() == Some("Hand")
            && p.take("ChangeType").as_deref() == Some("Card.YouOwn")
            && p.take("ChangeNum").as_deref() == Some("1")
            && p.take("Hidden").as_deref() == Some("True")
            && p.take("Mandatory").as_deref() == Some("True")
            && p.exhausted()
    }

    /// "If this creature is enchanted" of an ability that resolves: as it was,
    /// if it has left (CR 608.2h). So the filter names no zone, unlike the
    /// same words of a static ability or a trigger's condition.
    pub(super) fn lane_faults_wears_something(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<String> {
        let worn = match valid {
            "Card.Self+enchanted" => "Filter::Enchanted",
            "Card.Self+equipped" => "Filter::Equipped",
            _ => return None,
        };
        if !matches!(p.peek("PresentCompare"), None | Some("GE1"))
            || p.has("PresentDefined")
            || p.has("PresentZone")
            || p.has("PresentPlayer")
        {
            return None;
        }
        p.take("PresentCompare");
        let filter = format!("Filter::And(&[Filter::This, {worn}])");
        let filter = self.body.filter_static("CHECK", &filter);
        Some(format!("Condition::SourceMatches(&{filter})"))
    }

    /// "If a creature you control would enter while you control an attacking
    /// creature, instead it enters tapped and attacking."
    fn lane_faults_enters_attacking(&mut self, mut p: Params) -> Option<()> {
        let mut body = self.lane_faults_body(&mut p, "ChangeZone")?;
        if body.take("Attacking").as_deref() != Some("True")
            || body.take("Tapped").as_deref() != Some("True")
            || body.take("Origin").as_deref() != Some("All")
            || body.take("Destination").as_deref() != Some("Battlefield")
            || body.take("Defined").as_deref() != Some("ReplacedCard")
            || !body.exhausted()
            || p.take("Destination").as_deref() != Some("Battlefield")
        {
            return None;
        }
        let valid = p.take("ValidCard")?;
        let present = p.take("IsPresent")?;
        let condition = self.present_clause(&mut p, &present)?;
        if !p.exhausted() || valid.contains("Self") {
            return None;
        }
        let filter = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("ENTER", &filter);
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::EnterTappedAttacking {{ \
             filter: &{filter}, condition: {condition} }})"
        ));
        Some(())
    }

    /// "If you would create a Food token, instead create a Food token and a
    /// Treasure token": several kinds, one of each for each token replaced.
    fn lane_faults_tokens_become_each(&mut self, mut p: Params) -> Option<()> {
        let valid_token = p.take("ValidToken")?;
        let valid_player = p.take("ValidPlayer");
        let mut body = self.lane_faults_body(&mut p, "ReplaceToken")?;
        if !matches!(
            p.take("ReplacementResult").as_deref(),
            None | Some("Updated")
        ) || body.take("Type").as_deref() != Some("ReplaceToken")
        {
            return None;
        }
        let stems = body.take("TokenScript")?;
        let stems: Vec<&str> = stems.split(',').map(str::trim).collect();
        if stems.len() < 2 || !p.exhausted() || !body.exhausted() {
            return None;
        }
        let (scope, kind) = super::saga_ward_convoke::parse_token_rule_scope(
            Some(&valid_token),
            valid_player.as_deref(),
        )?;
        // Academy Manufactor's rule names its three kinds itself.
        if kind.contains(',') || kind == "Card" {
            return None;
        }
        let tokens = stems
            .iter()
            .map(|stem| {
                let token = self.resolve_token_body(stem)?;
                Some(format!("&generated_tokens::{}", token.constant))
            })
            .collect::<Option<Vec<_>>>()?;
        let kind = self.filter_expr(&kind)?;
        let filter = self.body.filter_static("TOKEN", &kind);
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::TokensBecomeOneOfEach {{ \
             controller_filter: {scope}, token_filter: &{filter}, tokens: &[{}], condition: None }})",
            tokens.join(", ")
        ));
        Some(())
    }

    /// "If you would lose unspent mana, that mana becomes colorless instead."
    fn lane_faults_lost_mana(&mut self, mut p: Params) -> Option<()> {
        let refused = "replacement `R: Event$ LoseMana`";
        let body = self.lane_faults_body(&mut p, "ReplaceMana");
        let yours = p.take("ValidPlayer").as_deref() == Some("You");
        let replaced = matches!(
            p.take("ReplacementResult").as_deref(),
            None | Some("Replaced")
        );
        let becomes = body.and_then(|mut body| {
            let color = mana_letter(&body.take("ReplaceType")?)?;
            body.exhausted().then_some(color)
        });
        let Some(color) = becomes.filter(|_| yours && replaced && p.exhausted()) else {
            return self.deny(refused.to_string());
        };
        self.push_static_with_cond(
            "Filter::Any",
            &format!("Modifier::UnspentManaBecomes({color})"),
            "",
        );
        Some(())
    }

    /// "Permanents your opponents control can't be turned face up during your
    /// turn"; "as this creature is turned face up, put four +1/+1 counters on
    /// it".
    fn lane_faults_turned_face_up(&mut self, mut p: Params) -> Option<()> {
        if p.take("Layer").as_deref() == Some("CantHappen") {
            let valid = p.take("ValidCard")?.replace("+inZoneBattlefield", "");
            let filter = match valid.as_str() {
                "Card.EnchantedBy+faceDown" => {
                    "Filter::And(&[Filter::AttachedToBySource, Filter::FaceDown])".to_string()
                }
                _ => self.filter_expr(&valid)?,
            };
            let yours = p.take("PlayerTurn").map(|yours| yours == "True");
            let mut cond =
                self.static_conditions(&mut p, "a `can't be turned` with `CheckSVar`")?;
            if let Some(yours) = yours {
                if !yours || !cond.is_empty() {
                    return None;
                }
                cond = ", condition = Some(Condition::YourTurn)".to_string();
            }
            if !p.exhausted() {
                return None;
            }
            self.push_static_with_cond(&filter, "Modifier::CantBeTurnedFaceUp", &cond);
            return Some(());
        }
        if p.take("ValidCard").as_deref() != Some("Card.Self")
            || !matches!(p.take("Secondary").as_deref(), None | Some("True"))
        {
            return None;
        }
        let mut body = self.lane_faults_body(&mut p, "PutCounter")?;
        if body.take("Defined").as_deref() != Some("Self") {
            return None;
        }
        let kind = super::counter_kind(body.take("CounterType")?.trim())?;
        let amount = self.amount_or_count_ext(&body.take("CounterNum")?)?;
        if !p.exhausted() || !body.exhausted() {
            return None;
        }
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::TurnedFaceUpWithCounters {{ \
             kind: {kind}, amount: {amount} }})"
        ));
        Some(())
    }

    /// "If a land is tapped for mana, it produces {B} instead of any other
    /// type and amount", "… twice as much of that mana instead".
    fn lane_faults_tapped_mana(&mut self, mut p: Params) -> Option<()> {
        let refused = "replacement `R: Event$ ProduceMana`";
        let mut read = |tx: &mut Self| {
            let mut body = tx.lane_faults_body(&mut p, "ReplaceMana")?;
            let at_least = match p.take("ManaAmount") {
                None => 1,
                Some(amount) => amount.strip_prefix("GE")?.parse::<u32>().ok()?,
            };
            let production = if let Some(color) = body.take("ReplaceMana") {
                let color = mana_letter(&color)?;
                format!("TappedProduction::One {{ color: {color}, at_least: {at_least} }}")
            } else if at_least > 1 {
                return None;
            } else if let Some(color) = body.take("ReplaceType") {
                match color.as_str() {
                    "Any" => "TappedProduction::ColorOfChoice".to_string(),
                    color => format!("TappedProduction::Type({})", mana_letter(color)?),
                }
            } else {
                let times: u32 = body.take("ReplaceAmount")?.parse().ok()?;
                format!("TappedProduction::Times({times})")
            };
            // Whoever activates a mana ability of a permanent controls it.
            let yours = match p.take("ValidActivator").as_deref() {
                None => "",
                Some("You") => "YouCtrl",
                Some(_) => return None,
            };
            let mut valid = p.take("ValidCard")?;
            if !yours.is_empty() {
                valid.push(if valid.contains('.') { '+' } else { '.' });
                valid.push_str(yours);
            }
            if !matches!(p.take("Secondary").as_deref(), None | Some("True"))
                || !p.exhausted()
                || !body.exhausted()
            {
                return None;
            }
            Some((tx.filter_expr(&valid)?, production))
        };
        let Some((filter, production)) = read(self) else {
            return self.deny(refused.to_string());
        };
        self.push_static_with_cond(
            &filter,
            &format!("Modifier::TappedManaInstead({production})"),
            "",
        );
        Some(())
    }

    /// "Enchanted creature can't become untapped": no untap step, effect or
    /// cost untaps it. A line about an untap step says less and is the older
    /// reader's.
    fn lane_faults_cant_become_untapped(&mut self, mut p: Params) -> Option<()> {
        if p.has("ValidStepTurnToController")
            || p.take("Layer").as_deref() != Some("CantHappen")
            || !matches!(p.take("Secondary").as_deref(), None | Some("True"))
            || !self
                .oracle
                .to_ascii_lowercase()
                .contains("can't become untapped")
        {
            return None;
        }
        let valid = p.take("ValidCard")?;
        let filter = match valid.as_str() {
            "Card.EnchantedBy" => "Filter::AttachedToBySource".to_string(),
            "Card.Self" => "Filter::This".to_string(),
            _ => self.filter_expr(&valid)?,
        };
        let cond = self.static_conditions(&mut p, "a `can't become untapped` with `CheckSVar`")?;
        if !p.exhausted() {
            return None;
        }
        self.push_static_with_cond(&filter, "Modifier::CantBecomeUntapped", &cond);
        Some(())
    }

    /// "If … would be destroyed, instead remove all +1/+1 counters from it
    /// and all damage already dealt to it is healed", and "… instead
    /// sacrifice this Aura and that land gains indestructible until end of
    /// turn".
    fn lane_faults_instead_of_destruction(&mut self, mut p: Params) -> Option<()> {
        if p.has("Regeneration") {
            return None;
        }
        let valid = p.take("ValidCard")?;
        let with = p.take("ReplaceWith")?;
        let (api, mut first) = Params::parse(self.svars.get(with.trim())?)?;
        first.drop_prose();
        let next = first.take("SubAbility")?;
        let (then, mut second) = Params::parse(self.svars.get(next.trim())?)?;
        second.drop_prose();
        let instead = match (api.as_str(), then.as_str()) {
            ("RemoveCounter", "HealDamage")
                if first.take("Defined").as_deref() == Some("ReplacedCard")
                    && first.take("CounterNum").as_deref() == Some("All")
                    && second.take("Defined").as_deref() == Some("ReplacedCard") =>
            {
                let kind = super::counter_kind(first.take("CounterType")?.trim())?;
                format!("DestructionInstead::RemoveCountersAndHeal({kind})")
            }
            ("Sacrifice", "Pump")
                if matches!(first.take("Defined").as_deref(), None | Some("Self"))
                    && matches!(first.take("SacValid").as_deref(), None | Some("Self"))
                    && matches!(
                        second.take("Defined").as_deref(),
                        Some("ReplacedCard" | "Enchanted")
                    )
                    && second.take("KW").as_deref() == Some("Indestructible") =>
            {
                "DestructionInstead::SacrificeSourceForIndestructible".to_string()
            }
            _ => return None,
        };
        if !p.exhausted() || !first.exhausted() || !second.exhausted() {
            return None;
        }
        let filter = if valid == "Card.EnchantedBy" {
            "Filter::AttachedToBySource".to_string()
        } else {
            self.filter_expr(&valid)?
        };
        self.push_static_with_cond(
            &filter,
            &format!("Modifier::InsteadOfDestruction({instead})"),
            "",
        );
        Some(())
    }

    /// "If a creature you control would connive, instead you draw a card,
    /// then that creature connives."
    fn lane_faults_draw_before_conniving(&mut self, mut p: Params) -> Option<()> {
        let refused = "replacement `R: Event$ Connive`";
        let valid = p.take("ValidCard");
        let body = self.lane_faults_body(&mut p, "Draw");
        let connives = body.is_some_and(|mut draw| {
            let then = draw
                .take("SubAbility")
                .and_then(|name| Params::parse(self.svars.get(name.trim())?));
            matches!(draw.take("Defined").as_deref(), None | Some("You"))
                && matches!(draw.take("NumCards").as_deref(), None | Some("1"))
                && draw.exhausted()
                && then.is_some_and(|(api, mut then)| {
                    then.drop_prose();
                    api == "Connive"
                        && then.take("Defined").as_deref() == Some("ReplacedCard")
                        && then.exhausted()
                })
        });
        let Some(valid) = valid.filter(|_| connives && p.exhausted()) else {
            return self.deny(refused.to_string());
        };
        let filter = self.filter_expr(&valid)?;
        self.push_static_with_cond(&filter, "Modifier::DrawBeforeConniving", "");
        Some(())
    }

    /// "You don't lose unspent red mana as steps and phases end."
    pub(super) fn lane_faults_unspent_mana_stays(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        let who = match p.take("ValidPlayer").as_deref() {
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some("Player.Opponent" | "Opponent") => "PlayerRel::EachOpponent",
            Some(_) => return None,
        };
        let color = match p.take("ManaType") {
            None => "None".to_string(),
            Some(name) => format!("Some({})", mana_word(&name)?),
        };
        p.exhausted().then(|| {
            self.push_static_with_cond(
                "Filter::Any",
                &format!("Modifier::UnspentManaStays {{ who: {who}, color: {color} }}"),
                "",
            );
        })
    }

    /// "A legendary card with the same name as a legendary permanent you
    /// control": what stands after the word is a valid-string of its own.
    pub(super) fn lane_faults_shares_a_name(
        &self,
        which: &str,
        named: &str,
        card_zone: bool,
    ) -> Option<String> {
        if named.contains("sharesNameWith") || which.contains(',') || named.contains(',') {
            return None;
        }
        let which = self.filter_expr_in_zone(which, card_zone)?;
        let named = self.filter_expr(named)?;
        Some(format!(
            "Filter::And(&[{which}, Filter::SharesNameWithPermanent(&{named})])"
        ))
    }

    /// "The same name as a card in your graveyard", "as a nontoken
    /// permanent".
    pub(super) fn lane_faults_same_name(atom: &str) -> Option<String> {
        let whose = match atom.strip_prefix("sharesNameWith ")? {
            "YourGraveyard" => "SharesNameWithCardInGraveyard(&Filter::OwnedBy(PlayerRel::You))",
            "NonToken" => "SharesNameWithPermanent(&Filter::Not(&Filter::IsToken))",
            _ => return None,
        };
        Some(format!("Filter::{whose}"))
    }

    /// The unspent mana in your pool, as a P/T count.
    pub(super) fn lane_faults_pt_count(count: &str) -> Option<String> {
        let color = match count.strip_prefix("Count$ManaPool:")?.trim() {
            "All" => "None".to_string(),
            name => format!("Some({})", mana_word(name)?),
        };
        Some(format!("PtCount::UnspentMana({color})"))
    }

    /// "Prevent all but 1 of that damage" to you or to permanents: a
    /// permanent and its controller are dealt damage apart, so each has the
    /// line to itself.
    pub(super) fn lane_faults_you_and_permanents(valid: &str) -> Option<[String; 2]> {
        let (you, permanents): (Vec<&str>, Vec<&str>) = valid
            .split(',')
            .map(str::trim)
            .partition(|who| *who == "You");
        (you.len() == 1 && !permanents.is_empty())
            .then(|| ["You".to_string(), permanents.join(",")])
    }

    /// "As this land enters, you may behold a [quality]. If you don't, this
    /// land enters tapped." Beholding one you control shows nobody anything
    /// new, so controlling one is enough; a card in hand is revealed.
    pub(super) fn lane_faults_tapped_unless_behold(&mut self, cost: &str) -> Option<String> {
        let inner = cost.strip_prefix("Behold<")?.strip_suffix('>')?;
        self.enters_tapped_unless_reveal(inner)
            .and_then(|read| {
                Some(
                    read.strip_prefix("EnterModifier::TappedUnlessReveal(")?
                        .to_string(),
                )
            })
            .map(|filter| format!("EnterModifier::TappedUnlessRevealOrControl({filter}"))
    }
}

/// Costs that put cards of the payer's graveyard on the bottom of the
/// payer's library.
impl Tx<'_> {
    /// Costs that move cards of the payer's choice from one zone into another,
    /// one part for each card: `PutCardToLibFromGrave<N/P/FILTER>` and its
    /// twin for the hand (`P` is the place in the library, 0 on top and -1 on
    /// the bottom), `ExiledMoveToGrave<N/FILTER>` ("put a card an opponent
    /// owns from exile into that player's graveyard") and
    /// `ExileAnyGrave<N/FILTER>`. `None` when the token is another cost.
    pub(super) fn lane_faults_library_cost(&mut self, token: &str) -> Option<Option<Vec<String>>> {
        let (head, inner) = token.strip_suffix('>')?.split_once('<')?;
        if let Some(deed) = self.lane_faults_deed(head, inner) {
            return Some(Some(vec![format!("Do(CostDeed::{deed})")]));
        }
        let from = match head {
            "PutCardToLibFromGrave" => "YourGraveyard",
            "PutCardToLibFromHand" => "YourHand",
            "PutCardToLibFromBattlefield" => "Battlefield",
            "ExiledMoveToGrave" => "Exile",
            "ExileAnyGrave" => "AnyGraveyard",
            "ExileFromStack" => "YourSpells",
            "untapYType" => return Some(self.lane_faults_untapped(token, inner)),
            _ => return None,
        };
        if self.zones_burial(token).is_some() {
            return Some(self.deny(format!("cost `{token}` as a choice of its own")));
        }
        Some(self.lane_faults_moved_cards(token, from, inner))
    }

    /// `PayLife<X>` where X is something the board says, as "half your life,
    /// rounded up" (Lurking Evil) or "1 life for each card in your hand",
    /// whose words follow a slash. Only an activated ability's.
    pub(super) fn lane_faults_life_amount(&mut self, life: &str) -> Option<String> {
        let name = life.split('/').next()?;
        let counted = self.svars.get(name)?;
        if self.on_a_spell
            || self.trigger_mode.is_some()
            || !counted.starts_with("Count$")
            || counted.starts_with("Count$xPaid")
        {
            return None;
        }
        let amount = self.amount_or_count_ext(name)?;
        Some(format!("Do(CostDeed::PayLife(&{amount}))"))
    }

    /// A cost that asks nothing: `Mill<N>`, `Unattach<…>` of the Equipment
    /// that has or grants the ability, and `GainLife<N/Player.Other/*>`,
    /// where the star is every such player at once.
    fn lane_faults_deed(&self, head: &str, inner: &str) -> Option<String> {
        let number = |n: &str| n.parse::<u8>().ok().filter(|n| *n > 0);
        match (head, inner.split('/').next()?) {
            ("Mill", n) if !inner.contains('/') => Some(format!("Mill({})", number(n)?)),
            ("Unattach", "OriginalHost") if !self.on_a_spell => Some("UnattachGrantor".to_string()),
            ("Unattach", "CARDNAME" | "NICKNAME") if !self.on_a_spell => {
                Some("UnattachSelf".to_string())
            }
            ("GainLife", n) if inner.ends_with("/Player.Other/*") => {
                Some(format!("OthersGainLife({})", number(n)?))
            }
            _ => None,
        }
    }

    /// Whether this written cost moves a card to or from a library, which no
    /// mana ability does (CR 605.1a).
    pub(super) fn lane_faults_cost_moves_library(cost: &str) -> bool {
        [
            "ExileTopOfLibrary(",
            "CostDeed::Mill(",
            "PutSelfOnLibraryBottom",
            "CostTo::Library",
        ]
        .iter()
        .any(|part| cost.contains(part))
    }

    /// `untapYType<N/FILTER>`: "untap two tapped blue creatures you control",
    /// one part for each.
    fn lane_faults_untapped(&mut self, token: &str, inner: &str) -> Option<Vec<String>> {
        let mut fields = inner.split('/').map(str::trim);
        let count = fields.next().and_then(|n| n.parse::<usize>().ok());
        let (Some(count @ 1..=15), Some(spec)) = (count, fields.next()) else {
            return self.deny(format!("cost `{token}`"));
        };
        if self.on_a_spell || !spec.contains("YouCtrl") {
            return self.deny(format!("cost `{token}`"));
        }
        let expr = self.filter_expr(&spec.replace(';', ","))?;
        let name = self.body.filter_static("COST", &expr);
        Some(vec![format!("UntapOther(&{name})"); count])
    }

    pub(super) fn lane_faults_moved_cards(
        &mut self,
        token: &str,
        from: &str,
        inner: &str,
    ) -> Option<Vec<String>> {
        let mut fields = inner.split('/').map(str::trim);
        let count = fields.next().unwrap_or_default();
        let to = match from {
            "Exile" => "Graveyard",
            "AnyGraveyard" | "YourSpells" => "Exile",
            "YourHand" if token.starts_with("ExileFromHand<") => "Exile",
            _ => match fields.next() {
                Some("0") => "LibraryTop",
                Some("-1") => "LibraryBottom",
                _ => return self.deny(format!("cost `{token}`")),
            },
        };
        let Some(spec) = fields.next() else {
            return self.deny(format!("cost `{token}`"));
        };
        let Some(count) = count.parse::<usize>().ok().filter(|n| (1..=6).contains(n)) else {
            return self.deny(format!("a cost naming `{count}` objects"));
        };
        if matches!(spec, "CARDNAME" | "NICKNAME") {
            // Only what the ability is activated from can be itself.
            let there = match from {
                "YourGraveyard" => self.in_graveyard_activation,
                "Battlefield" => !self.in_graveyard_activation,
                _ => false,
            };
            if count != 1 || !there || to != "LibraryBottom" {
                return self.deny(format!("cost `{token}` naming itself"));
            }
            return Some(vec!["PutSelfOnLibraryBottom".to_string()]);
        }
        if from == "Battlefield" || spec.contains("Triggered") {
            return self.deny(format!("cost `{token}`"));
        }
        let (from, spec) = if from == "Exile" && spec.ends_with(".ExiledWithSource") {
            ("ExiledWithThis", spec.trim_end_matches(".ExiledWithSource"))
        } else {
            (from, spec)
        };
        let spec = if from == "YourSpells" {
            // Whose they are is the cost's own word.
            let spec = spec.replace("Spell.", "Card.").replace("+YouCtrl", "");
            if spec.contains("Self") || count != 1 {
                return self.deny(format!("cost `{token}`"));
            }
            spec
        } else {
            spec.to_string()
        };
        let expr = self.filter_expr_in_zone(&spec.replace(';', ","), true)?;
        let name = self.body.filter_static("COST", &expr);
        Some(vec![
            format!(
                "MoveCard(&MoveCost {{ from: CostFrom::{from}, to: CostTo::{to}, filter: &{name} }})"
            );
            count
        ])
    }
}

impl Tx<'_> {
    /// Whether the card's own words name an opponent as the one who is dealt
    /// combat damage, and nowhere any player.
    pub(super) fn lane_faults_only_an_opponent(&self) -> bool {
        self.oracle.contains("combat damage to an opponent")
            && !self.oracle.contains("damage to a player")
    }
}

/// Flashback costs beyond what [`Tx::cost_pieces`] spells.
impl Tx<'_> {
    /// The mana and the parts of a flashback cost, "behold three Elementals"
    /// as three parts, which the cast pays with three different cards.
    pub(super) fn lane_faults_flashback_cost(
        &mut self,
        rest: &str,
    ) -> Option<(String, Vec<String>)> {
        let several = |token: &str| {
            let (count, valid) = token.strip_prefix("Behold<")?.split_once('/')?;
            let count = count
                .parse::<usize>()
                .ok()
                .filter(|n| (2..=5).contains(n))?;
            Some((count, format!("Behold<1/{valid}")))
        };
        let tokens = super::cost_parts(rest);
        let Some((at, (count, one))) = tokens
            .iter()
            .enumerate()
            .find_map(|(at, token)| Some((at, several(token)?)))
        else {
            return self.lane_flashback_pieces(rest);
        };
        let mut others = tokens;
        others.remove(at);
        let (mana, mut parts) = self.lane_flashback_pieces(&others.join(" "))?;
        let beheld = self.parse_behold_cost_token(&one)?;
        parts.extend(vec![beheld; count]);
        Some((mana, parts))
    }
}

/// Prices that remove a counter of any kind, or have another player draw.
impl Tx<'_> {
    /// "Unless you remove a counter from a permanent you control".
    pub(super) fn lane_faults_price_of_a_counter(&mut self, raw: &str) -> Option<Option<Price>> {
        let alone =
            raw.starts_with("RemoveAnyCounter<1/Any/") && raw.find('>') == Some(raw.len() - 1);
        if !alone || !self.oracle.contains("unless you remove a counter") {
            return None;
        }
        let first = self.lane_faults_done_first(raw);
        Some(first.map(|first| Price::Together(Together::effects_only(first))))
    }

    /// `Draw<N/Player.X>` in an `UnlessCost$`, alone or beside other parts:
    /// "have target opponent draw three cards", "that player may draw a card".
    /// Those cards are drawn once the rest is paid.
    pub(super) fn lane_faults_price_with_draws(&mut self, raw: &str) -> Option<Option<Price>> {
        let start = raw.find("Draw<")?;
        let end = start + raw[start..].find('>')?;
        let (count, who) = raw[start + "Draw<".len()..end].split_once('/')?;
        let who = who.trim().strip_prefix("Player.")?;
        let who = match who {
            "targetedBy" => Some("PlayerRel::Chosen"),
            "TriggeredTarget" | "TriggeredPlayer" => self.player_rel(Some(who)),
            _ => None,
        };
        let (Some(who), Ok(count)) = (who, count.trim().parse::<u32>()) else {
            return Some(self.deny(format!("an unless-cost of `{raw}`")));
        };
        let first =
            format!("Effect::DrawCardsFor {{ amount: Amount::Fixed({count}), who: {who} }}");
        let rest = format!("{} {}", raw[..start].trim(), raw[end + 1..].trim());
        if rest.trim().is_empty() {
            return Some(Some(Price::Together(Together::effects_only(first))));
        }
        let read = self.cost_pieces(rest.trim()).and_then(|(mana, parts)| {
            let together = Together::of_parts(&parts).filter(|_| mana.is_empty());
            together.or_else(|| self.deny(format!("an unless-cost of `{raw}`")))
        });
        Some(read.map(|together| Price::Together(Together { first, ..together })))
    }
}

impl Tx<'_> {
    /// `ExileFromStack<1/Card.Self>` beside other parts: "you may exile this
    /// spell and four cards named … from your graveyard. If you do, …".
    pub(super) fn lane_faults_price_with_this_spell(&mut self, raw: &str) -> Option<Option<Price>> {
        const THIS: &str = "ExileFromStack<1/Card.Self>";
        if !self.on_a_spell || !raw.contains(THIS) {
            return None;
        }
        let rest = raw.replacen(THIS, "", 1);
        let read = self.cost_pieces(rest.trim()).and_then(|(mana, parts)| {
            Together::of_all(&mana, &parts)
                .and_then(|together| together.with_first("Effect::ExileSource".to_string()))
                .or_else(|| self.deny(format!("an unless-cost of `{raw}`")))
        });
        Some(read.map(Price::Together))
    }
}

/// A price of several parts paid while resolving, with what else the player
/// has happen as part of it ([`Price::Together`]).
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Together {
    /// The mana in its printed spelling, empty for none.
    mana: String,
    /// The other parts, equal ones side by side.
    parts: Vec<String>,
    /// Effects that are part of the price.
    first: String,
}

impl Together {
    /// A price that is only something the player has happen.
    fn effects_only(first: String) -> Self {
        Self {
            mana: String::new(),
            parts: Vec::new(),
            first,
        }
    }

    /// The parts of one price: at least two like parts that name an object,
    /// with at most one payment of life beside them. A price one of the
    /// smaller effects already spells is `None`.
    pub(super) fn of_parts(parts: &[String]) -> Option<Self> {
        let is_life = |part: &&String| part.starts_with("PayLife(");
        let (life, objects): (Vec<&String>, Vec<&String>) = parts.iter().partition(is_life);
        let part = objects.first()?;
        let single = asks_for_an_object(part) && !part.starts_with("TapN {");
        let several = objects.len() > 1 || !life.is_empty();
        (single && several && life.len() < 2 && objects.iter().all(|other| other == part)).then(
            || Self {
                parts: objects.into_iter().chain(life).cloned().collect(),
                ..Self::effects_only(String::new())
            },
        )
    }

    /// One part that names an object, for a price with a consequence on both
    /// answers.
    pub(super) fn of_one(part: &str) -> Option<Self> {
        let tapped = part
            .strip_prefix("TapN { filter: ")
            .and_then(|rest| rest.strip_suffix(" }"))
            .and_then(|rest| rest.split_once(", count: "));
        let parts = match tapped {
            Some((filter, count)) => {
                vec![format!("TapOther({filter})"); count.parse().ok()?]
            }
            None if asks_for_an_object(part) => vec![part.to_string()],
            None => return None,
        };
        Some(Self {
            parts,
            ..Self::effects_only(String::new())
        })
    }

    /// Any price made of mana, life, objects the player names and deeds that
    /// ask nothing. "Sacrifice this" is done first of what the price buys.
    pub(super) fn of_all(mana: &str, parts: &[String]) -> Option<Self> {
        let mut price = Self::effects_only(String::new());
        price.mana = mana.to_string();
        for part in parts {
            if part == "SacrificeSelf" || part == "Sacrifice(&Filter::This)" {
                if !price.first.is_empty() {
                    return None;
                }
                price.first = "Effect::SacrificeSelf".to_string();
            } else if part.starts_with("PutCounterOnOther")
                || !(asks_for_an_object(part)
                    || part.starts_with("CollectEvidence(")
                    || part.starts_with("PayLife(")
                    || part.starts_with("Do(CostDeed::Mill("))
            {
                return None;
            } else {
                price.parts.push(part.clone());
            }
        }
        Some(price)
    }

    /// Whether what dealt the event's damage is sacrificed for it.
    pub(super) fn sacrifices_the_event(&self) -> bool {
        self.first == "Effect::SacrificeEvent"
    }

    /// The same price with `first` done before anything it buys.
    fn with_first(self, first: String) -> Option<Self> {
        self.first.is_empty().then_some(Self { first, ..self })
    }

    /// The effect, with what follows each answer.
    pub(super) fn effect(&self, payer: &str, paid: &str, unpaid: &str) -> String {
        let mut parts = self.parts.clone();
        if !self.mana.is_empty() {
            parts.insert(0, format!("\"{}\"", self.mana));
        }
        let cost = if parts.is_empty() {
            "Cost::FREE".to_string()
        } else {
            format!("cost!({})", parts.join(", "))
        };
        // "You may collect evidence 4" alone buys nothing.
        let paid = [self.first.as_str(), paid]
            .into_iter()
            .filter(|effects| !effects.is_empty() && *effects != "Effect::Sequence(&[])")
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "Effect::PlayerMayPayTogether(&PriceTogether {{ player: {payer}, cost: {cost}, \
             paid: &[{paid}], unpaid: &[{unpaid}] }})"
        )
    }
}

impl Tx<'_> {
    /// `AB$ … | Cost$ …` run by a trigger, where no smaller price fits: "you
    /// may pay {1} and discard a card. If you do, …".
    ///
    /// Two costs are no cost of the DSL but something done first: the card
    /// the event put into a graveyard is exiled, and "you may draw two cards"
    /// draws them.
    pub(super) fn lane_faults_trigger_price(
        &mut self,
        body: &str,
    ) -> Option<(String, OptionalTriggerPrice)> {
        let lines: Vec<&str> = body.split(" | ").collect();
        let cost = lines
            .iter()
            .find_map(|part| part.strip_prefix("Cost$"))?
            .trim();
        // "You may … If you do, …": a card that prints one half without the
        // other does not offer a price.
        let printed = self.oracle.to_ascii_lowercase();
        let offered = printed.contains(" may ");
        let answered = [
            "if you do",
            "when you do",
            "if they do",
            "when they do",
            "if that player does",
        ]
        .iter()
        .any(|words| printed.contains(words));
        if offered != answered {
            return self.deny(format!(
                "a trigger's price `{cost}` the card does not offer"
            ));
        }
        let mut first = None;
        let mut asked = Vec::new();
        let mut evidence = Vec::new();
        for token in cost_parts(cost) {
            if token.starts_with("CollectEvidence<") {
                evidence.push(self.parse_collect_evidence_cost_token(&token)?);
                continue;
            }
            // The card says "other", its script does not.
            let token = if token.starts_with("tapXType<")
                && !token.contains("Other")
                && self.oracle.to_ascii_lowercase().contains("other untapped")
            {
                let kind = token.strip_suffix('>')?;
                let joint = if kind.contains('.') { '+' } else { '.' };
                format!("{kind}{joint}Other>")
            } else {
                token
            };
            match self.lane_faults_done_first(&token) {
                Some(_) if first.is_some() => return None,
                Some(done) => {
                    // "That creature" is what died, and its card is in
                    // exile once the price is paid.
                    if done == "Effect::ExileEventCardFromGraveyard" {
                        self.exiled_the_event_card = Some(false);
                    }
                    first = Some(done);
                }
                None => asked.push(token),
            }
        }
        let (mana, mut parts) = if asked.is_empty() {
            (String::new(), Vec::new())
        } else {
            self.cost_pieces(&asked.join(" "))?
        };
        parts.append(&mut evidence);
        let price = Together::of_all(&mana, &parts);
        let price = match first {
            Some(first) => price.and_then(|price| price.with_first(first)),
            None => price.filter(|price| !price.parts.is_empty() || !price.first.is_empty()),
        };
        let Some(price) = price else {
            return self.deny(format!("a trigger's price `{cost}`"));
        };
        let rest: Vec<&str> = lines
            .into_iter()
            .filter(|part| !part.starts_with("Cost$"))
            .collect();
        Some((rest.join(" | "), OptionalTriggerPrice::Together(price)))
    }
}

impl Tx<'_> {
    /// `Effect` with a `CantAttack` about players: "that player can't attack
    /// you or permanents you control during their next turn", "you can't
    /// attack that player this turn". Nothing is taken from `p` where it is
    /// another sentence.
    pub(super) fn lane_faults_player_cant_attack(
        &self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let mut read = p.clone();
        let body = self.svars.get(read.take("StaticAbilities")?.trim())?;
        let (mode, mut rule) = Params::parse(body)?;
        rule.drop_prose();
        if mode != "CantAttack" || rule.take("ValidCard").as_deref() != Some("Creature.YouCtrl") {
            return None;
        }
        let permanents = match rule.take("Target")?.as_str() {
            "Player.IsRemembered" => false,
            "Player.IsRemembered,Permanent.RememberedPlayerCtrl" => true,
            _ => return None,
        };
        let who = self.player_rel(read.take("EffectOwner").as_deref())?;
        let player = match read.take("RememberObjects")?.as_str() {
            "You" => "PlayerRel::You",
            "Targeted" | "TargetedPlayer"
                if target.is_some_and(|aimed| aimed.starts_with("TargetSpec::Player(")) =>
            {
                "PlayerRel::Chosen"
            }
            _ => return None,
        };
        let duration = match read.take("Duration").as_deref() {
            None => "UntilEndOfTurn",
            Some("UntilTheEndOfYourNextTurn") => "UntilEndOfYourNextTurn",
            Some(_) => return None,
        };
        if who == player || !rule.exhausted() || !read.exhausted() {
            return None;
        }
        *p = read;
        Some(vec![format!(
            "Effect::CantAttackPlayer {{ who: {who}, player: {player}, permanents: {permanents}, \
             duration: Duration::{duration} }}"
        )])
    }
}

/// "[This] gains 'This creature can't be blocked'": an ability it can lose,
/// not a rule about it. Gained for good, the plain keyword already is one
/// (`layers/restrictions.rs`).
pub(super) fn granted_rule(bit: &str, duration: &str) -> String {
    let rule = format!("Modifier::AddKeyword(KeywordSet::{bit})");
    if duration == "Duration::Indefinitely" {
        rule
    } else {
        format!("Modifier::GrantStatic {{ filter: &Filter::This, modifier: &{rule} }}")
    }
}

/// A cost is paid in the order it is written, so what taps the source or
/// touches its counters goes before what moves it, whatever order the script
/// names them in ("{T}, Return this to its owner's hand").
pub(super) fn the_source_leaves_last(parts: &mut Vec<String>) {
    let moves = |part: &String| {
        matches!(
            part.as_str(),
            "SacrificeSelf"
                | "DiscardSelf"
                | "ExileSelf"
                | "PutSelfOnLibraryBottom"
                | "ReturnSelfToHand"
        )
    };
    let needs = |part: &String| {
        matches!(
            part.as_str(),
            "TapSelf" | "UntapSelf" | "ExertSelf" | "RevealChosenPlayer" | "PayAttachedManaCost"
        ) || part.starts_with("RemoveCounterSelf")
            || part.starts_with("PutCounterSelf")
    };
    let Some(leaves) = parts.iter().position(moves) else {
        return;
    };
    let (first, last): (Vec<_>, Vec<_>) = parts.drain(leaves..).partition(needs);
    parts.extend(first);
    parts.extend(last);
}

/// `Activated.Loyalty` with more words: whose activation it is, and how many
/// counters it cost at least. Leaves plain `Activated.Loyalty` behind.
pub(super) fn loyalty_words(
    valid: &mut Option<String>,
    mut who: &'static str,
) -> (&'static str, Option<u16>) {
    let mut removed = None;
    let Some(more) = valid
        .as_deref()
        .and_then(|v| v.strip_prefix("Activated.Loyalty+"))
    else {
        return (who, None);
    };
    for word in more.split('+') {
        let least = word.strip_prefix("CountersRemovedToPayGE");
        match (word, who, least.and_then(|n| n.parse().ok())) {
            ("OppCtrl", "PlayerRel::EachPlayer", _) => who = "PlayerRel::EachOpponent",
            ("YouCtrl", "PlayerRel::EachPlayer", _) => who = "PlayerRel::You",
            (_, _, Some(n)) if removed.is_none() => removed = Some(n),
            _ => return (who, None),
        }
    }
    *valid = Some("Activated.Loyalty".to_string());
    (who, removed)
}
