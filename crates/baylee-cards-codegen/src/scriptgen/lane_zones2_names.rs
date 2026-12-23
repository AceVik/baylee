//! A card name chosen as the ability resolves, and what is then looked
//! through for it.
use super::lane_zones2::Aim;
use super::{Chain, Params, Tx};

/// The player a line's own `ValidTgts$` names.
const THEM: &str = "PlayerRel::Chosen";

impl Tx<'_> {
    /// "Choose a card name …" and what the name is looked for in.
    pub(super) fn zones2_names_a_card(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let who = match (p.take("Defined").as_deref(), aim.is_here()) {
            (None | Some("You"), false) => "PlayerRel::You",
            (None, true) => THEM,
            _ => return None,
        };
        p.claim_label("ValidDescription", "ValidCards");
        let (types, not_types, not_supertypes) =
            self.parse_name_card_filter(p.take("ValidCards").as_deref())?;
        if !p.exhausted() {
            return None;
        }
        let named = format!(
            "Effect::ChooseCardName {{ player: {who}, types: {types}, excluded_types: \
             {not_types}, excluded_supertypes: {not_supertypes}, remember: false }}"
        );
        let (api, step) = self.named_step(sub.as_deref())?;
        let then = match api.as_str() {
            "Reveal" if aim.is_nobody() => self.zones2_named_at_random(sub, chain)?,
            "RevealHand" if aim.is_nobody() => self.zones2_named_in_hand(sub, chain)?,
            "Dig" if aim.is_here() => self.zones2_named_on_top(sub, chain)?,
            "DigUntil" if aim.is_nobody() => self.zones2_named_deeper(step, sub, chain)?,
            "ChooseNumber" if aim.is_nobody() => self.zones2_named_that_often(sub, chain)?,
            _ => return None,
        };
        Some(std::iter::once(named).chain(then).collect())
    }

    /// The filter for a card with the chosen name.
    fn zones2_the_name(&mut self) -> String {
        self.body.filter_static("NAMED", "Filter::NamedBySource")
    }

    /// A step done only if a card with the name was among those revealed,
    /// without that condition. `sub` is then what comes after it.
    fn zones2_if_it_was_named(
        &mut self,
        sub: &mut Option<String>,
        times: &[&str],
    ) -> Option<String> {
        let (api, mut step) = self.named_step(sub.take().as_deref())?;
        if step.take("ConditionDefined")? != "Remembered"
            || step.take("ConditionPresent")? != "Card.NamedCard"
            || !times.contains(&step.take("ConditionCompare")?.as_str())
        {
            return None;
        }
        *sub = step.take("SubAbility");
        self.zones2_forgotten(sub);
        Some(step.to_node_spec(&api))
    }

    fn zones2_revealed_by_that_name(&mut self, then: &[String]) -> String {
        let name = self.zones2_the_name();
        format!(
            "Effect::IfCondition {{ condition: Condition::AmountAtLeast(Amount::ThisWay(\
             ThisWay::Revealed(&{name})), 1), then: &[{}], otherwise: &[] }}",
            then.join(", ")
        )
    }

    /// "… then reveal a card at random from your hand. If that card has the
    /// chosen name, …"
    fn zones2_named_at_random(
        &mut self,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let (_, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        Self::zones2_says(
            &mut step,
            &[
                ("Random", "True"),
                ("RememberRevealed", "True"),
                ("?Defined", "You"),
            ],
        )?;
        let hit = self.zones2_if_it_was_named(sub, &["EQ1", "GE1"])?;
        let hit = self.zones2_apart(&hit, chain)?;
        let hit = self.zones2_revealed_by_that_name(&hit);
        Some(vec![
            "Effect::RevealRandomFromHand { who: PlayerRel::You, count: Amount::Fixed(1) }"
                .to_string(),
            hit,
        ])
    }

    /// "… That player reveals their hand. If a card with the chosen name is
    /// revealed this way, …"
    fn zones2_named_in_hand(
        &mut self,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let (_, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        let caught =
            Self::zones2_says(&mut step, &[("Defined", "*"), ("RememberRevealed", "True")])?;
        let who = self.wave11_player_of_line(Some(&caught[0]), None, false)?;
        let hit = self.zones2_if_it_was_named(sub, &["GE1"])?;
        let hit = self.zones2_apart(&hit, chain)?;
        let hit = self.zones2_revealed_by_that_name(&hit);
        Some(vec![format!("Effect::RevealHand {{ who: {who} }}"), hit])
    }

    /// "Target player chooses a card name, then reveals the top card of
    /// their library. If that card has the chosen name, that player puts it
    /// into their hand. Otherwise, they put it into their graveyard and …"
    fn zones2_named_on_top(
        &mut self,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let (_, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        Self::zones2_says(
            &mut step,
            &[
                ("DigNum", "1"),
                ("Defined", "Targeted"),
                ("ChangeNum", "All"),
                ("ChangeValid", "Card.NamedCard"),
                ("DestinationZone2", "Graveyard"),
                ("Reveal", "True"),
                ("RememberChanged", "True"),
            ],
        )?;
        let miss = self.zones2_if_it_was_named(sub, &["EQ0"])?;
        let before = chain.target.clone();
        let miss = self.zones2_apart(&miss, chain)?;
        (chain.target == before).then(|| {
            vec![format!(
                "Effect::RevealTopByNameThen {{ player: {THEM}, matched: SearchDest::Hand, \
                 otherwise: SearchDest::Graveyard, otherwise_effects: &[{}] }}",
                miss.join(", ")
            )]
        })
    }

    /// "Target player reveals cards from the top of their library until a
    /// card with that name is revealed. If it is, that player puts the rest
    /// of the revealed cards into their graveyard and puts the card with the
    /// chosen name on top of their library. Otherwise, the player shuffles."
    fn zones2_named_deeper(
        &mut self,
        mut step: Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        *sub = step.take("SubAbility");
        self.zones2_targets_a_player("DigUntil", &mut step, chain)?;
        Self::zones2_says(
            &mut step,
            &[
                ("Valid", "Card.NamedCard"),
                ("NoMoveFound", "True"),
                ("FoundDestination", "Library"),
                ("FoundLibraryPosition", "0"),
                ("RevealedDestination", "Graveyard"),
                ("NoneFoundDestination", "Library"),
                ("NoneFoundLibraryPosition", "0"),
                ("Shuffle", "True"),
                ("ShuffleCondition", "NoneFound"),
            ],
        )?;
        let name = self.zones2_the_name();
        Some(vec![format!(
            "Effect::IfCondition {{ condition: Condition::AmountAtLeast(Amount::CountOf {{ \
             filter: &{name}, zone: ZoneSel::LibraryOf({THEM}) }}, 1), then: &[\
             Effect::RevealUntilNamed {{ player: {THEM}, matched: SearchDest::TopOfLibrary, \
             otherwise: SearchDest::Graveyard }}], otherwise: &[{}, \
             Effect::ShuffleLibrary {{ who: {THEM} }}] }}",
            whole_library_shown()
        )])
    }

    /// "Choose a nonland card name and a number greater than 0. Target
    /// player reveals their library. If that library contains exactly the
    /// chosen number of cards with the chosen name, …"
    fn zones2_named_that_often(
        &mut self,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let (api, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        let number = self.zones2_apart(&step.to_node_spec(&api), chain)?;
        if chain.target.is_some() {
            return None;
        }
        let (api, mut step) = self.named_step(sub.take().as_deref())?;
        *sub = step.take("SubAbility");
        if api != "PeekAndReveal" {
            return None;
        }
        self.zones2_targets_a_player(&api, &mut step, chain)?;
        let caught = Self::zones2_says(
            &mut step,
            &[
                ("PeekAmount", "*"),
                ("NoPeek", "True"),
                ("RememberRevealed", "True"),
            ],
        )?;
        if !self.zones2_number_is(&caught[0], &["TargetedPlayer$CardsInLibrary"]) {
            return None;
        }
        let compare = self
            .named_step(sub.as_deref())?
            .1
            .take("ConditionCompare")?;
        let chosen = compare.strip_prefix("EQ")?;
        if !self.zones2_number_is(chosen, &["Count$ChosenNumber"]) {
            return None;
        }
        let hit = self.zones2_if_it_was_named(sub, &[&compare])?;
        let hit = self.zones2_apart(&hit, chain)?;
        let name = self.zones2_the_name();
        Some(
            number
                .into_iter()
                .chain([
                    whole_library_shown(),
                    format!(
                        "Effect::IfCondition {{ condition: Condition::AmountCompare {{ left: \
                         &Amount::CountOf {{ filter: &{name}, zone: ZoneSel::LibraryOf({THEM}) }}, \
                         op: AmountCmp::Equal, right: &Amount::ResolutionChosenNumber }}, \
                         then: &[{}], otherwise: &[] }}",
                        hit.join(", ")
                    ),
                ])
                .collect(),
        )
    }
}

/// The targeted player reveals their library.
fn whole_library_shown() -> String {
    format!(
        "Effect::RevealTop {{ player: {THEM}, count: Amount::LibrarySize({THEM}), \
         filter: &Filter::Any, if_matches: &[], otherwise: &[] }}"
    )
}
