//! Wordings of filters, targets and conditions the card language already
//! says and no older reader knew: each function answers `None` for a
//! wording that is not its own, so the reader that called it goes on. Where
//! the answer is an `Option` inside an `Option`, the inner `None` refuses.
#![allow(clippy::option_option)]

use super::atoms::{Bound, count_bound};
use super::event_modes::counters_on_what_left;
use super::{Chain, Params, Tx};

/// The tokens you created this turn, as a count.
pub(super) const TOKENS_YOU_CREATED: &str =
    "Count$ThisTurnEntered_Battlefield_Card.tokenCreated+YouOwn";

/// "That player" of the trigger whose effect a reflexive trigger is part of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ReflexivePlayer {
    /// The one the damage was dealt to.
    Damaged,
    /// The same, and the reflexive trigger asks for them, so it has to
    /// remember them.
    DamagedAsked,
    /// The one this creature attacks.
    Defending,
}

/// The atoms of one valid-string, alternative by alternative.
fn alternatives(valid: &str) -> Vec<Vec<&str>> {
    valid
        .split(',')
        .map(|alt| {
            alt.split(['.', '+'])
                .map(str::trim)
                .filter(|atom| !atom.is_empty())
                .collect()
        })
        .collect()
}

/// Whether an atom says whose a permanent or a card is.
fn says_whose(atom: &str) -> bool {
    atom.contains("Ctrl") || atom.contains("Own") || atom.contains("ControlledBy")
}

