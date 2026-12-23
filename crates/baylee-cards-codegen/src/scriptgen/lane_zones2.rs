//! Cards taken off the top of a library, and what is counted of a discard,
//! where the older readers know neither the word nor the piece it needs.
//!
//! These rules run where [`Tx::chain_once`] and the rules of
//! [`super::lane_zones`] have refused a line, so a line that already reads
//! keeps its reading. A parameter no rule names stays on the line and
//! refuses it.

use super::{Chain, Params, Tx};

/// What this lane keeps while it reads a card.
#[derive(Default)]
pub(super) struct State {
    /// The variable a damage line stores its excess in, for the line below.
    excess: Option<String>,
    /// The card whose permission is being read lies face down, so the right
    /// to look at it is part of how it was exiled.
    looks: bool,
    /// The trigger being read works while its source is in exile.
    pub(super) from_exile: bool,
}

/// What a line's instruction aims at.
#[derive(Clone, Copy)]
pub(super) struct Aim<'a> {
    target: Option<&'a str>,
    /// The line itself names one player as its target.
    player_here: bool,
}

impl<'a> Aim<'a> {
    /// Nothing is targeted.
    pub(super) const fn is_nobody(self) -> bool {
        self.target.is_none()
    }

    /// The line itself names one player as its target.
    pub(super) const fn is_here(self) -> bool {
        self.player_here
    }

    /// The target as an effect names it: a targeted player is the chosen one.
    pub(super) fn named(self) -> Option<&'a str> {
        match self.target {
            Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent") => {
                Some("TargetSpec::Player(PlayerRel::Chosen)")
            }
            target => target,
        }
    }
}

/// Who looks at a card as it is exiled face down.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Nobody,
    By(&'static str),
}

/// Whose libraries a line takes cards from.
pub(super) struct Libraries {
    /// The players an effect walks through one by one, if they are several.
    each: Option<&'static str>,
    /// Which of those players take part.
    only: Option<&'static str>,
    /// The player whose library one pass looks at.
    library: &'static str,
}

impl Libraries {
    /// The player whose library one pass looks at.
    pub(super) const fn library(&self) -> &'static str {
        self.library
    }

    /// Whether only one library is meant.
    pub(super) const fn is_one(&self) -> bool {
        self.each.is_none()
    }

    pub(super) fn around(&self, effect: String) -> String {
        let Some(each) = self.each else {
            return effect;
        };
        let effect = match self.only {
            None => effect,
            Some(condition) => format!(
                "Effect::IfCondition {{ condition: {condition}, then: &[{effect}], otherwise: &[] }}"
            ),
        };
        format!("Effect::ForEachPlayer {{ players: {each}, effects: &[{effect}] }}")
    }
}

/// CR 207.2c, "corrupted": three or more poison counters.
const CORRUPTED: &str = "Condition::AmountAtLeast(Amount::PlayerCounters { player: \
                         PlayerRel::EventPlayer, kind: CounterKind::Poison }, 3)";

