//! "Until you reveal …": what a card says of the cards it turned over,
//! where the older readers know the turning over and not what follows.

use super::constants::counter_kind;
use super::lane_zones2::{Aim, Libraries};
use super::{Params, Tx};

/// Every card the enclosing capture remembers that is still in `zone` goes
/// to the bottom of its owner's library in a random order.
fn rest_to_bottom(zone: &str) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
         filter: &Filter::InZone(ZoneRef::{zone}), min: 0, max: Amount::Fixed(0), \
         reveal_chosen: false, movement: ChooseMove::None, \
         not_chosen_movement: ChooseMove::BottomOfLibraryRandom, then: &[], for_unchosen: &[] }}"
    )
}

/// The names a script gives the cards it turned over.
#[derive(Default)]
struct Names {
    /// The cards that were looked for.
    found: Vec<&'static str>,
    /// Every card turned over, the found ones with them.
    all: Vec<&'static str>,
}

impl Names {
    fn of(p: &mut Params) -> Option<Self> {
        let mut names = Self::default();
        for (key, name, found) in [
            ("RememberFound", "Remembered", true),
            ("RememberRevealed", "Remembered", false),
            ("ImprintFound", "Imprinted", true),
            ("ImprintRevealed", "Imprinted", false),
        ] {
            match p.take(key).as_deref() {
                None => {}
                Some("True") if found => names.found.push(name),
                Some("True") => names.all.push(name),
                Some(_) => return None,
            }
        }
        // One name for both is a name for all of them.
        names.found.retain(|name| !names.all.contains(name));
        Some(names)
    }

    fn name(list: &[&str], defined: Option<&str>) -> bool {
        defined.is_some_and(|defined| {
            let defined = defined.strip_suffix("Card").unwrap_or(defined);
            list.contains(&defined)
        })
    }

    fn found(&self, defined: Option<&str>) -> bool {
        Self::name(&self.found, defined)
    }

    /// `Card.IsRemembered`, `Creature.IsImprinted`: the filter without the
    /// name, if the name is one of `list`.
    fn filter(list: &[&str], valid: &str) -> Option<String> {
        list.iter().find_map(|name| {
            let mark = format!("Is{name}");
            let (kind, atoms) = valid.split_once('.')?;
            let rest: Vec<&str> = atoms.split('+').filter(|atom| *atom != mark).collect();
            (rest.len() + 1 == atoms.split('+').count()).then(|| {
                if rest.is_empty() {
                    kind.to_string()
                } else {
                    format!("{kind}.{}", rest.join("+"))
                }
            })
        })
    }
}

/// What a card goes on to say of the cards it turned over.
#[derive(Default)]
struct Follow {
    /// Said of the found ones, right after they were found.
    then: Vec<String>,
    /// Said of all of them, once every library is done.
    after: Vec<String>,
    /// The cards not found go to the bottom of that library.
    bottom: bool,
}

/// How the cards are turned over and where they go.
struct Turning {
    filter: String,
    count: String,
    exiling: bool,
    found: String,
    rest: &'static str,
}

impl Turning {
    /// One creature card is found: nothing else is assimilated (CR 701.72b).
    fn finds_one_creature(&self) -> bool {
        self.count == "Amount::Fixed(1)" && self.filter == "Filter::CREATURE"
    }
}

