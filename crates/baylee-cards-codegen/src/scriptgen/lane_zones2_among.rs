//! "… from among them": the top cards of a library are looked at, revealed,
//! exiled or milled, and the lines that follow play some, take some and say
//! where the rest goes.
//!
//! The first instruction stands in an `Effect::CaptureAffected`, so what
//! follows speaks of exactly those cards, wherever they are by then.

use super::lane_zones2::Aim;
use super::{Params, Tx};

/// The cards an instruction speaks of.
pub(super) struct Among {
    /// What the script calls them.
    name: &'static str,
    /// The zone they lie in until something takes them away.
    zone: &'static str,
    /// The player whose library was searched for them and is shuffled after.
    searched: Option<&'static str>,
}

impl Among {
    /// Cards a search found and left where they were.
    pub(super) const fn searched(library: &'static str) -> Self {
        Self {
            name: "Remembered",
            zone: "Library",
            searched: Some(library),
        }
    }

    /// `Permanent.IsRemembered` without the name; `None`: other cards.
    fn filter(&self, valid: &str) -> Option<String> {
        let mark = format!("Is{}", self.name);
        let (kind, atoms) = valid.split_once('.')?;
        let rest: Vec<&str> = atoms.split('+').filter(|atom| *atom != mark).collect();
        (rest.len() + 1 == atoms.split('+').count()).then(|| {
            if rest.is_empty() {
                kind.to_string()
            } else {
                format!("{kind}.{}", rest.join("+"))
            }
        })
    }

    fn is(&self, defined: Option<&str>) -> bool {
        defined == Some(self.name)
    }

    /// A choice among them. `rest` moves those not chosen.
    fn choice(filter: &str, min: u8, max: &str, movement: &str, rest: &str, then: &str) -> String {
        format!(
            "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
             filter: &{filter}, min: {min}, max: {max}, reveal_chosen: false, \
             movement: {movement}, not_chosen_movement: {rest}, then: &[{then}], \
             for_unchosen: &[] }}"
        )
    }

    /// Whatever is still in the zone goes to `place`.
    fn rest(&self, place: &str) -> String {
        Self::choice(
            &format!("Filter::InZone(ZoneRef::{})", self.zone),
            0,
            "Amount::Fixed(0)",
            "ChooseMove::None",
            place,
            "",
        )
    }
}