impl Tx<'_> {
    /// Whether the card whose exile permission is being read may be looked
    /// at because of how it was exiled.
    pub(super) fn zones2_looks_at_exile(&self) -> bool {
        self.zones2.looks
    }

    /// "Whenever you play a land from exile", and from anywhere other than
    /// your hand: that is one line for the zones no hand is and one for the
    /// hand of another player.
    pub(super) fn zones2_land_played_from(&self, p: &mut Params, valid: &str) -> Option<String> {
        let mut from: Vec<String> = p
            .take("Origin")?
            .split(',')
            .map(|zone| zone.trim().to_string())
            .collect();
        from.sort_unstable();
        let from: Vec<&str> = from.iter().map(String::as_str).collect();
        let (who, origin) = match (valid, from.as_slice()) {
            ("Land", ["Exile"]) => ("EachPlayer", "Exile"),
            ("Land.YouCtrl", ["Exile"]) => ("You", "Exile"),
            ("Land.OppCtrl", ["Exile"]) => ("EachOpponent", "Exile"),
            ("Land.YouCtrl", ["Ante", "Command", "Exile", "Graveyard", "Library"]) => {
                ("You", "NoHand")
            }
            ("Land.YouCtrl+YouDontOwn", ["Hand"]) => ("You", "AnotherHand"),
            _ => return self.deny("a `LandPlayed` trigger from other zones".to_string()),
        };
        Some(format!(
            "Trigger::PlaysLandFrom {{ who: PlayerRel::{who}, from: LandOrigin::{origin} }}"
        ))
    }

    pub(super) fn zones2_prints(&self, any: &[&str]) -> bool {
        let oracle = self.oracle.to_ascii_lowercase();
        any.iter().any(|words| oracle.contains(words))
    }

    fn zones2_is_read_by_the_trigger(&mut self, spec: &str) -> bool {
        let statics = self.body.statics.len();
        let unclaimed = self.unclaimed.borrow().clone();
        let read = self
            .wave24e_dig_trigger_chain(spec, &mut Chain::default())
            .is_some();
        self.body.statics.truncate(statics);
        *self.unclaimed.borrow_mut() = unclaimed;
        read
    }

    /// Reads one line with the rules below and hands the rest of the chain
    /// back to the reader.
    pub(super) fn zones2_line(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(spec)?;
        p.drop_prose();
        if api == "ChangeZone"
            && p.peek("ChangeType") == Some("Remembered.sameName")
            && self.capture_scope.is_some()
        {
            let named = spec.replace("Remembered.sameName", "Card.sharesNameWith Remembered");
            return self.chain(&named, chain);
        }
        if api == "ChangeZone" && p.has("TargetsWithSameCreatureType") {
            return self.zones2_pair_to_the_hand(&mut p, chain);
        }
        if p.peek("TgtZone") == Some("Battlefield,Exile")
            && matches!(api.as_str(), "AddOrRemoveCounter" | "ChangeZone")
        {
            return self.zones2_line_with_an_exiled_target(&api, p, chain);
        }
        match api.as_str() {
            "Counter" if p.has("UnlessCost") => {
                return self.zones2_countered_unless_the_hand_goes(p, chain);
            }
            "SacrificeAll" if p.has("ValidTgts") => {
                return self.zones2_the_target_is_sacrificed(p, chain);
            }
            "Destroy" if p.has("ValidTgts") => {
                return self.zones2_destroys_and_asks_for_more(p, chain);
            }
            "ChangeZone" if p.has("RememberLKI") => {
                return self.zones2_exiles_for_lands(p, chain);
            }
            _ => {}
        }
        // A trigger has its own readings of these lines, and they come after
        // the chain's.
        if api == "Dig"
            && p.peek("RememberChanged") == Some("True")
            && self.trigger_mode.is_some()
            && chain.effects.is_empty()
            && self.zones2_is_read_by_the_trigger(spec)
        {
            return None;
        }
        let mut player_here = false;
        if p.has("ValidTgts") {
            if chain.target.is_some()
                || self.line_is_gated_on_kicking(&p)
                || !matches!(p.peek("ValidTgts"), Some("Opponent" | "Player"))
                || p.has("TargetMin")
                || p.has("TargetMax")
            {
                return None;
            }
            p.claim_label("ValidTgtsDesc", "ValidTgts");
            let valid = p.take("ValidTgts")?;
            self.chain_target(&api, &mut p, &valid, chain, None)?;
            player_here = true;
        }
        let target = chain.target.clone();
        let aim = Aim {
            target: target.as_deref(),
            player_here,
        };
        let mut sub = p.take("SubAbility");
        let (said, next, before) = (p.clone(), sub.clone(), self.body.statics.len());
        let read = self
            .zones2_step(&api, &mut p, &mut sub, aim, chain)
            .filter(|_| p.exhausted() || Self::only_condition_keys_left(&p));
        let effects = if let Some(effects) = read {
            effects
        } else {
            (p, sub) = (said, next);
            self.body.statics.truncate(before);
            if Self::wave27c_capture_flag(&api, &p).is_some() {
                self.zones2_remembering(&api, &mut p, &mut sub, aim, chain)?
            } else {
                self.zones2_general(&api, &mut p, aim)?
            }
        };
        let effects = self.wrap_line_condition(&api, &mut p, &mut sub, aim.named(), effects)?;
        if !p.exhausted() {
            return None;
        }
        chain.effects.extend(effects);
        self.chain_sub_ability(sub, chain)
    }

    /// One line whose sentence a rule of its own reads.
    #[allow(clippy::too_many_lines)] // one arm per sentence
    fn zones2_step(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        Some(match api {
            _ if Self::zones2_is_face_down(api, p) => self.zones2_face_down(api, p, aim)?,
            _ if Self::zones2_asks_for_different(api, p, aim) => {
                self.zones2_picks_different(api, p)?
            }
            "ChangeZone" if Self::zones2_has_a_total(p) => {
                self.zones2_within_total(api, p, chain)?
            }
            "CopyPermanent" if p.peek("Defined") == Some("Exiled") => {
                self.zones2_copy_the_exiled_card(p)?
            }
            "ChooseCard" if aim.is_nobody() && Self::zones2_has_a_total(p) => {
                self.zones2_keep_within_total(p, sub)?
            }
            "ChangeZone" if p.peek("AtRandom") == Some("True") => {
                self.zones2_exiles_at_random_then_plays(p, sub, aim)?
            }
            "ChangeZone" if p.peek("Destination") == Some("Library") => {
                self.zones2_search(p, sub, aim, chain)?
            }
            "ChangeZone" if p.peek("DestinationAlternative") == Some("Graveyard") => {
                self.zones2_search_for_hand_or_graveyard(p, aim)?
            }
            "ChangeZoneAll" if aim.is_nobody() => self.zones2_sweep_into_library(p)?,
            "Dig" if p.peek("Defined") == Some("Player.Opponent") => {
                self.zones2_exile_then_choose_each(p, sub, aim)?
            }
            "Dig" if p.peek("ChangeNum") == Some("0") && aim.is_nobody() => self.zones2_first_of(
                &[
                    |tx, p, sub, _, chain| tx.zones2_shows_and_buries(p, sub, chain),
                    |tx, p, sub, _, chain| tx.zones2_mills_for_symbols(p, sub, chain),
                ],
                p,
                sub,
                aim,
                chain,
            )?,
            "Dig" if p.peek("LibraryPosition") == Some("0") && aim.is_nobody() => {
                if p.has("SkipReorder") {
                    self.zones2_looks_and_puts_face_down(p, sub)?
                } else if p.has("ChangeValid") {
                    self.zones2_takes_what_shares_a_type(p)?
                } else {
                    self.zones2_counters_its_equal(p, sub, chain)?
                }
            }
            "Dig" if p.has("ForEachColorPair") && aim.is_nobody() => {
                self.zones2_one_of_each_pair(p)?
            }
            "Dig"
                if p.peek("DestinationZone") == Some("Hand")
                    && p.peek("SkipReorder") == Some("True")
                    && aim.is_nobody() =>
            {
                self.zones2_rounds(p, sub)?
            }
            "Dig"
                if p.has("ExileFaceDown")
                    && aim.is_nobody()
                    && self.zones2_prints(&["an opponent chooses one of those piles"]) =>
            {
                self.zones2_makes_two_piles(p, sub)?
            }
            "Dig" if p.has("RememberMovedToZone") && aim.is_nobody() => {
                self.zones2_life_for_what_it_buries(p, sub)?
            }
            "Dig" if p.peek("DestinationZone") == Some("Exile") => {
                let (kept, after) = (p.clone(), sub.clone());
                if let Some(effects) = self.zones2_exiles_and_offers(p, sub, aim, chain) {
                    return Some(effects);
                }
                if let Some(effects) = self.zones2_exile_from_top(p, sub, aim) {
                    effects
                } else if aim.is_nobody() {
                    *p = kept;
                    *sub = after;
                    self.zones2_exile_among(p, sub)?
                } else {
                    return None;
                }
            }
            "PeekAndReveal" => self.zones2_shows_the_top(p, sub, aim, chain)?,
            "Dig"
                if p.has("RememberRevealed")
                    || p.has("RememberChanged") && !p.has("DestinationZone") =>
            {
                self.zones2_takes_and_counts(p, sub, aim, chain)?
            }
            "GenericChoice" => self.zones2_one_or_the_other(p, aim, chain)?,
            "Mill" if aim.is_nobody() => self.zones2_mill_then_cast(p, sub)?,
            "DelayedTrigger" if aim.is_nobody() => self.zones2_return_sacrificed(p)?,
            "Sacrifice" if p.has("Destroy") => self.zones2_destroys_its_pick(p, aim)?,
            "Sacrifice" if p.peek("Defined") == Some("Player.withMostTypeLand") => {
                self.zones2_the_richest_pay(p)?
            }
            "SacrificeAll" if aim.is_nobody() => self.zones2_each_finds_as_many(p, sub)?,
            "ChoosePlayer" if aim.is_nobody() => self.zones2_offers_to_an_opponent(p, sub)?,
            "ChooseCard" if p.has("EachBasicType") => {
                self.zones2_destroys_one_of_each_basic_type(p, sub)?
            }
            "Sacrifice" if p.has("ConditionManaNotSpent") => {
                self.zones2_sacrifice_unless_spent(p)?
            }
            "Sacrifice" if aim.is_nobody() => match p.peek("SacValid") {
                None => self.zones2_sacrifice_self_then(p, sub)?,
                Some("Card.Self") => self.zones2_may_sacrifice_itself_then(p, sub, aim)?,
                Some(_) => self.zones2_sacrifices_and_returns_as_many(p, sub)?,
            },
            "Discard" if p.peek("Mode") == Some("Hand") => {
                if p.has("Optional") {
                    self.zones2_hands_for_a_price(p, sub)?
                } else if p.peek("Defined") == Some("Player") {
                    self.zones2_discard_hands_then_draw(p, sub, aim)?
                } else {
                    self.zones2_discards_then_picks(p, sub, aim)?
                }
            }
            "Repeat" if aim.is_nobody() => self.zones2_discards_and_burns(p)?,
            "Reveal" if p.has("ConditionCheckSVar") => {
                self.zones2_reveals_or_just_searches(p, sub, chain)?
            }
            "Reveal" if aim.is_nobody() => self.zones2_reveals_or_controls(p, sub, chain)?,
            "RevealHand" if p.has("Look") => self.zones2_casts_from_their_hand(p, sub, aim)?,
            "RevealHand" if aim.is_nobody() => self.zones2_loses_to_a_hand(p, sub, chain)?,
            "Draw" if aim.is_nobody() => self.zones2_keeps_what_it_drew(p, sub)?,
            "DigUntil" => self.zones2_reveal_until(p, sub, aim)?,
            "RepeatEach"
                if self
                    .named_step(p.peek("RepeatSubAbility"))
                    .is_some_and(|(api, _)| api == "Reveal") =>
            {
                self.zones2_tokens_for_cards_shown(p, sub)?
            }
            "RepeatEach" if p.has("RepeatPlayers") && sub.is_some() => {
                self.zones2_each_draws_what_they_discarded(p, sub)?
            }
            "RepeatEach"
                if self
                    .named_step(p.peek("RepeatSubAbility"))
                    .is_some_and(|(api, _)| api == "Mill") =>
            {
                self.zones2_mills_for_each(p)?
            }
            "RepeatEach" => self.zones2_each_exiles_all_but(p)?,
            "PutCounterAll" | "RemoveCounterAll" if aim.is_nobody() => {
                self.zones2_counters_on_exiled(api, p)?
            }
            "RemoveCounter" if aim.is_nobody() => self.zones2_counters_off_a_chosen_card(p)?,
            "NameCard" => self.zones2_names_a_card(p, sub, aim, chain)?,
            _ => return None,
        })
    }

    /// "Look at the top X cards of your library, where X is the excess damage
    /// dealt this way": the line after the damage, which `chain` already has.
    pub(super) fn zones2_excess_then(
        &mut self,
        excess: &str,
        line: &str,
        chain: &mut Chain,
    ) -> Option<()> {
        let before = self.zones2.excess.replace(excess.to_string());
        let read = self.chain_sub_ability(Some(line.trim().to_string()), chain);
        self.zones2.excess = before;
        read
    }

    pub(super) fn zones2_amount(&mut self, raw: &str) -> Option<String> {
        if self.zones2.excess.as_deref() == Some(raw.trim()) {
            return Some("Amount::ThisWay(ThisWay::ExcessDamage)".to_string());
        }
        self.amount_or_count_ext(raw)
    }

    /// Whose top cards a line speaks of.
    pub(super) fn zones2_libraries(
        &self,
        defined: Option<&str>,
        aim: Aim<'_>,
    ) -> Option<Libraries> {
        if !aim.player_here && defined == Some("Opponent.IsCorrupted") {
            return Some(Libraries {
                each: Some("PlayerRel::EachOpponent"),
                only: Some(CORRUPTED),
                library: "PlayerRel::EventPlayer",
            });
        }
        let who = self.wave11_player_of_line(defined, aim.named(), aim.player_here)?;
        let several = |each| Libraries {
            each: Some(each),
            only: None,
            library: "PlayerRel::EventPlayer",
        };
        Some(match who {
            "PlayerRel::EachPlayer" => several("PlayerRel::EachPlayer"),
            "PlayerRel::Opponent" | "PlayerRel::EachOpponent" => several("PlayerRel::EachOpponent"),
            one if Self::is_single_player_rel(one) => Libraries {
                each: None,
                only: None,
                library: one,
            },
            _ => return None,
        })
    }

    /// "Return two target creature cards that share a creature type from your
    /// graveyard to your hand": two targets, each restricted by the other.
    fn zones2_pair_to_the_hand(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        let two = p.take("TargetMin").as_deref() == Some("2")
            && p.take("TargetMax").as_deref() == Some("2");
        if !two
            || p.take("TargetsWithSameCreatureType")? != "True"
            || p.take("Origin")? != "Graveyard"
            || p.take("Destination")? != "Hand"
            || !matches!(p.take("Mandatory").as_deref(), None | Some("True"))
            || chain.target.is_some()
            || !chain.effects.is_empty()
            || !self.zones2_prints(&["two target creature cards that share a creature type"])
        {
            return None;
        }
        let valid = p.take("ValidTgts")?;
        let expr = self.filter_expr_in_zone(valid.strip_suffix(".YouOwn")?, true)?;
        let pair = self.body.filter_static(
            "PAIR",
            &format!("Filter::And(&[{expr}, Filter::SharesCreatureTypeWithOtherTarget])"),
        );
        let sub = p.take("SubAbility");
        if !p.exhausted() {
            return None;
        }
        let spec = format!("TargetSpec::CardInGraveyard(&{pair}, PlayerRel::You)");
        let effect = format!("Effect::GraveyardToHand {{ target: {spec} }}");
        chain.effects.push(effect.clone());
        chain
            .effects
            .push(format!("Effect::WithSecondTarget(&[{effect}])"));
        chain.target = Some(spec.clone());
        chain.second_target = Some(spec);
        self.chain_sub_ability(sub, chain)
    }

    /// "Put all creatures on the bottom of their owners' libraries."
    fn zones2_sweep_into_library(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if (p.take("Origin")?.as_str(), p.take("Destination")?.as_str())
            != ("Battlefield", "Library")
        {
            return None;
        }
        let top = match p.take("LibraryPosition")?.as_str() {
            "0" => true,
            "-1" => false,
            _ => return None,
        };
        let valid = p.take("ChangeType")?;
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("TUCKED", &expr);
        Some(vec![format!(
            "Effect::PutAllInLibrary {{ filter: &{filter}, top: {top} }}"
        )])
    }

    /// "Look at the top card of that player's library, then exile it face
    /// down. You may play that card for as long as it remains exiled", and
    /// the same for some of several cards, face down or face up.
    fn zones2_exile_from_top(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        p.take("DestinationZone")?;
        p.take("IsCurse");
        let defined = p.take("Defined");
        let libraries = self.zones2_libraries(defined.as_deref(), aim)?;
        let raw_count = p.take("DigNum")?;
        let count = self.zones2_amount(&raw_count)?;
        let face_down = match p.take("ExileFaceDown").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let seen_by = self.zones2_who_looks(p, aim, face_down)?;
        let valid = p.take("ChangeValid").filter(|valid| valid != "Card");
        let filter = match &valid {
            None => "Filter::Any".to_string(),
            Some(valid) => {
                let expr = self.filter_expr_in_zone(valid, true)?;
                self.body.filter_static("DIG", &expr)
            }
        };
        let optional = match p.take("Optional").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let (min, max) = match p.take("ChangeNum").as_deref() {
            Some("All") if !optional && valid.is_none() => {
                ("u8::MAX".to_string(), "u8::MAX".to_string())
            }
            raw => {
                let n = u8::try_from(self.plain_num(raw.unwrap_or("1"))?)
                    .ok()
                    .filter(|n| *n > 0)?;
                (if optional { 0 } else { n }.to_string(), n.to_string())
            }
        };
        let all = max == "u8::MAX";
        // Every card face up is what the older readers say with a sweep.
        if all && !face_down {
            return None;
        }
        // A card nobody is shown cannot be picked from among others.
        if !all && face_down && seen_by != Look::By("PlayerRel::You") {
            return None;
        }
        // "You may exile the top card" says nothing of a card left there.
        if optional
            && count == "Amount::Fixed(1)"
            && !["DestinationZone2", "LibraryPosition2"]
                .iter()
                .any(|key| p.has(key))
        {
            return None;
        }
        let rest = Self::zones2_rest(p, all)?;
        let dest = if face_down {
            let seen_by = match seen_by {
                Look::Nobody => "None".to_string(),
                Look::By(who) => format!("Some({who})"),
            };
            format!("PeekPickDest::ExileFaceDown {{ seen_by: {seen_by} }}")
        } else {
            "PeekPickDest::Exile".to_string()
        };
        let library = libraries.library;
        let effect = libraries.around(format!(
            "Effect::PeekAndReveal {{ library: {library}, count: {count}, reveal_all: false, \
             reveal_chosen: false, filter: &{filter}, min_pick: {min}, max_pick: {max}, \
             picked: {dest}, rest: {rest}, if_picked: &[] }}"
        ));
        match p.take("RememberChanged").as_deref() {
            None => return Some(vec![effect]),
            Some("True") => {}
            Some(_) => return None,
        }
        // Nobody plays a card nobody may look at (CR 406.3).
        if face_down && seen_by == Look::Nobody {
            return None;
        }
        let permission = self.zones2_permission(sub, aim, face_down, library)?;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{effect}], then: \
             &[Effect::GrantRememberedExilePermission {{ filter: &Filter::Any, \
             permission: {permission} }}] }}"
        )])
    }

    /// "Each player exiles all but the bottom six cards of their library face
    /// down."
    fn zones2_each_exiles_all_but(&self, p: &mut Params) -> Option<Vec<String>> {
        if p.take("RepeatPlayers")? != "Player" {
            return None;
        }
        let (api, mut dig) = self.named_step(p.take("RepeatSubAbility").as_deref())?;
        if api != "Dig"
            || dig.take("Defined")? != "Player.IsRemembered"
            || dig.take("DestinationZone")? != "Exile"
            || dig.take("ChangeNum")? != "All"
            || dig.take("ExileFaceDown")? != "True"
            || dig.take("NoReveal")? != "True"
        {
            return None;
        }
        let kept: u32 = self
            .svars
            .get(dig.take("DigNum")?.trim())?
            .trim()
            .strip_prefix("Count$ValidLibrary Card.RememberedPlayerCtrl/Minus.")?
            .parse()
            .ok()?;
        dig.exhausted().then(|| {
            vec![format!(
                "Effect::ForEachPlayer {{ players: PlayerRel::EachPlayer, effects: \
                 &[Effect::PeekAndReveal {{ library: PlayerRel::EventPlayer, count: \
                 Amount::SaturatingSub {{ base: &Amount::LibrarySize(PlayerRel::EventPlayer), \
                 subtract: {kept} }}, reveal_all: false, reveal_chosen: false, \
                 filter: &Filter::Any, min_pick: u8::MAX, max_pick: u8::MAX, \
                 picked: PeekPickDest::ExileFaceDown {{ seen_by: None }}, \
                 rest: PeekRestDest::StayInOrder, if_picked: &[] }}] }}"
            )]
        })
    }

    /// Who looks at a card exiled face down.
    fn zones2_who_looks(&self, p: &mut Params, aim: Aim<'_>, face_down: bool) -> Option<Look> {
        let you = [p.take("WithMayLook"), p.take("ForceRevealToController")];
        if you.iter().flatten().any(|value| value != "True") {
            return None;
        }
        let looks = you.iter().flatten().count() > 0;
        // "Target opponent looks at the top card …, then exiles it".
        let other = p.take("ForceReveal");
        let exiler = p.take("DefinedExiler");
        if let Some(other) = other {
            if looks || exiler.as_deref() != Some(other.as_str()) {
                return None;
            }
            let who = self.wave11_player_of_line(Some(&other), aim.named(), false)?;
            return (face_down && Self::is_single_player_rel(who)).then_some(Look::By(who));
        }
        if exiler.is_some() {
            return None;
        }
        if looks {
            return (face_down && !p.has("NoReveal")).then_some(Look::By("PlayerRel::You"));
        }
        // A look the script grants nobody and the card speaks of is a word
        // the script dropped.
        (matches!(p.take("NoReveal").as_deref(), None | Some("True"))
            && !(face_down && self.zones2_prints(&["look at "])))
        .then_some(Look::Nobody)
    }

    /// Where the cards go that were not picked.
    fn zones2_rest(p: &mut Params, all: bool) -> Option<&'static str> {
        let zone = p.take("DestinationZone2");
        // The place of the picked cards, which exile does not have.
        if !matches!(p.take("LibraryPosition").as_deref(), None | Some("-1")) {
            return None;
        }
        let place = p.take("LibraryPosition2");
        let random = match p.take("RestRandomOrder").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if all {
            return (zone.is_none() && place.is_none() && !random)
                .then_some("PeekRestDest::StayInOrder");
        }
        match zone.as_deref() {
            None | Some("Library") if matches!(place.as_deref(), None | Some("-1")) => {
                Some(if random {
                    "PeekRestDest::BottomOfLibrary { random: true }"
                } else {
                    "PeekRestDest::BottomOfLibrary { random: false }"
                })
            }
            Some("Graveyard") if place.is_none() && !random => {
                p.take("SkipReorder");
                Some("PeekRestDest::Graveyard")
            }
            _ => None,
        }
    }

    /// The permission to play what was just exiled, as an `ExilePermission`,
    /// and the cleanup after it.
    pub(super) fn zones2_permission(
        &mut self,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        looks: bool,
        library: &str,
    ) -> Option<String> {
        let (api, mut effect) = self.named_step(sub.take().as_deref())?;
        if api != "Effect"
            || !matches!(
                effect.take("RememberObjects").as_deref(),
                Some("Remembered" | "RememberedCard")
            )
        {
            return None;
        }
        let permission = self.zones2_permission_of(&mut effect, sub, aim, looks, library)?;
        if let Some(name) = sub.take() {
            self.consume_optional_remember_cleanup(name, sub)?;
        }
        Some(permission)
    }

    /// The permission an `Effect` line gives, whatever cards it is for.
    pub(super) fn zones2_permission_of(
        &mut self,
        effect: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        looks: bool,
        library: &str,
    ) -> Option<String> {
        // The permission is for this object and ends when it moves (CR 400.7).
        for key in ["ForgetOnMoved", "ExileOnMoved"] {
            if !matches!(effect.take(key).as_deref(), None | Some("Exile")) {
                return None;
            }
        }
        let owner = match effect.take("EffectOwner").as_deref() {
            None | Some("You") => None,
            Some(other) => {
                let who = self.wave11_player_of_line(Some(other), aim.named(), false)?;
                Some(who).filter(|who| Self::is_single_player_rel(who) && *who != "PlayerRel::You")
            }
        };
        let duration = effect.take("Duration");
        let name = effect.take("StaticAbilities")?;
        *sub = effect.take("SubAbility");
        if name.contains(',') || !effect.exhausted() {
            return None;
        }
        self.zones2.looks = looks;
        let spec = self.parse_exile_play_static(
            &name,
            super::effects::ExileAffectedMarker::Remembered,
            library == "PlayerRel::You",
            duration.as_deref(),
        );
        self.zones2.looks = false;
        let mut spec = spec.filter(|spec| !spec.has_extra_filter())?;
        // Any type covers colorless as well (CR 106.1b); the card's own word
        // decides where the script says more than it.
        if self.zones2_prints(&["mana of any color to cast"])
            && !self.zones2_prints(&["mana of any type"])
        {
            spec.any_type_is_any_color();
        }
        let mut permission = spec.to_expr();
        if let Some(owner) = owner {
            if permission.contains(".for_player(") {
                return None;
            }
            permission = format!("{permission}.for_player({owner})");
        }
        Some(permission)
    }

    /// "Each player discards their hand, then draws cards equal to the
    /// greatest number of cards a player discarded this way."
    fn zones2_discard_hands_then_draw(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        p.take("Mode")?;
        if aim.player_here
            || p.take("Defined")? != "Player"
            || p.take("RememberDiscarded")? != "True"
            || !self.zones2_prints(&["equal to the greatest number of cards a player discarded"])
        {
            return None;
        }
        let (api, mut draw) = self.named_step(sub.take().as_deref())?;
        let counted = self.svars.get(draw.take("NumCards")?.trim())?;
        if api != "Draw"
            || draw.take("Defined")? != "Player"
            || !counted
                .trim()
                .strip_prefix("PlayerCountPlayers$HighestValid")
                .is_some_and(|rest| rest.ends_with(" Card.IsRemembered+YouOwn"))
        {
            return None;
        }
        if let Some(name) = draw.take("SubAbility") {
            self.consume_optional_remember_cleanup(name, sub)?;
        }
        draw.exhausted().then(|| {
            vec![
                "Effect::DiscardHand { who: PlayerRel::EachPlayer }".to_string(),
                "Effect::DrawCardsFor { amount: Amount::HighestThisWay(ThisWay::Discarded), \
                 who: PlayerRel::EachPlayer }"
                    .to_string(),
            ]
        })
    }
}
