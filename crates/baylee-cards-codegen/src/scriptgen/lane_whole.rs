//! Instructions a script spreads over several lines that only together say
//! one thing: "target opponent whose turn it is may cast a spell from their
//! hand … if they do, you copy that spell … if they don't, you draw a card".
//!
//! Each is held to every parameter of every one of its lines, so a script
//! that says more or less is left to the other readers.

use super::{Chain, Params, Tx};

/// The card types a nonland card can have (CR 205.2a).
const NONLAND_TYPES: [&str; 8] = [
    "Artifact",
    "Battle",
    "Creature",
    "Enchantment",
    "Instant",
    "Kindred",
    "Planeswalker",
    "Sorcery",
];

/// Takes what `said` lists, and tells whether all of it was there.
fn says(p: &mut Params, said: &[(&str, &str)]) -> bool {
    said.iter()
        .all(|(key, value)| p.take(key).as_deref() == Some(*value))
}

/// The name of the step behind another one, which has none if it is the last.
struct Behind(Option<String>);

impl Tx<'_> {
    /// Reads such an instruction, from its first line on.
    pub(super) fn lane_whole(&mut self, api: &str, p: &Params, chain: &mut Chain) -> Option<()> {
        if !chain.effects.is_empty() || chain.target.is_some() || self.capture_scope.is_some() {
            return None;
        }
        let mut first = p.clone();
        first.claim_label("ValidTgtsDesc", "ValidTgts");
        match api {
            "Play" => self.lane_whole_their_free_spell(&mut first, chain),
            "RevealHand" => self.lane_whole_hand_or_creature(&mut first, chain),
            "TargetOnly" => self.lane_whole_one_of_each_type(first, chain),
            _ => None,
        }
    }

    /// The step `name`, if it is `api` and says `said` and nothing more; and
    /// the name of the one behind it.
    fn lane_whole_step(
        &self,
        name: Option<&str>,
        api: &str,
        said: &[(&str, &str)],
    ) -> Option<Behind> {
        let (found, mut step) = self.named_step(name)?;
        step.claim_label("ValidTgtsDesc", "ValidTgts");
        let next = step.take("SubAbility");
        (found == api && says(&mut step, said) && step.exhausted()).then_some(Behind(next))
    }

    /// The last step of a chain that remembered something.
    fn lane_whole_forgets(&self, name: Option<&str>) -> Option<()> {
        self.lane_whole_step(name, "Cleanup", &[("ClearRemembered", "True")])?
            .0
            .is_none()
            .then_some(())
    }

    /// "Target opponent whose turn it is may cast a spell from their hand
    /// without paying its mana cost. If they do, you copy that spell. You may
    /// choose new targets for the copy. If they don't, you draw a card."
    fn lane_whole_their_free_spell(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        let copy = p.take("SubAbility");
        if !says(
            p,
            &[
                ("ValidTgts", "Player.Opponent+Active"),
                ("Controller", "Targeted"),
                ("Valid", "Card.TargetedPlayerCtrl"),
                ("ValidZone", "Hand"),
                ("ValidSA", "Spell"),
                ("WithoutManaCost", "True"),
                ("Optional", "True"),
                ("Amount", "1"),
                ("RememberPlayed", "True"),
            ],
        ) || !p.exhausted()
            || !self.zones_prints(&["if they do, you copy that spell. you may choose new targets"])
            || !self.zones_prints(&["if they don't, you draw a card"])
        {
            return None;
        }
        let draw = self
            .lane_whole_step(
                copy.as_deref(),
                "CopySpellAbility",
                &[
                    ("Defined", "ValidStack Spell.IsRemembered"),
                    ("ConditionDefined", "Remembered"),
                    ("ConditionPresent", "Card"),
                    ("MayChooseTarget", "True"),
                ],
            )?
            .0;
        let last = self
            .lane_whole_step(
                draw.as_deref(),
                "Draw",
                &[
                    ("ConditionDefined", "Remembered"),
                    ("ConditionPresent", "Card"),
                    ("ConditionCompare", "EQ0"),
                ],
            )?
            .0;
        self.lane_whole_forgets(last.as_deref())?;
        chain.target = Some("TargetSpec::ActiveOpponent".to_string());
        chain.effects.push(
            "Effect::CaptureAffected { first: &[Effect::Play { source: PlaySource::Zone { \
             zone: ZoneRef::Hand, owner: PlayerRel::Chosen }, filter: &Filter::Any, \
             controller: PlayerRel::Chosen, count: PlayCount::One, \
             cost: PlayCostMode::WithoutPayingManaCost, cast_only: true, copy: false, \
             exile_instead_of_graveyard: false, optional: true }], \
             then: &[Effect::ForEachRemembered { filter: &Filter::Any, \
             effects: &[Effect::CopySpellOrAbility { target: TargetSpec::EventObject, \
             controller: PlayerRel::You, amount: Amount::Fixed(1), mods: &[], \
             may_choose_new_targets: true }] }, \
             Effect::IfCondition { condition: Condition::AmountCompare { \
             left: &Amount::RememberedCount, op: AmountCmp::Equal, right: &Amount::Fixed(0) }, \
             then: &[Effect::draw(1)], otherwise: &[] }] }"
                .to_string(),
        );
        Some(())
    }

    /// "Choose target opponent and up to one target creature they control.
    /// They reveal their hand. You may exile a nonland card from their hand or
    /// the chosen creature until this leaves the battlefield."
    fn lane_whole_hand_or_creature(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        let second = p.take("SubAbility");
        if !says(p, &[("ValidTgts", "Opponent")])
            || !p.exhausted()
            || !self.zones_prints(&["you may exile a nonland card from their hand or the chosen"])
        {
            return None;
        }
        let exile = self
            .lane_whole_step(
                second.as_deref(),
                "TargetOnly",
                &[
                    ("ValidTgts", "Creature.ControlledBy ParentTarget"),
                    ("TargetMin", "0"),
                    ("TargetMax", "1"),
                ],
            )?
            .0;
        self.lane_whole_step(
            exile.as_deref(),
            "ChangeZone",
            &[
                ("Origin", "Hand,Battlefield"),
                ("Destination", "Exile"),
                ("DefinedPlayer", "Targeted"),
                ("Chooser", "You"),
                ("ChangeNum", "1"),
                ("ChangeType", "Card.targetedBy,Card.nonLand+inZoneHand"),
                ("Hidden", "True"),
                ("Duration", "UntilHostLeavesPlay"),
            ],
        )?
        .0
        .is_none()
        .then_some(())?;
        chain.target = Some("TargetSpec::AnyOpponent".to_string());
        chain.second_target =
            Some("TargetSpec::ObjectOfFirstTargetsPlayer(&Filter::CREATURE)".to_string());
        chain.second_target_up_to = Some(1);
        chain
            .effects
            .push("Effect::RevealHand { who: PlayerRel::Chosen }".to_string());
        chain.effects.push(
            "Effect::IfCondition { condition: Condition::SourceInZone(ZoneRef::Battlefield), \
             then: &[Effect::CaptureAffected { first: &[Effect::ChooseCard { \
             chooser: PlayerRel::You, zone: ChooseZone::HandOrTargets(PlayerRel::Chosen), \
             filter: &Filter::NONLAND, min: 0, max: Amount::Fixed(1), \
             movement: ChooseMove::Exile, then: &[] }], \
             then: &[Effect::HoldRememberedWhereFound] }], otherwise: &[] }"
                .to_string(),
        );
        Some(())
    }

    /// "Exile up to one target nonland card of each card type from your
    /// graveyard. Copy those cards. You may cast any number of spells with
    /// total mana value N or less from among the copies without paying their
    /// mana costs."
    fn lane_whole_one_of_each_type(&mut self, first: Params, chain: &mut Chain) -> Option<()> {
        if !self.zones_prints(&["up to one target nonland card of each card type from your"]) {
            return None;
        }
        let mut open = NONLAND_TYPES.to_vec();
        let mut step = first;
        let exile = loop {
            let next = step.take("SubAbility");
            let valid = step.take("ValidTgts")?;
            let (kind, atoms) = valid.split_once('.')?;
            let at = open.iter().position(|open| *open == kind)?;
            if atoms
                .split('+')
                .any(|atom| !matches!(atom, "nonLand" | "YouOwn"))
                || !atoms.contains("YouOwn")
                || !says(
                    &mut step,
                    &[
                        ("TargetMin", "0"),
                        ("TargetMax", "1"),
                        ("TgtZone", "Graveyard"),
                    ],
                )
                || (step.take("TargetUnique").as_deref() == Some("True"))
                    == (open.len() == NONLAND_TYPES.len())
                || !step.exhausted()
            {
                return None;
            }
            open.remove(at);
            if open.is_empty() {
                break next;
            }
            let (api, more) = self.named_step(next.as_deref())?;
            if api != "TargetOnly" {
                return None;
            }
            step = more;
            step.claim_label("ValidTgtsDesc", "ValidTgts");
        };
        let play = self
            .lane_whole_step(
                exile.as_deref(),
                "ChangeZone",
                &[
                    ("Origin", "Graveyard"),
                    ("Destination", "Exile"),
                    ("Defined", "Targeted"),
                    ("RememberChanged", "True"),
                ],
            )?
            .0;
        let (api, mut play) = self.named_step(play.as_deref())?;
        let last = play.take("SubAbility");
        let most: u8 = play.take("WithTotalCMC")?.parse().ok()?;
        if api != "Play"
            || !says(
                &mut play,
                &[
                    ("Valid", "Card.nonLand+IsRemembered"),
                    ("ValidZone", "Exile"),
                    ("Amount", "All"),
                    ("WithoutManaCost", "True"),
                    ("ValidSA", "Spell"),
                    ("Optional", "True"),
                    ("CopyCard", "True"),
                ],
            )
            || !play.exhausted()
            || !self.zones_prints(&[&format!("with total mana value {most} or less from among")])
        {
            return None;
        }
        self.lane_whole_forgets(last.as_deref())?;
        let cards = "TargetSpec::CardInGraveyard(&Filter::NONLAND, PlayerRel::You)";
        chain.target = Some(cards.to_string());
        chain.target_up_to = u8::try_from(NONLAND_TYPES.len()).ok();
        chain.target_constraint =
            Some("TargetConstraint::Related(TargetRelation::OneOfEachCardType)");
        chain.effects.push(format!("Effect::exile({cards})"));
        chain.effects.push(format!(
            "Effect::Play {{ source: PlaySource::Subject({cards}), filter: &Filter::Any, \
             controller: PlayerRel::You, count: PlayCount::All, \
             cost: PlayCostMode::WithoutPayingWithinTotal({most}), cast_only: true, copy: true, \
             exile_instead_of_graveyard: false, optional: true }}"
        ));
        Some(())
    }

    /// "For each graveyard with seven or more cards in it": every player has
    /// one graveyard, so the players are counted.
    pub(super) fn lane_whole_full_graveyards(def: &str) -> Option<String> {
        let said = def
            .trim()
            .strip_prefix("PlayerCountPlayers$HasPropertyHasCardsInGraveyard_Card_GE")?;
        let (least, change) = said.split_once('/').unwrap_or((said, ""));
        let least: u8 = least.parse().ok()?;
        Self::wrap_amount_suffix(
            format!(
                "Amount::PlayersWho(PlayerRel::EachPlayer, DefenderIs::PlayerWithGraveyardOf({least}))"
            ),
            change,
        )
    }
}
