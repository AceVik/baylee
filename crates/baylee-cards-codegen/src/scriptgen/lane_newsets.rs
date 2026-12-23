//! Sentences of the newest sets that the older rules do not read, where the
//! DSL has the effect.

use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// "[A player] looks at the top N cards of your library and separates
    /// them into a face-down pile and a face-up pile. [Another] chooses one":
    /// the look and the piles in two lines. `p` is the look; nothing here is
    /// refused, so a line of any other shape goes on to the older rule.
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
        if let Some(valid) = piles.take("ValidTgts") {
            self.chain_target(&api, &mut piles, &valid, chain, None)?;
        }
        let next = piles.take("SubAbility");
        let effect = self.face_down_and_face_up(&mut piles, &count, chain.target.as_deref())?;
        chain.effects.push(effect);
        self.chain_sub_ability(next, chain)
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
}
