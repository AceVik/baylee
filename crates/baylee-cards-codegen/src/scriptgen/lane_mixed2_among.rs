//! Wordings of the lane "mixed2" that choose among the cards a step has just
//! moved or revealed, or count them: "you may put a creature card exiled this
//! way onto the battlefield", "the greatest power among creature cards put into
//! your graveyard this way". Each function answers `None` for a wording that is
//! not its own.

use super::{Chain, Params, Tx};

const YOU: &str = "PlayerRel::You";

/// One card of what is remembered, or none, and what is done with it.
fn one_of_them(filter: &str, least: u8, movement: &str, then: &[String]) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
         filter: &{filter}, min: {least}, max: Amount::Fixed(1), reveal_chosen: false, \
         movement: ChooseMove::{movement}, not_chosen_movement: ChooseMove::None, \
         then: &[{}], for_unchosen: &[] }}",
        then.join(", ")
    )
}

fn capture(first: &str, then: &[String]) -> Vec<String> {
    vec![format!(
        "Effect::CaptureAffected {{ first: &[{first}], then: &[{}] }}",
        then.join(", ")
    )]
}

/// "If evidence was collected", said of one more step.
fn collected_too(step: &mut Params) -> bool {
    step.take("ConditionDefined").as_deref() == Some("Collected")
        && step.take("ConditionPresent").as_deref() == Some("Card")
}