impl Tx<'_> {
    /// A presence clause in the words the older readers know.
    ///
    /// - "in your graveyard" written as a card you *control*: a card there
    ///   has no controller (CR 109.4), so the script means its owner.
    /// - "that player has … cards in hand" on a trigger of a step: the
    ///   player whose step it is (CR 500.1).
    pub(super) fn lane_filter_respell_present(&self, p: &Params, valid: &str) -> Option<String> {
        if p.has("PresentPlayer") || p.has("PresentDefined") {
            return None;
        }
        match p.peek("PresentZone") {
            Some("Graveyard") => alternatives(valid)
                .iter()
                .all(|alt| {
                    alt.contains(&"YouCtrl")
                        && alt.iter().filter(|atom| says_whose(atom)).count() == 1
                })
                .then(|| valid.replace("YouCtrl", "YouOwn")),
            Some("Hand")
                if valid.trim() == "Card.ControlledBy TriggeredPlayer"
                    && self.trigger_mode.as_deref() == Some("Phase")
                    && !self.in_delayed =>
            {
                Some("Card.ActivePlayerCtrl".to_string())
            }
            _ => None,
        }
    }

    /// A presence clause no older reader has a condition for. The outer
    /// `None` leaves `p` as it was; the inner one is a refusal.
    pub(super) fn lane_filter_present(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<Option<String>> {
        if p.has("PresentPlayer") || p.has("PresentDefined") {
            return None;
        }
        let compare = p
            .peek("PresentCompare")
            .map_or_else(|| "GE1".to_string(), str::to_string);
        let read = match p.peek("PresentZone") {
            Some("Exile") => self.lane_filter_opponents_exile(valid, &compare),
            None | Some("Battlefield") => self
                .lane_filter_arrivals(valid, &compare)
                .or_else(|| self.lane_filter_renowned(valid, &compare))
                .or_else(|| self.lane_filter_compared_with_opponent(valid, &compare))
                .or_else(|| self.lane_filter_relative_count(valid, &compare))
                .or_else(|| self.lane_filter_exact_count(valid, &compare)),
            Some(_) => None,
        }?;
        p.take("PresentZone");
        p.take("PresentCompare");
        Some(read)
    }

    /// "As long as an opponent owns a card in exile".
    fn lane_filter_opponents_exile(
        &mut self,
        valid: &str,
        compare: &str,
    ) -> Option<Option<String>> {
        let whose_is_opponents = alternatives(valid).iter().all(|alt| {
            alt.iter()
                .filter(|atom| says_whose(atom))
                .eq(std::iter::once(&"OppOwn"))
        });
        // Two cards of two opponents are not "an opponent owns two cards":
        // one card and none are the counts that say nothing about it.
        let negated = match compare {
            "GE1" => false,
            "EQ0" => true,
            _ => return None,
        };
        if !whose_is_opponents || valid.contains("Exiled") || valid.contains("Remembered") {
            return None;
        }
        let Some(expr) = self.filter_expr_in_zone(valid, true) else {
            return Some(None);
        };
        let name = self.body.filter_static("CHECK", &expr);
        let one = format!(
            "Condition::AmountAtLeast(Amount::CountOf {{ filter: &{name}, zone: ZoneSel::ExileAll }}, 1)"
        );
        Some(Some(if negated {
            format!("Condition::Not(&{one})")
        } else {
            one
        }))
    }

    /// "If it's renowned" (CR 702.112b).
    fn lane_filter_renowned(&self, valid: &str, compare: &str) -> Option<Option<String>> {
        let _ = self;
        let positive = match valid.trim() {
            "Card.Self+IsRenowned" | "Creature.Self+IsRenowned" => true,
            "Card.Self+!IsRenowned" | "Creature.Self+!IsRenowned" => false,
            _ => return None,
        };
        let positive = match compare {
            "GE1" | "EQ1" => positive,
            "EQ0" => !positive,
            _ => return None,
        };
        Some(Some(
            if positive {
                "Condition::IsRenowned"
            } else {
                "Condition::Not(&Condition::IsRenowned)"
            }
            .to_string(),
        ))
    }

    /// "If an opponent controls more … than you", written as one side's
    /// count against the other's. The script adds up all opponents, the card
    /// asks each of them, so the printed words are the ones that decide.
    fn lane_filter_compared_with_opponent(
        &mut self,
        valid: &str,
        compare: &str,
    ) -> Option<Option<String>> {
        let (this_side, other_side) = match compare.get(..2)? {
            "GT" => ("OppCtrl", "YouCtrl"),
            "LT" => ("YouCtrl", "OppCtrl"),
            _ => return None,
        };
        let counted = self
            .svars
            .get(compare.get(2..)?)?
            .trim()
            .strip_prefix("Count$Valid ")?
            .trim()
            .to_string();
        let neutral = |valid: &str, side: &str| -> Option<String> {
            let (base, rest) = valid.trim().split_once('.')?;
            let atoms: Vec<&str> = rest.split('+').map(str::trim).collect();
            let kept: Vec<&str> = atoms.iter().copied().filter(|a| *a != side).collect();
            if kept.len() + 1 != atoms.len() || kept.iter().any(|a| says_whose(a)) {
                return None;
            }
            Some(if kept.is_empty() {
                base.to_string()
            } else {
                format!("{base}.{}", kept.join("+"))
            })
        };
        let ours = neutral(valid, this_side)?;
        if neutral(&counted, other_side)? != ours
            || !self
                .oracle
                .to_ascii_lowercase()
                .contains("if an opponent controls more ")
        {
            return None;
        }
        let Some(expr) = self.filter_expr(&ours) else {
            return Some(None);
        };
        let name = self.body.filter_static("CHECK", &expr);
        Some(Some(format!("Condition::OpponentControlsMore(&{name})")))
    }

    /// A count of permanents that names this card ("another", "attached to
    /// it") or a side of the table that is not simply yours. The whole
    /// battlefield is walked with this card as the source, so every atom
    /// keeps what it is relative to.
    fn lane_filter_relative_count(&mut self, valid: &str, compare: &str) -> Option<Option<String>> {
        let alts = alternatives(valid);
        let every = |atom: &str| alts.iter().all(|alt| alt.contains(&atom));
        let any = |atoms: &[&str]| alts.iter().flatten().any(|atom| atoms.contains(atom));
        // `StrictlyOther` is older readings' word for "another"; three scripts
        // that no card is built from read it here today, and stay as they are.
        if any(&[
            "Self",
            "StrictlySelf",
            "StrictlyOther",
            "EnchantedBy",
            "EquippedBy",
            "AttachedBy",
        ]) {
            return None;
        }
        let whose: Vec<&str> = alts
            .iter()
            .flatten()
            .copied()
            .filter(|atom| says_whose(atom))
            .collect();
        let bound = count_bound(compare);
        let known = if whose.is_empty() || every("YouCtrl") && whose.len() == alts.len() {
            any(&["Other", "Attached"])
        } else if whose.len() != alts.len() {
            false
        } else if every("DefenderCtrl") {
            self.trigger_about_self_attacking && self.trigger_mode.as_deref() == Some("Attacks")
        } else if every("OppCtrl") {
            // "An opponent controls a …": two permanents of two opponents
            // are not "an opponent controls two".
            matches!(bound, Some(Bound::AtLeast(1) | Bound::AtMost(0)))
        } else {
            every("YourTeamCtrl")
        };
        if !known {
            return None;
        }
        let bound = bound?;
        let Some(expr) = self.filter_expr(valid) else {
            return Some(None);
        };
        let name = self.body.filter_static("CHECK", &expr);
        Some(Some(match bound {
            Bound::AtLeast(n) => format!("Condition::BattlefieldCount(&{name}, {n})"),
            Bound::AtMost(n) => format!("Condition::BattlefieldCountAtMost(&{name}, {n})"),
        }))
    }

    /// "Exactly thirteen permanents": at least and at most that many.
    pub(super) fn lane_filter_exact_count(
        &mut self,
        valid: &str,
        compare: &str,
    ) -> Option<Option<String>> {
        let n: u8 = compare.strip_prefix("EQ")?.parse().ok()?;
        // "One" is mostly another way to write "it is there".
        let exactly_one = if self.oracle.contains("xactly one ") {
            1
        } else {
            2
        };
        let alts = alternatives(valid);
        let yours = alts.iter().all(|alt| alt.contains(&"YouCtrl"));
        let whose = alts.iter().flatten().filter(|a| says_whose(a)).count();
        let relative = alts.iter().flatten().any(|atom| {
            matches!(
                *atom,
                "Self" | "Other" | "EnchantedBy" | "EquippedBy" | "AttachedBy" | "Attached"
            )
        });
        if n < exactly_one || relative || whose != if yours { alts.len() } else { 0 } {
            return None;
        }
        let Some(expr) = self.filter_expr(valid) else {
            return Some(None);
        };
        let name = self.body.filter_static("CHECK", &expr);
        let count = if yours { "Control" } else { "Battlefield" };
        Some(Some(format!(
            "Condition::All(&[Condition::{count}Count(&{name}, {n}), Condition::{count}CountAtMost(&{name}, {n})])"
        )))
    }

    /// The alternative cost a card was cast for, as the condition that asks
    /// whether it was paid (CR 118.9, 702.190a).
    fn lane_filter_paid_cost(&self, atom: &str) -> Option<&'static str> {
        let (keyword, cond) = match atom {
            // `AltCostPaid` holds for the card's own alternative cost, and the
            // sentence has to name which one that is.
            "prowled" => ("prowl", "Condition::AltCostPaid"),
            "surged" => ("surge", "Condition::AltCostPaid"),
            "spectacle" => ("spectacle", "Condition::AltCostPaid"),
            "sneaked" => ("sneak", "Condition::WasSneaked"),
            _ => return None,
        };
        self.oracle
            .to_ascii_lowercase()
            .contains(&format!("{keyword} cost was paid"))
            .then_some(cond)
    }

    /// "When this enters, if its prowl cost was paid": the condition, with
    /// the trigger left as one about this card entering. From the stack or
    /// from anywhere is the same event here, because a card that entered
    /// from anywhere else had no cost paid.
    pub(super) fn lane_filter_self_enters_paid(&self, p: &mut Params) -> Option<&'static str> {
        if p.peek("Destination") != Some("Battlefield")
            || !matches!(p.peek("Origin"), Some("Any" | "Stack"))
        {
            return None;
        }
        let cond = self.lane_filter_paid_cost(p.peek("ValidCard")?.strip_prefix("Card.Self+")?)?;
        p.take("Origin");
        p.entries.push(("Origin".to_string(), "Any".to_string()));
        Some(cond)
    }

    /// "If that creature is attacking", with the target named inside the
    /// filter (`Creature.targetedBy+attacking`): the same question asked of
    /// the target, which is how the older readers know it.
    pub(super) fn lane_filter_respell_condition(&self, p: &mut Params, target: Option<&str>) {
        let single = self.current_object_target
            || target.is_some_and(|spec| spec.starts_with("TargetSpec::Object("));
        let asked = p.peek("ConditionPresent").is_some_and(|valid| {
            alternatives(valid)
                .iter()
                .all(|alt| alt.len() > 1 && alt.contains(&"targetedBy"))
        });
        if !single
            || !asked
            || p.has("ConditionDefined")
            || !matches!(p.peek("ConditionCompare"), None | Some("GE1"))
        {
            return;
        }
        let valid = p.take("ConditionPresent").unwrap_or_default();
        let bare = valid
            .split(',')
            .filter_map(|alt| super::targets::strip_atom_from_alt(alt, "targetedBy"))
            .collect::<Vec<_>>()
            .join(",");
        p.entries
            .push(("ConditionDefined".to_string(), "Targeted".to_string()));
        p.entries.push(("ConditionPresent".to_string(), bare));
    }

    /// "If this spell's prowl cost was paid" on one step of an effect.
    pub(super) fn lane_filter_paid_condition(&mut self, p: &mut Params) -> Option<String> {
        let about_this = match p.peek("ConditionDefined") {
            None | Some("Self") => true,
            Some("TriggeredCard") => {
                self.trigger_is_self && self.trigger_mode.as_deref() == Some("ChangesZone")
            }
            Some(_) => false,
        };
        if !about_this || p.has("PresentPlayer") || p.has("PresentZone") {
            return None;
        }
        let atoms = p.peek("ConditionPresent")?.strip_prefix("Card.")?;
        let (paid, this_turn) = match atoms.strip_prefix("ThisTurnEntered+") {
            Some(rest) => (self.lane_filter_paid_cost(rest)?, true),
            None => (self.lane_filter_paid_cost(atoms)?, false),
        };
        // A permanent that left before its ability resolves has forgotten which
        // cost it was cast for; the spell itself is still there.
        if paid == "Condition::AltCostPaid" && !self.on_a_spell {
            return None;
        }
        let positive = match p.peek("PresentCompare") {
            None | Some("GE1" | "EQ1") => true,
            Some("EQ0") => false,
            Some(_) => return None,
        };
        p.take("ConditionDefined");
        p.take("ConditionPresent");
        p.take("PresentCompare");
        let paid = if this_turn {
            let entered = self.body.filter_static("CHECK", "Filter::EnteredThisTurn");
            format!("Condition::All(&[Condition::SourceMatches(&{entered}), {paid}])")
        } else {
            paid.to_string()
        };
        Some(if positive {
            paid
        } else {
            format!("Condition::Not(&{paid})")
        })
    }

    /// "Copy target instant or sorcery spell" with no `TargetType$`: only a
    /// spell can be an instant or a sorcery on the stack.
    pub(super) fn lane_filter_copied_spell(&mut self, valid: &str) -> Option<String> {
        let all_spells = alternatives(valid).iter().all(|alt| {
            matches!(alt.first(), Some(&("Instant" | "Sorcery")))
                && alt[1..]
                    .iter()
                    .all(|atom| matches!(*atom, "YouCtrl" | "OppCtrl"))
        });
        if !all_spells {
            return None;
        }
        self.target_spec(valid, "Counter")
    }

    /// One atom of a valid-string no older reader has a filter for.
    pub(super) fn lane_filter_atom(&self, atom: &str, card_zone: bool) -> Option<String> {
        if let Some(expr) = self.lane_filter_compared_atom(atom, card_zone) {
            return Some(expr);
        }
        if let Some(name) = atom.strip_prefix("named") {
            // `namedOld_Mill`: the card's own name with its spaces written
            // as underscores.
            let own = self.script_name;
            return (name.contains('_') && name.replace('_', " ") == own)
                .then(|| format!("Filter::Named({own:?})"));
        }
        if atom == "powerLTCount$CardPower" && !self.on_a_spell {
            return Some("Filter::PowerLessThanSourcePower".to_string());
        }
        let event_card = matches!(
            atom,
            "NotDefinedTriggeredCard" | "!TriggeredCard" | "!TriggeredNewCard"
        ) && self.trigger_mode.as_deref() == Some("ChangesZone");
        let event_target = atom == "NotDefinedTriggeredTarget"
            && self.trigger_mode.as_deref() == Some("BecomesTarget");
        if event_card || event_target {
            // The reference is the triggering object only until an object is
            // chosen as a target; from there on it is that target. A check
            // made on resolution comes after that choice.
            let asked_on_resolution = self
                .svars
                .values()
                .any(|line| line.contains("ConditionPresent$") && line.contains(atom));
            return (!self.on_a_spell
                && !self.in_delayed
                && !self.current_object_target
                && !asked_on_resolution)
                .then(|| "Filter::Not(&Filter::Reference)".to_string());
        }
        if card_zone {
            return None;
        }
        match atom {
            "attackingYouOrYourPW" => Some("Filter::AttackingYouOrYourPlaneswalker".to_string()),
            "CrewedThisTurn" | "SaddledThisTurn" => {
                let verb = if atom == "CrewedThisTurn" {
                    "crewed it this turn"
                } else {
                    "saddled it this turn"
                };
                // What was tapped for this permanent is what crewed it only
                // where nothing else on it is paid for by tapping.
                (self.trigger_mode.is_some()
                    && (self.trigger_is_self || self.trigger_about_self_attacking)
                    && self.oracle.contains(verb)
                    && !self.oracle.contains("ap an untapped"))
                .then(|| "Filter::TappedToPayForSourceThisTurn".to_string())
            }
            "sharesCreatureTypeWith TriggeredAttacker"
                if !self.on_a_spell
                    && !self.in_delayed
                    && !self.current_object_target
                    && self.trigger_mode.as_deref() == Some("Attacks") =>
            {
                Some("Filter::SharesCreatureTypeWith(&Filter::Reference)".to_string())
            }
            "ControlledBy Spawner>TriggeredDefendingPlayer"
                if self.lane_filter_reflexive_player.get() == Some(ReflexivePlayer::Defending) =>
            {
                Some("Filter::ControlledByDefendingPlayer".to_string())
            }
            _ => None,
        }
    }

    /// A mana value or a power compared with an amount, where the older
    /// readers know neither the comparison nor the amount.
    fn lane_filter_compared_atom(&self, atom: &str, card_zone: bool) -> Option<String> {
        let (stat, rest) = if let Some(rest) = atom.strip_prefix("cmc") {
            ("Cmc", rest)
        } else {
            ("Power", atom.strip_prefix("power")?)
        };
        let (cmp, var) = rest.split_at_checked(2)?;
        if card_zone || !var.chars().next()?.is_ascii_alphabetic() {
            return None;
        }
        let amount = match self.svars.get(var.trim())?.trim() {
            // Asked of the target as the spell resolves. In what may be
            // targeted the engine never looks for this amount, and then the
            // colours are not recorded.
            "Count$Converge"
                if self.on_a_spell
                    && ["if its power is ", "if its mana value is "]
                        .iter()
                        .any(|asked| self.oracle.contains(asked)) =>
            {
                "Amount::ColorsOfManaSpentToCast"
            }
            "Count$ValidGraveyard Card.YouOwn" => {
                "Amount::CountOf { filter: &Filter::Any, zone: ZoneSel::GraveyardYou }"
            }
            "Revealed$CardManaCost"
                if self.on_a_spell && self.oracle.contains("the revealed card's mana value") =>
            {
                "Amount::BeheldOrRevealedManaValue"
            }
            _ => return None,
        };
        let at_most = format!("Filter::{stat}AtMostAmount(&{amount})");
        let equal = format!("Filter::{stat}EqualsAmount(&{amount})");
        match cmp {
            "LE" => Some(at_most),
            "LT" => Some(format!("Filter::And(&[{at_most}, Filter::Not(&{equal})])")),
            "EQ" => Some(equal),
            _ => None,
        }
    }

    /// "Search your library for a white card, a blue card and …": one search
    /// that finds at most one card of each kind (CR 701.23).
    pub(super) fn lane_filter_search_each(
        &mut self,
        p: &mut Params,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        let kinds = p
            .peek("ChangeType")?
            .trim()
            .strip_prefix("EACH ")?
            .to_string();
        if targets_here || p.peek("Origin") != Some("Library") || p.has("Defined") {
            return None;
        }
        let mut read = p.clone();
        read.take("Origin");
        read.take("ChangeType");
        read.take("ChangeTypeDesc");
        if !matches!(read.take("ChangeNum").as_deref(), None | Some("1"))
            || !matches!(read.take("DefinedPlayer").as_deref(), None | Some("You"))
        {
            return None;
        }
        let tapped = match read.take("Tapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let find = match (read.take("Destination").as_deref(), tapped) {
            (Some("Hand"), false) => "Find::HAND",
            (Some("Graveyard"), false) => "Find::GRAVEYARD",
            (Some("Battlefield"), false) => "Find::BATTLEFIELD",
            (Some("Battlefield"), true) => "Find::BATTLEFIELD_TAPPED",
            _ => return None,
        };
        let mut filters = Vec::new();
        for kind in kinds.split('&') {
            let expr = self.filter_expr_in_zone(kind.trim(), true)?;
            // A card without a quality has to be found (CR 701.23d).
            if expr == "Filter::Any" {
                return None;
            }
            filters.push(format!("&{}", self.body.filter_static("SEARCH", &expr)));
        }
        if filters.len() < 2 {
            return None;
        }
        *p = read;
        Some(vec![format!(
            "Effect::SearchLibraryEach {{ filters: &[{}], find: &{find}, optional: false }}",
            filters.join(", ")
        )])
    }

    /// The second instance of "target" on a line: "any other target" and
    /// "target creature that player or that planeswalker's controller
    /// controls".
    pub(super) fn lane_filter_second_target(
        &mut self,
        api: &str,
        valid: &str,
        p: &mut Params,
        chain: &Chain,
    ) -> Option<String> {
        let first = chain.target.as_deref()?;
        // Three groups of targets have no effect that deals them their
        // damage as one event (CR 120.4b).
        if api == "DealDamage"
            && chain.second_target.is_none()
            && p.peek("TargetUnique") == Some("True")
        {
            if valid == "Any" {
                // Another object or another player than the first
                // (CR 601.2c): the caller turns `TargetUnique$` into the
                // constraint that says so.
                return Some("TargetSpec::AnyTarget".to_string());
            }
            if valid == "Player" && first.starts_with("TargetSpec::Object(") {
                // A player is never the permanent chosen first.
                p.take("TargetUnique");
                return Some("TargetSpec::AnyPlayer".to_string());
            }
        }
        let player = first.starts_with("TargetSpec::Player(")
            || matches!(first, "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent");
        let mut named = Vec::new();
        let mut kept: Vec<String> = Vec::new();
        for alt in alternatives(valid) {
            let (whose, atoms): (Vec<&str>, Vec<&str>) =
                alt.iter().partition(|atom| says_whose(atom));
            let [whose] = whose[..] else {
                return None;
            };
            named.push(whose);
            let (base, atoms) = atoms.split_first()?;
            let alt = if atoms.is_empty() {
                (*base).to_string()
            } else {
                format!("{base}.{}", atoms.join("+"))
            };
            if !kept.contains(&alt) {
                kept.push(alt);
            }
        }
        let either = named
            .iter()
            .all(|whose| *whose == "ControlledBy TargetedOrController")
            || (named.contains(&"ControlledBy ParentTarget")
                && named.contains(&"ControlledBy ParentTargetedController")
                && named.len() == 2
                && kept.len() == 1);
        let that_player = named
            .iter()
            .all(|whose| *whose == "ControlledBy ParentTarget");
        // "That player" is bound to the first target for triggered abilities
        // only; a spell or an activated ability would never find a target.
        if self.trigger_mode.is_none() || !(either || (that_player && player)) {
            return None;
        }
        let expr = self.filter_expr(&kept.join(","))?;
        let name = self.body.filter_static("TARGET", &expr);
        Some(format!("TargetSpec::ObjectOfFirstTargetsPlayer(&{name})"))
    }

    /// "3 damage to target player and 3 damage to target creature that
    /// player controls": one sentence is one damage event (CR 120.4b), which
    /// the script says by gathering the damage first. One amount is the
    /// effect that deals to both groups; two amounts are two instructions of
    /// one list, which a resolution deals together.
    pub(super) fn lane_filter_one_damage_event(
        &mut self,
        chain: &mut Chain,
        next: Option<&str>,
        effects: Vec<String>,
    ) -> Option<Vec<String>> {
        let gathered = next
            .and_then(|name| self.svars.get(name.trim()))
            .is_some_and(|line| line.trim().starts_with("DB$ DamageResolve"));
        let read_here = chain.second_target.as_deref().is_some_and(|spec| {
            spec == "TargetSpec::AnyTarget"
                || spec.starts_with("TargetSpec::ObjectOfFirstTargetsPlayer(")
        });
        if !gathered || !read_here {
            return Some(effects);
        }
        let amount = |effect: &str| -> Option<String> {
            let (amount, _) = effect
                .strip_prefix("Effect::DealDamage { amount: ")?
                .rsplit_once(", target: ")?;
            Some(amount.to_string())
        };
        let first = chain.effects.last().and_then(|effect| amount(effect));
        let second = match &effects[..] {
            [only] => only
                .strip_prefix("Effect::WithSecondTarget(&[")
                .and_then(amount),
            _ => None,
        };
        if first.is_none() || second.is_none() {
            return self.deny("one damage event of two amounts".to_string());
        }
        if first != second {
            return Some(effects);
        }
        chain.effects.pop();
        Some(vec![format!(
            "Effect::DealDamageToBothTargetInstances {{ amount: {} }}",
            first?
        )])
    }

    /// "Each creature that player controls" of a sweep, where the ability
    /// has one player for its target. A sweep in the same sentence as damage
    /// to that player is one event with it (CR 120.4b): the two instructions
    /// stand side by side in one list, which a resolution deals together.
    pub(super) fn lane_filter_chosen_players(&mut self, valid: &str) -> Option<String> {
        // "Creatures target player controls can't block this turn" reaches
        // creatures that arrive later (CR 611.2c), and what is read for it
        // beside the sweep fixes its set (Ember Gale).
        let bans_blocks = self.svars.values().any(|line| {
            line.trim().starts_with("Mode$ CantBlock") && line.contains("RememberedPlayerCtrl")
        });
        if bans_blocks || self.current_single_player_rel != Some("PlayerRel::Chosen") {
            return None;
        }
        let valid = valid.replace("ControlledBy TargetedPlayer", "TargetedPlayerCtrl");
        let (who, bare) = self.extract_battlefield_ctrl_atom(&valid, true)?;
        if who != "PlayerRel::Chosen" {
            return None;
        }
        let expr = self.filter_expr(&bare)?;
        Some(format!(
            "Filter::And(&[{expr}, Filter::ControlledBy({who})])"
        ))
    }

    /// "Another card named …" in a cost (grandeur): a name with a comma in
    /// it, which a valid-string would read as two alternatives. Only the
    /// card's own name is known to be one name.
    pub(super) fn lane_filter_own_name(&self, spec: &str) -> Option<String> {
        let own = self.script_name;
        (own.contains(',') && spec.strip_prefix("Card.named") == Some(own))
            .then(|| format!("Filter::Named({own:?})"))
    }

    /// Whether the presence clause of a spell line is the card's "Cast this
    /// spell only if …", which is asked as the spell is cast (CR 601.3).
    pub(super) fn lane_filter_cast_only_if(&self) -> bool {
        self.oracle
            .matches("ast this spell only if you control")
            .count()
            == 1
    }

    /// Whom "that player" would name in a reflexive trigger of the trigger
    /// being read.
    pub(super) fn lane_filter_reflexive_player(&self) -> Option<ReflexivePlayer> {
        match self.trigger_mode.as_deref()? {
            "DamageDone" | "DamageDoneOnce" => Some(ReflexivePlayer::Damaged),
            "Attacks" if self.trigger_about_self_attacking => Some(ReflexivePlayer::Defending),
            _ => None,
        }
    }

    /// "Target creature that player controls" of a reflexive trigger, "that
    /// player" being the one the triggering damage was dealt to.
    pub(super) fn lane_filter_damaged_players_target(
        &mut self,
        valid: &str,
        api: &str,
    ) -> Option<String> {
        const WHOSE: &str = "ControlledBy Spawner>TriggeredTarget";
        if api == "Counter"
            || !valid.contains(WHOSE)
            || !matches!(
                self.lane_filter_reflexive_player.get(),
                Some(ReflexivePlayer::Damaged | ReflexivePlayer::DamagedAsked)
            )
        {
            return None;
        }
        let bare = valid
            .split(',')
            .map(|alt| super::targets::strip_atom_from_alt(alt, WHOSE))
            .collect::<Option<Vec<_>>>()?;
        let expr = self.filter_expr(&bare.join(","))?;
        let name = self.body.filter_static("TARGET", &expr);
        self.lane_filter_reflexive_player
            .set(Some(ReflexivePlayer::DamagedAsked));
        Some(format!("TargetSpec::ObjectOfEventPlayer(&{name})"))
    }

    /// "Destroy each nonland permanent with mana value equal to the number of
    /// charge counters on this artifact", which was sacrificed to ask: the
    /// older readers know it only where the count is called `X`.
    pub(super) fn lane_filter_destroy_counted(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<String> {
        let (bare, var) = valid
            .rsplit_once("+cmcEQ")
            .or_else(|| valid.rsplit_once(".cmcEQ"))?;
        if var == "X"
            || bare.contains(',')
            || p.has("NoRegen")
            || !self.cost_sacrifices_self
            || !self
                .svars
                .get(var)?
                .trim()
                .starts_with("Count$CardCounters.")
        {
            return None;
        }
        let filter = self.filter_expr(bare)?;
        let value = self.amount_num(var)?;
        Some(format!(
            "Effect::DestroyAllWithManaValue {{ filter: &{filter}, value: {value} }}"
        ))
    }

    /// Amounts the older readers have no words for.
    pub(super) fn lane_filter_amount(&self, def: &str) -> Option<String> {
        let (base, suffix) = def
            .split_once('/')
            .map_or((def, None), |(b, s)| (b, Some(s)));
        if suffix.is_none()
            && self.trigger_mode.as_deref() == Some("ChangesZone")
            && !self.trigger_is_self
            && !self.in_delayed
            && let Some(amount) = counters_on_what_left(base.trim())
        {
            return Some(amount);
        }
        let amount = match base.trim() {
            "PlayerCountOpponents$HasPropertywasDealtCombatDamageThisTurn" => {
                "Amount::OpponentsDealtCombatDamageThisTurn"
            }
            // "For each counter on it" of this card as it last was.
            "TriggeredCard$CardCounters.ALL" | "TriggeredCardLKICopy$CardCounters.ALL"
                if self.trigger_is_self && !self.in_delayed =>
            {
                "Amount::TotalCountersOnSource"
            }
            // The creator of a token is its owner (CR 111.2).
            TOKENS_YOU_CREATED => {
                "Amount::TokensCreatedThisTurn { filter: &Filter::Any, creator: PlayerRel::You }"
            }
            "Count$ValidLibrary Card.TargetedPlayerOwn"
                if self.current_single_player_rel == Some("PlayerRel::Chosen") =>
            {
                "Amount::LibrarySize(PlayerRel::Chosen)"
            }
            _ => return None,
        };
        match suffix.map(str::trim) {
            None => Some(amount.to_string()),
            Some(suffix) => {
                let n: u32 = suffix.strip_prefix("Minus.")?.parse().ok()?;
                Some(format!(
                    "Amount::SaturatingSub {{ base: &{amount}, subtract: {n} }}"
                ))
            }
        }
    }

    /// "If you have exactly 1 life".
    pub(super) fn lane_filter_exact_life(compare: &str) -> Option<String> {
        let n: u32 = compare.strip_prefix("EQ")?.parse().ok()?;
        Some(format!(
            "Condition::All(&[Condition::AmountAtLeast(Amount::LifeTotal(PlayerRel::You), {n}), \
             Condition::LifeAtMost({n})])"
        ))
    }

    /// [`Self::lane_filter_arrivals`] for a static's presence clause.
    pub(super) fn lane_filter_take_arrivals(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<Option<String>> {
        let compare = p.peek("PresentCompare").unwrap_or("GE1").to_string();
        let read = self.lane_filter_arrivals(valid, &compare)?;
        for key in ["IsPresent", "PresentZone", "PresentCompare"] {
            p.take(key);
        }
        Some(read)
    }

    /// "If another Knight entered the battlefield under your control this
    /// turn": the arrivals are counted as they happened, so one that has
    /// left again or changed sides since still counts.
    fn lane_filter_arrivals(&mut self, valid: &str, compare: &str) -> Option<Option<String>> {
        if !self
            .oracle
            .contains("entered the battlefield under your control this turn")
        {
            return None;
        }
        let Some(Bound::AtLeast(n)) = count_bound(compare) else {
            return None;
        };
        let alts = alternatives(valid);
        let [alt] = &alts[..] else {
            return None;
        };
        let mut another = false;
        let mut under_you = 0;
        let mut kept = Vec::new();
        for atom in alt {
            match *atom {
                "ThisTurnEntered" | "EnteredUnder You" => under_you += 1,
                "Other" | "StrictlyOther" => another = true,
                other => kept.push(other),
            }
        }
        if under_you != 2 {
            return None;
        }
        let (base, atoms) = kept.split_first()?;
        let bare = if atoms.is_empty() {
            (*base).to_string()
        } else {
            format!("{base}.{}", atoms.join("+"))
        };
        let Some(expr) = self.filter_expr(&bare) else {
            return Some(None);
        };
        let name = self.body.filter_static("CHECK", &expr);
        Some(Some(format!(
            "Condition::AmountAtLeast(Amount::EnteredThisTurn {{ filter: &{name}, from: None, \
             to: ZoneRef::Battlefield, owner_or_ctrl: PlayerRel::You, exclude_source: {another} }}, {n})"
        )))
    }
}
