//! "Search its controller's graveyard, hand, and library for any number of
//! cards with the same name as that creature and exile them. Then that player
//! shuffles.": a script searches the three zones one after another, the card
//! asks one question about all of them.

use super::lane_zones::{captured, set, spec_of};
use super::{Chain, Params, Tx};

const GATE: [&str; 5] = [
    "Condition",
    "ConditionDefined",
    "ConditionPresent",
    "ConditionCompare",
    "ConditionZone",
];

/// The three steps as one search.
#[derive(PartialEq, Eq)]
struct Search {
    /// Whose zones, as the script names the player.
    whose: String,
    /// Which cards, as the script names them.
    kind: String,
    /// The condition the steps share.
    gate: Vec<(&'static str, String)>,
}

struct ByName {
    search: Search,
    /// The player the first step aims at.
    target: Option<String>,
    /// Which zones' cards are remembered, and which imprinted.
    remembered: [bool; 3],
    imprinted: [bool; 3],
    /// The steps' names, and what follows them.
    steps: Vec<String>,
    next: Option<String>,
}

impl Tx<'_> {
    /// "Target player reveals their hand, then you choose a nonland card from
    /// it": the choice alone, whose card the next steps speak of.
    pub(super) fn zones_chooses_from_their_hand(&mut self, p: &mut Params) -> Option<Vec<String>> {
        p.take("ChoiceZone");
        let choices = p.take("Choices")?;
        let (kinds, whose) = [
            ("+TargetedPlayerCtrl+inZoneHand", "Targeted"),
            ("+OwnedBy TriggeredTarget", "TriggeredTarget"),
        ]
        .into_iter()
        .find_map(|(suffix, whose)| Some((choices.strip_suffix(suffix)?, whose)))?;
        if p.take("Mandatory")? != "True"
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || !matches!(p.take("Amount").as_deref(), None | Some("1"))
            || !self.zones_prints(&[" reveals their hand"])
            || !self.zones_prints(&["you choose a"])
        {
            return None;
        }
        self.zones_from_hand(kinds, whose, 1, "ChooseMove::None")
    }

    /// "Target opponent reveals their hand. You choose a nonland card from it
    /// and exile that card." and "look at target opponent's hand. You may
    /// exile a nonland card from it.", each in one step of the script.
    pub(super) fn zones_exiles_from_their_hand(
        &mut self,
        p: &mut Params,
    ) -> Option<(Vec<String>, Vec<String>)> {
        if p.take("Chooser")? != "You"
            || !matches!(p.take("DefinedPlayer").as_deref(), None | Some("Targeted"))
            || p.take("ChangeNum")? != "1"
            || p.has("Hidden")
        {
            return None;
        }
        let kinds = p.take("ChangeType")?;
        if !p.has("Mandatory") {
            let looks = self
                .zones_prints(&["look at target opponent's hand. you may exile a nonland card"]);
            return (looks && kinds == "Card.nonLand")
                .then(|| self.zones_from_hand(&kinds, "Targeted", 0, "ChooseMove::Exile"))
                .flatten()
                .map(|chosen| (vec!["Effect::LookAtChosenHand".to_string()], chosen));
        }
        if p.take("Mandatory")? != "True"
            || !self.zones_prints(&["opponent reveals their hand. you choose a"])
            || !self.zones_prints(&["exile that card"])
        {
            return None;
        }
        Some((
            vec!["Effect::RevealHand { who: PlayerRel::Chosen }".to_string()],
            self.zones_from_hand(&kinds, "Targeted", 1, "ChooseMove::Exile")?,
        ))
    }