impl Tx<'_> {
    pub(super) fn lane_mixed2_among(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        match api {
            "Dig" if p.has("RememberMovedToZone") => self.among_put_in_the_graveyard(p, sub, chain),
            "Dig" if p.peek("DestinationZone") == Some("Exile") => {
                self.among_exiled_tops(p, sub, chain)
            }
            "Dig" if p.has("RememberRevealed") => self.among_revealed_tops(p, sub, chain),
            "Mill" => self.among_milled(p, sub),
            "DestroyAll" => self.among_destroyed(p, sub),
            "Reveal" => self.among_revealed_from_hand(p, sub),
            "GenericChoice" => self.among_as_often_as_you_choose(p, sub),
            "ChangeZone" if p.peek("ConditionDefined") == Some("Collected") => {
                self.among_same_name(p, sub)
            }
            _ => None,
        }
    }

    /// The number a step is about, asked for in the words of its SVar.
    fn among_number(&self, p: &mut Params, key: &str) -> Option<String> {
        let name = p.take(key)?;
        self.svars.get(name.trim()).cloned()
    }

    /// "Exile the top X cards of your library", and one of three sentences
    /// about them.
    fn among_exiled_tops(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        p.take("Reveal");
        let who = match p.take("Defined").as_deref() {
            None | Some("You") => YOU,
            Some("Player") => "PlayerRel::EachPlayer",
            Some(_) => return None,
        };
        if p.take("DestinationZone").as_deref() != Some("Exile")
            || p.take("ChangeNum").as_deref() != Some("All")
            || !matches!(p.take("ChangeValid").as_deref(), None | Some("Card"))
            || p.take("RememberChanged").as_deref() != Some("True")
        {
            return None;
        }
        let count = p.take("DigNum")?;
        let count = self.amount_or_count_ext(&count)?;
        let marked = p.take("ExileWithCounters");
        let first = format!("Effect::ExileTop {{ who: {who}, count: {count} }}");
        let (api, mut next) = self.moved_next(sub)?;
        let then = match (api.as_str(), marked) {
            ("ChangeZone", None) if who == YOU => self.among_one_enters(&mut next, sub)?,
            ("GenericChoice", None) if who == YOU && count == "Amount::Fixed(1)" => {
                self.among_damage_or_play(&mut next, chain)?
            }
            ("PutCounter", Some(kind)) => self.among_marked(&mut next, &kind)?,
            _ => return None,
        };
        if !next.exhausted() {
            return None;
        }
        self.moved_forgets(sub)?;
        Some(capture(&first, &then))
    }

    /// "You may put a creature card exiled this way onto the battlefield. It
    /// gains haste. Return it to your hand at the beginning of the next end
    /// step."
    fn among_one_enters(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("Origin").as_deref() != Some("Exile")
            || p.take("Destination").as_deref() != Some("Battlefield")
            || p.take("Imprint").as_deref() != Some("True")
            || p.take("Hidden").as_deref() != Some("True")
            || p.take("Optional").as_deref() != Some("True")
            || p.take("ChangeNum").as_deref() != Some("1")
        {
            return None;
        }
        let filter = self.among_filter(p, "ChangeType", "AMONG")?;
        let (api, mut gain) = self.moved_next(sub)?;
        if api != "Animate"
            || gain.take("Defined").as_deref() != Some("Imprinted")
            || gain.take("Keywords").as_deref() != Some("Haste")
            || gain.take("Duration").as_deref() != Some("Permanent")
            || gain.take("AtEOT").as_deref() != Some("Hand")
            || !gain.exhausted()
        {
            return None;
        }
        let then = [
            "Effect::ModifyEvent { modifier: Modifier::AddKeyword(KeywordSet::HASTE), \
             duration: Duration::Indefinitely }"
                .to_string(),
            "Effect::RegisterDelayedTrigger { when: DelayedTriggerWhen::AtStep { \
             step: DelayedStep::EndStep, whose: None, this_turn_only: false, recurring: false }, \
             condition: None, targets: None, remember: TriggerRemember::EventObject, \
             effects: &[Effect::ReturnToHand { target: TargetSpec::EventObject }] }"
                .to_string(),
        ];
        Some(vec![one_of_them(
            &filter,
            0,
            "Battlefield { tapped: false }",
            &then,
        )])
    }

    /// The filter of a remembered card, without the clause that says so.
    fn among_filter(&mut self, p: &mut Params, key: &str, name: &str) -> Option<String> {
        let valid = p.take(key)?;
        let valid = Self::strip_filter_attr(&valid, "IsRemembered")?;
        // A token is no card, and there is none left where cards are chosen.
        let valid = Self::strip_filter_attr(&valid, "!token").unwrap_or(valid);
        let expr = self.filter_expr_in_zone(&valid, true)?;
        Some(self.body.filter_static(name, &expr))
    }

    /// "You may have [this] deal damage to that creature equal to the exiled
    /// card's mana value. If you don't, you may play that card until end of
    /// turn."
    fn among_damage_or_play(&mut self, p: &mut Params, chain: &Chain) -> Option<Vec<String>> {
        let target = chain.target.clone()?;
        if p.take("Defined").as_deref() != Some("You") || !Self::zones_aims_at_one(chain) {
            return None;
        }
        let choices = p.take("Choices")?;
        let (damage, play) = choices.split_once(',')?;
        let (api, mut damage) = self.named_step(Some(damage))?;
        damage.drop_prose();
        if api != "DealDamage"
            || !matches!(
                damage.take("Defined").as_deref(),
                Some("ParentTarget" | "Targeted")
            )
            || self.among_number(&mut damage, "NumDmg").as_deref()
                != Some("Remembered$CardManaCost")
            || !damage.exhausted()
        {
            return None;
        }
        let (api, mut play) = self.named_step(Some(play))?;
        play.drop_prose();
        let says = play.take("StaticAbilities")?;
        if api != "Effect"
            || !matches!(
                play.take("RememberObjects").as_deref(),
                Some("RememberedCard" | "Remembered")
            )
            || !matches!(play.take("ExileOnMoved").as_deref(), None | Some("Exile"))
            || !play.exhausted()
        {
            return None;
        }
        let (mode, mut says) = Params::parse(self.svars.get(says.trim())?)?;
        says.drop_prose();
        if mode != "Continuous"
            || says.take("MayPlay").as_deref() != Some("True")
            || !matches!(says.take("EffectZone").as_deref(), None | Some("Command"))
            || says.take("Affected").as_deref() != Some("Card.IsRemembered")
            || says.take("AffectedZone").as_deref() != Some("Exile")
            || !says.exhausted()
        {
            return None;
        }
        Some(vec![format!(
            "Effect::MayDoElse {{ then: &[Effect::DealDamage {{ \
             amount: Amount::RememberedManaValue, target: {target} }}], \
             otherwise: &[Effect::GrantRememberedExilePermission {{ filter: &Filter::Any, \
             permission: ExilePermission::play(PlayWindow::ThisTurn) }}] }}"
        )])
    }

    /// "Put a fetch counter on each of them. Put a +1/+1 counter on [this] for
    /// each noncreature card exiled this way."
    fn among_marked(&mut self, p: &mut Params, mark: &str) -> Option<Vec<String>> {
        let mark = super::counter_kind(mark)?;
        let kind = super::counter_kind(&p.take("CounterType")?)?;
        let counted = self.among_number(p, "CounterNum")?;
        let valid = counted.strip_prefix("Count$ValidExile ")?;
        if p.has("Defined") {
            return None;
        }
        let valid = Self::strip_filter_attr(valid, "IsRemembered")?;
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("COUNTED", &expr);
        Some(vec![
            format!(
                "Effect::ForEachRemembered {{ filter: &Filter::Any, \
                 effects: &[Effect::AddCountersTo {{ target: TargetSpec::EventObject, \
                 kind: {mark}, amount: Amount::Fixed(1) }}] }}"
            ),
            format!(
                "Effect::AddCounterSource {{ kind: {kind}, \
                 amount: Amount::ThisWay(ThisWay::Exiled(&{filter})) }}"
            ),
        ])
    }

    /// "Look at the top four cards of your library. Put one of them into your
    /// hand and the rest into your graveyard. You gain life equal to the
    /// greatest power among creature cards put into your graveyard this way."
    fn among_put_in_the_graveyard(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if p.take("RememberMovedToZone").as_deref() != Some("2")
            || p.peek("DestinationZone2") != Some("Graveyard")
            || p.has("Defined")
        {
            return None;
        }
        let looks = self.moved_apart(&super::lane_zones::spec_of("Dig", p))?;
        while let Some(key) = p.first_key().map(str::to_string) {
            p.take(&key);
        }
        let (api, mut gain) = self.moved_next(sub)?;
        if api != "GainLife" || !matches!(gain.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        let counted = self.among_number(&mut gain, "LifeAmount")?;
        let valid = counted
            .strip_prefix("Count$ValidGraveyard ")?
            .strip_suffix("$GreatestCardPower")?;
        let valid = Self::strip_filter_attr(valid, "IsRemembered")?;
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("COUNTED", &expr);
        if !gain.exhausted() {
            return None;
        }
        self.moved_forgets(sub)?;
        chain.effects.extend(looks);
        Some(vec![format!(
            "Effect::GainLife {{ amount: Amount::GreatestThisWay {{ \
             what: ThisWay::Milled(&{filter}), of: CardNumber::Power, who: PlayerRel::You }} }}"
        )])
    }

    /// "Reveal the top ten cards of your library. For each blue mana symbol in
    /// the mana costs of the revealed cards, target opponent mills a card. Then
    /// put the cards you revealed this way on the bottom of your library in any
    /// order."
    fn among_revealed_tops(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if p.take("RememberRevealed").as_deref() != Some("True")
            || p.take("Reveal").as_deref() != Some("True")
            || p.take("ChangeNum").as_deref() != Some("0")
            || p.has("Defined")
            || chain.target.is_some()
            || !self
                .oracle
                .to_ascii_lowercase()
                .contains("on the bottom of your library in any order")
        {
            return None;
        }
        let count = p.take("DigNum")?;
        let count = self.amount_or_count_ext(&count)?;
        let (api, mut mill) = self.moved_next(sub)?;
        if api != "Mill" || mill.take("ValidTgts").as_deref() != Some("Opponent") {
            return None;
        }
        let symbols = self.among_symbols(&mut mill, "NumCards", "ZoneSel::LibraryYou")?;
        if !mill.exhausted() {
            return None;
        }
        self.moved_forgets(sub)?;
        chain.target = Some("TargetSpec::AnyOpponent".to_string());
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::RevealTop {{ player: PlayerRel::You, \
             count: {count}, filter: &Filter::Any, if_matches: &[], otherwise: &[] }}], then: &[Effect::Mill {{ target: PlayerRel::Chosen, \
             amount: {symbols} }}, Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Remembered, filter: &Filter::Any, min: 0, max: Amount::Fixed(0), \
             reveal_chosen: false, movement: ChooseMove::None, \
             not_chosen_movement: ChooseMove::BottomOfLibraryChosenOrder, then: &[], \
             for_unchosen: &[] }}] }}"
        )])
    }

    /// The mana symbols of one color in the costs of the remembered cards, in
    /// the zone they are in.
    fn among_symbols(&self, p: &mut Params, key: &str, zone: &str) -> Option<String> {
        let counted = self.among_number(p, key)?;
        let said = counted.strip_prefix("Remembered$ChromaSource.")?;
        let (color, twice) = match said.split_once('/') {
            None => (said, false),
            Some((color, "Twice")) => (color, true),
            Some(_) => return None,
        };
        let color = super::color_const(color)?;
        let symbols = format!(
            "Amount::ManaSymbolsIn {{ zone: {zone}, filter: &Filter::IsRemembered, \
             color: {color} }}"
        );
        Some(if twice {
            format!("Amount::Times {{ factor: 2, base: &{symbols} }}")
        } else {
            symbols
        })
    }

    /// "Each player mills three cards. You may exile a creature card from among
    /// the cards milled this way. If you do, [this] becomes a copy of that card,
    /// except it has this ability."
    fn among_milled(&mut self, p: &mut Params, sub: &mut Option<String>) -> Option<Vec<String>> {
        if p.take("Defined").as_deref() != Some("Player")
            || p.take("RememberMilled").as_deref() != Some("True")
            || !self
                .oracle
                .to_ascii_lowercase()
                .contains("you may exile a creature card from among the cards milled this way")
        {
            return None;
        }
        let count = p.take("NumCards")?;
        let count = self.amount_or_count_ext(&count)?;
        let (api, mut exile) = self.moved_next(sub)?;
        if api != "ChangeZone"
            || exile.take("Origin").as_deref() != Some("Graveyard")
            || exile.take("Destination").as_deref() != Some("Exile")
            || exile.take("Hidden").as_deref() != Some("True")
            || exile.take("ChangeNum").as_deref() != Some("1")
            || exile.take("Imprint").as_deref() != Some("True")
        {
            return None;
        }
        exile.take("ForgetOtherRemembered");
        exile.take("SelectPrompt");
        let filter = self.among_filter(&mut exile, "ChangeType", "AMONG")?;
        let (api, mut copy) = self.moved_next(sub)?;
        if api != "Clone"
            || copy.take("Defined").as_deref() != Some("Imprinted")
            || copy.take("ConditionDefined").as_deref() != Some("Imprinted")
            || copy.take("ConditionZone").as_deref() != Some("Exile")
            || copy.take("ConditionPresent").as_deref() != Some("Card")
            || copy.take("GainThisAbility").as_deref() != Some("True")
            || !copy.exhausted()
            || !exile.exhausted()
            || sub.is_some()
        {
            return None;
        }
        let copy = "Effect::BecomeCopy { subject: TargetSlot::This, subject_filter: None, \
                    original: TargetSpec::EventObject, original_is_second_target: false, \
                    until_eot: false, mods: &[CopyMod::KeepResolvingAbility] }"
            .to_string();
        Some(capture(
            &format!("Effect::Mill {{ target: PlayerRel::EachPlayer, amount: {count} }}"),
            &[one_of_them(&filter, 0, "Exile", &[copy])],
        ))
    }

    /// "Destroy all creatures, then return a creature card put into a graveyard
    /// this way to the battlefield under your control. It's a black Zombie in
    /// addition to its other colors and types."
    fn among_destroyed(&mut self, p: &mut Params, sub: &mut Option<String>) -> Option<Vec<String>> {
        if p.take("RememberDestroyed").as_deref() != Some("True") {
            return None;
        }
        let destroys = self.moved_apart(&super::lane_zones::spec_of("DestroyAll", p))?;
        while let Some(key) = p.first_key().map(str::to_string) {
            p.take(&key);
        }
        let (api, mut back) = self.moved_next(sub)?;
        if api != "ChangeZone"
            || back.take("Origin").as_deref() != Some("Graveyard")
            || back.take("Destination").as_deref() != Some("Battlefield")
            || back.take("Hidden").as_deref() != Some("True")
            || back.take("ChangeNum").as_deref() != Some("1")
            || back.take("GainControl").as_deref() != Some("True")
        {
            return None;
        }
        let filter = self.among_filter(&mut back, "ChangeType", "AMONG")?;
        let becomes = back.take("StaticEffect")?;
        let becomes = self.among_entry_modifiers(&becomes)?;
        if !back.exhausted() {
            return None;
        }
        self.moved_forgets(sub)?;
        let enters = format!(
            "Effect::MoveAndModify {{ subject: MoveSubject::Target(TargetSpec::EventObject), \
             expected_origin: Some(ZoneRef::Graveyard), blink: false, owner_control: false, \
             tapped: false, face: None, counters: None, modifiers: &[{becomes}], \
             duration: Duration::Indefinitely, attach_source: false, when_source_leaves: None }}"
        );
        Some(capture(
            &destroys.join(", "),
            &[one_of_them(&filter, 1, "None", &[enters])],
        ))
    }

    /// The types and colors a card has in addition from the moment it enters.
    fn among_entry_modifiers(&mut self, name: &str) -> Option<String> {
        let (mode, mut says) = Params::parse(self.svars.get(name.trim())?)?;
        says.drop_prose();
        if mode != "Continuous" || says.take("Affected").as_deref() != Some("Card.IsRemembered") {
            return None;
        }
        let mut modifiers = Vec::new();
        for subtype in says.take("AddType")?.split('&') {
            let subtype = self.single_subtype_const(subtype.trim())?;
            modifiers.push(format!("Modifier::AddSubtype({subtype})"));
        }
        if let Some(color) = says.take("AddColor") {
            let color = super::color_const(color.trim())?;
            modifiers.push(format!(
                "Modifier::AddColor(ColorSet::from_slice(&[{color}]))"
            ));
        }
        says.exhausted().then(|| modifiers.join(", "))
    }

    /// "You may reveal a Dinosaur card from your hand. If you do or if you
    /// control another Dinosaur, …" and "reveal any number of cards in your
    /// hand. You gain 2 life for each green mana symbol in those cards' mana
    /// costs."
    fn among_revealed_from_hand(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("RememberRevealed").as_deref() != Some("True") {
            return None;
        }
        let any_number = p.take("AnyNumber").as_deref() == Some("True");
        let optional = p.take("Optional").as_deref() == Some("True");
        if any_number == optional {
            return None;
        }
        let filter = match p.take("RevealValid") {
            None => "Filter::Any".to_string(),
            Some(valid) => {
                let expr = self.filter_expr_in_zone(&valid, true)?;
                self.body.filter_static("REVEALED", &expr)
            }
        };
        let (api, mut gain) = self.moved_next(sub)?;
        if api != "GainLife" || !matches!(gain.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        let (most, then) = if any_number {
            let life = self.among_symbols(&mut gain, "LifeAmount", "ZoneSel::HandYou")?;
            (
                "Amount::HandSize(PlayerRel::You)",
                format!("Effect::GainLife {{ amount: {life} }}"),
            )
        } else {
            let asked = gain.take("ConditionCheckSVar")?;
            let other = asked.strip_prefix("Count$RememberedSize/Plus.")?;
            let other = self
                .svars
                .get(other)?
                .strip_prefix("Count$Valid ")?
                .to_string();
            let expr = self.filter_expr(&other)?;
            let other = self.body.filter_static("OTHER", &expr);
            let life = gain.take("LifeAmount")?;
            let life = self.amount_or_count_ext(&life)?;
            (
                "Amount::Fixed(1)",
                format!(
                    "Effect::IfCondition {{ condition: Condition::Any(&[\
                     Condition::AmountAtLeast(Amount::RememberedCount, 1), \
                     Condition::BattlefieldCount(&{other}, 1)]), \
                     then: &[Effect::GainLife {{ amount: {life} }}], \
                     otherwise: &[] }}"
                ),
            )
        };
        if !gain.exhausted() {
            return None;
        }
        self.moved_forgets(sub)?;
        Some(capture(
            &format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::You), filter: &{filter}, min: 0, max: {most}, \
                 reveal_chosen: true, movement: ChooseMove::None, \
                 not_chosen_movement: ChooseMove::None, then: &[], for_unchosen: &[] }}"
            ),
            &[then],
        ))
    }

    /// "As many times as you choose, you may exile the top card of your library.
    /// If the total mana value of the cards exiled this way is 13 or less, you
    /// may cast any number of spells from among those cards without paying their
    /// mana costs."
    fn among_as_often_as_you_choose(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("Defined").as_deref() != Some("You") || sub.is_some() {
            return None;
        }
        let choices = p.take("Choices")?;
        let (repeat, stop) = choices.split_once(',')?;
        let (api, mut repeat) = self.named_step(Some(repeat))?;
        if api != "Repeat"
            || repeat.take("RepeatOptional").as_deref() != Some("True")
            || repeat.take("SubAbility").as_deref() != Some(stop)
        {
            return None;
        }
        let mut again = Some(repeat.take("RepeatSubAbility")?);
        let (api, mut dig) = self.moved_next(&mut again)?;
        if api != "Dig"
            || again.is_some()
            || dig.take("DigNum").as_deref() != Some("1")
            || dig.take("ChangeNum").as_deref() != Some("All")
            || !matches!(dig.take("ChangeValid").as_deref(), None | Some("Card"))
            || dig.take("DestinationZone").as_deref() != Some("Exile")
            || dig.take("RememberChanged").as_deref() != Some("True")
            || dig.has("Defined")
        {
            return None;
        }
        dig.take("Reveal");
        let mut stop = Some(stop.to_string());
        let (api, mut cast) = self.moved_next(&mut stop)?;
        cast.drop_prose();
        if !dig.exhausted()
            || !repeat.exhausted()
            || api != "Play"
            || cast.take("Defined").as_deref() != Some("Remembered")
            || cast.take("ValidSA").as_deref() != Some("Spell")
            || cast.take("Amount").as_deref() != Some("All")
            || cast.take("WithoutManaCost").as_deref() != Some("True")
            || cast.take("Optional").as_deref() != Some("True")
            || self
                .among_number(&mut cast, "ConditionCheckSVar")
                .as_deref()
                != Some("Remembered$CardManaCost")
        {
            return None;
        }
        let most: u32 = cast
            .take("ConditionSVarCompare")?
            .strip_prefix("LE")?
            .parse()
            .ok()?;
        if !cast.exhausted() {
            return None;
        }
        self.moved_forgets(&mut stop)?;
        Some(capture(
            "Effect::RepeatProcess { effects: &[Effect::ExileTop { who: PlayerRel::You, \
             count: Amount::Fixed(1) }], max_times: None, \
             pre_condition: Some(Condition::AmountAtLeast(Amount::LibrarySize(PlayerRel::You), 1)), \
             post_condition: None, optional: true, optional_before_first: true, \
             per_pass_this_way: false }",
            &[format!(
                "Effect::IfCondition {{ condition: Condition::AmountCompare {{ \
                 left: &Amount::RememberedManaValue, op: AmountCmp::AtMost, \
                 right: &Amount::Fixed({most}) }}, then: &[Effect::Play {{ \
                 source: PlaySource::Remembered, filter: &Filter::Any, \
                 controller: PlayerRel::You, count: PlayCount::All, \
                 cost: PlayCostMode::WithoutPayingManaCost, cast_only: true, copy: false, \
                 exile_instead_of_graveyard: false, optional: true }}], otherwise: &[] }}"
            )],
        ))
    }

    /// A step of a search through one zone after another, which the text calls
    /// one search: "search their graveyard, hand, and library for … and exile
    /// them". Gives back the number of cards the step may find.
    fn among_zone_searched(
        &self,
        sub: &mut Option<String>,
        origin: &str,
        named: &str,
        collected: bool,
    ) -> Option<(Params, String)> {
        let (api, mut step) = self.moved_next(sub)?;
        step.drop_prose();
        if api != "ChangeZone"
            || step.take("Origin").as_deref() != Some(origin)
            || step.take("Destination").as_deref() != Some("Exile")
            || step.take("ChangeType").as_deref() != Some(named)
            || step.take("Chooser").as_deref() != Some("You")
            || !matches!(step.take("Hidden").as_deref(), None | Some("True"))
            || (origin == "Library") != (step.take("Shuffle").as_deref() == Some("True"))
            || (origin == "Hand") != (step.take("Imprint").as_deref() == Some("True"))
            || (collected && !collected_too(&mut step))
        {
            return None;
        }
        let number = step.take("ChangeNum")?;
        Some((step, number))
    }

    /// "… then draws a card for each card exiled from their hand this way."
    fn among_draws_for_the_hand(
        &self,
        sub: &mut Option<String>,
        who: &str,
        collected: bool,
    ) -> Option<()> {
        let (api, mut draw) = self.moved_next(sub)?;
        if api != "Draw"
            || draw.take("Defined").as_deref() != Some(who)
            || self.among_number(&mut draw, "NumCards").as_deref() != Some("Imprinted$Amount")
            || (collected && !collected_too(&mut draw))
        {
            return None;
        }
        draw.exhausted().then_some(())
    }

    /// "Choose a card name. Search target opponent's graveyard, hand, and
    /// library for up to four cards with that name and exile them. That player
    /// shuffles, then draws a card for each card exiled from their hand this
    /// way": the steps after the name, as the target and the most cards found.
    pub(super) fn lane_mixed2_named_search(
        &self,
        first: &str,
        chain: &Chain,
    ) -> Option<(String, u8)> {
        let mut sub = Some(first.to_string());
        let mut most = None;
        let mut target = None;
        for origin in ["Graveyard", "Hand", "Library"] {
            let (mut step, number) =
                self.among_zone_searched(&mut sub, origin, "Card.NamedCard", false)?;
            if origin == "Graveyard" {
                target = Some(Self::parse_name_card_target_player(&mut step, chain)?);
            }
            if step.take("RememberChanged").as_deref() != Some("True")
                || !matches!(
                    (step.take("DefinedPlayer").as_deref(), origin),
                    (Some("Targeted"), _) | (None, "Graveyard")
                )
                || !step.exhausted()
            {
                return None;
            }
            // Four, and four less what has been found already.
            let number = if let Ok(number) = number.parse::<u8>() {
                (origin == "Graveyard").then_some(number)?
            } else {
                let left = self.svars.get(number.trim())?;
                let (found, most) = left.strip_prefix("SVar$")?.split_once("/NMinus.")?;
                if self.svars.get(found).map(String::as_str) != Some("Remembered$Amount") {
                    return None;
                }
                most.parse().ok()?
            };
            if most.is_some_and(|most| most != number) {
                return None;
            }
            most = Some(number);
        }
        self.among_draws_for_the_hand(&mut sub, "Targeted", false)?;
        let (api, mut last) = self.moved_next(&mut sub)?;
        if api != "Cleanup" || last.take("ClearRemembered").as_deref() != Some("True") {
            return None;
        }
        last.take("ClearImprinted");
        last.take("ClearNamedCard");
        let target = target.filter(|target| self.lobotomy_target_matches_oracle(target))?;
        (last.exhausted() && sub.is_none()).then_some((target, most?))
    }

    /// What follows [`Self::lane_mixed2_named_search`] on the chosen name.
    pub(super) fn lane_mixed2_search_for_the_name(&mut self, most: u8) -> [String; 3] {
        let named = self.body.filter_static("NAMED", "Filter::NamedBySource");
        [
            "Effect::LookAtChosenHand".to_string(),
            format!(
                "Effect::SearchAllZonesAndExile {{ whose: PlayerRel::Chosen, \
                 filter: &{named}, up_to: Some({most}) }}"
            ),
            "Effect::DrawCardsFor { amount: Amount::ThisWay(ThisWay::ExiledFromHand(\
             &Filter::Any)), who: PlayerRel::Chosen }"
                .to_string(),
        ]
    }

    /// "If evidence was collected, exile a card from an opponent's graveyard.
    /// Then search its owner's graveyard, hand, and library for any number of
    /// cards with that name and exile them. That player shuffles, then draws a
    /// card for each card exiled from their hand this way."
    fn among_same_name(&mut self, p: &mut Params, sub: &mut Option<String>) -> Option<Vec<String>> {
        if p.take("Mandatory").as_deref() != Some("True")
            || !matches!(
                p.take("ChangeType").as_deref(),
                Some("Card.OppCtrl" | "Card.OppOwn")
            )
            || p.take("Hidden").as_deref() != Some("True")
            || p.take("Origin").as_deref() != Some("Graveyard")
            || p.take("Destination").as_deref() != Some("Exile")
            || p.take("RememberChanged").as_deref() != Some("True")
        {
            return None;
        }
        for origin in ["Graveyard", "Hand", "Library"] {
            let (mut step, number) =
                self.among_zone_searched(sub, origin, "Remembered.sameName", true)?;
            if step.take("DefinedPlayer").as_deref() != Some("RememberedController")
                || !step.exhausted()
                || self.svars.get(number.trim()).map(String::as_str)
                    != Some(&format!(
                        "PlayerCountDefinedRememberedOwner$CardsIn{origin}"
                    ))
            {
                return None;
            }
        }
        self.among_draws_for_the_hand(sub, "RememberedController", true)?;
        self.moved_forgets(sub)?;
        let effects = capture(
            "Effect::ChooseCardEx { chooser: PlayerRel::You, \
             zone: ChooseZone::Graveyard(PlayerRel::EachOpponent), filter: &Filter::Any, min: 1, \
             max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::Exile, \
             not_chosen_movement: ChooseMove::None, then: &[], for_unchosen: &[] }",
            &[
                "Effect::LookAtHandOf { who: PlayerRel::RememberedOwner }".to_string(),
                "Effect::SearchAllZonesAndExile { whose: PlayerRel::RememberedOwner, \
                 filter: &Filter::SharesNameWithRemembered, up_to: None }"
                    .to_string(),
                "Effect::DrawCardsFor { amount: Amount::ThisWay(ThisWay::ExiledFromHand(\
                 &Filter::Any)), who: PlayerRel::RememberedOwner }"
                    .to_string(),
            ],
        );
        self.wrap_optional_cost_condition("ChangeZone", p, &effects)
            .ok()?
    }

    /// "Each creature you control gets +1/+1 for each white mana symbol in its
    /// mana cost."
    pub(super) fn lane_mixed2_own_symbols(
        &self,
        power: Option<&str>,
        toughness: Option<&str>,
    ) -> Option<String> {
        let own = |said: Option<&str>| {
            said.is_some_and(|said| said.trim_start_matches('+') == "AffectedX")
        };
        if !own(power) || !own(toughness) {
            return None;
        }
        let said = self.svars.get("AffectedX")?.trim();
        let color = super::color_const(said.strip_prefix("Count$ChromaSource.")?)?;
        Some(format!(
            "Modifier::ModifyPTByCount(PtCount::ManaSymbolsOfAffected({color}))"
        ))
    }

    /// `Count$IsPrime N.THEN.0`: "you control a prime number of lands", with
    /// what `THEN` counts as a second condition.
    pub(super) fn lane_mixed2_prime_condition(&mut self, var: &str, cmp: &str) -> Option<String> {
        if cmp != "GE1" {
            return None;
        }
        let said = self.svars.get(var.trim())?.trim().to_string();
        let mut parts = said.strip_prefix("Count$IsPrime ")?.split('.');
        let (number, also, none) = (parts.next()?, parts.next()?, parts.next()?);
        if none != "0" || parts.next().is_some() {
            return None;
        }
        let number = self
            .svars
            .get(number)?
            .strip_prefix("Count$Valid ")?
            .to_string();
        // The token the ability makes afterwards is no land.
        let number = Self::strip_filter_attr(&number, "!IsRemembered").unwrap_or(number);
        let expr = self.filter_expr(&number)?;
        let filter = self.body.filter_static("NUMBER", &expr);
        let also = self.svar_condition_clause(also, "GE1")?;
        let mut all = vec![
            also,
            format!(
                "Condition::AmountIsPrime(Amount::CountOf {{ filter: &{filter}, \
                 zone: ZoneSel::Battlefield }})"
            ),
        ];
        // The script leaves out whose end step it is.
        if self
            .oracle
            .to_ascii_lowercase()
            .contains("at the beginning of your end step")
        {
            all.insert(0, "Condition::YourTurn".to_string());
        }
        Some(format!("Condition::All(&[{}])", all.join(", ")))
    }
}
