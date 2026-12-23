//! What an ability leaves for the end of the turn, a card's own place in a
//! library and a card from outside the game: the lines of lane "zones" that
//! need `Effect::PutInLibrary`, `Effect::WishFromOutside` or an ability that
//! waits for what a step remembered.
//!
//! Like the rest of the lane these rules run only where the reader refused a
//! line, and leave nothing on it unread.

use super::lane_zones::{Line, captured, spec_of};
use super::{CardScript, Chain, Params, Tx};

/// "Third from the top", by how many cards lie above.
const PLACES: [&str; 7] = [
    "on top of ",
    "second from the top",
    "third from the top",
    "fourth from the top",
    "fifth from the top",
    "sixth from the top",
    "seventh from the top",
];

/// "Search your library for a Goblin permanent card", where the script names
/// the type alone: an instant or a sorcery can be a Goblin too, and is not
/// what the card says.
pub(super) fn finds_permanent_cards(script: &mut CardScript) {
    let oracle = script.oracle.to_ascii_lowercase();
    if !oracle.contains(" permanent card") {
        return;
    }
    let lines = script.rules.iter_mut().map(|(_, line)| line);
    for line in lines.chain(script.svars.values_mut()) {
        let Some(at) = line
            .find("ChangeType$ ")
            .filter(|_| line.contains("Origin$ Library"))
        else {
            continue;
        };
        let start = at + "ChangeType$ ".len();
        let end = line[start..]
            .find(" |")
            .map_or(line.len(), |len| start + len);
        let valid = line[start..end].trim();
        let (kind, rest) = valid.split_once('.').unwrap_or((valid, ""));
        let printed = format!(
            "search your library for a {} permanent card",
            kind.to_ascii_lowercase()
        );
        if kind == "Permanent" || valid.contains(',') || !oracle.contains(&printed) {
            continue;
        }
        let join = if rest.is_empty() { "" } else { "+" };
        let permanent = format!("Permanent.{kind}{join}{rest}");
        line.replace_range(start..end, &permanent);
    }
}

/// A tempting offer's searches shuffle together, once all are done.
pub(super) const ALL_SHUFFLE_LAST: &str =
    "then each player who searched a library this way shuffles";

/// The API of a step, and what its script says besides the kinds.
type Step = (&'static str, &'static [(&'static str, &'static str)]);

/// The steps behind a look at a library, of which one card is put onto the
/// battlefield and may be turned over.
const PUT_AND_TURN: [Step; 5] = [
    (
        "ChooseCard",
        &[
            ("Defined", "You"),
            ("Amount", "1"),
            ("ChoiceZone", "Library"),
            ("Reveal", "True"),
        ],
    ),
    (
        "ChangeZone",
        &[
            ("Origin", "Library"),
            ("Destination", "Battlefield"),
            ("Defined", "ChosenCard"),
            ("Optional", "True"),
            ("Imprint", "True"),
        ],
    ),
    (
        "SetState",
        &[
            ("Defined", "Imprinted"),
            ("ConditionDefined", "Imprinted"),
            ("ConditionPresent", "Card.DoubleFaced"),
            ("Mode", "Transform"),
            ("Optional", "True"),
        ],
    ),
    (
        "ChangeZoneAll",
        &[
            ("ChangeType", "Card.IsRemembered"),
            ("Origin", "Library"),
            ("Destination", "Library"),
            ("LibraryPosition", "-1"),
            ("RandomOrder", "True"),
        ],
    ),
    (
        "Cleanup",
        &[("ClearRemembered", "True"), ("ClearImprinted", "True")],
    ),
];

/// At least one card was remembered.
const SOME: &str = "Condition::AmountAtLeast(Amount::RememberedCount, 1)";

