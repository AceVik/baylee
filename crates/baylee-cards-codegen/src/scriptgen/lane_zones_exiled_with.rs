//! Cards "exiled with" a permanent, and assimilation: a whole graveyard
//! exiled by a permanent that speaks of those cards later, and creatures and
//! creature cards that become Borg under another player's control.

use super::lane_zones::{Line, captured, set, spec_of};
use super::{Chain, Params, Tx};

/// The first field of a printed effect, up to the comma or brace after it.
fn first_field(fields: &str) -> Option<&str> {
    let mut depth = 0_u32;
    for (at, letter) in fields.char_indices() {
        match letter {
            '(' | '[' | '{' => depth += 1,
            ',' if depth == 0 => return Some(&fields[..at]),
            ')' | ']' | '}' => {
                let Some(outer) = depth.checked_sub(1) else {
                    return Some(fields[..at].trim_end());
                };
                depth = outer;
            }
            _ => {}
        }
    }
    None
}

/// One card of a hand, chosen and moved as `to` says.
fn hand_choice(chooser: &str, whose: &str, filter: &str, min: u8, to: &str) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: {chooser}, zone: ChooseZone::Hand({whose}), \
         filter: &{filter}, min: {min}, max: Amount::Fixed(1), reveal_chosen: false, \
         movement: ChooseMove::{to}, not_chosen_movement: ChooseMove::None, then: &[], \
         for_unchosen: &[] }}"
    )
}

/// An exile from a hand that lasts until the source leaves the battlefield,
/// and that a source already gone does not do (CR 610.3b).
fn held(exile: &str, then: &str) -> String {
    format!(
        "Effect::IfCondition {{ condition: Condition::SourceInZone(ZoneRef::Battlefield), \
         then: &[{}], otherwise: &[] }}",
        captured(exile, then)
    )
}

