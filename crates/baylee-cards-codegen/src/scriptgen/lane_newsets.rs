//! Sentences of the newest sets that the older rules do not read, where the
//! DSL has the effect.

use super::{Chain, Params, Tx};

/// The player an Aura or a Curse is attached to, as a filter names them.
pub(super) fn enchanted_player(raw: &str) -> Option<&'static str> {
    Some(match raw {
        "You" | "Player.You" => "PlayerRel::You",
        "Opponent" | "Player.Opponent" => "PlayerRel::EachOpponent",
        "Player.EnchantedBy" => "PlayerRel::EnchantedPlayer",
        _ => return None,
    })
}

impl Tx<'_> {
    /// "[A player] looks at the top N cards of your library and separates
    /// them into a face-down pile and a face-up pile. [Another] chooses one":
    /// the look and the piles in two lines. `p` is the look; nothing here is
    /// refused and `chain` changes only once all of it is read, so a line of
    /// any other shape goes on to the older rule as it was.
    pub(super) fn newsets_look_and_separate(
        &mut self,
        p: &Params,
        sub: Option<&str>,
        targets_here: bool,
        chain: &mut Chain,
    ) -> Option<()> {
        let mut p = p.clone();
        p.drop_prose();
        let looked_at = p.take("NoReveal").as_deref() == Some("True")
            && p.take("RememberPeeked").as_deref() == Some("True")
            && matches!(p.take("Defined").as_deref(), None | Some("You"));
        // Whose look it is, the pile line says: who separates has seen them.
        let by_another = match p.take("NoPeek").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let count = p.take("PeekAmount")?;
        if targets_here || !looked_at || !p.exhausted() {
            return None;
        }
        let (api, mut piles) = Params::parse(self.svars.get(sub?.trim())?)?;
        piles.drop_prose();
        if api != "TwoPiles"
            || piles.take("DefinedCards").as_deref() != Some("Remembered")
            || (piles.peek("Separator") == Some("You")) == by_another
        {
            return None;
        }
        let mut read = chain.clone();
        if let Some(valid) = piles.take("ValidTgts") {
            self.chain_target(&api, &mut piles, &valid, &mut read, None)?;
        }
        let next = piles.take("SubAbility");
        let effect = self.face_down_and_face_up(&mut piles, &count, read.target.as_deref())?;
        read.effects.push(effect);
        self.chain_sub_ability(next, &mut read)?;
        *chain = read;
        Some(())
    }

    /// The same sentence in one line that names the cards itself.
    pub(super) fn newsets_separate_top(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let mut piles = p.clone();
        let count = piles
            .take("DefinedCards")?
            .strip_prefix("Top_")?
            .strip_suffix("_OfLibrary")?
            .to_string();
        let effect = self.face_down_and_face_up(&mut piles, &count, target)?;
        *p = piles;
        Some(vec![effect])
    }

    fn face_down_and_face_up(
        &mut self,
        piles: &mut Params,
        count: &str,
        target: Option<&str>,
    ) -> Option<String> {
        if piles.take("FaceDown").as_deref() != Some("One")
            || !matches!(piles.take("Defined").as_deref(), None | Some("You"))
            || !matches!(piles.take("Zone").as_deref(), None | Some("Library"))
        {
            return None;
        }
        let separator = match piles.take("Separator")?.as_str() {
            "You" => "PlayerRel::You",
            "Opponent" if target.is_none() => "PlayerRel::Opponent",
            "Targeted" | "TargetedPlayer" if target == Some("TargetSpec::AnyOpponent") => {
                "PlayerRel::Chosen"
            }
            _ => return None,
        };
        let chooser = match piles.take("Chooser")?.as_str() {
            "You" => "PlayerRel::You",
            "Opponent" => "PlayerRel::Opponent",
            _ => return None,
        };
        let count = self.amount_or_count_ext(count)?;
        let chosen = self.library_remembered_pile_move(&piles.take("ChosenPile")?)?;
        let other = self.library_remembered_pile_move(&piles.take("UnchosenPile")?)?;
        if !piles.exhausted() {
            return None;
        }
        let put = |to: &str| {
            format!(
                "&[Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Found, \
                 filter: &Filter::Any, min: 0, max: Amount::Fixed(0), reveal_chosen: false, \
                 movement: ChooseMove::None, not_chosen_movement: {to}, then: &[], \
                 for_unchosen: &[] }}]"
            )
        };
        Some(format!(
            "Effect::SeparateFaceDownAndFaceUp {{ separator: {separator}, \
             pile_chooser: {chooser}, library: PlayerRel::You, count: {count}, \
             chosen_pile: {}, unchosen_pile: {} }}",
            put(chosen),
            put(other)
        ))
    }

    /// "If [a player] would lose life, they lose twice that much life
    /// instead", from whatever they would lose it.
    pub(super) fn newsets_twice_the_life(&mut self, mut p: Params) -> Option<()> {
        let who = match p.take("ValidPlayer").as_deref() {
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some("Player.EnchantedBy") => "PlayerRel::EnchantedPlayer",
            Some(_) => return None,
        };
        let mut body = self.lane_faults_body(&mut p, "ReplaceEffect")?;
        let value = body.take("VarValue")?;
        let value = self.svars.get(value.trim()).unwrap_or(&value).trim();
        if value != "ReplaceCount$Amount/Twice"
            || body.take("VarName").as_deref() != Some("Amount")
            || !body.exhausted()
        {
            return None;
        }
        let mut cond = self.static_conditions(&mut p, "twice the life lost with `CheckSVar`")?;
        match p.take("PlayerTurn").as_deref() {
            None => {}
            Some("True") if cond.is_empty() => {
                cond = ", condition = Some(Condition::YourTurn)".to_string();
            }
            Some(_) => return None,
        }
        p.exhausted().then(|| {
            self.push_static_with_cond(
                "Filter::Any",
                &format!("Modifier::DoesInstead(DeedInstead::LoseTwiceTheLife {{ who: {who} }})"),
                &cond,
            );
        })
    }

    /// "If you would create one or more tokens, you may instead create that
    /// many …": a token of its own, copies of the permanent this is attached
    /// to, or copies of one the player chooses. `p` is the replacement
    /// without its body, `body` the body without its `Type$`.
    pub(super) fn newsets_may_create_instead(
        &mut self,
        mut p: Params,
        valid_token: Option<&str>,
        valid_player: Option<&str>,
        mut body: Params,
    ) -> Option<()> {
        let yours = matches!(
            (valid_token, valid_player),
            (None, Some("You"))
                | (
                    Some("Permanent.YouCtrl" | "Card.YouCtrl"),
                    None | Some("You")
                )
        );
        let applies = yours
            && p.take("Optional").as_deref() == Some("True")
            && matches!(p.take("Layer").as_deref(), None | Some("Copy"));
        let mut clauses = Vec::new();
        match p.take("PlayerTurn").as_deref() {
            None => {}
            Some("True") => clauses.push("Condition::YourTurn".to_string()),
            Some(_) => return None,
        }
        if p.peek("IsPresent") == Some("Card.Self+AttachedTo Creature") {
            p.take("IsPresent");
            clauses.push("Condition::AttachedMatches(&Filter::CREATURE)".to_string());
        }
        if let Some(count) = p.take("CheckSVar") {
            let bound = p.take("SVarCompare").unwrap_or_else(|| "GE1".to_string());
            clauses.push(self.svar_condition_clause(&count, &bound)?);
        }
        let condition = match clauses.as_slice() {
            [] => "None".to_string(),
            [one] => format!("Some({one})"),
            several => format!("Some(Condition::All(&[{}]))", several.join(", ")),
        };
        let script = body.take("TokenScript")?;
        let choices = body.take("ValidChoices");
        if !applies || !p.exhausted() || !body.exhausted() {
            return None;
        }
        let instead = match (script.as_str(), choices.as_deref()) {
            ("Chosen", Some("Card.EquippedBy" | "Card.EnchantedBy")) => {
                "TokensInstead::CopiesOfAttached".to_string()
            }
            ("Chosen", Some(choices)) => {
                let filter = self.filter_expr(choices)?;
                let filter = self.body.filter_static("ORIGINAL", &filter);
                format!("TokensInstead::CopiesOfChosen(&{filter})")
            }
            (script, None) if !script.contains(',') => {
                let token = self.resolve_token_body(script)?;
                format!(
                    "TokensInstead::Token(&generated_tokens::{})",
                    token.constant
                )
            }
            _ => return None,
        };
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::MayCreateTokensInstead {{ \
             controller_filter: &Filter::ControlledByYou, instead: {instead}, \
             condition: {condition} }})"
        ));
        Some(())
    }
}