impl Tx<'_> {
    /// The place a script and its card name for one card in a library.
    fn zones_library_place(&self, position: &str) -> Option<String> {
        if position == "-1" {
            return self
                .zones_prints(&["on the bottom of "])
                .then(|| "LibraryPlace::Bottom".to_string());
        }
        let above: usize = position.trim().parse().ok()?;
        self.zones_prints(&[PLACES.get(above)?])
            .then(|| format!("LibraryPlace::Beneath({above})"))
    }

    /// "When this creature dies, put it into its owner's library fifth from
    /// the top", "put this card from your graveyard into your library third
    /// from the top".
    pub(super) fn zones_into_library(&self, p: &mut Params) -> Option<Vec<String>> {
        if p.take("Destination")? != "Library" {
            return None;
        }
        let place = self.zones_library_place(&p.take("LibraryPosition")?)?;
        let origin = p.take("Origin");
        let departs = self.trigger_changes_zone_to_graveyard
            || self.trigger_changes_zone_to_graveyard_or_exile;
        let (card, departed) = match p.take("Defined").as_deref() {
            Some("TriggeredNewCardLKICopy" | "TriggeredNewCard")
                if departs
                    && (origin.is_none()
                        || origin.as_deref() == Some("Graveyard")
                            && self.trigger_changes_zone_to_graveyard) =>
            {
                ("TargetSpec::EventObject", true)
            }
            None | Some("Self")
                if origin.as_deref() == Some("Graveyard")
                    && !self.on_a_spell
                    && place != "LibraryPlace::Beneath(0)" =>
            {
                ("TargetSpec::ThisObject", false)
            }
            _ => return None,
        };
        p.exhausted().then(|| {
            vec![format!(
                "Effect::PutInLibrary {{ card: {card}, departed: {departed}, place: {place} }}"
            )]
        })
    }

    /// "Search your library for a land card and put it onto the battlefield.
    /// Each opponent may search ...": the first search, which leaves its
    /// shuffle for later.
    pub(super) fn zones_first_search(
        &mut self,
        p: &mut Params,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        let kind = p.take("ChangeType")?;
        if line.targets_here
            || p.take("NoShuffle")? != "True"
            || p.take("ChangeNum").is_some_and(|n| n != "1")
            || p.take("Hidden").is_some_and(|hidden| hidden != "True")
            || !self.zones_prints(&[" onto the battlefield. each opponent may search "])
        {
            return None;
        }
        let kind = kind.strip_suffix(".YouCtrl").unwrap_or(&kind);
        let filter = self.filter_expr_in_zone(kind, true)?;
        let name = self.body.filter_static("SEARCH", &filter);
        Some(vec![format!(
            "Effect::SearchLibraryBeforeShuffle {{ filter: &{name}, \
             finds: &[Find::BATTLEFIELD], optional: false }}"
        )])
    }

    /// "For each opponent who searches a library this way, search your
    /// library for ...": how many cards that is.
    pub(super) fn zones_search_again(
        &mut self,
        sub: &mut Option<String>,
        kind: &str,
        destination: &str,
    ) -> Option<&'static str> {
        let (api, mut own) = self.named_step(sub.take().as_deref())?;
        if api != "ChangeZone"
            || !self.zones_prints(&[ALL_SHUFFLE_LAST])
            || !self.zones_prints(&[
                "for each opponent who searches a library this way, search your library for a ",
            ])
            || own.take("Origin")? != "Library"
            || own.take("Destination")? != destination
            || own.take("ChangeNum")? != "Count$RememberedSize"
            || own.take("Shuffle")? != "True"
            || own.take("Hidden").is_some_and(|hidden| hidden != "True")
        {
            return None;
        }
        let found = own.take("ChangeType")?;
        *sub = own.take("SubAbility");
        self.zones_ends(sub);
        (found.strip_suffix(".YouCtrl").unwrap_or(&found) == kind && own.exhausted())
            .then_some("Amount::Players(PlayerRel::RememberedPlayer)")
    }

    /// "Mill a card" as a price.
    pub(super) fn zones_mill_cost(token: &str) -> Option<String> {
        let count: u8 = token
            .strip_prefix("Mill<")?
            .strip_suffix('>')?
            .parse()
            .ok()?;
        (count > 0).then(|| format!("Mill({count})"))
    }

    /// "Shuffle enchanted creature into its owner's library", "put enchanted
    /// creature into its owner's library third from the top".
    pub(super) fn zones_host_into_library(&self, p: &mut Params) -> Option<Vec<String>> {
        let position = p.take("LibraryPosition");
        let place = if p.take("Shuffle").as_deref() == Some("True") {
            let shuffled = matches!(position.as_deref(), None | Some("0"))
                && self.zones_prints(&[
                    "shuffle enchanted creature into its owner's library",
                    "enchanted creature's owner shuffles it into their library",
                ]);
            shuffled.then(|| "LibraryPlace::Shuffled".to_string())?
        } else {
            self.zones_library_place(&position?)?
        };
        Some(vec![format!(
            "Effect::PutInLibrary {{ card: TargetSpec::Object(&Filter::AttachedToBySource), \
             departed: false, place: {place} }}"
        )])
    }

    /// "You may reveal a sorcery card you own from outside the game and put it
    /// into your hand". A script that names only the cards outside the game
    /// offers none in exile, and what it leaves open the sentence says.
    pub(super) fn zones_from_outside(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let shown = p.take("Reveal").as_deref() == Some("True");
        let must = p.take("Mandatory").as_deref() == Some("True");
        let sentence = match (must, shown) {
            (false, true) => "you may reveal a",
            (false, false) => "you may put a",
            (true, false) => "put a",
            (true, true) => return None,
        };
        if !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !matches!(p.take("Hidden").as_deref(), None | Some("True"))
            || !self.zones_prints(&["from outside the game"])
            || !self.zones_prints(&[sentence])
            || must && self.zones_prints(&["you may put a"])
        {
            return None;
        }
        let valid = Self::strip_your_graveyard_owner(&p.take("ChangeType")?)?;
        if !p.exhausted() {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("WISH", &filter);
        Some(vec![format!(
            "Effect::WishFromOutside {{ filter: &{filter}, may: {}, reveal: {shown} }}",
            !must
        )])
    }

    /// "For each opponent, put a creature card from that player's graveyard …
    /// onto the battlefield under your control": one is chosen in each
    /// graveyard, and the chosen cards enter together.
    pub(super) fn zones_one_from_each_graveyard(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let fixed = [
            ("Origin", "Graveyard"),
            ("Destination", "Battlefield"),
            ("DefinedPlayer", "Opponent"),
            ("Chooser", "You"),
            ("ChangeNum", "1"),
            ("GainControl", "True"),
            ("Hidden", "True"),
        ];
        let valid = p.take("ChangeType")?;
        let words = [
            "for each opponent, put a",
            "from that player's graveyard",
            "under your control",
        ];
        if !fixed
            .iter()
            .all(|(key, value)| p.take(key).as_deref() == Some(value))
            || !p.exhausted()
            || !words.iter().all(|words| self.zones_prints(&[words]))
        {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("GRAVE_CHOICE", &filter);
        let chosen = format!(
            "Effect::RepeatEach {{ domain: RepeatDomain::EachOpponent, effects: &[\
             Effect::ChooseCard {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Graveyard(PlayerRel::EventPlayer), filter: &{filter}, min: 1, \
             max: Amount::Fixed(1), movement: ChooseMove::None, then: &[] }}] }}"
        );
        let put = Self::format_move_and_modify(
            "MoveSubject::AllInZone { zone: ZoneSel::GraveyardOpponents, \
             filter: &Filter::IsRemembered }",
            Some("ZoneRef::Graveyard"),
            false,
            false,
            false,
            None,
            None,
            &[],
            "Duration::Indefinitely",
        );
        Some(vec![captured(&chosen, &put)])
    }

    /// "Target land gains "…" until this card is cast from exile. You may
    /// cast this card for as long as it remains exiled.", from an ability
    /// that exiled its own card from the hand.
    pub(super) fn zones_until_it_is_cast(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let alone = ["StaticAbilities", "Triggers", "ImprintCards", "Duration"];
        if self.on_a_spell
            || chain.target.is_some()
            || !self.zones_prints(&["target land gains "])
            || !self.zones_prints(&[" is cast from exile. you may cast "])
            || !self.zones_prints(&[" for as long as it remains exiled"])
            || alone.iter().any(|key| !p.has(key))
        {
            return None;
        }
        p.take("RememberObjects");
        let names = p.take("StaticAbilities")?;
        let (gives, plays) = names.split_once(',')?;
        let (mode, mut gives) = self.named_step(Some(gives))?;
        if mode != "Continuous"
            || gives.take("Affected")? != "Card.IsRemembered+!IsImprinted"
            || !matches!(
                gives.take("AffectedZone").as_deref(),
                None | Some("Battlefield")
            )
        {
            return None;
        }
        let (mode, mut plays) = self.named_step(Some(plays))?;
        plays.take("Secondary");
        if mode != "Continuous"
            || plays.take("MayPlay")? != "True"
            || plays.take("Affected")? != "Card.IsImprinted+IsRemembered"
            || plays.take("AffectedZone")? != "Exile"
            || !plays.exhausted()
        {
            return None;
        }
        let (mode, mut cast) = self.named_step(p.take("Triggers").as_deref())?;
        let (end, mut ends) = self.named_step(cast.take("Execute").as_deref())?;
        if mode != "SpellCast"
            || cast.take("ValidCard")? != "Card.IsImprinted+IsRemembered+wasCastFromExile"
            || cast.take("Static")? != "True"
            || !cast.exhausted()
            || end != "ChangeZone"
            || ends.take("Origin")? != "Command"
            || ends.take("Destination")? != "Exile"
            || ends.take("Defined")? != "Self"
            || !ends.exhausted()
            || p.take("ImprintCards")? != "Self"
            || p.take("Duration")? != "Permanent"
            || p.take("ForgetOnMoved")? != "Exile"
        {
            return None;
        }
        let ability = gives.take("AddAbility")?;
        if !gives.exhausted() {
            return None;
        }
        let super::statics::GrantedActivated::Modifier(modifier) =
            self.build_grant_activated_modifier(ability.trim(), "AddAbility$", false)?
        else {
            return None;
        };
        let valid = p.take("ValidTgts")?;
        self.chain_target("Pump", &mut p, &valid, chain, None)?;
        if !Self::zones_aims_at_one(chain) || !p.exhausted() {
            return None;
        }
        chain.effects.push(format!(
            "Effect::ModifyTargets {{ modifier: {modifier}, \
             duration: Duration::UntilCastFromExile }}"
        ));
        chain.effects.push(
            "Effect::AddTempModifier { target: TargetSpec::ThisObject, \
             modifier: Modifier::ZonePlayGrant(ZonePlayGrant::exiled()), \
             duration: Duration::Indefinitely }"
                .to_string(),
        );
        Some(())
    }

    /// "Until the end of your next turn, target creature attacks that player
    /// each combat if able."
    pub(super) fn zones_must_attack(
        &mut self,
        p: &mut Params,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        let target = line
            .target
            .filter(|_| line.targets_here && line.one_target)?;
        let (mode, mut must) = self.named_step(p.take("StaticAbilities").as_deref())?;
        let who = match (
            p.take("RememberObjects")?.as_str(),
            must.take("MustAttack")?.as_str(),
        ) {
            ("Targeted & TriggeredTarget", "Player.IsRemembered")
                if self.zones_prints(&["attacks that player each combat if able"]) =>
            {
                self.wave11_player_of_line(Some("TriggeredTarget"), None, false)
                    .filter(|who| *who == "PlayerRel::DamagedPlayer")?
            }
            ("Targeted", "Player")
                if self.zones_prints(&["attacks a player each combat if able"]) =>
            {
                "PlayerRel::EachPlayer"
            }
            _ => return None,
        };
        if mode != "MustAttack"
            || !matches!(
                must.take("ValidCreature")?.as_str(),
                "Creature.IsRemembered" | "Card.IsRemembered"
            )
            || !must.exhausted()
            || p.take("ExileOnMoved")? != "Battlefield"
        {
            return None;
        }
        let duration = self.animate_duration(p)?;
        Some(vec![format!(
            "Effect::AddTempModifier {{ target: {target}, \
             modifier: Modifier::MustAttackPlayer({who}), duration: {duration} }}"
        )])
    }

    /// "Look at the top seven cards of your library. You may put a Vehicle card
    /// from among them onto the battlefield. If it's a double-faced card, you
    /// may transform it. Put the rest on the bottom of your library in a
    /// random order."
    pub(super) fn zones_look_put_and_turn(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let words = [
            "you may put a",
            " from among them onto the battlefield. if it's a double-faced card, you may \
             transform it. put the rest on the bottom of your library in a random order.",
        ];
        if !words.iter().all(|words| self.zones_prints(&[words])) {
            return None;
        }
        let looks = [
            ("Defined", "You"),
            ("NoReveal", "True"),
            ("RememberPeeked", "True"),
        ];
        let mut next = p.take("SubAbility");
        let count = u8::try_from(self.plain_num(&p.take("PeekAmount")?)?).ok()?;
        if !looks
            .iter()
            .all(|(key, value)| p.take(key).as_deref() == Some(value))
            || !p.exhausted()
        {
            return None;
        }
        let mut kinds = None;
        for (wanted, keys) in PUT_AND_TURN {
            let (api, mut step) = self.named_step(next.as_deref())?;
            next = step.take("SubAbility");
            if wanted == "ChooseCard" {
                kinds = step.take("Choices");
                step.take("ChoiceTitle");
            }
            if api != wanted
                || !keys
                    .iter()
                    .all(|(key, value)| step.take(key).as_deref() == Some(value))
                || !step.exhausted()
            {
                return None;
            }
        }
        let kinds = kinds?
            .split(',')
            .map(|kind| kind.strip_suffix(".IsRemembered"))
            .collect::<Option<Vec<_>>>()?
            .join(",");
        if next.is_some() {
            return None;
        }
        let picked = self.zones_pick_each(
            &format!(
                "PickFrom::LookedTop {{ count: Amount::Fixed({count}), reveal_picked: false }}"
            ),
            &[(&kinds, "ChooseMove::Battlefield { tapped: false }")],
            "ChooseMove::BottomOfLibraryRandom",
        )?;
        let [picked] = picked.as_slice() else {
            return None;
        };
        chain.effects.push(captured(
            picked,
            "Effect::ForEachRemembered { filter: &Filter::DoubleFaced, \
             effects: &[Effect::MayDo { effects: &[Effect::SetState { \
             subject: StateSubject::EventObject, transition: StateTransition::Transform, \
             if_cant: &[] }] }] }",
        ));
        Some(())
    }

    /// "You may reveal exactly two cards you own with different names from
    /// outside the game. An opponent chooses one of them. You put that card
    /// into your hand."
    pub(super) fn zones_two_from_outside(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let (api, mut pick) = self.named_step(p.take("SubAbility").as_deref())?;
        let shows = [
            ("Origin", "Sideboard"),
            ("ChangeNum", "2"),
            ("Exactly", "True"),
            ("DifferentNames", "True"),
            ("Hidden", "True"),
            ("Reveal", "True"),
            ("RememberChanged", "True"),
        ];
        let picks = [
            ("Chooser", "Opponent"),
            ("Origin", "Sideboard"),
            ("Destination", "Hand"),
            ("ChangeType", "Card.IsRemembered"),
            ("ChangeNum", "1"),
            ("Mandatory", "True"),
            ("Hidden", "True"),
        ];
        let words = [
            "you may reveal exactly two ",
            " with different names from outside the game. an opponent chooses one of them. \
             you put that card into your hand.",
        ];
        p.claim_label("ChangeTypeDesc", "ChangeType");
        pick.take("SelectPrompt");
        let mut sub = pick.take("SubAbility");
        self.zones_ends(&mut sub);
        let valid = Self::strip_your_graveyard_owner(&p.take("ChangeType")?)?;
        if api != "ChangeZone"
            || !words.iter().all(|words| self.zones_prints(&[words]))
            || !shows
                .iter()
                .all(|(key, value)| p.take(key).as_deref() == Some(value))
            || !picks
                .iter()
                .all(|(key, value)| pick.take(key).as_deref() == Some(value))
            || !p.exhausted()
            || !pick.exhausted()
        {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("WISH", &filter);
        chain.effects.push(captured(
            &format!("Effect::RevealTwoFromOutside {{ filter: &{filter} }}"),
            &format!(
                "Effect::IfCondition {{ condition: {SOME}, then: &[\
                 Effect::ChoosePlayerFrom {{ among: PlayerRel::EachOpponent }}, \
                 Effect::ChooseCard {{ chooser: PlayerRel::Chosen, zone: ChooseZone::Remembered, \
                 filter: &Filter::Any, min: 1, max: Amount::Fixed(1), \
                 movement: ChooseMove::Hand, then: &[] }}], otherwise: &[] }}"
            ),
        ));
        self.chain_sub_ability(sub, chain)
    }

    /// Whether a step waits for the end of the turn because of what the steps
    /// before it remembered.
    pub(super) fn zones_is_later(&self, p: &Params) -> bool {
        self.capture_scope.is_some() && Self::zones_waits_for_the_end(p)
    }

    /// The step itself, wherever it stands.
    pub(super) fn zones_waits_for_the_end(p: &Params) -> bool {
        p.peek("Mode") == Some("Phase")
            && matches!(p.peek("Phase"), Some("End of Turn" | "End Of Turn"))
            && p.peek("ConditionDefined") == Some("Remembered")
            && matches!(p.peek("RememberObjects"), None | Some("Remembered"))
            && !["NextTurn", "OptionalDecider", "ThisTurn"]
                .iter()
                .any(|key| p.has(key))
    }

    /// "If you do, return a land you control to its owner's hand at the
    /// beginning of the next end step", "at the beginning of the next end
    /// step, put it on the bottom of your library. When you do, draw a card."
    pub(super) fn zones_later(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        p.take("ConditionDefined");
        if p.take("ConditionPresent")? != "Card" {
            return None;
        }
        let sub = p.take("SubAbility");
        let step = if p.take("RememberObjects").is_some() {
            self.zones_later_about_it(p)?
        } else {
            // Nothing of what was remembered is spoken of: the ability itself
            // reads like any other, outside of the capture.
            let scope = self.capture_scope.take();
            let waits = self.delayed_trigger(p, None, false, chain);
            self.capture_scope = scope;
            format!(
                "Effect::IfCondition {{ condition: {SOME}, then: &[{}], otherwise: &[] }}",
                waits?
            )
        };
        if !p.exhausted() {
            return None;
        }
        chain.effects.push(step);
        self.chain_sub_ability(sub, chain)
    }

    fn zones_later_about_it(&mut self, p: &mut Params) -> Option<String> {
        p.take("Mode");
        p.take("Phase");
        let (api, mut put) = self.named_step(p.take("Execute").as_deref())?;
        if api != "ChangeZone"
            || !matches!(
                put.take("Defined")?.as_str(),
                "DelayTriggerRememberedLKI" | "DelayTriggerRemembered"
            )
            || put.take("Origin")? != "Battlefield"
            || put.take("Destination")? != "Library"
        {
            return None;
        }
        let place = self.zones_library_place(&put.take("LibraryPosition")?)?;
        let moved = format!(
            "Effect::PutInLibrary {{ card: TargetSpec::EventObject, departed: false, \
             place: {place} }}"
        );
        let effects = if put.take("RememberChanged").as_deref() == Some("True") {
            let then = self.zones_when_you_do(put.take("SubAbility").as_deref())?;
            captured(&moved, &then)
        } else {
            moved
        };
        put.exhausted().then(|| {
            format!(
                "Effect::ForEachRemembered {{ filter: &Filter::Any, \
                 effects: &[Effect::RegisterDelayedTrigger {{ \
                 when: DelayedTriggerWhen::AtStep {{ step: DelayedStep::EndStep, whose: None, \
                 this_turn_only: false, recurring: false }}, condition: None, targets: None, \
                 remember: TriggerRemember::EventObject, effects: &[{effects}] }}] }}"
            )
        })
    }

    /// "You may have the chosen creatures fight each other. Whenever a creature
    /// that fought this way dies this turn, you draw a card."
    pub(super) fn zones_hears_of_the_fight(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let (api, mut fight) = self.named_step(p.take("SubAbility").as_deref())?;
        if api != "Fight" {
            return None;
        }
        let (api, mut hears) = self.named_step(fight.take("SubAbility").as_deref())?;
        let bound = [
            ("RememberObjects", "Targeted"),
            ("ConditionDefined", "Targeted"),
            ("ConditionPresent", "Creature"),
            ("ConditionCompare", "EQ2"),
        ];
        if api != "Effect"
            || !self.zones_prints(&["whenever a creature that fought this way dies this turn, "])
            || !bound
                .iter()
                .all(|(key, value)| hears.take(key).as_deref() == Some(value))
        {
            return None;
        }
        let (mode, mut dies) = self.named_step(hears.take("Triggers").as_deref())?;
        let event = [
            ("Origin", "Battlefield"),
            ("Destination", "Graveyard"),
            ("ValidCard", "Creature.IsRemembered"),
            ("TriggerZones", "Command"),
        ];
        if mode != "ChangesZone"
            || !hears.exhausted()
            || !event
                .iter()
                .all(|(key, value)| dies.take(key).as_deref() == Some(value))
        {
            return None;
        }
        let body = self.svars.get(dies.take("Execute")?.trim())?.clone();
        if !dies.exhausted() {
            return None;
        }
        self.chain_once(&spec_of("TargetOnly", &p), chain)?;
        let start = chain.effects.len();
        self.chain_once(&spec_of("Fight", &fight), chain)?;
        let fought = chain.effects.split_off(start);
        let [fought] = fought.as_slice() else {
            return None;
        };
        if !fought.starts_with("Effect::Fight {") {
            return None;
        }
        let mut then = Chain::default();
        self.chain(&body, &mut then)?;
        if then.target.is_some() || then.effects.is_empty() {
            return None;
        }
        chain.effects.push(captured(
            fought,
            &format!(
                "Effect::ForEachRemembered {{ filter: &Filter::Any, \
                 effects: &[Effect::RegisterDelayedTrigger {{ \
                 when: DelayedTriggerWhen::OnTrigger {{ trigger: &Trigger::Dies(&Filter::This), \
                 watch: TriggerRemember::EventObject, duration: DelayedDuration::ThisTurn }}, \
                 condition: None, targets: None, remember: TriggerRemember::EventObject, \
                 effects: &[{}] }}] }}",
                then.effects.join(", ")
            ),
        ));
        Some(())
    }

    /// "When you do, draw a card.", where doing it is what was remembered.
    fn zones_when_you_do(&mut self, step: Option<&str>) -> Option<String> {
        let (api, mut when) = self.named_step(step)?;
        let mut after = when.take("SubAbility");
        self.zones_ends(&mut after);
        if api != "ImmediateTrigger"
            || after.is_some()
            || !self.zones_prints(&["when you do, "])
            || when.take("ConditionDefined")? != "Remembered"
            || when.take("ConditionPresent")? != "Card"
        {
            return None;
        }
        let body = self.svars.get(when.take("Execute")?.trim())?.clone();
        if !when.exhausted() {
            return None;
        }
        let mut then = Chain::default();
        let scope = self.capture_scope.take();
        let read = self.chain(&body, &mut then);
        self.capture_scope = scope;
        read?;
        if then.target.is_some() || then.effects.is_empty() {
            return None;
        }
        Some(format!(
            "Effect::IfCondition {{ condition: {SOME}, then: &[Effect::ReflexiveTrigger {{ \
             when: ReflexiveWhen::Always, once: true, condition: None, targets: None, \
             remember: TriggerRemember::None, effects: &[{}] }}], otherwise: &[] }}",
            then.effects.join(", ")
        ))
    }
}