impl Tx<'_> {
    /// `PeekAndReveal` of several cards that the following lines remember.
    pub(super) fn zones2_peek_among(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if !matches!(p.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        let raw = p.take("PeekAmount").unwrap_or_else(|| "1".to_string());
        let count = self.amount_or_count_ext(&raw)?;
        let mut flag = |key: &str| match p.take(key).as_deref() {
            None => Some(false),
            Some("True") => Some(true),
            Some(_) => None,
        };
        let (peeked, revealed) = (flag("RememberPeeked")?, flag("RememberRevealed")?);
        let (no_peek, no_reveal) = (flag("NoPeek")?, flag("NoReveal")?);
        if peeked == revealed
            || peeked != no_reveal
            || (no_peek && no_reveal)
            || !matches!(p.take("RevealValid").as_deref(), None | Some("Card"))
        {
            return None;
        }
        let first = format!(
            "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
             reveal_all: {revealed}, reveal_chosen: false, filter: &Filter::Any, min_pick: 0, \
             max_pick: 0, picked: PeekPickDest::StayOnTop, rest: PeekRestDest::StayInOrder, \
             if_picked: &[] }}"
        );
        let among = Among {
            name: "Remembered",
            zone: "Library",
            searched: None,
        };
        self.zones2_then_among(first, &among, sub)
    }

    /// "Exile the top four cards of your library. You may cast any number of
    /// spells from among them … Put the rest into your hand."
    pub(super) fn zones2_exile_among(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let name = match (p.take("RememberChanged"), p.take("Imprint")) {
            (Some(yes), None) if yes == "True" => "Remembered",
            (None, Some(yes)) if yes == "True" => "Imprinted",
            _ => return None,
        };
        if !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || p.take("ChangeNum")? != "All"
            || p.take("DestinationZone")? != "Exile"
        {
            return None;
        }
        let raw = p.take("DigNum")?;
        // Herald of Amity: what the older rule says of one spell it says
        // here too, so that a card it reads keeps its reading.
        if name == "Remembered"
            && let Some((effect, next)) = sub.as_deref().and_then(|sub| {
                self.try_wave26e_dig_exile_multi_followup(&raw, "PlayerRel::You", sub)
            })
        {
            *sub = next;
            return Some(vec![effect]);
        }
        let count = self.amount_or_count_ext(&raw)?;
        let first = format!("Effect::ExileTop {{ who: PlayerRel::You, count: {count} }}");
        let among = Among {
            name,
            zone: "Exile",
            searched: None,
        };
        self.zones2_then_among(first, &among, sub)
    }

    /// Everything said of the cards after `first`.
    pub(super) fn zones2_then_among(
        &mut self,
        first: String,
        among: &Among,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let mut after = Vec::new();
        let mut shuffled = among.searched.is_none();
        for _ in 0..8 {
            let Some(name) = sub.clone() else {
                break;
            };
            let (api, mut step) = self.named_step(Some(&name))?;
            let next = step.take("SubAbility");
            let effect = match api.as_str() {
                "Cleanup" => {
                    for key in [
                        "ClearRemembered",
                        "ClearImprinted",
                        "ClearChosenCard",
                        "ClearChosenPlayer",
                    ] {
                        if !matches!(step.take(key).as_deref(), None | Some("True")) {
                            return None;
                        }
                    }
                    if !step.exhausted() {
                        return None;
                    }
                    *sub = next;
                    break;
                }
                "Play" => self.zones2_play_among(&mut step, among)?,
                "ChangeZone" => self.zones2_take_among(&mut step, among)?,
                "ChangeZoneAll" => {
                    if among.filter(&step.take("ChangeType")?)? != "Card"
                        || step.take("Origin")? != among.zone
                    {
                        return None;
                    }
                    among.rest(self.zones2_place(&mut step)?)
                }
                "Shuffle" => {
                    let library = among.searched?;
                    let whose = match step.take("Defined").as_deref() {
                        None | Some("You") => "PlayerRel::You",
                        Some("RememberedController" | "Targeted") => "PlayerRel::Chosen",
                        Some(_) => return None,
                    };
                    if whose != library
                        || !self.zones2_prints(&["then shuffle", "then that player shuffles"])
                    {
                        return None;
                    }
                    shuffled = true;
                    format!("Effect::ShuffleLibrary {{ who: {whose} }}")
                }
                "Draw" => {
                    // "If that card is still on top of your library, draw a card."
                    if !among.is(step.take("ConditionDefined").as_deref())
                        || step.take("ConditionPresent")? != "Card"
                        || !matches!(step.take("Defined").as_deref(), None | Some("You"))
                        || !matches!(step.take("NumCards").as_deref(), None | Some("1"))
                        || !self.zones2_prints(&["still on top of your library"])
                    {
                        return None;
                    }
                    "Effect::IfCondition { condition: Condition::RememberedMatches(\
                     &Filter::InZone(ZoneRef::Library)), then: &[Effect::draw(1)], \
                     otherwise: &[] }"
                        .to_string()
                }
                _ => return None,
            };
            if !step.exhausted() {
                return None;
            }
            after.push(effect);
            *sub = next;
        }
        if after.is_empty() || !shuffled {
            return None;
        }
        Some(vec![Self::zones2_captured(first, &after)])
    }

    /// "You may cast a spell with mana value 3 or less from among them
    /// without paying its mana cost."
    fn zones2_play_among(&mut self, step: &mut Params, among: &Among) -> Option<String> {
        let valid = match (step.take("Defined"), step.take("Valid")) {
            (Some(defined), None) if among.is(Some(&defined)) => "Card".to_string(),
            (None, Some(valid)) => among.filter(&valid)?,
            _ => return None,
        };
        if !matches!(
            step.take("ValidZone").as_deref(),
            None | Some("Library" | "Exile")
        ) || !matches!(step.take("Controller").as_deref(), None | Some("You"))
            || step.take("WithoutManaCost")? != "True"
        {
            return None;
        }
        // "Cast that card" is no choice, as long as it can be cast.
        let optional = step.take("Optional").as_deref() == Some("True");
        if optional != self.zones2_prints(&["you may cast"]) {
            return None;
        }
        step.take("ForgetPlayed");
        let count = match step.take("Amount").as_deref() {
            None | Some("1") => "PlayCount::One".to_string(),
            Some("All") => "PlayCount::All".to_string(),
            Some(n) => format!("PlayCount::UpTo({})", n.parse::<u8>().ok()?),
        };
        let spell = step.take("ValidSA").unwrap_or_else(|| "Spell".to_string());
        let mut atoms = spell.split(['.', '+']);
        if atoms.next() != Some("Spell") {
            return None;
        }
        let mut cost = "PlayCostMode::WithoutPayingManaCost".to_string();
        for atom in atoms {
            let limit = self.amount_or_count_ext(atom.strip_prefix("cmcLE")?)?;
            cost = format!("PlayCostMode::WithoutPayingIfManaValueWithin(&{limit})");
        }
        // A land is no spell (CR 305.9).
        let valid = match valid.as_str() {
            "Card" | "Card.nonLand" => "Card.nonLand".to_string(),
            other => other.to_string(),
        };
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("AMONG", &expr);
        Some(format!(
            "Effect::Play {{ source: PlaySource::Remembered, filter: &{filter}, \
             controller: PlayerRel::You, count: {count}, cost: {cost}, cast_only: true, \
             copy: false, exile_instead_of_graveyard: false, optional: {optional} }}"
        ))
    }

    /// "You may put a permanent card from among them onto the battlefield",
    /// or into the hand, and "put the rest into your hand".
    fn zones2_take_among(&mut self, step: &mut Params, among: &Among) -> Option<String> {
        if step.take("Origin")? != among.zone {
            return None;
        }
        step.take("ForgetChanged");
        if !matches!(step.take("Shuffle").as_deref(), None | Some("False")) {
            return None;
        }
        // The one card revealed: "if it's a land card, you may …".
        let single = among.is(step.peek("Defined"));
        let valid = if single {
            step.take("Defined");
            if step.has("ConditionDefined") {
                if !among.is(step.take("ConditionDefined").as_deref()) {
                    return None;
                }
                step.take("ConditionPresent")?
            } else if step.take("Optional").is_none() {
                // Every one of them.
                return Some(among.rest(self.zones2_place(step)?));
            } else {
                return None;
            }
        } else {
            among.filter(&step.take("ChangeType")?)?
        };
        let max = match step.take("ChangeNum") {
            None => 1,
            Some(raw) => u8::try_from(self.plain_num(&raw)?)
                .ok()
                .filter(|n| *n > 0)?,
        };
        let mandatory = step.take("Mandatory").as_deref() == Some("True");
        step.take("Optional");
        let min = if mandatory { max } else { 0 };
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static(
            "AMONG",
            &format!(
                "Filter::And(&[{expr}, Filter::InZone(ZoneRef::{})])",
                among.zone
            ),
        );
        let max = format!("Amount::Fixed({max})");
        let onto_battlefield = step.peek("Destination") == Some("Battlefield");
        let counters = self.take_with_counters_amount(step).ok()?;
        let Some(counters) = counters else {
            let place = self.zones2_place(step)?;
            return Some(Among::choice(
                &filter,
                min,
                &max,
                place,
                "ChooseMove::None",
                "",
            ));
        };
        if !onto_battlefield || max != "Amount::Fixed(1)" {
            return None;
        }
        step.take("Destination");
        let enter = Self::format_move_and_modify(
            "MoveSubject::Target(TargetSpec::EventObject)",
            None,
            false,
            false,
            false,
            None,
            Some(&counters),
            &[],
            "Duration::Indefinitely",
        );
        Some(Among::choice(
            &filter,
            min,
            &max,
            "ChooseMove::None",
            "ChooseMove::None",
            &enter,
        ))
    }

    /// Where a line puts cards of your library, as a `ChooseMove`.
    fn zones2_place(&self, step: &mut Params) -> Option<&'static str> {
        let zone = step.take("Destination")?;
        let place = step.take("LibraryPosition");
        let random = step.take("RandomOrder");
        let tapped = step.take("Tapped");
        match (
            zone.as_str(),
            place.as_deref(),
            random.as_deref(),
            tapped.as_deref(),
        ) {
            ("Hand", None, None, None) => Some("ChooseMove::Hand"),
            ("Graveyard", None, None, None) => Some("ChooseMove::Graveyard"),
            ("Battlefield", None, None, None) => Some("ChooseMove::Battlefield { tapped: false }"),
            ("Battlefield", None, None, Some("True")) => {
                Some("ChooseMove::Battlefield { tapped: true }")
            }
            ("Library", Some("-1"), Some("True"), None) => {
                Some("ChooseMove::BottomOfLibraryRandom")
            }
            ("Library", Some("-1"), None, None) if self.zones2_prints(&["in any order"]) => {
                Some("ChooseMove::BottomOfLibraryChosenOrder")
            }
            _ => None,
        }
    }

    /// "Each player mills that many cards. For each player, you may cast a
    /// card that player milled this way without paying its mana cost."
    pub(super) fn zones2_mill_then_cast(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("Defined")? != "Player" || p.take("RememberMilled")? != "True" {
            return None;
        }
        let count = self.amount_or_count_ext(&p.take("NumCards")?)?;
        let (api, mut each) = self.named_step(sub.take().as_deref())?;
        if api != "RepeatEach" || each.take("RepeatPlayers")? != "Player" {
            return None;
        }
        let (api, mut choose) = self.named_step(each.take("RepeatSubAbility").as_deref())?;
        if api != "ChooseCard"
            || choose.take("Defined")? != "You"
            || choose.take("Choices")? != "Card.IsRemembered+nonLand+ControlledBy Remembered"
            || choose.take("ChoiceZone")? != "Graveyard"
            || choose.take("ImprintChosen")? != "True"
            || !choose.exhausted()
        {
            return None;
        }
        let (api, mut play) = self.named_step(each.take("SubAbility").as_deref())?;
        if !each.exhausted()
            || api != "Play"
            || play.take("Valid")? != "Card.IsImprinted"
            || play.take("ValidZone")? != "Graveyard"
            || play.take("Amount")? != "All"
            || play.take("ValidSA")? != "Spell"
            || play.take("WithoutManaCost")? != "True"
            || play.take("Optional")? != "True"
        {
            return None;
        }
        let (api, mut cleanup) = self.named_step(play.take("SubAbility").as_deref())?;
        if !play.exhausted()
            || api != "Cleanup"
            || cleanup.take("ClearRemembered")? != "True"
            || cleanup.take("ClearImprinted")? != "True"
            || !cleanup.exhausted()
        {
            return None;
        }
        let filter = self.body.filter_static(
            "AMONG",
            "Filter::And(&[Filter::Not(&Filter::LAND), Filter::OwnedBy(PlayerRel::EventPlayer), \
             Filter::InZone(ZoneRef::Graveyard)])",
        );
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::Mill {{ amount: {count}, target: \
             TargetSpec::Player(PlayerRel::EachPlayer) }}], then: &[Effect::ForEachPlayer {{ \
             players: PlayerRel::EachPlayer, effects: &[Effect::Play {{ \
             source: PlaySource::Remembered, filter: &{filter}, controller: PlayerRel::You, \
             count: PlayCount::One, cost: PlayCostMode::WithoutPayingManaCost, cast_only: true, \
             copy: false, exile_instead_of_graveyard: false, optional: true }}] }}] }}"
        )])
    }

    /// "Each opponent exiles the top X cards of their library. For each
    /// opponent, choose a land card that player owns exiled this way. You may
    /// play the chosen cards for as long as they remain exiled."
    pub(super) fn zones2_exile_then_choose_each(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        if p.take("Defined")? != "Player.Opponent"
            || p.take("ChangeNum")? != "All"
            || p.take("DestinationZone")? != "Exile"
            || p.take("RememberChanged")? != "True"
        {
            return None;
        }
        let count = self.amount_or_count_ext(&p.take("DigNum")?)?;
        let (api, mut each) = self.named_step(sub.take().as_deref())?;
        if api != "RepeatEach" || each.take("RepeatPlayers")? != "Opponent" {
            return None;
        }
        let (api, mut choose) = self.named_step(each.take("RepeatSubAbility").as_deref())?;
        let choices = choose.take("Choices")?;
        let valid = choices.strip_suffix(".IsRemembered+RememberedPlayerOwn")?;
        if api != "ChooseCard"
            || choose.take("ChoiceZone")? != "Exile"
            || choose.take("Mandatory")? != "True"
            || choose.take("Amount")? != "1"
            || choose.take("ImprintChosen")? != "True"
        {
            return None;
        }
        choose.take("ChoiceTitle");
        if !choose.exhausted() {
            return None;
        }
        let (api, mut effect) = self.named_step(each.take("SubAbility").as_deref())?;
        if !each.exhausted() || api != "Effect" || effect.take("RememberObjects")? != "Imprinted" {
            return None;
        }
        let permission =
            self.zones2_permission_of(&mut effect, sub, aim, false, "PlayerRel::EventPlayer")?;
        let (api, mut cleanup) = self.named_step(sub.take().as_deref())?;
        for key in ["ClearRemembered", "ClearImprinted", "ClearChosenCard"] {
            cleanup.take(key);
        }
        if api != "Cleanup" || !cleanup.exhausted() {
            return None;
        }
        let expr = self.filter_expr_in_zone(valid, true)?;
        let filter = self.body.filter_static(
            "AMONG",
            &format!(
                "Filter::And(&[{expr}, Filter::OwnedBy(PlayerRel::EventPlayer), \
                 Filter::InZone(ZoneRef::Exile)])"
            ),
        );
        let choice = Among::choice(
            &filter,
            1,
            "Amount::Fixed(1)",
            "ChooseMove::None",
            "ChooseMove::None",
            "",
        );
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::ForEachPlayer {{ players: \
             PlayerRel::EachOpponent, effects: &[Effect::ExileTop {{ who: PlayerRel::EventPlayer, \
             count: {count} }}] }}], then: &[Effect::ForEachPlayer {{ players: \
             PlayerRel::EachOpponent, effects: &[Effect::CaptureAffected {{ first: &[{choice}], \
             then: &[Effect::GrantRememberedExilePermission {{ filter: &Filter::Any, \
             permission: {permission} }}] }}] }}] }}"
        )])
    }

    /// "Reveal the top five cards of your library. Put a land card from among
    /// them onto the battlefield tapped and the rest into your graveyard."
    pub(super) fn zones2_dig_onto_battlefield(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || p.take("DestinationZone")? != "Battlefield"
            || p.take("DestinationZone2")? != "Graveyard"
        {
            return None;
        }
        let count = self.amount_or_count_ext(&p.take("DigNum")?)?;
        // The script leaves the reveal out where the card prints it. A card that
        // prints a look as well does not say which of the two this one is.
        let said = p.take("Reveal").as_deref() == Some("True");
        let printed = self.zones2_prints(&["reveal the top "]);
        if !said && printed && self.zones2_prints(&["look at the top "]) {
            return None;
        }
        let public = said || printed;
        let expr = self.filter_expr_in_zone(&p.take("ChangeValid")?, true)?;
        let filter = self.body.filter_static("DIG", &expr);
        let max = u8::try_from(self.plain_num(&p.take("ChangeNum")?)?)
            .ok()
            .filter(|n| *n > 0)?;
        let optional = p.take("Optional").as_deref() == Some("True");
        if optional != self.zones2_prints(&["you may put", "up to "]) {
            return None;
        }
        let min = if optional { 0 } else { max };
        let tapped = match p.take("Tapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        Some(vec![format!(
            "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, \
             reveal_all: {public}, reveal_chosen: false, filter: &{filter}, min_pick: {min}, \
             max_pick: {max}, picked: PeekPickDest::Battlefield {{ tapped: {tapped} }}, \
             rest: PeekRestDest::Graveyard, if_picked: &[] }}"
        )])
    }

    /// "Return that card to the battlefield … at the beginning of the next
    /// end step", for the permanent sacrificed as the ability's cost.
    pub(super) fn zones2_return_sacrificed(&self, p: &mut Params) -> Option<Vec<String>> {
        if p.take("Mode")? != "Phase"
            || p.take("Phase")? != "End of Turn"
            || p.take("RememberObjects")? != "SacrificedCards"
        {
            return None;
        }
        let (api, mut back) = self.named_step(p.take("Execute").as_deref())?;
        if api != "ChangeZone"
            || !matches!(
                back.take("Defined").as_deref(),
                Some("DelayTriggerRemembered" | "DelayTriggerRememberedLKI")
            )
            || !matches!(
                back.take("Origin").as_deref(),
                Some("Graveyard,Exile" | "Exile,Graveyard")
            )
            || back.take("Destination")? != "Battlefield"
            || !back.exhausted()
        {
            return None;
        }
        // A returning card names no controller in the script, and the card
        // does.
        let owner = self.zones2_prints(&["return that card to the battlefield under its owner's"]);
        if owner == self.zones2_prints(&["return that card to the battlefield under your control"])
        {
            return None;
        }
        let enter = Self::format_move_and_modify(
            "MoveSubject::Target(TargetSpec::EventObject)",
            None,
            false,
            owner,
            false,
            None,
            None,
            &[],
            "Duration::Indefinitely",
        );
        Some(vec![format!(
            "Effect::RegisterDelayedTrigger {{ when: DelayedTriggerWhen::AtStep {{ step: \
             DelayedStep::EndStep, whose: None, this_turn_only: false, recurring: false }}, \
             condition: None, targets: None, remember: TriggerRemember::SacrificedObject, \
             effects: &[{enter}] }}"
        )])
    }

    /// "Sacrifice it. If you do, …".
    pub(super) fn zones2_sacrifice_self_then(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("Defined")? != "Self" || p.take("RememberSacrificed")? != "True" {
            return None;
        }
        let (api, mut then) = self.named_step(sub.take().as_deref())?;
        if api != "Dig"
            || then.take("ConditionDefined")? != "Remembered"
            || then.take("ConditionPresent")? != "Card"
            || !self.zones2_prints(&["if you do, exile the top "])
        {
            return None;
        }
        let mut next = then.take("SubAbility");
        let effects = self.zones2_exile_among(&mut then, &mut next)?;
        if !then.exhausted() {
            return None;
        }
        *sub = next;
        Some(vec![format!(
            "Effect::SacrificeSelfThen {{ then: &[{}] }}",
            effects.join(", ")
        )])
    }
}