    fn zones_from_hand(
        &mut self,
        kinds: &str,
        whose: &str,
        min: u8,
        to: &str,
    ) -> Option<Vec<String>> {
        let whose = self.zones_named_player(whose, true)?;
        let filter = self.filter_expr_in_zone(kinds, true)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        Some(vec![format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::Hand({whose}), \
             filter: &{name}, min: {min}, max: Amount::Fixed(1), movement: {to}, then: &[] }}"
        )])
    }

    /// Reads the steps from `first` on; nothing where they are another thing.
    fn zones_by_name_steps(&self, first: Option<&str>) -> Option<ByName> {
        let mut next = first.map(str::to_string);
        let mut found: Option<ByName> = None;
        for (at, zone) in ["Graveyard", "Hand", "Library"].into_iter().enumerate() {
            let name = next.take()?;
            let (api, mut step) = self.named_step(Some(&name))?;
            next = step.take("SubAbility");
            step.take("AlreadyRevealed");
            step.take("IsCurse");
            let target = step.take("ValidTgts");
            let search = Search {
                whose: step
                    .take("DefinedPlayer")
                    .or_else(|| step.take("Defined"))
                    .or_else(|| target.as_ref().map(|_| "Targeted".to_string()))?
                    .replace("TargetedPlayer", "Targeted"),
                kind: step.take("ChangeType")?,
                gate: GATE
                    .into_iter()
                    .filter_map(|key| Some((key, step.take(key)?)))
                    .collect(),
            };
            let everything = api == "ChangeZoneAll" && at == 0;
            if step.take("Origin")? != zone
                || step.take("Destination")? != "Exile"
                || !(everything
                    || (api == "ChangeZone"
                        && step.take("Chooser")? == "You"
                        && self.zones_counts_as_printed(&step.take("ChangeNum")?)))
                || !matches!(step.take("Hidden").as_deref(), None | Some("True"))
                || (at == 2 && step.take("Shuffle")? != "True")
                || (at > 0 && target.is_some())
            {
                return None;
            }
            let remembered = step.take("RememberChanged").as_deref() == Some("True");
            let imprinted = step.take("Imprint").as_deref() == Some("True");
            if !step.exhausted() {
                return None;
            }
            let all = found.get_or_insert_with(|| ByName {
                search: Search {
                    whose: search.whose.clone(),
                    kind: search.kind.clone(),
                    gate: search.gate.clone(),
                },
                target,
                remembered: [false; 3],
                imprinted: [false; 3],
                steps: Vec::new(),
                next: None,
            });
            if all.search != search {
                return None;
            }
            all.remembered[at] = remembered;
            all.imprinted[at] = imprinted;
            all.steps.push(name);
        }
        let mut all = found?;
        all.next = next;
        Some(all)
    }

    /// Whether three searches for the cards of one name follow.
    pub(super) fn zones_are_by_name_steps(&self, first: Option<&str>) -> bool {
        self.zones_by_name_steps(first).is_some()
    }

    /// Whether the number a step asks for is the printed one: as many as the
    /// zone holds, or four less those found before.
    fn zones_counts_as_printed(&self, count: &str) -> bool {
        let four = self.zones_prints(&["for up to four cards with "]);
        let body = self.svars.get(count.trim()).map_or(count, String::as_str);
        if body.trim() == "4" || body.contains("NMinus.4") {
            return four;
        }
        !four
            && ["$CardsInGraveyard", "$CardsInHand", "$CardsInLibrary"]
                .iter()
                .any(|zone| body.trim().ends_with(zone))
    }

    /// "All", "any number of" or "up to four", as the card prints it.
    fn zones_exile_named(&self, whose: &str, from_hand: bool) -> Option<String> {
        if !self.zones_prints(&["graveyard, hand, and library"])
            || !self.zones_prints(&["player shuffles"])
        {
            return None;
        }
        let printed = [
            ("for all cards with ", "None", true),
            ("for any number of cards with ", "None", false),
            ("for up to four cards with ", "Some(4)", false),
        ];
        let mut said = printed
            .iter()
            .filter(|(words, ..)| self.zones_prints(&[words]));
        let (_, most, all) = said.next()?;
        said.next().is_none().then(|| {
            format!(
                "Effect::ExileNamed {{ whose: {whose}, most: {most}, all: {all}, \
                 from_hand: {from_hand} }}"
            )
        })
    }

    /// Whose zones are searched.
    fn zones_named_player(&self, whose: &str, remembered: bool) -> Option<&'static str> {
        let owner = self.zones_prints(&["search its owner's graveyard"]);
        Some(match whose {
            "TargetedController" if owner => "PlayerRel::OwnerOfTarget",
            "TargetedController"
                if self.zones_prints(&[
                    "search its controller's graveyard",
                    "library of that spell's controller",
                ]) =>
            {
                "PlayerRel::ControllerOfTarget"
            }
            "Targeted" => "PlayerRel::Chosen",
            "TriggeredTarget" => self
                .wave11_player_of_line(Some(whose), None, false)
                .filter(|who| *who == "PlayerRel::DamagedPlayer")?,
            "RememberedController" if remembered && owner => "PlayerRel::OwnerOfEvent",
            _ => return None,
        })
    }

    /// The search and what is done for each card exiled from the hand.
    fn zones_search_and_count(&mut self, by: &mut ByName, whose: &str) -> Option<String> {
        const HAND: [bool; 3] = [false, true, false];
        let counted = |this: &Self, name: &str| match this.svars.get(name.trim())?.trim() {
            "Remembered$Amount" | "Count$RememberedSize" => Some(by.remembered == HAND),
            "Imprinted$Amount" => Some(by.imprinted == HAND),
            _ => None,
        };
        let per_card = self.zones_prints(&[" for each card exiled from their hand this way"]);
        let after = self
            .named_step(by.next.as_deref())
            .filter(|(api, _)| matches!(api.as_str(), "Draw" | "Token"));
        let Some((api, mut step)) = after else {
            return if per_card {
                None
            } else {
                self.zones_exile_named(whose, false)
            };
        };
        let next = step.take("SubAbility");
        for (key, _) in &by.search.gate {
            step.take(key);
        }
        let (player, amount) = if api == "Draw" {
            ("Defined", "NumCards")
        } else {
            ("TokenOwner", "TokenAmount")
        };
        if !per_card
            || step.take(player)?.replace("TargetedPlayer", "Targeted") != by.search.whose
            || !counted(self, &step.take(amount)?)?
        {
            return None;
        }
        let then = if api == "Draw" {
            if !step.exhausted() {
                return None;
            }
            format!("Effect::DrawCardsFor {{ who: {whose}, amount: Amount::RememberedCount }}")
        } else {
            let mut tokens = Chain {
                target: Some("TargetSpec::AnyOpponent".to_string()),
                ..Chain::default()
            };
            set(&mut step, "TokenOwner", "Targeted");
            set(&mut step, "TokenAmount", "1");
            self.chain(&spec_of(&api, &step), &mut tokens)?;
            let [token] = tokens.effects.as_slice() else {
                return None;
            };
            let one = "amount: Amount::Fixed(1)";
            (token.starts_with("Effect::CreateTokensFor { player: PlayerRel::Chosen,")
                && token.matches(one).count() == 1)
                .then(|| token.replace(one, "amount: Amount::RememberedCount"))?
        };
        by.next = next;
        Some(captured(&self.zones_exile_named(whose, true)?, &then))
    }

    /// The condition the steps share, around their effect.
    fn zones_gated(&mut self, gate: &[(&'static str, String)], effect: String) -> Option<String> {
        if gate.is_empty() {
            return Some(effect);
        }
        let mut probe = Params {
            entries: vec![("LifeAmount".to_string(), "1".to_string())],
            ..Params::parse("DB$ GainLife | LifeAmount$ 1")?.1
        };
        for (key, value) in gate {
            set(&mut probe, key, value);
        }
        let mut read = Chain::default();
        self.chain(&spec_of("GainLife", &probe), &mut read)?;
        let [read] = read.effects.as_slice() else {
            return None;
        };
        let (before, after) = read.split_once("Effect::gain_life(1)").or_else(|| {
            let (before, rest) = read.split_once("Effect::GainLife {")?;
            Some((before, rest.split_once('}')?.1))
        })?;
        Some(format!("{before}{effect}{after}"))
    }

    /// The steps behind a card this resolution chose or exiled: "for any
    /// number of cards with the same name as that card". Returns what follows
    /// and the steps it read.
    pub(super) fn zones_by_name_of_remembered(
        &mut self,
        first: &str,
        chain: &mut Chain,
    ) -> Option<(Vec<String>, Option<String>)> {
        self.capture_scope.as_ref()?;
        let mut by = self.zones_by_name_steps(Some(first))?;
        if by.search.kind != "Remembered.sameName"
            || by.target.is_some()
            || self.zones_prints(&["choose target card in a graveyard"])
            || !self.zones_prints(&[
                "cards with the same name as the exiled card",
                "cards with the same name as the chosen card",
                "cards with the same name as that card",
                "cards with that name",
            ])
        {
            return None;
        }
        let whose = self.zones_named_player(&by.search.whose, true)?;
        let mut gate = std::mem::take(&mut by.search.gate);
        // "If the exiled card is a God card."
        let which = if gate.first() == Some(&("ConditionDefined", "Remembered".to_string())) {
            let [_, (_, kinds), more @ ..] = gate.as_slice() else {
                return None;
            };
            if more
                .iter()
                .any(|(key, value)| *key != "ConditionCompare" || value != "GE1")
                || !self.zones_prints(&["if the exiled card is a"])
            {
                return None;
            }
            let filter = self.filter_expr_in_zone(kinds, true)?;
            gate = Vec::new();
            // A token that was exiled is no card (CR 111.6).
            let filter = format!("Filter::And(&[Filter::Not(&Filter::IsToken), {filter}])");
            Some(self.body.filter_static("WHICH", &filter))
        } else {
            None
        };
        let search = self.zones_search_and_count(&mut by, whose)?;
        if which.is_none() && gate.is_empty() {
            chain
                .effects
                .extend(["Effect::NameOfRemembered".to_string(), search]);
            return Some((by.steps, by.next));
        }
        let effect = self.zones_gated(
            &gate,
            match which {
                Some(which) => format!(
                    "Effect::ForEachRemembered {{ filter: &{which}, effects: &[\
                     Effect::NameOfRemembered, {search}] }}"
                ),
                // Without a card the zones are searched and the library is
                // shuffled all the same (CR 701.23c).
                None => format!("Effect::NameOfRemembered, {search}"),
            },
        )?;
        chain.effects.push(effect);
        Some((by.steps, by.next))
    }

    /// Such a search behind the spell's target or behind a name its
    /// controller chose.
    pub(super) fn zones_by_name(
        &mut self,
        api: &str,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        if self.capture_scope.is_some() || !chain.effects.is_empty() {
            return None;
        }
        let sub = p.take("SubAbility");
        if api == "NameCard" {
            return self.zones_by_chosen_name(&p, sub.as_deref(), chain);
        }
        let mut by = self.zones_by_name_steps(sub.as_deref())?;
        if by.target.is_some()
            || !self.zones_prints(&[" cards with the same name as that "])
            || !p.has("ValidTgts")
        {
            return None;
        }
        let whose = self.zones_named_player(&by.search.whose, false)?;
        // "Choose target card in a graveyard": the search exiles it, and the
        // script does so first.
        let in_a_graveyard = p.take("RememberTargets").as_deref() == Some("True");
        if in_a_graveyard {
            p.take("ForgetOtherTargets");
        }
        // "With the same name as that land": the name it had, which is not
        // the one of the card in exile where it was a copy.
        let as_it_was = !in_a_graveyard
            && by.search.kind == "Remembered.sameName"
            && api == "ChangeZone"
            && p.peek("Origin") == Some("Battlefield")
            && self.zones_prints(&[
                "cards with the same name as that land",
                "cards with the same name as that creature",
                "cards with the same name as that artifact",
                "cards with the same name as that permanent",
            ])
            && p.take("RememberChanged").as_deref() == Some("True");
        let kind = if in_a_graveyard || as_it_was {
            "Remembered.sameName"
        } else {
            "TargetedCard.sameName"
        };
        if by.search.kind != kind
            || in_a_graveyard != self.zones_prints(&["choose target card in a graveyard"])
        {
            return None;
        }
        self.chain(&spec_of(api, &p), chain)?;
        let target = chain.target.clone()?;
        if chain.effects.is_empty() || !Self::zones_aims_at_one(chain) {
            return None;
        }
        if in_a_graveyard {
            chain.effects.clear();
        }
        let gate = std::mem::take(&mut by.search.gate);
        let search = self.zones_search_and_count(&mut by, whose)?;
        let search = self.zones_gated(&gate, search)?;
        chain
            .effects
            .insert(0, format!("Effect::NameOf {{ card: {target} }}"));
        chain.effects.push(search);
        self.zones_ends(&mut by.next);
        self.chain_sub_ability(by.next, chain)
    }

    /// "Choose a card name. Search target opponent's graveyard, hand, and
    /// library for up to four cards with that name and exile them."
    fn zones_by_chosen_name(
        &mut self,
        choice: &Params,
        first: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        let mut by = self
            .zones_by_name_steps(first)
            .or_else(|| self.zones_by_name_at_once(first))?;
        if by.search.kind != "Card.NamedCard"
            || !by.search.gate.is_empty()
            || by.search.whose != "Targeted"
            || !self.zones_prints(&["cards with that name", "cards with the chosen name"])
        {
            return None;
        }
        self.chain(&spec_of("NameCard", choice), chain)?;
        let printed = if self.zones_prints(&["search target opponent's graveyard, hand, "]) {
            "Opponent"
        } else {
            "Player"
        };
        // A script may aim at any player where the card says opponent.
        by.target.take()?;
        let mut aims = Params::parse("DB$ RevealHand | Defined$ You")?.1;
        self.chain_target("RevealHand", &mut aims, printed, chain, None)?;
        let search = self.zones_search_and_count(&mut by, "PlayerRel::Chosen")?;
        chain.effects.push(search);
        self.zones_ends(&mut by.next);
        self.chain_sub_ability(by.next, chain)
    }

    /// The same as one step.
    fn zones_by_name_at_once(&self, first: Option<&str>) -> Option<ByName> {
        let (api, mut step) = self.named_step(first)?;
        let next = step.take("SubAbility");
        let target = step.take("ValidTgts");
        let keys = [
            ("Origin", "Graveyard,Hand,Library"),
            ("Destination", "Exile"),
            ("DefinedPlayer", "Targeted"),
            ("Chooser", "You"),
            ("Hidden", "True"),
        ];
        let kind = step.take("ChangeType")?;
        (api == "ChangeZone"
            && keys
                .iter()
                .all(|(key, value)| step.take(key).as_deref() == Some(value))
            && self.zones_counts_as_printed(&step.take("ChangeNum")?)
            && step.exhausted())
        .then(|| ByName {
            search: Search {
                whose: "Targeted".to_string(),
                kind,
                gate: Vec::new(),
            },
            target,
            remembered: [false; 3],
            imprinted: [false; 3],
            steps: vec![first.unwrap_or_default().to_string()],
            next,
        })
    }
}