impl Tx<'_> {
    /// `DigUntil`, with everything the following lines say of the cards.
    pub(super) fn zones2_reveal_until(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        p.take("IsCurse");
        p.take("NoPutDesc");
        p.claim_label("ValidDescription", "Valid");
        let defined = p.take("Defined").map(|defined| {
            if defined == "Player.Opponent" {
                "Opponent".to_string()
            } else {
                defined
            }
        });
        let libraries = self.zones2_libraries(defined.as_deref(), aim)?;
        let names = Names::of(p)?;
        if p.has("MinTotalCMC") {
            return self.zones2_until_mana_value(p, sub, aim, &libraries, &names);
        }
        let mut turning = self.zones2_turning(p, &libraries)?;
        let mut follow = Follow::default();
        if let Some(put) = Self::zones2_optional_put(p, &mut turning)? {
            follow.then.push(put);
        }
        if !p
            .entries
            .iter()
            .all(|(key, _)| key.starts_with("Condition"))
        {
            return None;
        }
        self.zones2_follow(sub, aim, &libraries, &names, &mut turning, &mut follow)?;
        if follow.bottom {
            turning.rest = match (turning.rest, libraries.is_one()) {
                ("RevealUntilRest::Exile" | "RevealUntilRest::StayInLibrary", true)
                    if follow.after.is_empty() =>
                {
                    "RevealUntilRest::BottomRandom"
                }
                // The cards are still spoken of where they are.
                (rest @ ("RevealUntilRest::Exile" | "RevealUntilRest::StayInLibrary"), _) => {
                    let zone = if rest == "RevealUntilRest::Exile" {
                        "Exile"
                    } else {
                        "Library"
                    };
                    follow.after.push(rest_to_bottom(zone));
                    rest
                }
                _ => return None,
            };
        }
        let Turning {
            filter,
            count,
            exiling,
            found,
            rest,
        } = turning;
        let library = libraries.library();
        let then = follow.then.join(", ");
        let effect = libraries.around(format!(
            "Effect::RevealUntilThen {{ library: {library}, filter: &{filter}, count: {count}, \
             max_revealed: None, exile_while_revealing: {exiling}, found: {found}, rest: {rest}, \
             then: &[{then}] }}"
        ));
        Some(vec![Self::zones2_captured(effect, &follow.after)])
    }

    /// `effect`, and then what is said of the cards it touched.
    pub(super) fn zones2_captured(effect: String, after: &[String]) -> String {
        if after.is_empty() {
            return effect;
        }
        format!(
            "Effect::CaptureAffected {{ first: &[{effect}], then: &[{}] }}",
            after.join(", ")
        )
    }

    /// "Until they have exiled cards with total mana value 20 or greater".
    fn zones2_until_mana_value(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        libraries: &Libraries,
        names: &Names,
    ) -> Option<Vec<String>> {
        let total = u16::try_from(self.plain_num(&p.take("MinTotalCMC")?)?).ok()?;
        if !matches!(p.take("Valid").as_deref(), None | Some("Card"))
            || p.take("FoundDestination")? != "Exile"
            || p.take("RevealedDestination")? != "Exile"
            || !names.found.is_empty()
        {
            return None;
        }
        let library = libraries.library();
        let effect = libraries.around(format!(
            "Effect::ExileUntilManaValue {{ library: {library}, at_least: {total} }}"
        ));
        let mut after = Vec::new();
        if !names.all.is_empty() {
            after.push(self.zones2_grant_remembered(sub, aim, library)?);
        }
        Some(vec![Self::zones2_captured(effect, &after)])
    }

    /// The permission a following `Effect` line gives for the remembered
    /// cards.
    fn zones2_grant_remembered(
        &mut self,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        library: &str,
    ) -> Option<String> {
        let permission = self.zones2_permission(sub, aim, false, library)?;
        Some(format!(
            "Effect::GrantRememberedExilePermission {{ filter: &Filter::Any, \
             permission: {permission} }}"
        ))
    }

    /// The filter, the number and the places of a `DigUntil`.
    fn zones2_turning(&mut self, p: &mut Params, libraries: &Libraries) -> Option<Turning> {
        let count = match p.take("Amount") {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => self.amount_or_count_ext(&raw)?,
        };
        let expr = self.filter_expr_in_zone(&p.take("Valid")?, true)?;
        let filter = self.body.filter_static("REVEAL_UNTIL", &expr);
        let flag = |p: &mut Params, key: &str| match p.take(key).as_deref() {
            None => Some(false),
            Some("True") => Some(true),
            Some(_) => None,
        };
        let random = flag(p, "RevealRandomOrder")?;
        let shuffle = flag(p, "Shuffle")?;
        let tapped = flag(p, "Tapped")?;
        let yours = flag(p, "GainControl")? || libraries.library() == "PlayerRel::You";
        let rest = match (
            p.take("RevealedDestination")?.as_str(),
            p.take("RevealedLibraryPosition").as_deref(),
        ) {
            ("Library", None | Some("0" | "-1")) if shuffle && !random => {
                "RevealUntilRest::ShuffleIntoLibrary"
            }
            _ if shuffle => return None,
            ("Library", None | Some("0")) if !random => "RevealUntilRest::StayInLibrary",
            ("Library", Some("-1")) if random => "RevealUntilRest::BottomRandom",
            ("Library", Some("-1")) if self.zones2_prints(&["in any order"]) => {
                "RevealUntilRest::BottomChosenOrder"
            }
            ("Exile", None) if !random => "RevealUntilRest::Exile",
            ("Graveyard", None) if !random => "RevealUntilRest::Graveyard",
            _ => return None,
        };
        let found = match p.take("FoundDestination").as_deref() {
            Some("Battlefield") => format!(
                "RevealUntilFound::Battlefield {{ tapped: {tapped}, under_your_control: {yours} }}"
            ),
            _ if tapped => return None,
            None if rest == "RevealUntilRest::StayInLibrary" => {
                "RevealUntilFound::StayInLibrary".to_string()
            }
            Some("Exile") => "RevealUntilFound::Exile".to_string(),
            Some("Hand") => "RevealUntilFound::Hand".to_string(),
            Some("Graveyard") => "RevealUntilFound::Graveyard".to_string(),
            _ => return None,
        };
        Some(Turning {
            filter,
            count,
            exiling: found == "RevealUntilFound::Exile" && rest == "RevealUntilRest::Exile",
            found,
            rest,
        })
    }

    /// "You may put that card onto the battlefield. If you don't, put it into
    /// your hand": the hand also takes an Aura that finds nothing to enchant.
    #[allow(clippy::option_option)]
    fn zones2_optional_put(p: &mut Params, turning: &mut Turning) -> Option<Option<String>> {
        if !p.has("OptionalFoundMove") {
            return Some(None);
        }
        if p.take("OptionalFoundMove")? != "True"
            || p.take("OptionalNoDestination")? != "Hand"
            || turning.count != "Amount::Fixed(1)"
            || turning.found
                != "RevealUntilFound::Battlefield { tapped: false, under_your_control: true }"
        {
            return None;
        }
        turning.found = "RevealUntilFound::StayInLibrary".to_string();
        Some(Some(
            "Effect::ChooseCardEx { chooser: PlayerRel::You, zone: ChooseZone::Found, filter: \
             &Filter::Any, min: 0, max: Amount::Fixed(1), reveal_chosen: false, movement: \
             ChooseMove::Battlefield { tapped: false }, not_chosen_movement: ChooseMove::Hand, \
             then: &[], for_unchosen: &[] }, Effect::ChooseCardEx { chooser: PlayerRel::You, \
             zone: ChooseZone::Found, filter: &Filter::InZone(ZoneRef::Library), min: 0, max: \
             Amount::Fixed(0), reveal_chosen: false, movement: ChooseMove::None, \
             not_chosen_movement: ChooseMove::Hand, then: &[], for_unchosen: &[] }"
                .to_string(),
        ))
    }

    /// The lines after a `DigUntil` that speak of its cards.
    fn zones2_follow(
        &mut self,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        libraries: &Libraries,
        names: &Names,
        turning: &mut Turning,
        follow: &mut Follow,
    ) -> Option<()> {
        for _ in 0..8 {
            let Some(name) = sub.clone() else {
                return Some(());
            };
            let (api, mut step) = self.named_step(Some(&name))?;
            let next = step.take("SubAbility");
            match api.as_str() {
                "Cleanup" => {
                    for key in ["ClearRemembered", "ClearImprinted", "ClearChosenCard"] {
                        if !matches!(step.take(key).as_deref(), None | Some("True")) {
                            return None;
                        }
                    }
                    *sub = next;
                    return step.exhausted().then_some(());
                }
                "DelayedTrigger" => {
                    let sacrifice = self.zones2_sacrifice_found(&mut step, names)?;
                    follow.then.push(sacrifice);
                }
                "Assimilate" if names.found(step.peek("Defined")) => {
                    step.take("Defined");
                    if !turning.finds_one_creature() || !libraries.is_one() {
                        return None;
                    }
                    follow
                        .then
                        .push("Effect::Assimilate { target: TargetSpec::EventObject }".to_string());
                }
                "ChangeZoneAll" if !follow.bottom => {
                    Self::zones2_all_to_the_bottom(&mut step, names, turning)?;
                    follow.bottom = true;
                }
                "ChangeZone"
                    if turning.exiling
                        && names.found(step.peek("Defined"))
                        && libraries.is_one() =>
                {
                    step.take("Defined");
                    if step.take("Origin")? != "Exile" || step.take("Destination")? != "Battlefield"
                    {
                        return None;
                    }
                    turning.found = "RevealUntilFound::Battlefield { tapped: false, \
                                     under_your_control: true }"
                        .to_string();
                }
                "PutCounter" if names.found(step.peek("Defined")) => {
                    step.take("Defined");
                    let (suspend, after) = self.zones2_suspend(&mut step, next.as_ref(), names)?;
                    follow.then.push(suspend);
                    *sub = after;
                    if step.exhausted() {
                        continue;
                    }
                    return None;
                }
                "PutCounter" if step.peek("Optional") == Some("True") => {
                    let (choice, after) = self.zones2_counter_or_cast(
                        &mut step,
                        next.as_ref(),
                        aim,
                        libraries,
                        names,
                    )?;
                    follow.after.push(choice);
                    *sub = after;
                    if step.exhausted() {
                        continue;
                    }
                    return None;
                }
                "ChooseCard" => {
                    let (choice, after) =
                        self.zones2_assimilate_one(&mut step, next.as_ref(), names)?;
                    follow.after.push(choice);
                    *sub = after;
                    if step.exhausted() {
                        continue;
                    }
                    return None;
                }
                "Effect" if turning.exiling => {
                    // The permission names one set; which one decides what it
                    // is given for.
                    let remembered = step.peek("RememberObjects")?.to_string();
                    if !Names::name(&names.all, Some(&remembered)) {
                        return None;
                    }
                    let grant = self.zones2_grant_remembered(sub, aim, libraries.library())?;
                    follow.after.push(grant);
                    return Some(());
                }
                _ => return None,
            }
            if !step.exhausted() {
                return None;
            }
            *sub = next;
        }
        None
    }

    /// "Then put all cards revealed this way on the bottom of your library in
    /// a random order."
    fn zones2_all_to_the_bottom(step: &mut Params, names: &Names, turning: &Turning) -> Option<()> {
        let from = match turning.rest {
            "RevealUntilRest::Exile" => "Exile",
            "RevealUntilRest::StayInLibrary" => "Library",
            _ => return None,
        };
        (Names::filter(&names.all, &step.take("ChangeType")?)? == "Card"
            && step.take("Origin")? == from
            && step.take("Destination")? == "Library"
            && step.take("LibraryPosition")? == "-1"
            && step.take("RandomOrder")? == "True")
            .then_some(())
    }

    /// "Sacrifice those lands at the beginning of your next end step."
    fn zones2_sacrifice_found(&mut self, step: &mut Params, names: &Names) -> Option<String> {
        if step.take("Mode")? != "Phase"
            || step.take("Phase")? != "End of Turn"
            || !names.found(step.take("RememberObjects").as_deref())
        {
            return None;
        }
        let whose = match step.take("ValidPlayer").as_deref() {
            None => "None",
            Some("You") => "Some(PlayerRel::You)",
            Some(_) => return None,
        };
        let (api, mut sacrifice) = self.named_step(step.take("Execute").as_deref())?;
        if api != "SacrificeAll"
            || !matches!(
                sacrifice.take("Defined").as_deref(),
                Some("DelayTriggerRemembered" | "DelayTriggerRememberedLKI")
            )
            || !sacrifice.exhausted()
        {
            return None;
        }
        Some(format!(
            "Effect::RepeatEachObject {{ zone: ZoneSel::Battlefield, filter: &Filter::Any, \
             only_found: true, then: &[Effect::RegisterDelayedTrigger {{ when: \
             DelayedTriggerWhen::AtStep {{ step: DelayedStep::EndStep, whose: {whose}, \
             this_turn_only: false, recurring: false }}, condition: None, targets: None, \
             remember: TriggerRemember::EventObject, effects: &[Effect::IfEventObjectMatches {{ \
             filter: &Filter::ControlledByYou, then: &[Effect::SacrificeEvent] }}] }}] }}"
        ))
    }

    /// "Put two time counters on that card. If it doesn't have suspend, it
    /// gains suspend", and the line after the two.
    fn zones2_suspend(
        &mut self,
        step: &mut Params,
        next: Option<&String>,
        names: &Names,
    ) -> Option<(String, Option<String>)> {
        if step.take("CounterType")? != "TIME" {
            return None;
        }
        let counters = self.amount_or_count_ext(&step.take("CounterNum")?)?;
        let (api, mut gains) = self.named_step(next.map(String::as_str))?;
        let defined = gains.take("Defined")?;
        let after = gains.take("SubAbility");
        if api != "Pump"
            || !names.found(Some(defined.strip_suffix(".withoutSuspend")?))
            || gains.take("KW")? != "Suspend"
            || gains.take("PumpZone")? != "Exile"
            || gains.take("Duration")? != "Permanent"
            || !gains.exhausted()
        {
            return None;
        }
        Some((
            format!(
                "Effect::SuspendCard {{ target: TargetSpec::EventObject, counters: {counters} }}"
            ),
            after,
        ))
    }

    /// "You may put a +1/+1 counter on this creature. If you don't, you may
    /// cast the exiled nonland card until end of turn."
    fn zones2_counter_or_cast(
        &mut self,
        step: &mut Params,
        next: Option<&String>,
        aim: Aim<'_>,
        libraries: &Libraries,
        names: &Names,
    ) -> Option<(String, Option<String>)> {
        if step.take("Optional")? != "True"
            || step.take("Defined")? != "Self"
            || step.take("RememberPut")? != "True"
            || !libraries.is_one()
            || names.found.contains(&"Remembered")
            || !names.all.is_empty()
        {
            return None;
        }
        let kind = counter_kind(&step.take("CounterType")?)?;
        let amount = self.amount_or_count_ext(&step.take("CounterNum")?)?;
        let (api, mut cast) = self.named_step(Some(next?))?;
        if api != "Effect"
            || !names.found(cast.take("RememberObjects").as_deref())
            || cast.take("ConditionDefined")? != "Remembered"
            || cast.take("ConditionPresent")? != "Card"
            || cast.take("ConditionCompare")? != "EQ0"
        {
            return None;
        }
        let mut after = None;
        let permission =
            self.zones2_permission_of(&mut cast, &mut after, aim, false, libraries.library())?;
        // Every other card exiled this way is a land.
        if !permission.starts_with("ExilePermission::cast(")
            || !self.zones2_prints(&["until they exile a nonland card"])
        {
            return None;
        }
        let nonland = self
            .body
            .filter_static("NONLAND", "Filter::Not(&Filter::LAND)");
        Some((
            format!(
                "Effect::MayDoElse {{ then: &[Effect::AddCounterSource {{ kind: {kind}, \
                 amount: {amount} }}], otherwise: &[Effect::GrantRememberedExilePermission {{ \
                 filter: &{nonland}, permission: {permission} }}] }}"
            ),
            after,
        ))
    }

    /// "Assimilate one of the creature cards revealed this way."
    fn zones2_assimilate_one(
        &mut self,
        step: &mut Params,
        next: Option<&String>,
        names: &Names,
    ) -> Option<(String, Option<String>)> {
        let valid = Names::filter(&names.all, &step.take("Choices")?)?;
        if step.take("ChoiceZone")? != "Library"
            || step.take("Mandatory")? != "True"
            || step.take("ForgetChosen")? != "True"
        {
            return None;
        }
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static(
            "REVEALED",
            &format!("Filter::And(&[{expr}, Filter::InZone(ZoneRef::Library)])"),
        );
        let (api, mut assimilate) = self.named_step(next.map(String::as_str))?;
        let after = assimilate.take("SubAbility");
        if api != "Assimilate"
            || assimilate.take("Defined")? != "ChosenCard"
            || !assimilate.exhausted()
        {
            return None;
        }
        Some((
            format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
                 filter: &{filter}, min: 1, max: Amount::Fixed(1), reveal_chosen: false, \
                 movement: ChooseMove::None, not_chosen_movement: ChooseMove::None, then: \
                 &[Effect::Assimilate {{ target: TargetSpec::EventObject }}], for_unchosen: &[] }}"
            ),
            after,
        ))
    }
}