impl Tx<'_> {
    /// Whether a line exiles a whole graveyard for a permanent that says what
    /// happens to the cards "exiled with" it. Such a line is read here alone,
    /// so no other reader can leave the bond out.
    pub(super) fn zones_is_exile_with_source(&self, spec: &str) -> bool {
        !self.on_a_spell
            && self.zones_prints(&["exiled with "])
            && Params::parse(spec).is_some_and(|(api, p)| {
                api == "ChangeZoneAll"
                    && p.peek("Origin") == Some("Graveyard")
                    && p.peek("Destination") == Some("Exile")
            })
    }

    /// "When this enters, exile target opponent's graveyard."
    pub(super) fn zones_exile_with_source(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(spec)?;
        p.drop_prose();
        let sub = p.take("SubAbility");
        let start = chain.effects.len();
        self.chain_once(&spec_of(&api, &p), chain)?;
        let exile = chain.effects.split_off(start);
        let [exile] = exile.as_slice() else {
            return None;
        };
        chain
            .effects
            .push(if exile.contains("ChooseMove::ExileLinked") {
                exile.clone()
            } else if exile.starts_with("Effect::ExileGraveyard {") {
                captured(exile, "Effect::LinkRemembered")
            } else {
                return None;
            });
        self.chain_sub_ability(sub, chain)
    }

    /// "Exile a card from your hand", "you may exile a nonland card from your
    /// hand": whether it is a choice is the sentence's, whatever the script
    /// says. A permanent that speaks of the cards "exiled with" it keeps the
    /// bond.
    pub(super) fn zones_own_hand_to_exile(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let may = self.zones_prints(&["you may exile a"]);
        let must = !may && self.zones_prints(&["exile a"]);
        if !(may || must)
            || !self.zones_prints(&[" from your hand"])
            || p.has("DefinedPlayer")
            || p.has("Chooser")
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || (p.take("Mandatory").as_deref() == Some("True") && !must)
            || p.peek("ExileFaceDown").is_some()
        {
            return None;
        }
        p.take("Hidden");
        let valid = p.take("ChangeType").unwrap_or_else(|| "Card".to_string());
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        let exile = format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Hand(PlayerRel::You), filter: &{name}, min: {}, \
             max: Amount::Fixed(1), movement: ChooseMove::Exile, then: &[] }}",
            u8::from(must)
        );
        if self.on_a_spell || !self.zones_prints(&["exiled with "]) {
            return Some(vec![exile]);
        }
        Some(vec![captured(&exile, "Effect::LinkRemembered")])
    }

    /// "You may exile a nonland card from it until this creature leaves the
    /// battlefield", of an opponent's hand, and "each opponent exiles a card
    /// from their hand until …".
    pub(super) fn zones_hold_from_hand(
        &mut self,
        p: &mut Params,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || p.take("Duration").as_deref() != Some("UntilHostLeavesPlay")
            || !self.zones_prints(&[" until "])
            || !self.zones_prints(&[" leaves the battlefield"])
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
        {
            return None;
        }
        let whose = p.take("DefinedPlayer");
        let valid = p.take("ChangeType")?;
        let mut effects = Vec::new();
        if line.target.is_none() {
            if whose.as_deref() != Some("Opponent")
                || p.has("Chooser")
                || p.take("Mandatory").as_deref() != Some("True")
                || !self.zones_prints(&["each opponent exiles a card from their hand until "])
                || valid != "Card"
            {
                return None;
            }
            p.take("Hidden");
            let choice = hand_choice(
                "PlayerRel::EventPlayer",
                "PlayerRel::EventPlayer",
                "Filter::Any",
                1,
                "None",
            );
            effects.push(held(
                &format!(
                    "Effect::RepeatEach {{ domain: RepeatDomain::EachOpponent, \
                     effects: &[{choice}] }}"
                ),
                "Effect::MoveRemembered(ChooseMove::Exile), Effect::HoldRemembered(ZoneRef::Hand)",
            ));
            return Some(effects);
        }
        if !line.one_target
            || !matches!(
                line.target,
                Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
            )
            || p.take("Chooser").as_deref() != Some("You")
        {
            return None;
        }
        if line.targets_here {
            if whose.is_some() || !self.zones_prints(&["look at target opponent's hand"]) {
                return None;
            }
            effects.push("Effect::LookAtChosenHand".to_string());
        } else if whose.as_deref() != Some("Targeted")
            || !self.zones_prints(&["target opponent reveals their hand"])
        {
            return None;
        }
        let may = self.zones_prints(&["you may exile a"]);
        let must =
            self.zones_prints(&["you choose a"]) && self.zones_prints(&["exile that card until "]);
        if !may && !must {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        effects.push(held(
            &hand_choice(
                "PlayerRel::You",
                "PlayerRel::Chosen",
                &name,
                u8::from(!may),
                "Exile",
            ),
            "Effect::HoldRemembered(ZoneRef::Hand)",
        ));
        Some(effects)
    }

    /// "Look at the top card of that player's library, then exile it face
    /// down. You may play that card for as long as it remains exiled.": the
    /// line that exiles it face up, with the cards turned down.
    pub(super) fn zones_exile_face_down(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        const OPEN: &str = "Effect::ExileTopWithPermission {";
        let (api, mut p) = Params::parse(spec)?;
        if api != "Dig"
            || p.take("ExileFaceDown")? != "True"
            || p.take("WithMayLook")? != "True"
            || !self.zones_prints(&[" face down"])
        {
            return None;
        }
        let start = chain.effects.len();
        self.chain_once(&spec_of(&api, &p), chain)?;
        let exile = chain.effects.get_mut(start)?;
        if !exile.starts_with(OPEN) {
            return None;
        }
        *exile = exile.replacen(OPEN, "Effect::ExileTopFaceDown {", 1);
        // The script has one word for both, and only one pays {C} (CR 609.4b,
        // 118.14).
        let any_color = self.zones_prints(&["as though it were mana of any color"]);
        if any_color && !self.zones_prints(&["mana of any type"]) {
            let exile = &mut chain.effects[start];
            *exile = exile.replace(".spend_mana_as_any_type()", ".spend_mana_as_any_color()");
        }
        Some(())
    }

    /// "It becomes plotted", of the card just exiled.
    pub(super) fn zones_becomes_plotted(&self, p: &mut Params) -> Option<Vec<String>> {
        self.capture_scope.as_ref()?;
        (p.take("Defined")? == "Remembered"
            && p.take("Attributes")? == "Plotted"
            && self.zones_prints(&["it becomes plotted"]))
        .then(|| {
            vec![
                "Effect::ForEachRemembered { filter: &Filter::Any, \
                 effects: &[Effect::Plot { target: TargetSpec::EventObject }] }"
                    .to_string(),
            ]
        })
    }

    /// "If all cards exiled with this Saga share a card type": one card type
    /// that none of them lacks, which no card at all makes true of each.
    pub(super) fn zones_all_exiled_share_a_type(&mut self, p: &mut Params) -> Option<String> {
        let counts = |key: &str, what: &str| {
            self.svars
                .get(key)
                .is_some_and(|body| body.trim() == format!("ExiledWith${what}"))
        };
        let all = p
            .peek("ConditionSVarCompare")?
            .strip_prefix("EQ")
            .is_some_and(|all| counts(all, "Amount"));
        if !all
            || !counts(p.peek("ConditionCheckSVar")?, "SharesCardTypes")
            || !self.zones_prints(&["if all cards exiled with this "])
            || !self.zones_prints(&[" share a card type, "])
        {
            return None;
        }
        p.take("ConditionCheckSVar");
        p.take("ConditionSVarCompare");
        let none_lacks: Vec<String> = [
            "ARTIFACT",
            "BATTLE",
            "CREATURE",
            "ENCHANTMENT",
            "INSTANT",
            "KINDRED",
            "LAND",
            "PLANESWALKER",
            "SORCERY",
        ]
        .iter()
        .map(|kind| {
            format!(
                "Condition::Not(&Condition::AmountAtLeast(Amount::CountOf {{ \
                 filter: &Filter::Not(&Filter::HasType(TypeSet::{kind})), \
                 zone: ZoneSel::LinkedExile }}, 1))"
            )
        })
        .collect();
        Some(format!("Condition::Any(&[{}])", none_lacks.join(", ")))
    }

    /// "Each opponent exiles a card from their graveyard", "you may exile a
    /// card from your graveyard", on a permanent that speaks of the cards
    /// "exiled with" it.
    pub(super) fn zones_exiles_from_graveyards(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if self.on_a_spell || p.take("Hidden")? != "True" || p.take("ChangeNum")? != "1" {
            return None;
        }
        let must = p.take("Mandatory").as_deref() == Some("True");
        let (everybody, words) = match p.take("DefinedPlayer").as_deref() {
            Some("Opponent" | "Player.Opponent") if must => (
                Some("RepeatDomain::EachOpponent"),
                "each opponent exiles a card from their graveyard",
            ),
            Some("Player") if must => (
                Some("RepeatDomain::EachPlayer"),
                "each player exiles a card from their graveyard",
            ),
            None | Some("You") if must => (None, "exile a card from your graveyard"),
            None | Some("You") => (None, "you may exile a card from your graveyard"),
            _ => return None,
        };
        if !self.zones_prints(&[words])
            || everybody.is_none() && !matches!(p.take("Chooser").as_deref(), None | Some("You"))
            || !matches!(p.take("ChangeType")?.as_str(), "Card" | "Card.YouOwn")
            || !p.exhausted()
        {
            return None;
        }
        let who = if everybody.is_some() {
            "PlayerRel::EventPlayer"
        } else {
            "PlayerRel::You"
        };
        let chosen = format!(
            "Effect::ChooseCard {{ chooser: {who}, zone: ChooseZone::Graveyard({who}), \
             filter: &Filter::Any, min: {}, max: Amount::Fixed(1), \
             movement: ChooseMove::{}, then: &[] }}",
            u8::from(must),
            if everybody.is_some() {
                "None"
            } else {
                "ExileLinked"
            }
        );
        Some(vec![match everybody {
            // All of them choose, and then the cards leave at once (CR 101.4).
            Some(domain) => captured(
                &format!("Effect::RepeatEach {{ domain: {domain}, effects: &[{chosen}] }}"),
                "Effect::MoveRemembered(ChooseMove::ExileLinked)",
            ),
            None => chosen,
        }])
    }

    /// "Return each creature card you own exiled with it to the battlefield."
    pub(super) fn zones_returns_what_it_exiled(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let valid = p.take("ChangeType")?;
        let cards = valid
            .strip_suffix("+ExiledWithSource")?
            .strip_suffix(".YouOwn")?;
        if self.on_a_spell
            || cards.contains([',', '+', '.'])
            || !self.zones_prints(&[&format!(
                "return each {} card you own exiled with ",
                cards.to_ascii_lowercase()
            )])
            || !p.exhausted()
        {
            return None;
        }
        let filter = self.filter_expr_in_zone(&format!("{cards}.YouOwn"), true)?;
        let filter = self.body.filter_static("EXILED_WITH", &filter);
        Some(vec![Self::format_move_and_modify(
            &format!("MoveSubject::AllInZone {{ zone: ZoneSel::LinkedExile, filter: &{filter} }}"),
            Some("ZoneRef::Exile"),
            false,
            true,
            false,
            None,
            None,
            &[],
            "Duration::Indefinitely",
        )])
    }

    /// "Assimilate target creature card from a graveyard": the target is read
    /// as the return to the battlefield that assimilation begins with.
    pub(super) fn zones_assimilate(&mut self, mut p: Params, chain: &mut Chain) -> Option<()> {
        let sub = p.take("SubAbility");
        if chain.target.is_some()
            || !p.has("ValidTgts")
            || p.take("TgtZone").as_deref() != Some("Graveyard")
        {
            return None;
        }
        set(&mut p, "Origin", "Graveyard");
        set(&mut p, "Destination", "Battlefield");
        set(&mut p, "GainControl", "True");
        let start = chain.effects.len();
        self.chain_once(&spec_of("ChangeZone", &p), chain)?;
        let returned = chain.effects.split_off(start);
        let [returned] = returned.as_slice() else {
            return None;
        };
        let target =
            first_field(returned.strip_prefix("Effect::GraveyardToBattlefield { target: ")?)?;
        chain
            .effects
            .push(format!("Effect::Assimilate {{ target: {target} }}"));
        self.chain_sub_ability(sub, chain)
    }

    /// "Assimilate a creature card exiled with it."
    pub(super) fn zones_assimilate_exiled(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let (api, mut then) = self.named_step(p.take("SubAbility").as_deref())?;
        if api != "Assimilate"
            || then.take("Defined")? != "ChosenCard"
            || !self.zones_prints(&["assimilate a creature card exiled with it."])
            || p.take("ChoiceZone")? != "Exile"
            || p.take("Choices")? != "Creature.ExiledWithSource"
            || p.take("Mandatory")? != "True"
            || !p.exhausted()
        {
            return None;
        }
        let mut sub = then.take("SubAbility");
        if !then.exhausted() {
            return None;
        }
        self.zones_ends(&mut sub);
        chain.effects.push(
            "Effect::ChooseCardEx { chooser: PlayerRel::You, zone: ChooseZone::LinkedExile, \
             filter: &Filter::CREATURE, min: 1, max: Amount::Fixed(1), reveal_chosen: false, \
             movement: ChooseMove::None, not_chosen_movement: ChooseMove::None, \
             then: &[Effect::Assimilate { target: TargetSpec::EventObject }], \
             for_unchosen: &[] }"
                .to_string(),
        );
        self.chain_sub_ability(sub, chain)
    }

    /// "Target opponent exiles cards from the top of their library until they
    /// exile a creature card. Assimilate that card. They put the rest on the
    /// bottom in a random order."
    pub(super) fn zones_assimilate_the_first(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let words = [
            "exiles cards from the top of their library until they exile a creature card",
            "assimilate that card. they put the rest on the bottom in a random order",
        ];
        let (api, mut then) = self.named_step(p.take("SubAbility").as_deref())?;
        if api != "Assimilate" || !words.iter().all(|words| self.zones_prints(&[words])) {
            return None;
        }
        let (api, mut rest) = self.named_step(then.take("SubAbility").as_deref())?;
        let gathers = [
            ("Valid", "Creature"),
            ("FoundDestination", "Exile"),
            ("RevealedDestination", "Exile"),
            ("ImprintRevealed", "True"),
            ("RememberFound", "True"),
        ];
        let buries = [
            ("ChangeType", "Card.IsImprinted"),
            ("Origin", "Exile"),
            ("Destination", "Library"),
            ("LibraryPosition", "-1"),
            ("RandomOrder", "True"),
        ];
        p.take("IsCurse");
        if api != "ChangeZoneAll"
            || !gathers
                .iter()
                .all(|(key, value)| p.take(key).as_deref() == Some(value))
            || !buries
                .iter()
                .all(|(key, value)| rest.take(key).as_deref() == Some(value))
            || then.take("Defined")? != "Remembered"
            || !then.exhausted()
            || chain.target.is_some()
            || p.peek("ValidTgts") != Some("Opponent")
        {
            return None;
        }
        let mut sub = rest.take("SubAbility");
        self.zones_ends(&mut sub);
        if sub.is_some() || !rest.exhausted() {
            return None;
        }
        let valid = p.take("ValidTgts")?;
        self.chain_target("Mill", &mut p, &valid, chain, None)?;
        if !p.exhausted() || !Self::zones_aims_at_one(chain) {
            return None;
        }
        chain.effects.push(
            "Effect::RevealUntilThen { library: PlayerRel::Chosen, filter: &Filter::CREATURE, \
             count: Amount::Fixed(1), max_revealed: None, exile_while_revealing: true, \
             found: RevealUntilFound::Exile, rest: RevealUntilRest::BottomRandom, \
             then: &[Effect::Assimilate { target: TargetSpec::EventObject }] }"
                .to_string(),
        );
        Some(())
    }
}
