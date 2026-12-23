//! Zone moves whose script says the same thing as one this reader knows, in
//! other words, or leaves a word to the printed sentence.
//!
//! These rules run only where [`Tx::chain_once`] refused a line, so a line
//! that already reads keeps its reading. A rule either respells the line as
//! an equivalent one and hands that back to the reader, or writes the effect
//! itself. Neither may drop a parameter: what a rule does not name stays on
//! the line and refuses it.

use super::chains::LineFlags;
use super::trace::{self, Reader};
use super::{Chain, Params, Tx, counter_kind};
use std::collections::BTreeSet;

/// What a refused line left behind, put back before the next attempt.
pub(super) struct Mark {
    chain: Chain,
    statics: String,
    unclaimed: Option<String>,
}

/// `ChangeZone` parameters that say which cards move. A line with none of
/// them and no target moves its own source.
const SUBJECT_KEYS: [&str; 14] = [
    "ValidTgts",
    "Defined",
    "DefinedPlayer",
    "ChangeType",
    "ChangeNum",
    "Chooser",
    "Hidden",
    "ChooseFromDefined",
    "ThisDefinedAndTgts",
    "Imprint",
    "RememberChanged",
    "OriginAlternative",
    "DestinationAlternative",
    "Announce",
];

/// Stands for a [`Chain`]'s target constraint where nobody chooses the
/// target at all.
pub(super) const AT_RANDOM: &str = "at random";

/// How many rules [`Tx::zones_respell`] knows.
const RESPELLINGS: usize = 4;

/// What stands around the effects of a line: a condition, a price that stops
/// them or one that buys them.
struct Wrap {
    before: String,
    after: String,
    /// The effects go into one `&Effect` and not into a list.
    single: bool,
    /// Everything that follows the line stands inside as well.
    whole: bool,
    /// What the next steps speak of is read before the effects are put in,
    /// so that they go around the captured step and not around those.
    captured: bool,
}

impl Wrap {
    fn list(before: String, after: &str) -> Self {
        Self {
            before,
            after: after.to_string(),
            single: false,
            whole: false,
            captured: false,
        }
    }

    /// Puts the wrap around the step a capture looks at.
    fn around_first(&self, read: &[String]) -> Option<Vec<String>> {
        const FIRST: &str = "Effect::CaptureAffected { first: &[";
        let (capture, after) = read.split_first()?;
        let steps = capture.strip_prefix(FIRST)?;
        let mut open = 0_usize;
        let end = steps.char_indices().find_map(|(at, c)| {
            match c {
                '[' => open += 1,
                ']' if open == 0 => return Some(at),
                ']' => open -= 1,
                _ => {}
            }
            None
        })?;
        let (first, then) = steps.split_at(end);
        let first = self.around(&[first.to_string()]).join(", ");
        let mut effects = vec![format!("{FIRST}{first}{then}")];
        effects.extend_from_slice(after);
        Some(effects)
    }

    fn around(&self, inner: &[String]) -> Vec<String> {
        let body = match inner {
            [one] if self.single => format!("&{one}"),
            _ if self.single => format!("&Effect::Sequence(&[{}])", inner.join(", ")),
            _ => inner.join(", "),
        };
        vec![format!("{}{body}{}", self.before, self.after)]
    }
}

pub(super) fn spec_of(api: &str, p: &Params) -> String {
    let mut spec = format!("DB$ {api}");
    for (key, value) in &p.entries {
        spec.push_str(" | ");
        spec.push_str(key);
        spec.push_str("$ ");
        spec.push_str(value);
    }
    spec
}

pub(super) fn set(p: &mut Params, key: &str, value: &str) {
    p.take(key);
    p.entries.push((key.to_string(), value.to_string()));
}

/// CR 701.23b: a search of a hidden zone for cards with a stated quality
/// may find fewer than it asks for, so "two basic land cards" is "up to
/// two basic land cards" and needs no word saying so.
fn zones_qualified_search(api: &str, p: &mut Params) -> bool {
    if api != "ChangeZone"
        || p.peek("Origin") != Some("Library")
        || p.has("Optional")
        || p.has("Defined")
        || p.peek("ChangeType").is_none_or(|valid| {
            valid
                .split(',')
                .any(|alt| matches!(alt.trim(), "Card" | "Card.YouOwn"))
        })
    {
        return false;
    }
    p.take("Mandatory");
    set(p, "Optional", "True");
    true
}

impl Tx<'_> {
    /// Reads one line and what follows it, with the rules of this module as
    /// a second chance.
    pub(super) fn chain(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        trace::reading(Reader::Chain, spec, || {
            if self.zones_is_exile_with_source(spec) {
                return self.zones_exile_with_source(spec, chain);
            }
            // The rules before this one put them on permanents only.
            if self.zones_counts_on_exiled(spec) {
                return self.zones_line(spec, chain);
            }
            let before = self.mark(chain);
            if self.chain_once(spec, chain).is_some() {
                return Some(());
            }
            let refused = self.mark(chain);
            if self.zones_waits_for_the_engine() {
                return None;
            }
            for rule in 0..RESPELLINGS {
                let Some((api, mut p)) = Params::parse(spec) else {
                    break;
                };
                p.drop_prose();
                if self.zones_respell(rule, &api, &mut p, chain.target.is_some()) {
                    self.put_back(&before, chain);
                    if self.chain_once(&spec_of(&api, &p), chain).is_some() {
                        return Some(());
                    }
                }
            }
            self.put_back(&before, chain);
            if self.zones_exile_face_down(spec, chain).is_some() {
                return Some(());
            }
            self.put_back(&before, chain);
            if self.zones_line(spec, chain).is_some() {
                return Some(());
            }
            self.put_back(&before, chain);
            if self.zones2_line(spec, chain).is_some() {
                return Some(());
            }
            self.put_back(&before, chain);
            if self.lane_mixed2_kept(spec, chain).is_some() {
                return Some(());
            }
            self.put_back(&before, chain);
            if self.lane_mixed2_known(spec, chain).is_some() {
                return Some(());
            }
            self.put_back(&refused, chain);
            None
        })
    }

    /// Applies one respelling, and says whether it changed the line.
    fn zones_respell(&self, rule: usize, api: &str, p: &mut Params, prior_target: bool) -> bool {
        match rule {
            0 => self.zones_source_by_default(api, p, prior_target),
            1 => self.zones_redundant_word(api, p),
            2 => self.zones_prints(&["search your library for "]) && zones_qualified_search(api, p),
            _ => self.zones_printed_choice(api, p),
        }
    }

    pub(super) fn mark(&self, chain: &Chain) -> Mark {
        Mark {
            chain: chain.clone(),
            statics: self.body.statics.clone(),
            unclaimed: self.unclaimed.borrow().clone(),
        }
    }

    pub(super) fn put_back(&mut self, mark: &Mark, chain: &mut Chain) {
        chain.clone_from(&mark.chain);
        self.body.statics.clone_from(&mark.statics);
        self.unclaimed.borrow_mut().clone_from(&mark.unclaimed);
    }

    fn zones_oracle(&self) -> String {
        self.oracle.to_ascii_lowercase()
    }

    /// Whether the card prints one of these words. A rule that settles what a
    /// script leaves open asks the sentence, and does not run without one.
    pub(super) fn zones_prints(&self, any: &[&str]) -> bool {
        let oracle = self.zones_oracle();
        any.iter().any(|words| oracle.contains(words))
    }

    /// An `Effect` step that says once more which cards its permission is
    /// about, as the permission itself does.
    pub(super) fn zones_drop_repeated_affected(effect: &mut Params) {
        if effect.peek("Affected") == Some("Card.IsRemembered")
            && effect.peek("AffectedZone") == Some("Exile")
        {
            effect.take("Affected");
            effect.take("AffectedZone");
        }
    }

    /// A permission to cast an exiled card and not to play it: the land on
    /// the back of a card stays where it is.
    pub(super) fn zones_only_casts(&self) -> bool {
        self.zones_prints(&["may cast "]) && !self.zones_prints(&["may play "])
    }

    /// Whether another sentence of the card is one the engine still gets
    /// wrong, so that no rule here may complete the card: a count of "each
    /// other" creature is taken from the source and not from the creature
    /// that grows, and "when you do" after a mana ability is never heard,
    /// because that ability resolves without the stack (CR 605.3b).
    fn zones_waits_for_the_engine(&self) -> bool {
        // The script spells a line break as two characters.
        let oracle = self.zones_oracle().replace("\\n", "\n");
        let grows = oracle.split(['\n', '.']).any(|sentence| {
            sentence.trim_start().starts_with("each ")
                && sentence.contains(" gets +")
                && sentence.contains(" for each other ")
        });
        let answers_mana = oracle.split('\n').any(|line| {
            line.split_once(": add ")
                .is_some_and(|(_, after)| after.contains(". when you do, "))
        });
        grows || answers_mana
    }

    // ----- respellings ------------------------------------------------

    /// A permanent's own ability that names nothing moves that permanent.
    fn zones_source_by_default(&self, api: &str, p: &mut Params, prior_target: bool) -> bool {
        if api != "ChangeZone"
            || self.on_a_spell
            || prior_target
            || !matches!(p.peek("Origin"), Some("Battlefield" | "Graveyard"))
            || SUBJECT_KEYS.iter().any(|key| p.has(key))
            || !(self.zones_prints(&["this creature", "this card", "this permanent"])
                || self.zones_prints(&[&self.script_name.to_ascii_lowercase()]))
        {
            return false;
        }
        set(p, "Defined", "Self");
        true
    }

    /// Words that repeat what the line already says.
    fn zones_redundant_word(&self, api: &str, p: &mut Params) -> bool {
        let before = p.entries.len();
        match api {
            // One target is one card.
            "ChangeZone"
                if p.has("ValidTgts")
                    && !p.has("ChangeType")
                    && !p.has("TargetMax")
                    && p.peek("ChangeNum") == Some("1") =>
            {
                p.take("ChangeNum");
            }
            "ChangeZone"
                if p.has("DefinedPlayer") && p.peek("DefinedPlayer") == p.peek("Chooser") =>
            {
                p.take("Chooser");
            }
            // The number in words, beside the number.
            "ChangeZone" if p.has("ChangeNumDesc") => {
                p.take("ChangeNumDesc");
            }
            // A search for one card says so twice.
            "ChangeZone"
                if p.peek("Origin") == Some("Library")
                    && p.has("ChangeType")
                    && !p.has("ChangeNum")
                    && p.peek("NumCards") == Some("1") =>
            {
                p.take("NumCards");
            }
            // The source is in plain sight and nobody chooses it.
            "ChangeZone"
                if p.peek("Origin") == Some("Battlefield")
                    && p.peek("Defined") == Some("Self")
                    && !p.has("ChangeType") =>
            {
                p.take("Hidden");
            }
            // Nobody chooses what is milled, and a sacrifice is chosen by
            // whoever makes it.
            "Mill" | "Sacrifice"
                if p.peek("Mode") == Some("TgtChoose") && (api == "Mill" || p.has("SacValid")) =>
            {
                p.take("Mode");
            }
            // Where the condition is printed.
            "Mill" if p.has("ConditionCheckSVar") && p.peek("IfDesc") == Some("True") => {
                p.take("IfDesc");
            }
            // A player target is chosen among players.
            "TargetOnly"
                if matches!(p.peek("ValidTgts"), Some("Opponent" | "Player"))
                    && p.peek("Choices") == Some("Player") =>
            {
                p.take("Choices");
            }
            // The prompt of the first pick, beside the filter it describes,
            // and the reveal of cards that all go to exile face up.
            "Dig" if p.has("ChangeValid") => {
                p.take("PrimaryPrompt");
                if p.peek("DestinationZone") == Some("Exile")
                    && p.peek("ChangeNum") == Some("All")
                    && p.peek("ChangeValid") == Some("Card")
                    && !p.has("ExileFaceDown")
                    && p.peek("Reveal") == Some("True")
                    && !self.zones_prints(&["reveal"])
                {
                    p.take("Reveal");
                }
            }
            "Sacrifice"
                if !self.on_a_spell
                    && p.peek("ValidCard") == Some("Card.Self")
                    && !p.has("SacValid")
                    && !p.has("Defined") =>
            {
                p.take("ValidCard");
            }
            _ => {}
        }
        p.entries.len() != before
    }

    /// A look at the top of the library that leaves out whether its pick is
    /// shown and whether it must be made, where the printed sentence says
    /// both.
    fn zones_printed_choice(&self, api: &str, p: &mut Params) -> bool {
        if api != "Dig" || p.has("Reveal") || p.has("Optional") || p.has("ForceRevealToController")
        {
            return false;
        }
        let oracle = self.zones_oracle();
        let looks = oracle.matches("look at the top ").count();
        let reveals = oracle.matches("reveal the top ").count();
        if looks + reveals != 1 {
            return false;
        }
        if reveals == 1 {
            set(p, "Reveal", "True");
            return true;
        }
        // The pick itself, in the sentence that follows the look.
        let offered = oracle
            .split_once("look at the top ")
            .and_then(|(_, after)| after.split_once(". "))
            .is_some_and(|(_, next)| {
                let sentence = next.split(". ").next().unwrap_or_default();
                (sentence.starts_with("you may reveal a") || sentence.starts_with("you may put a"))
                    && sentence.contains(" from among them")
            });
        if offered {
            set(p, "Optional", "True");
        }
        offered
    }

    // ----- what stands around a line ------------------------------------

    /// Takes a condition or a price this reader does not know elsewhere off
    /// a line, and says what it puts around the line's effects.
    fn zones_wrap(&mut self, api: &str, p: &mut Params) -> Option<Wrap> {
        if let Some(condition) = self.zones_opponent_ahead(p) {
            return Some(Wrap::list(
                format!("Effect::IfCondition {{ condition: {condition}, then: &["),
                "], otherwise: &[] }",
            ));
        }
        if let Some(condition) = self.zones_all_exiled_share_a_type(p) {
            return Some(Wrap::list(
                format!("Effect::IfCondition {{ condition: {condition}, then: &["),
                "], otherwise: &[] }",
            ));
        }
        self.zones_unless_sacrificed(p)
            .or_else(|| self.zones_paid_first(p))
            .or_else(|| self.zones_tapped_first(p))
            .or_else(|| self.zones_buried_first(p))
            .or_else(|| self.zones_may_return(api, p))
            .or_else(|| self.zones_enters_with(api, p))
    }

    /// "… to the battlefield tapped and attacking with a finality counter on
    /// it": the counters are the entering permanent's own, whatever puts it
    /// there.
    fn zones_enters_with(&mut self, api: &str, p: &mut Params) -> Option<Wrap> {
        if api != "ChangeZone"
            || p.peek("Destination") != Some("Battlefield")
            || !self.zones_prints(&[
                " counter on it",
                " counters on it",
                " counter on that ",
                " counters on that ",
                " counter on them",
                " counters on them",
                " additional +1/+1 counters",
                " additional +1/+1 counter",
            ])
        {
            return None;
        }
        let (kind, amount) = self.take_with_counters_amount(p).ok()??;
        Some(Wrap {
            captured: Self::wave27c_capture_flag(api, p).is_some() && p.has("SubAbility"),
            ..Wrap::list(
                format!(
                    "Effect::EntersWith {{ filter: &Filter::Any, kind: {kind}, \
                     amount: {amount}, effects: &["
                ),
                "] }",
            )
        })
    }

    /// "You may tap two other untapped creatures you control. If you do, …"
    fn zones_tapped_first(&mut self, p: &mut Params) -> Option<Wrap> {
        self.trigger_mode.as_ref()?;
        let inner = p
            .peek("Cost")?
            .strip_prefix("tapXType<")?
            .strip_suffix('>')?
            .to_string();
        let (count, valid) = inner.split_once('/')?;
        let count: u8 = count.parse().ok().filter(|n| *n > 1)?;
        if !self.zones_prints(&["you may tap "]) || !self.zones_prints(&["if you do, "]) {
            return None;
        }
        // The word "other" is the card's; a script leaves it to the attack.
        let other = self.zones_prints(&[" other untapped "]);
        let valid = match (valid.contains('.'), other) {
            (true, _) => return None,
            (false, true) => format!("{valid}.Other+YouCtrl"),
            (false, false) => format!("{valid}.YouCtrl"),
        };
        let filter = self.filter_expr(&valid)?;
        let name = self.body.filter_static("PRICE", &filter);
        p.take("Cost");
        Some(Wrap {
            single: true,
            whole: true,
            ..Wrap::list(
                format!(
                    "Effect::PlayerMayPayCostThen {{ player: PlayerRel::You, \
                     cost: &CostPart::TapN {{ filter: &{name}, count: {count} }}, effect: "
                ),
                " }",
            )
        })
    }

    /// "You may put an instant or sorcery card from your graveyard on the
    /// bottom of your library. If you do, …", and the same for an exiled card
    /// an opponent owns.
    fn zones_buried_first(&mut self, p: &mut Params) -> Option<Wrap> {
        self.trigger_mode.as_ref()?;
        let cost = p.peek("Cost")?.strip_suffix('>')?;
        let (valid, zone, movement, printed) =
            if let Some(valid) = cost.strip_prefix("PutCardToLibFromGrave<1/-1/") {
                (
                    valid.replace(';', ","),
                    "ChooseZone::Graveyard(PlayerRel::You)",
                    "ChooseMove::BottomOfLibrary",
                    "from your graveyard on the bottom of your library. if you do, ",
                )
            } else if cost
                .strip_prefix("ExiledMoveToGrave<1/")
                .is_some_and(|rest| rest.split('/').next() == Some("Card.OppOwn"))
            {
                (
                    "Card".to_string(),
                    "ChooseZone::Exile(PlayerRel::EachOpponent)",
                    "ChooseMove::Graveyard",
                    "you may put a card an opponent owns from exile into that player's graveyard. \
                     if you do, ",
                )
            } else {
                return None;
            };
        if !self.zones_prints(&[printed]) || !self.zones_prints(&["you may put a"]) {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("PRICE", &filter);
        p.take("Cost");
        Some(Wrap {
            whole: true,
            ..Wrap::list(
                format!(
                    "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: {zone}, \
                     filter: &{name}, min: 0, max: Amount::Fixed(1), movement: {movement}, \
                     then: &["
                ),
                "] }",
            )
        })
    }

    /// "You may return target card … It gains haste.": what follows is about
    /// the returned card alone, so it stands behind the same choice.
    fn zones_may_return(&self, api: &str, p: &mut Params) -> Option<Wrap> {
        if api != "ChangeZone"
            || p.peek("Optional") != Some("True")
            || p.peek("Origin") != Some("Graveyard")
            || p.peek("Destination") != Some("Battlefield")
            || !p.has("ValidTgts")
            || p.entries
                .iter()
                .any(|(key, _)| key.starts_with("Condition"))
            || !self.zones_prints(&["you may return target "])
        {
            return None;
        }
        let mut next = p.peek("SubAbility").map(str::to_string);
        while let Some((api, mut step)) = self.named_step(next.as_deref()) {
            if api != "Cleanup" && step.peek("Defined") != Some("Remembered") {
                return None;
            }
            next = step.take("SubAbility");
        }
        p.take("Optional");
        Some(Wrap {
            whole: true,
            ..Wrap::list("Effect::MayDo { effects: &[".to_string(), "] }")
        })
    }

    /// "If an opponent controls more lands than you" and "if an opponent has
    /// more life than you".
    fn zones_opponent_ahead(&mut self, p: &mut Params) -> Option<String> {
        if p.has("ConditionDefined") || p.has("ConditionZone") || p.has("ConditionCheckSVar") {
            return None;
        }
        if let (Some(who), Some(compare)) =
            (p.peek("ConditionLifeTotal"), p.peek("ConditionLifeAmount"))
        {
            let (operator, amount) = compare.split_at_checked(2)?;
            let amount = self.svars.get(amount)?.trim();
            let left = match (who, operator, amount) {
                ("You", "LT", "PlayerCountOpponents$HighestLifeTotal")
                    if self.zones_prints(&["if an opponent has more life than you"]) =>
                {
                    "PlayerRel::MostLifeOrTied"
                }
                ("TargetedOrController", "GT", "Count$YourLifeTotal")
                    if self.zones_prints(&[
                        "if that player or that planeswalker's controller has more life than you",
                    ]) =>
                {
                    "PlayerRel::TargetPlayerOrController"
                }
                _ => return None,
            };
            p.take("ConditionLifeTotal");
            p.take("ConditionLifeAmount");
            p.take("ConditionDescription");
            return Some(format!(
                "Condition::AmountCompare {{ left: &Amount::LifeTotal({left}), \
                 op: AmountCmp::GreaterThan, right: &Amount::LifeTotal(PlayerRel::You) }}"
            ));
        }
        let (operator, amount) = p.peek("ConditionCompare")?.split_at_checked(2)?;
        let counted = self
            .svars
            .get(amount)?
            .trim()
            .strip_prefix("Count$Valid ")?;
        let present = p.peek("ConditionPresent")?;
        let (yours, theirs) = match operator {
            "LT" => (present, counted),
            "GT" => (counted, present),
            _ => return None,
        };
        let valid = yours.strip_suffix(".YouCtrl")?.to_string();
        if theirs.strip_suffix(".OppCtrl") != Some(valid.as_str())
            || valid.contains([',', '.'])
            || !self.zones_prints(&["if an opponent controls more "])
        {
            return None;
        }
        let filter = self.filter_expr(&valid)?;
        p.take("ConditionPresent");
        p.take("ConditionCompare");
        p.take("ConditionDescription");
        let name = self.body.filter_static("MORE", &filter);
        Some(format!("Condition::OpponentControlsMore(&{name})"))
    }

    /// "Sacrifice this creature unless you sacrifice two lands."
    fn zones_unless_sacrificed(&mut self, p: &mut Params) -> Option<Wrap> {
        let inner = p
            .peek("UnlessCost")?
            .strip_prefix("Sac<")?
            .strip_suffix('>')?
            .to_string();
        let (count, valid) = inner.split_once('/')?;
        let count: u8 = count.parse().ok().filter(|n| *n > 1)?;
        if p.peek("UnlessPayer") != Some("You")
            || p.has("UnlessSwitched")
            || p.has("UnlessResolveSubs")
            || !self.zones_prints(&["unless you sacrifice "])
        {
            return None;
        }
        let valid = valid.split('/').next()?;
        let filter = self.filter_expr(valid)?;
        let name = self.body.filter_static("PRICE", &filter);
        p.take("UnlessCost");
        p.take("UnlessPayer");
        Some(Wrap {
            single: true,
            ..Wrap::list(
                format!(
                    "Effect::PlayerMaySacrificeNOr {{ player: PlayerRel::You, filter: &{name}, \
                     count: {count}, effect: "
                ),
                " }",
            )
        })
    }

    /// "You may discard two cards. If you do, …": a price in cards that is
    /// not one object the player names. What a player cannot do they cannot
    /// choose to do (CR 608.2d), so nobody is asked who has too few.
    fn zones_paid_first(&self, p: &mut Params) -> Option<Wrap> {
        self.trigger_mode.as_ref()?;
        let cost = p.peek("Cost")?.to_string();
        let count = |kind: &str, of: &str| -> Option<u8> {
            cost.strip_prefix(kind)?
                .strip_suffix(of)?
                .parse()
                .ok()
                .filter(|n| *n > 0)
        };
        let (held, pay, words) = if let Some(n) = count("Discard<", "/Card>").filter(|n| *n > 1) {
            (
                format!("Amount::HandSize(PlayerRel::You), {n}"),
                format!("Effect::DiscardForPlayers {{ who: PlayerRel::You, count: {n} }}"),
                "you may discard ",
            )
        } else {
            let n = count("Mill<", ">")?;
            (
                format!("Amount::LibrarySize(PlayerRel::You), {n}"),
                format!("Effect::Mill {{ amount: Amount::Fixed({n}), target: PlayerRel::You }}"),
                "you may mill ",
            )
        };
        if !self.zones_prints(&[words]) || !self.zones_prints(&["if you do, "]) {
            return None;
        }
        p.take("Cost");
        Some(Wrap {
            whole: true,
            ..Wrap::list(
                format!(
                    "Effect::IfCondition {{ condition: Condition::AmountAtLeast({held}), \
                     then: &[Effect::MayDo {{ effects: &[{pay}, "
                ),
                "] }], otherwise: &[] }",
            )
        })
    }

    /// "Return this card and target land card from your graveyard to the
    /// battlefield", "shuffle it and target creature into their owners'
    /// libraries": both cards move in one event.
    fn zones_source_and_target(&self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        let target = line.target.filter(|_| line.targets_here)?;
        if self.on_a_spell
            || p.take("ThisDefinedAndTgts")? != "Self"
            || p.has("GainControl")
            || p.has("WithCountersType")
            || p.has("Transformed")
        {
            return None;
        }
        match (p.take("Origin")?.as_str(), p.take("Destination")?.as_str()) {
            ("Graveyard", "Battlefield") => {
                let tapped = p.take("Tapped").as_deref() == Some("True");
                Some(vec![Self::format_move_and_modify(
                    &format!("MoveSubject::SourceAndTargets({target})"),
                    Some("ZoneRef::Graveyard"),
                    false,
                    false,
                    tapped,
                    None,
                    None,
                    &[],
                    "Duration::Indefinitely",
                )])
            }
            ("Battlefield", "Library") if p.take("Shuffle").as_deref() == Some("True") => {
                // A card shuffled in has no place of its own.
                p.take("LibraryPosition");
                Some(vec![
                    "Effect::ShuffleSourceAndTargetsIntoOwnersLibraries".to_string(),
                ])
            }
            _ => None,
        }
    }

    /// The bookkeeping a script ends with stops with the resolution, so the
    /// last step of a chain that only forgets says nothing.
    pub(super) fn zones_ends(&self, sub: &mut Option<String>) {
        while let Some((api, mut last)) = self.named_step(sub.as_deref()) {
            let next = last.take("SubAbility");
            if api != "Cleanup"
                || last
                    .entries
                    .iter()
                    .any(|(key, value)| !key.starts_with("Clear") || value != "True")
            {
                break;
            }
            *sub = next;
        }
    }

    /// Reads a step that stands apart from the chain, aiming where the chain
    /// does.
    fn zones_apart(&mut self, spec: &str, chain: &Chain) -> Option<Vec<String>> {
        let mut apart = chain.clone();
        apart.effects.clear();
        self.chain(spec, &mut apart)?;
        (apart.target == chain.target).then_some(apart.effects)
    }

    /// "Pirate creature card" where the script asks for a Pirate only, which
    /// a card with changeling that is no creature is as well.
    fn zones_says_creature_card(&self, p: &mut Params) {
        if p.peek("Origin") == Some("Battlefield") {
            return;
        }
        for key in ["ValidTgts", "ChangeType", "ChangeValid"] {
            let Some(valid) = p.peek(key).map(str::to_string) else {
                continue;
            };
            let (base, rest) = valid.split_once('.').unwrap_or((&valid, ""));
            if base.is_empty()
                || matches!(base, "Creature" | "Card" | "Permanent")
                || rest.split('+').any(|part| part == "Creature")
                || valid.contains(',')
                || !base.chars().all(char::is_alphabetic)
                || !self.zones_prints(&[&format!("{} creature card", base.to_ascii_lowercase())])
            {
                continue;
            }
            let also = if rest.is_empty() {
                String::new()
            } else {
                format!("+{rest}")
            };
            set(p, key, &format!("Creature.{base}{also}"));
        }
    }

    // ----- effects ----------------------------------------------------

    /// Reads one line with the rules below and hands the rest of the chain
    /// back to the reader.
    fn zones_line(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(spec)?;
        p.drop_prose();
        self.zones_says_creature_card(&mut p);
        if let Some(wrap) = self.zones_wrap(&api, &mut p) {
            return self.zones_wrapped(&api, p, &wrap, chain);
        }
        let before = self.mark(chain);
        if self.zones_whole_forms(&api, p.clone(), chain).is_some() {
            return Some(());
        }
        self.put_back(&before, chain);
        let targets_here = p.has("ValidTgts");
        if targets_here {
            if chain.target.is_some() || self.line_is_gated_on_kicking(&p) {
                return None;
            }
            p.claim_label("ValidTgtsDesc", "ValidTgts");
            let valid = p.take("ValidTgts")?;
            // The card is picked at random, and the player is the target.
            let origin = (p.has("AtRandom") && matches!(valid.as_str(), "Opponent" | "Player"))
                .then(|| p.take("Origin"))
                .flatten();
            self.chain_target(&api, &mut p, &valid, chain, None)?;
            if let Some(origin) = origin {
                set(&mut p, "Origin", &origin);
            }
        }
        let target = chain.target.clone();
        let one_target = Self::zones_aims_at_one(chain);
        let mut sub = p.take("SubAbility");
        let line = Line {
            target: target.as_deref(),
            targets_here,
            one_target,
        };
        if let Some(effects) = self.lane_mixed2_moved(&api, &p, &mut sub, chain) {
            chain.effects.extend(effects);
            return self.chain_sub_ability(sub, chain);
        }
        if let Some(effects) = self.zones_remembering(&api, &p, &mut sub, line, chain) {
            chain.effects.extend(effects);
            return self.chain_sub_ability(sub, chain);
        }
        let effects = match api.as_str() {
            "ChangeZone" => self.zones_change_zone(&mut p, &mut sub, line, chain)?,
            "ChoosePlayer" => self.zones_choose_opponent(&mut p, sub.as_deref())?,
            "PeekAndReveal" => self.zones_look_and_put(&mut p, &mut sub, line)?,
            "Mill" if p.has("Imprint") => self.zones_mill_and_take(&mut p, &mut sub, chain)?,
            "Mill" => self.zones_owner_mills(&mut p, line)?,
            "ChangeZoneAll" if p.peek("Origin") == Some("Battlefield") => {
                self.zones_exile_all_for_now(&mut p, &mut sub, line)?
            }
            "ChangeZoneAll" => self.zones_hand_to_bottom_and_draw(&mut p, &mut sub)?,
            "Counter" => self.zones_countered_then(&mut p, &mut sub, line)?,
            "DigMultiple" => self.zones_reveal_one_of_each(&mut p, line)?,
            "Dig" if p.has("SkipReorder") && p.has("RememberChanged") => {
                self.zones_reveal_a_land_and_another(&mut p, &mut sub, line)?
            }
            "Dig" if p.has("Imprint") => self.zones_dig_for_life(&mut p, &mut sub, line)?,
            "Dig" => self.zones_dig(&mut p, line)?,
            "Discard" if p.peek("Mode") == Some("Hand") => {
                self.zones_each_may_discard_and_draw(&mut p, &mut sub)?
            }
            "Discard" => self.zones_discard(&mut p, line)?,
            "Sacrifice" => self.zones_sacrifice(&mut p, line)?,
            "RevealHand" if p.has("RememberRevealed") || p.has("ImprintRevealed") => {
                self.zones_reveal_then_choose(&mut p, &mut sub, line, chain)?
            }
            "RevealHand" => self.zones_look_at_hand(&mut p, line)?,
            "RearrangeTopOfLibrary" if !line.targets_here => self.zones_rearrange(&mut p)?,
            "RepeatEach" => self.zones_repeat_each(&mut p)?,
            "Play" => self.zones_offer_with_detour(&mut p, line)?,
            "Scry" => self.zones_players_may_scry(&mut p, line)?,
            "PutCounter" => self.zones_counters_in_exile(&mut p)?,
            "Effect" => self.zones_must_attack(&mut p, line)?,
            "AlterAttribute" if p.peek("Attributes") == Some("Plotted") => {
                self.zones_becomes_plotted(&mut p)?
            }
            "Pump" | "PumpAll" if p.peek("KW") == Some("Suspend") => {
                self.zones_gains_suspend(&mut p)?
            }
            _ => return None,
        };
        let effects = self.wrap_line_condition(&api, &mut p, &mut sub, line.aimed(), effects)?;
        if !p.exhausted() {
            return None;
        }
        chain.effects.extend(effects);
        self.chain_sub_ability(sub, chain)
    }

    /// Reads a line whose words around it are taken off, and puts them back
    /// around what was read.
    fn zones_wrapped(
        &mut self,
        api: &str,
        mut p: Params,
        wrap: &Wrap,
        chain: &mut Chain,
    ) -> Option<()> {
        let start = chain.effects.len();
        if wrap.captured {
            self.chain(&spec_of(api, &p), chain)?;
            let read = chain.effects.split_off(start);
            chain.effects.extend(wrap.around_first(&read)?);
            return Some(());
        }
        // What the player pays for is everything that follows; a condition
        // and a price to stop it govern this line alone.
        let sub = if wrap.whole {
            None
        } else {
            p.take("SubAbility")
        };
        self.chain(&spec_of(api, &p), chain)?;
        let inner = chain.effects.split_off(start);
        if inner.is_empty() {
            return None;
        }
        chain.effects.extend(wrap.around(&inner));
        self.chain_sub_ability(sub, chain)
    }

    /// The forms that read their line and what follows it in one go. What
    /// none of them reads is left as it was for the rules after them.
    fn zones_whole_forms(&mut self, api: &str, mut p: Params, chain: &mut Chain) -> Option<()> {
        if p.peek("TargetsAtRandom") == Some("True") {
            return self.zones_at_random(api, &mut p, chain);
        }
        if api == "PeekAndReveal" && p.has("RememberPeeked") {
            return self.zones_look_put_and_turn(p, chain);
        }
        if api == "ChangeZone" && p.has("DifferentNames") {
            return self.zones_two_from_outside(p, chain);
        }
        if matches!(api, "ChangeZone" | "Counter" | "NameCard") && p.has("SubAbility") {
            let before = self.mark(chain);
            if self.zones_by_name(api, p.clone(), chain).is_some() {
                return Some(());
            }
            self.put_back(&before, chain);
        }
        if api == "TargetOnly" {
            return self.zones_hears_of_the_fight(p, chain);
        }
        if api == "Assimilate" {
            return self.zones_assimilate(p, chain);
        }
        if matches!(api, "ChooseCard" | "DigUntil")
            && self
                .named_step(p.peek("SubAbility"))
                .is_some_and(|(next, _)| next == "Assimilate")
        {
            return if api == "ChooseCard" {
                self.zones_assimilate_exiled(p, chain)
            } else {
                self.zones_assimilate_the_first(p, chain)
            };
        }
        if api == "Effect" && self.zones_is_play_remembered(&p) {
            return self.zones_play_remembered_line(&mut p, chain);
        }
        if api == "ChangeZone" && p.peek("Imprint") == Some("True") {
            return self.zones_exile_and_let_play(&mut p, chain);
        }
        if api == "DelayedTrigger" && self.zones_is_later(&p) {
            return self.zones_later(&mut p, chain);
        }
        if api == "ChangeZone" && p.has("LibraryPosition") && !p.has("ValidTgts") {
            let mut place = p.clone();
            let sub = place.take("SubAbility");
            if let Some(effects) = self.zones_into_library(&mut place) {
                chain.effects.extend(effects);
                return self.chain_sub_ability(sub, chain);
            }
        }
        if api == "ChangeZone" && p.peek("DefinedPlayer") == Some("Opponent") {
            let mut each = p.clone();
            let sub = each.take("SubAbility");
            if let Some(effects) = self.zones_one_from_each_graveyard(&mut each) {
                chain.effects.extend(effects);
                return self.chain_sub_ability(sub, chain);
            }
        }
        if self.zones_prints(&["exiled with "]) {
            let mut linked = p.clone();
            let sub = linked.take("SubAbility");
            let ways = (linked.take("Origin"), linked.take("Destination"));
            let effects = match (api, ways.0.as_deref(), ways.1.as_deref()) {
                ("ChangeZone", Some("Graveyard"), Some("Exile")) => {
                    self.zones_exiles_from_graveyards(&mut linked)
                }
                ("ChangeZoneAll", Some("Exile"), Some("Battlefield")) => {
                    self.zones_returns_what_it_exiled(&mut linked)
                }
                _ => None,
            };
            if let Some(effects) = effects {
                chain.effects.extend(effects);
                return self.chain_sub_ability(sub, chain);
            }
        }
        if api == "Effect" && self.zones_is_detour(&p) {
            return self.zones_detour(&mut p, chain);
        }
        if api == "Effect" && p.has("ReplacementEffects") {
            return self.zones_return_with_more(&mut p, chain);
        }
        if api == "Effect" && p.peek("RememberObjects") == Some("Targeted & Self") {
            return self.zones_until_it_is_cast(p, chain);
        }
        let count = self.zones_time_counters_apart(api, &mut p)?;
        let start = chain.effects.len();
        self.time_counters = Some(count);
        let read = self.chain(&spec_of(api, &p), chain);
        self.time_counters = None;
        let given = chain.effects[start.min(chain.effects.len())..]
            .iter()
            .any(|effect| effect.contains("Effect::CountersInExile"));
        read.filter(|()| given)
    }

    /// "Target creature chosen at random": the line is read as if its
    /// controller chose, and the chain keeps that nobody does.
    fn zones_at_random(&mut self, api: &str, p: &mut Params, chain: &mut Chain) -> Option<()> {
        p.take("TargetsAtRandom");
        if chain.target.is_some()
            || !p.has("ValidTgts")
            || !self.zones_prints(&["chosen at random"])
        {
            return None;
        }
        self.chain(&spec_of(api, p), chain)?;
        if !Self::zones_aims_at_one(chain) || chain.target_up_to.is_some() {
            return None;
        }
        chain.target_constraint = Some(AT_RANDOM);
        Some(())
    }

    /// Whether every target the script leaves to chance is left to chance in
    /// what was read, so that no reader of a requirement can lose the word.
    pub(super) fn zones_random_targets_kept(&self, rules: &[(char, String)]) -> bool {
        let printed = self
            .svars
            .values()
            .chain(rules.iter().map(|(_, line)| line))
            .filter(|line| line.contains("TargetsAtRandom$ True"))
            .count();
        let read: usize = self
            .body
            .abilities
            .iter()
            .chain([&self.body.statics])
            .map(|text| text.matches(".chosen_at_random()").count())
            .sum();
        read >= printed
    }

    fn zones_play_remembered_line(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        let played = self.zones_play_remembered(p)?;
        let sub = p.take("SubAbility");
        if !p.exhausted() {
            return None;
        }
        chain.effects.extend(played);
        self.chain_sub_ability(sub, chain)
    }

    fn zones_change_zone(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        // Who the script expects to be hurt, the noun beside the filter and
        // the prompt say nothing the rules below do not ask the sentence.
        p.take("IsCurse");
        p.take("SelectPrompt");
        p.claim_label("ChangeTypeDesc", "ChangeType");
        if !p.has("Origin") {
            return self.zones_source_and_graveyard_to_library(p, line);
        }
        if p.has("ThisDefinedAndTgts") {
            return self.zones_source_and_target(p, line);
        }
        let origin = p.take("Origin")?;
        let destination = p.take("Destination")?;
        match (origin.as_str(), destination.as_str()) {
            ("Sideboard", "Hand") => self.zones_from_outside(p),
            ("Graveyard", "Library") if p.peek("Defined") == Some("Self") => {
                self.zones_self_to_library(p, line)
            }
            ("Hand,Graveyard" | "Graveyard,Hand", _) => {
                self.zones_from_either(p, &destination, &[], line)
            }
            ("Exile" | "Graveyard,Exile", "Battlefield")
                if !self.on_a_spell
                    && line.target.is_none()
                    && self.zones_prints(&[
                        "from exile to the battlefield",
                        "from exile onto the battlefield",
                    ]) =>
            {
                Self::zones_self_from_exile(p, &origin)
            }
            ("Hand" | "Graveyard", "Battlefield") if p.has("DefinedPlayer") => {
                self.zones_each_player_puts(p, &origin)
            }
            ("Hand", "Battlefield") => self.zones_one_of_each_from_hand(p, line),
            ("Hand", "Library") if p.has("RememberChanged") => {
                self.zones_any_to_bottom_and_draw(p, sub, line)
            }
            ("Hand", "Library") => self.zones_hand_to_library(p, line),
            ("Hand", "Exile") if p.has("Duration") => self.zones_hold_from_hand(p, line),
            ("Hand", "Exile") if line.target.is_none() => self.zones_own_hand_to_exile(p),
            ("Hand", "Exile") => self.zones_hand_to_exile(p, line),
            ("Library", _) if p.peek("ChangeType").is_some_and(|c| c.starts_with("EACH ")) => {
                self.zones_search_each(p, &destination)
            }
            ("Library", "Battlefield") if p.has("OriginAlternative") => {
                self.zones_search_hand_too(p, line)
            }
            ("Library", "Library") => self.zones_search_to_top(p, line),
            ("Library", "Hand" | "Battlefield")
                if matches!(
                    p.peek("DefinedPlayer"),
                    Some("Player" | "Player.Other" | "Opponent")
                ) =>
            {
                self.zones_players_may_search(p, sub, &destination, line)
            }
            ("Library", "Exile") => self.zones_search_another_library(p, line),
            ("Library", "Battlefield")
                if p.peek("NoShuffle") == Some("True")
                    && self.zones_prints(&[super::lane_zones_later::ALL_SHUFFLE_LAST]) =>
            {
                self.zones_first_search(p, line)
            }
            ("Library", "Battlefield") if p.peek("NoShuffle") == Some("True") => {
                self.zones_search_for_its_place(p, sub, line)
            }
            ("Graveyard", "Exile") if p.has("Defined") => self.zones_exile_the_dead(p),
            ("Graveyard", "Battlefield") if p.has("ConditionManaNotSpent") => {
                self.zones_return_by_color(p, sub, line)
            }
            ("Graveyard", "Battlefield") if p.has("AtRandom") => {
                self.zones_random_graveyard_card(p, line)
            }
            ("Graveyard", "Hand") if p.has("Chooser") && p.peek("Chooser") != Some("You") => {
                self.zones_graveyard_card_of_another(p, line)
            }
            ("Graveyard", _) => self.zones_graveyard_choice(p, &destination, line),
            ("Battlefield", "Hand") if p.has("RememberChanged") => {
                self.zones_bounce_or_sacrifice(p, sub, line)
            }
            ("Battlefield", "Hand") if p.peek("Chooser") == Some("TriggeredTarget") => {
                self.zones_player_bounces_own(p, line)
            }
            ("Battlefield", "Hand") => self.zones_bounce_chosen(p, line),
            ("Exile", _) => self.zones_linked_exile_choice(p, &destination, line),
            ("Battlefield", "Exile") if self.zones_asks_before_return(sub.as_deref()) => {
                self.zones_blink_if(p, sub, line, chain)
            }
            ("Battlefield", "Exile")
                if p.has("RememberLKI")
                    || (p.has("RememberTargets") && !p.has("ForgetOtherTargets")) =>
            {
                self.zones_blink_then(p, sub, line)
            }
            ("Battlefield", "Exile") => self.zones_exile_until_end_step(p, sub, line),
            _ => None,
        }
    }

    /// "Put this card from your graveyard on top of your library."
    fn zones_self_to_library(&self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if self.on_a_spell || line.target.is_some() || p.has("Shuffle") {
            return None;
        }
        p.take("Defined");
        matches!(p.take("LibraryPosition").as_deref(), None | Some("0"))
            .then(|| vec!["Effect::PutSourceOnTopOfLibrary".to_string()])
    }

    /// Each named player chooses in turn order, then every chosen card enters
    /// at once under its owner's control (CR 101.4).
    fn zones_each_player_puts(&mut self, p: &mut Params, origin: &str) -> Option<Vec<String>> {
        let (players, may) = match p.take("DefinedPlayer")?.as_str() {
            "Player" => ("PlayerRel::EachPlayer", "each player may "),
            "Player.Other" => ("PlayerRel::EachOtherPlayer", "each other player may "),
            "Player.Opponent" | "Opponent" => ("PlayerRel::EachOpponent", "each opponent may "),
            "CardOwner" => ("PlayerRel::OwnerOfSource", "that player may "),
            _ => return None,
        };
        let from_hand = origin == "Hand";
        if !from_hand && p.take("Hidden").as_deref() != Some("True") {
            return None;
        }
        let mandatory = p.take("Mandatory").as_deref() == Some("True");
        let optional = match p.take("Optional").as_deref() {
            None => false,
            Some("True") if !mandatory => true,
            Some(_) => return None,
        };
        let printed_may = self.zones_oracle().contains(may);
        // The word decides, and a script that contradicts it is not read.
        if mandatory == printed_may || (optional && !printed_may) {
            return None;
        }
        let tapped = match p.take("Tapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let count = if p.peek("ChangeNum") == Some("Any") && printed_may {
            p.take("ChangeNum");
            u8::MAX
        } else {
            u8::try_from(self.plain_num(p.take("ChangeNum").as_deref().unwrap_or("1"))?)
                .ok()
                .filter(|n| *n > 0)?
        };
        let valid = p.take("ChangeType")?;
        if !Self::is_permanent_card_filter(&valid) {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("PUT", &filter);
        let min = if printed_may { 0 } else { count };
        let (zone, all, from) = if from_hand {
            (
                "ChooseZone::Hand(PlayerRel::EventPlayer)",
                "ZoneSel::HandOf(PlayerRel::EachPlayer)",
                "ZoneRef::Hand",
            )
        } else {
            (
                "ChooseZone::Graveyard(PlayerRel::EventPlayer)",
                "ZoneSel::GraveyardAll",
                "ZoneRef::Graveyard",
            )
        };
        let enter = Self::format_move_and_modify(
            &format!("MoveSubject::AllInZone {{ zone: {all}, filter: &Filter::IsRemembered }}"),
            Some(from),
            false,
            true,
            tapped,
            None,
            None,
            &[],
            "Duration::Indefinitely",
        );
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::ForEachPlayer {{ players: {players}, \
             effects: &[Effect::ChooseCard {{ chooser: PlayerRel::EventPlayer, zone: {zone}, \
             filter: &{name}, min: {min}, max: Amount::Fixed({count}), movement: ChooseMove::None, \
             then: &[] }}] }}], then: &[{enter}] }}"
        )])
    }

    /// "Each opponent may put any number of creature cards from their hand onto
    /// the battlefield."
    fn zones_each_player_puts_any_number(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let players = p.take("RepeatPlayers")?;
        let (api, mut put) = self.named_step(p.take("RepeatSubAbility").as_deref())?;
        if api != "ChangeZone"
            || put.take("Origin")? != "Hand"
            || put.take("Destination")? != "Battlefield"
            || put.take("DefinedPlayer")? != "Remembered"
            || !self.zones_oracle().contains(" may put any number of ")
        {
            return None;
        }
        // As many as that player holds of what may be put is any number.
        let counted = self.svars.get(put.take("ChangeNum")?.trim())?.trim();
        let valid = put.peek("ChangeType")?;
        let held: Vec<String> = valid
            .split(',')
            .map(|alt| format!("{}.RememberedPlayerCtrl", alt.trim()))
            .collect();
        if counted.strip_prefix("Count$ValidHand ")? != held.join(",") {
            return None;
        }
        set(&mut put, "DefinedPlayer", &players);
        set(&mut put, "ChangeNum", "Any");
        let effects = self.zones_each_player_puts(&mut put, "Hand")?;
        put.exhausted().then_some(effects)
    }

    /// "Each other player may search their library for a land card and put
    /// that card onto the battlefield. Then each player who searched their
    /// library this way shuffles.", and "each player may search their library
    /// for up to X creature cards". Everybody decides first; the searches
    /// follow in turn order and all cards found move at once (CR 101.4).
    fn zones_players_may_search(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        destination: &str,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        let (players, printed) = match p.take("DefinedPlayer")?.as_str() {
            "Player.Other" => ("EachOtherPlayer", "each other player"),
            "Player" => ("EachPlayer", "each player"),
            "Opponent" => ("EachOpponent", "each opponent"),
            _ => return None,
        };
        // Who searches is counted for one more search, and all shuffle then.
        let counted = p.take("RememberSearcher").as_deref() == Some("True");
        if line.targets_here
            || p.take("Hidden").is_some_and(|hidden| hidden != "True")
            || p.take("Optional").as_deref() != Some("True")
            || !counted && p.take("ShuffleNonMandatory").as_deref() != Some("True")
        {
            return None;
        }
        let amount = p.take("ChangeNum").unwrap_or_else(|| "1".to_string());
        let (count, many) = if amount == "1" {
            ("Amount::Fixed(1)".to_string(), "")
        } else {
            (self.amount_or_count_ext(&amount)?, "up to ")
        };
        if !self.zones_prints(&[&format!("{printed} may search their library for {many}")])
            || (many.is_empty()
                && self.zones_prints(&[&format!("{printed} may search their library for up to ")]))
            || (p.take("Reveal").is_some() && !self.zones_prints(&[", reveal "]))
        {
            return None;
        }
        let find = match (destination, p.take("Tapped").as_deref()) {
            ("Battlefield", None) => "Find::BATTLEFIELD",
            ("Battlefield", Some("True")) => "Find::BATTLEFIELD_TAPPED",
            ("Hand", None) => "Find::HAND",
            _ => return None,
        };
        let kind = p.take("ChangeType")?;
        let filter = self.filter_expr_in_zone(&kind, true)?;
        // "Up to two cards" of any kind may be fewer, "a card" may not.
        if filter == "Filter::Any" && !many.is_empty() {
            return None;
        }
        let name = self.body.filter_static("SEARCH", &filter);
        let mut then = format!(
            "Effect::PlayersSearch {{ players: PlayerRel::RememberedPlayer, \
             filter: &{name}, count: {count}, find: &{find}, \
             shuffle: SearchShuffle::Searched }}"
        );
        if counted {
            let again = self.zones_search_again(sub, &kind, destination)?;
            then = format!(
                "{then}, Effect::IfCondition {{ condition: Condition::AmountAtLeast({again}, 1), \
                 then: &[Effect::PlayersSearch {{ players: PlayerRel::You, filter: &{name}, \
                 count: {again}, find: &{find}, shuffle: SearchShuffle::Searched }}], \
                 otherwise: &[Effect::ShuffleLibrary {{ who: PlayerRel::You }}] }}"
            );
        }
        Some(vec![captured(&asks(players, "Search"), &then)])
    }

    /// "Look at target player's hand and choose two cards from it. Put them
    /// on top of that player's library in any order." The cards go in the
    /// order they are chosen. Where the player chooses, it is their own hand.
    fn zones_hand_to_library(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if !line.targets_one_player()
            || !matches!(p.take("LibraryPosition").as_deref(), None | Some("0"))
            || p.has("Shuffle")
        {
            return None;
        }
        let count = u8::try_from(self.plain_num(p.take("ChangeNum").as_deref().unwrap_or("1"))?)
            .ok()
            .filter(|n| *n > 0)?;
        let mandatory = p.take("Mandatory").as_deref() == Some("True");
        let owner_chooses = match p.take("Chooser").as_deref() {
            None | Some("You") if self.zones_prints(&["look at target "]) => false,
            Some("Targeted") if self.zones_prints(&["on top of their library"]) => true,
            _ => return None,
        };
        let valid = p.take("ChangeType")?;
        if owner_chooses {
            return (valid == "Card" && !self.zones_oracle().contains("may put")).then(|| {
                vec![format!(
                    "Effect::PutFromHandOnTopFor {{ player: PlayerRel::Chosen, count: {count} }}"
                )]
            });
        }
        if !mandatory || valid != "Card" {
            return None;
        }
        Some(vec![
            "Effect::LookAtChosenHand".to_string(),
            format!(
                "Effect::ChooseCard {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::Chosen), filter: &Filter::Any, min: {count}, \
                 max: Amount::Fixed({count}), movement: ChooseMove::TopOfLibrary, then: &[] }}"
            ),
        ])
    }

    /// "You choose a nonland card from it. Exile that card.", after the
    /// targeted player revealed their hand.
    fn zones_hand_to_exile(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if line.targets_here
            || !line.one_target
            || !matches!(
                line.target,
                Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
            )
            || p.take("DefinedPlayer").as_deref() != Some("Targeted")
            || p.take("Chooser").as_deref() != Some("You")
            || p.take("Hidden").as_deref() != Some("True")
            || p.take("Mandatory").as_deref() != Some("True")
            || !self.zones_prints(&["exile that card", "exile it"])
        {
            return None;
        }
        let count = u8::try_from(self.plain_num(p.take("ChangeNum").as_deref().unwrap_or("1"))?)
            .ok()
            .filter(|n| *n > 0)?;
        let filter = self.filter_expr_in_zone(&p.take("ChangeType")?, true)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        Some(vec![format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::Hand(PlayerRel::Chosen), \
             filter: &{name}, min: {count}, max: Amount::Fixed({count}), \
             movement: ChooseMove::Exile, then: &[] }}"
        )])
    }

    /// "Search your library for a white card, a blue card, …": one card for
    /// each quality, all found in one search.
    fn zones_search_each(&mut self, p: &mut Params, destination: &str) -> Option<Vec<String>> {
        let find = match destination {
            "Hand" => "Find::HAND",
            "Graveyard" => "Find::GRAVEYARD",
            "Battlefield" => "Find::BATTLEFIELD",
            _ => return None,
        };
        if !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !matches!(p.take("DefinedPlayer").as_deref(), None | Some("You"))
            || !self.zones_prints(&["search your library for "])
        {
            return None;
        }
        let list = p.take("ChangeType")?;
        let mut filters = Vec::new();
        for part in list.strip_prefix("EACH ")?.split(" & ") {
            let filter = self.filter_expr_in_zone(part.trim(), true)?;
            // Without a quality the card must be found (CR 701.23d).
            if filter == "Filter::Any" {
                return None;
            }
            filters.push(format!("&{}", self.body.filter_static("SEARCH", &filter)));
        }
        if filters.len() < 2 {
            return None;
        }
        Some(vec![format!(
            "Effect::SearchLibraryEach {{ filters: &[{}], find: &{find}, optional: false }}",
            filters.join(", ")
        )])
    }

    /// "…, then shuffle and put those cards on top in any order."
    fn zones_search_to_top(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if line.targets_here
            || !matches!(p.take("LibraryPosition").as_deref(), None | Some("0"))
            || p.take("Reorder").as_deref() != Some("True")
            || p.has("Shuffle")
            || p.has("DefinedPlayer")
            || p.has("Chooser")
            || !self.zones_prints(&["cards on top", "them on top"])
        {
            return None;
        }
        let mandatory = p.take("Mandatory").as_deref() == Some("True");
        let valid = p.take("ChangeType")?;
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let unqualified = filter == "Filter::Any";
        let raw = p.take("ChangeNum")?;
        // As many as there are is any number.
        let all = self
            .svars
            .get(raw.trim())
            .is_some_and(|def| def.trim() == format!("Count$ValidLibrary {valid}+YouOwn"));
        let count = if all {
            "Amount::Fixed(255)".to_string()
        } else {
            self.amount_or_count_ext(&raw)?
        };
        if unqualified && (all || !mandatory) {
            return None;
        }
        let name = self.body.filter_static("SEARCH", &filter);
        Some(vec![format!(
            "Effect::SearchLibraryFor {{ library: PlayerRel::You, receiver: PlayerRel::You, \
             count: {count}, filter: &{name}, find: &Find::TOP_OF_LIBRARY, optional: {} }}",
            !unqualified
        )])
    }

    /// "Search target player's library for up to fifteen cards, exile them,
    /// then that player shuffles."
    fn zones_search_another_library(
        &mut self,
        p: &mut Params,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if !line.targets_one_player()
            || !matches!(p.take("Chooser").as_deref(), None | Some("You"))
            || !matches!(p.take("Shuffle").as_deref(), None | Some("True"))
            || p.has("Mandatory")
            || p.has("Optional")
        {
            return None;
        }
        let filter = self.filter_expr_in_zone(&p.take("ChangeType")?, true)?;
        // Any card at all must be found unless the card says "up to".
        if filter == "Filter::Any"
            && !self.zones_prints(&[
                "search target player's library for up to ",
                "search target opponent's library for up to ",
            ])
        {
            return None;
        }
        let raw = p.take("ChangeNum")?;
        let name = self.body.filter_static("SEARCH", &filter);
        let search = |count: &str| {
            format!(
                "Effect::SearchLibraryFor {{ library: PlayerRel::Chosen, receiver: PlayerRel::You, \
                 count: {count}, filter: &{name}, find: &Find::EXILE, optional: true }}"
            )
        };
        if let Some((kicked, unkicked)) = self.kicked_pair(&raw) {
            return (kicked > 0 && unkicked > 0).then(|| {
                vec![format!(
                    "Effect::IfKicked {{ then: &[{}], otherwise: &[{}] }}",
                    search(&format!("Amount::Fixed({kicked})")),
                    search(&format!("Amount::Fixed({unkicked})"))
                )]
            });
        }
        let count = self.amount_or_count_ext(&raw)?;
        Some(vec![search(&count)])
    }

    /// A card picked from a graveyard without targeting it, where the printed
    /// sentence says whose graveyard and whether the pick may be declined.
    fn zones_graveyard_choice(
        &mut self,
        p: &mut Params,
        destination: &str,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if line.targets_here || p.take("Hidden").as_deref() != Some("True") {
            return None;
        }
        let oracle = self.zones_oracle();
        let mandatory = p.take("Mandatory").as_deref() == Some("True");
        let count = u8::try_from(self.plain_num(p.take("ChangeNum").as_deref().unwrap_or("1"))?)
            .ok()
            .filter(|n| *n > 0)?;
        let each = match (
            p.take("DefinedPlayer").as_deref(),
            p.take("Chooser").as_deref(),
        ) {
            (Some("Player"), Some("You")) => true,
            (None | Some("You"), None | Some("You")) => false,
            _ => return None,
        };
        let shuffles = destination == "Library" && p.take("Shuffle").as_deref() == Some("True");
        let raw = p.take("ChangeType").unwrap_or_else(|| "Card".to_string());
        if let Some(list) = raw.strip_prefix("EACH ") {
            if each || mandatory || destination != "Hand" || count != 1 {
                return None;
            }
            return self.zones_graveyard_choice_of_each(list);
        }
        let targeted = raw
            .strip_suffix(".OwnedBy TargetedPlayer")
            .filter(|_| !each && line.one_player())
            .map(str::to_string);
        let (owner, valid) = if let Some(valid) = targeted {
            ("PlayerRel::Chosen", valid)
        } else if each {
            ("PlayerRel::EventPlayer", raw)
        } else {
            (
                "PlayerRel::You",
                Self::strip_your_graveyard_owner(&raw)?.clone(),
            )
        };
        let movement = match destination {
            "Library" if shuffles => "ChooseMove::TopOfLibrary",
            // They go in the order they are chosen.
            "Library"
                if !each
                    && mandatory
                    && matches!(p.take("LibraryPosition").as_deref(), None | Some("0"))
                    && p.take("Reorder").as_deref() == Some("True")
                    && oracle.contains("on top of your library in any order") =>
            {
                "ChooseMove::TopOfLibrary"
            }
            "Exile" if each && !self.on_a_spell && self.zones_card_links_exile() => {
                "ChooseMove::ExileLinked"
            }
            "Exile" if each && !self.zones_card_links_exile() => "ChooseMove::Exile",
            "Battlefield"
                if owner == "PlayerRel::Chosen"
                    && p.take("GainControl").as_deref() == Some("True") =>
            {
                "ChooseMove::Battlefield { tapped: false }"
            }
            _ => return None,
        };
        let min = if mandatory {
            count
        } else if oracle.contains("up to ") || oracle.contains("you may ") {
            0
        } else {
            return None;
        };
        if valid.contains("TopGraveyard") {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        let mut body = vec![format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::Graveyard({owner}), \
             filter: &{name}, min: {min}, max: Amount::Fixed({count}), movement: {movement}, \
             then: &[] }}"
        )];
        if shuffles {
            body.push(format!("Effect::ShuffleLibrary {{ who: {owner} }}"));
        }
        if each && shuffles {
            // Nobody owns a card chosen from an empty graveyard.
            body = vec![format!(
                "Effect::IfCondition {{ condition: Condition::AmountAtLeast(Amount::CountOf {{ \
                 filter: &Filter::Any, zone: ZoneSel::GraveyardOf({owner}) }}, 1), then: &[{}], \
                 otherwise: &[] }}",
                body.join(", ")
            )];
        }
        if each {
            return Some(vec![format!(
                "Effect::ForEachPlayer {{ players: PlayerRel::EachPlayer, effects: &[{}] }}",
                body.join(", ")
            )]);
        }
        Some(body)
    }

    /// "Return up to one creature card and up to one land card from your
    /// graveyard to your hand."
    fn zones_graveyard_choice_of_each(&mut self, list: &str) -> Option<Vec<String>> {
        let parts: Vec<&str> = list.split(" & ").collect();
        if self.zones_oracle().matches("up to one ").count() != parts.len() {
            return None;
        }
        let mut picks = Vec::new();
        for part in parts {
            let valid = Self::strip_your_graveyard_owner(part.trim())?;
            let filter = self.filter_expr_in_zone(&valid, true)?;
            let name = self.body.filter_static("CHOOSE", &filter);
            picks.push(format!(
                "Effect::ChooseCard {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Graveyard(PlayerRel::You), filter: &{name}, min: 0, \
                 max: Amount::Fixed(1), movement: ChooseMove::Hand, then: &[] }}"
            ));
        }
        Some(picks)
    }

    /// Whether another ability of this card reads the cards it exiled.
    fn zones_card_links_exile(&self) -> bool {
        self.svars.values().any(|body| body.contains("ExiledWith"))
            || self.zones_oracle().contains("exiled with ")
    }

    /// "Return up to two lands you control to their owner's hand": permanents
    /// chosen as the ability resolves, without targeting.
    fn zones_bounce_chosen(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if line.targets_here
            || line.target.is_some()
            || p.take("Hidden").as_deref() != Some("True")
            || !matches!(p.take("DefinedPlayer").as_deref(), None | Some("You"))
            || !matches!(p.take("Chooser").as_deref(), None | Some("You"))
        {
            return None;
        }
        let count = u8::try_from(self.plain_num(p.take("ChangeNum").as_deref().unwrap_or("1"))?)
            .ok()
            .filter(|n| *n > 0)?;
        let valid = p.take("ChangeType")?;
        if !valid.contains("YouCtrl") || !self.zones_prints(&["return "]) {
            return None;
        }
        let oracle = self.zones_oracle();
        let min = match p.take("Mandatory").as_deref() {
            Some("True") => count,
            None if oracle.contains("return up to ") => 0,
            None if oracle.contains("return a") && !oracle.contains("you may ") => count,
            _ => return None,
        };
        let filter = self.filter_expr(&valid)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        Some(vec![format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::Battlefield, \
             filter: &{name}, min: {min}, max: Amount::Fixed({count}), \
             movement: ChooseMove::Hand, then: &[] }}"
        )])
    }

    /// "You may put a creature card exiled with this onto the battlefield."
    fn zones_linked_exile_choice(
        &mut self,
        p: &mut Params,
        destination: &str,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || line.target.is_some()
            || !self.zones_prints(&["exiled with "])
            || p.take("Hidden").as_deref() != Some("True")
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
        {
            return None;
        }
        let movement = match destination {
            "Hand" => "ChooseMove::Hand",
            "Battlefield" if p.take("GainControl").as_deref() == Some("True") => {
                "ChooseMove::Battlefield { tapped: false }"
            }
            _ => return None,
        };
        let verb = if destination == "Hand" {
            "you may return "
        } else {
            "you may put "
        };
        let min = match p.take("Mandatory").as_deref() {
            Some("True") => 1,
            None if self.zones_oracle().contains(verb) => 0,
            _ => return None,
        };
        let raw = p.take("ChangeType")?;
        let mut alts = Vec::new();
        for alt in raw.split(',') {
            alts.push(match alt.trim().strip_suffix(".ExiledWithSource")? {
                // The printed noun, where the script leaves it out.
                "Card" if self.zones_oracle().contains(" creature card exiled with ") => "Creature",
                noun => noun,
            });
        }
        let filter = self.filter_expr_in_zone(&alts.join(","), true)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        Some(vec![format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::LinkedExile, \
             filter: &{name}, min: {min}, max: Amount::Fixed(1), movement: {movement}, \
             then: &[] }}"
        )])
    }

    /// "Exile target creature. Return that card to the battlefield under its
    /// owner's control with a +1/+1 counter on it at the beginning of the
    /// next end step", and what the spell does beside it.
    fn zones_exile_until_end_step(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        let exile = match p.take("Defined").as_deref() {
            None if line.targets_here
                && line.one_target
                && line
                    .target
                    .is_some_and(|t| t.starts_with("TargetSpec::Object(")) =>
            {
                format!("Effect::exile({})", line.target?)
            }
            Some("Self") if !self.on_a_spell && line.target.is_none() => {
                "Effect::ExileSource".to_string()
            }
            _ => return None,
        };
        let by_target = p.has("RememberTargets");
        if by_target {
            if p.take("RememberTargets").as_deref() != Some("True")
                || p.take("ForgetOtherTargets").as_deref() != Some("True")
            {
                return None;
            }
        } else if p.take("RememberChanged").as_deref() != Some("True") {
            return None;
        }
        let (api, mut delayed) = self.named_step(sub.take().as_deref())?;
        let remembers = matches!(
            delayed.take("RememberObjects").as_deref(),
            Some("Remembered" | "RememberedLKI")
        );
        if api != "DelayedTrigger"
            || delayed.take("Mode")? != "Phase"
            || delayed.take("Phase")? != "End of Turn"
            || remembers == by_target
        {
            return None;
        }
        if delayed.peek("ConditionDefined") == Some("Remembered")
            && delayed.peek("ConditionPresent") == Some("Card")
        {
            delayed.take("ConditionDefined");
            delayed.take("ConditionPresent");
        }
        let (api, mut back) = self.named_step(delayed.take("Execute").as_deref())?;
        *sub = delayed.take("SubAbility");
        if !delayed.exhausted()
            || api != "ChangeZone"
            || !match back.take("Defined")?.as_str() {
                "DelayTriggerRemembered" | "DelayTriggerRememberedLKI" => !by_target,
                "Remembered" => by_target,
                _ => false,
            }
            || back.take("Origin")? != "Exile"
            || back.take("Destination")? != "Battlefield"
        {
            return None;
        }
        // A returning source names no controller in the script, and the card
        // does.
        let oracle = self.zones_oracle();
        let yours = oracle.contains("to the battlefield under your control");
        if yours == oracle.contains("under its owner's control")
            || (back.take("GainControl").as_deref() == Some("True") && !yours)
        {
            return None;
        }
        let tapped = match back.take("Tapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let counters = self.take_with_counters_amount(&mut back).ok()?;
        if !back.exhausted() {
            return None;
        }
        self.zones_ends(sub);
        let enter = Self::format_move_and_modify(
            "MoveSubject::Target(TargetSpec::EventObject)",
            Some("ZoneRef::Exile"),
            false,
            !yours,
            tapped,
            None,
            counters.as_ref(),
            &[],
            "Duration::Indefinitely",
        );
        Some(vec![
            exile,
            format!(
                "Effect::RegisterDelayedTrigger {{ when: DelayedTriggerWhen::AtStep {{ \
                 step: DelayedStep::EndStep, whose: None, this_turn_only: false, \
                 recurring: false }}, condition: None, targets: None, \
                 remember: TriggerRemember::EachExiledThisWay, effects: &[{enter}] }}"
            ),
        ])
    }

    /// Looks at the top of a library this reader's `Dig` rules leave out.
    fn zones_dig(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        // "Reveals the top card of their library. If it's a permanent card,
        // they put it onto the battlefield", and the same for the top five
        // cards of each player.
        let count = u8::try_from(self.plain_num(&p.take("DigNum")?)?)
            .ok()
            .filter(|n| *n > 0)?;
        if p.has("Attacking") && !line.targets_here && !p.has("Defined") {
            p.take("Reveal");
            return self.zones_dig_attacker(p, count);
        }
        if p.peek("Reveal") == Some("True") {
            p.take("Reveal");
            let (library, each) = match p.take("Defined")?.as_str() {
                "TargetedOwner"
                    if line.one_target
                        && line
                            .target
                            .is_some_and(|t| t.starts_with("TargetSpec::Object(")) =>
                {
                    ("PlayerRel::OwnerOfTarget", false)
                }
                "Player" => ("PlayerRel::EventPlayer", true),
                _ => return None,
            };
            if p.take("ChangeNum")? != "All" || p.take("DestinationZone")? != "Battlefield" {
                return None;
            }
            let tapped = match p.take("Tapped").as_deref() {
                None => false,
                Some("True") => true,
                Some(_) => return None,
            };
            let rest = match (
                p.take("DestinationZone2").as_deref()?,
                p.take("LibraryPosition2").as_deref(),
            ) {
                ("Exile", None) => "RevealUntilRest::Exile",
                ("Graveyard", None) => "RevealUntilRest::Graveyard",
                ("Library", Some("0")) if count == 1 => "RevealUntilRest::StayInLibrary",
                _ => return None,
            };
            let valid = p.take("ChangeValid")?;
            if !Self::is_permanent_card_filter(&valid) {
                return None;
            }
            let filter = self.filter_expr_in_zone(&valid, true)?;
            let name = self.body.filter_static("DIG", &filter);
            let reveal = format!(
                "Effect::RevealUntilThen {{ library: {library}, filter: &{name}, \
                 count: Amount::Fixed({count}), max_revealed: Some(Amount::Fixed({count})), \
                 exile_while_revealing: false, found: RevealUntilFound::Battlefield {{ \
                 tapped: {tapped}, under_your_control: false }}, rest: {rest}, then: &[] }}"
            );
            return Some(vec![if each {
                format!(
                    "Effect::ForEachPlayer {{ players: PlayerRel::EachPlayer, effects: &[{reveal}] }}"
                )
            } else {
                reveal
            }]);
        }
        // "Reveal any number of Ally cards from among them, then put those
        // cards on top of your library in any order and the rest on the
        // bottom in any order."
        if line.targets_here
            || p.has("Defined")
            || p.take("ChangeNum")? != "Any"
            || p.take("DestinationZone")? != "Library"
            || p.take("LibraryPosition")? != "0"
            || !matches!(
                p.take("DestinationZone2").as_deref(),
                None | Some("Library")
            )
            || !matches!(p.take("LibraryPosition2").as_deref(), None | Some("-1"))
        {
            return None;
        }
        let oracle = self.zones_oracle();
        if !oracle.contains("reveal any number of ")
            || !oracle.contains(
                "on top of your library in any order and the rest on the bottom in any order",
            )
        {
            return None;
        }
        let filter = self.filter_expr_in_zone(&p.take("ChangeValid")?, true)?;
        let name = self.body.filter_static("DIG", &filter);
        Some(vec![format!(
            "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed({count}), \
             reveal_all: false, reveal_chosen: true, filter: &{name}, min_pick: 0, \
             max_pick: u8::MAX, picked: PeekPickDest::TopOfLibrary, \
             rest: PeekRestDest::BottomOfLibrary {{ random: false }}, if_picked: &[] }}"
        )])
    }

    /// "Look at target opponent's hand and choose up to two cards from it.
    /// That player discards those cards."
    fn zones_discard(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        let look = match p.take("Mode")?.as_str() {
            "LookYouChoose" => "Effect::LookAtChosenHand",
            // The script reveals where the card may only look.
            "RevealYouChoose" if self.zones_oracle().contains("look at target ") => {
                "Effect::LookAtChosenHand"
            }
            "RevealYouChoose" => "Effect::RevealHand { who: PlayerRel::Chosen }",
            _ => return None,
        };
        let oracle = self.zones_oracle();
        if !line.targets_one_player()
            || (line.target == Some("TargetSpec::AnyOpponent")
                && oracle.contains("look at target player's hand"))
            || p.take("Optional").as_deref() != Some("True")
            || !(oracle.contains("choose up to ") || oracle.contains("you may choose "))
        {
            return None;
        }
        p.claim_label("DiscardValidDesc", "DiscardValid");
        let count = self.amount_or_count_ext(p.take("NumCards").as_deref().unwrap_or("1"))?;
        let filter = match p.take("DiscardValid") {
            None => "Filter::Any".to_string(),
            Some(valid) => self.filter_expr_in_zone(&valid, true)?,
        };
        let name = self.body.filter_static("DISCARD", &filter);
        Some(vec![
            look.to_string(),
            format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::Chosen), filter: &{name}, min: 0, max: {count}, \
                 reveal_chosen: false, movement: ChooseMove::None, \
                 not_chosen_movement: ChooseMove::None, \
                 then: &[Effect::DiscardDefined {{ cards: DefinedObjects::Found }}], \
                 for_unchosen: &[] }}"
            ),
        ])
    }

    /// "Target opponent chooses a creature they control. Destroy that
    /// creature."
    fn zones_sacrifice(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if p.take("Destroy")? != "True"
            || !line.targets_one_player()
            || !self.zones_prints(&[". destroy that "])
        {
            return None;
        }
        let filter = self.filter_expr(&p.take("SacValid")?)?;
        let name = self.body.filter_static(
            "CHOOSE",
            &format!("Filter::And(&[{filter}, Filter::ControlledByChooser])"),
        );
        Some(vec![format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::Chosen, zone: ChooseZone::Battlefield, \
             filter: &{name}, min: 1, max: Amount::Fixed(1), movement: ChooseMove::None, \
             then: &[Effect::Destroy {{ target: TargetSpec::EventObject, no_regen: false }}] }}"
        )])
    }

    /// "Look at that player's hand." Every card, seen by you alone: as many
    /// cards at random as a hand can hold are all of them.
    fn zones_look_at_hand(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if p.take("Look").as_deref() != Some("True") || !self.zones_prints(&["look at "]) {
            return None;
        }
        let who = self.wave11_player_of_line(
            p.take("Defined").as_deref(),
            line.aimed(),
            line.targets_one_player(),
        )?;
        if !Self::is_single_player_rel(who) || who == "PlayerRel::You" {
            return None;
        }
        Some(vec![format!(
            "Effect::LookAtRandomFromHand {{ who: {who}, count: Amount::Fixed(255) }}"
        )])
    }

    /// "Look at the top X cards of your library, then put them back in any
    /// order."
    fn zones_rearrange(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || !self.zones_prints(&["back in any order"])
        {
            return None;
        }
        let count = self.amount_or_count_ext(&p.take("NumCards")?)?;
        Some(vec![format!(
            "Effect::PeekAndReveal {{ library: PlayerRel::You, count: {count}, reveal_all: false, \
             reveal_chosen: false, filter: &Filter::Any, min_pick: 0, max_pick: 0, \
             picked: PeekPickDest::StayOnTop, rest: PeekRestDest::TopAnyOrder, if_picked: &[] }}"
        )])
    }

    /// "Shuffle this artifact and your graveyard into their owner's
    /// library."
    fn zones_source_and_graveyard_to_library(
        &self,
        p: &mut Params,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || line.targets_here
            || p.take("Defined").as_deref() != Some("Valid Card.Self & ValidGraveyard Card.YouOwn")
            || p.take("Destination").as_deref() != Some("Library")
            || p.take("Shuffle").as_deref() != Some("True")
            || !self.zones_prints(&["and your graveyard into their owner's library"])
        {
            return None;
        }
        Some(vec![
            "Effect::PutSourceOnBottomOfLibrary".to_string(),
            "Effect::ShuffleLibrary { who: PlayerRel::OwnerOfSource }".to_string(),
            "Effect::ShuffleIntoLibrary { who: PlayerRel::You, hand: false, graveyard: true }"
                .to_string(),
        ])
    }

    /// "You may put a creature card and/or a land card from your hand onto
    /// the battlefield." Both are chosen before either enters.
    fn zones_one_of_each_from_hand(
        &mut self,
        p: &mut Params,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if line.targets_here
            || p.take("Optional").as_deref() != Some("True")
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !self.zones_prints(&[" and/or a"])
        {
            return None;
        }
        let list = p.take("ChangeType")?;
        let picks: Vec<(&str, &str)> = list
            .strip_prefix("EACH ")?
            .split(" & ")
            .map(|kind| (kind.trim(), "ChooseMove::Battlefield { tapped: false }"))
            .collect();
        if picks.len() < 2
            || !picks
                .iter()
                .all(|(kind, _)| Self::is_permanent_card_filter(kind))
        {
            return None;
        }
        self.zones_pick_each(
            "PickFrom::Zone(ChooseZone::Hand(PlayerRel::You))",
            &picks,
            "ChooseMove::None",
        )
    }

    /// "You may search your library for a basic land card and put it onto the
    /// battlefield tapped. If you search your library this way, put this
    /// creature on the bottom of its owner's library, then shuffle."
    fn zones_search_for_its_place(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || line.target.is_some()
            || p.take("NoShuffle").as_deref() != Some("True")
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !self.zones_prints(&["if you search your library this way, put this creature on the bottom of its owner's library, then shuffle"])
        {
            return None;
        }
        let find = match p.take("Tapped").as_deref() {
            None => "Find::BATTLEFIELD",
            Some("True") => "Find::BATTLEFIELD_TAPPED",
            Some(_) => return None,
        };
        let filter = self.filter_expr_in_zone(&p.take("ChangeType")?, true)?;
        let (api, mut own) = self.named_step(sub.take().as_deref())?;
        if api != "ChangeZone"
            || !matches!(own.take("Defined").as_deref(), None | Some("Self"))
            || own.take("Origin")? != "Battlefield"
            || own.take("Destination")? != "Library"
            || own.take("LibraryPosition")? != "-1"
            || own.take("Shuffle")? != "True"
        {
            return None;
        }
        *sub = own.take("SubAbility");
        if !own.exhausted() {
            return None;
        }
        let name = self.body.filter_static("SEARCH", &filter);
        // The trigger asks whether to search, for all of it at once.
        Some(vec![
            format!(
                "Effect::SearchLibraryBeforeShuffle {{ filter: &{name}, finds: &[{find}], \
                 optional: true }}"
            ),
            "Effect::PutSourceOnBottomOfLibrary".to_string(),
            "Effect::ShuffleLibrary { who: PlayerRel::You }".to_string(),
        ])
    }

    /// "Choose a creature card at random from target opponent's graveyard.
    /// Put that card onto the battlefield under your control."
    fn zones_random_graveyard_card(
        &mut self,
        p: &mut Params,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        let whose = if line.target == Some("TargetSpec::AnyOpponent") {
            "at random from target opponent's graveyard"
        } else {
            "at random from target player's graveyard"
        };
        if !line.targets_one_player()
            || p.take("AtRandom").as_deref() != Some("True")
            || p.take("Hidden").as_deref() != Some("True")
            || p.take("GainControl").as_deref() != Some("True")
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !self.zones_prints(&[whose])
        {
            return None;
        }
        let raw = p.take("ChangeType")?;
        let valid = raw
            .strip_suffix(".TargetedPlayerOwn")
            .or_else(|| raw.strip_suffix(".TargetedPlayerCtrl"))
            .or_else(|| {
                raw.strip_suffix(".OppOwn")
                    .filter(|_| line.target == Some("TargetSpec::AnyOpponent"))
            })?;
        if !Self::is_permanent_card_filter(valid) {
            return None;
        }
        let filter = self.filter_expr_in_zone(valid, true)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        Some(vec![format!(
            "Effect::ChooseCardConstrained {{ chooser: PlayerRel::You, \
             zone: ChooseZone::Graveyard(PlayerRel::Chosen), filter: &{name}, min: 1, \
             max: Amount::Fixed(1), at_random: true, distinct_names: false, \
             reveal_chosen: false, movement: ChooseMove::Battlefield {{ tapped: false }}, \
             then: &[] }}"
        )])
    }

    /// "Then choose an opponent. That player returns a card from their
    /// graveyard to their hand": the choice, before the step that uses it.
    fn zones_choose_opponent(&self, p: &mut Params, next: Option<&str>) -> Option<Vec<String>> {
        let (api, used) = self.named_step(next)?;
        (matches!(p.take("Defined").as_deref(), None | Some("You"))
            && matches!(
                p.take("Choices").as_deref(),
                Some("Player.Opponent" | "Opponent")
            )
            && api == "ChangeZone"
            && used.peek("Chooser") == Some("ChosenPlayer")
            && self.zones_prints(&["choose an opponent. that player "]))
        .then(|| vec!["Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }".to_string()])
    }

    /// "That player returns a card from their graveyard to their hand", after
    /// you chose the player, and "a nonland card of an opponent's choice from
    /// your graveyard".
    fn zones_graveyard_card_of_another(
        &mut self,
        p: &mut Params,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if line.targets_here
            || matches!(
                line.target,
                Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
            )
            || p.take("Hidden").as_deref() != Some("True")
            || p.take("Mandatory").as_deref() != Some("True")
        {
            return None;
        }
        let count = u8::try_from(self.plain_num(p.take("ChangeNum").as_deref().unwrap_or("1"))?)
            .ok()
            .filter(|n| *n > 0)?;
        let raw = p.take("ChangeType")?;
        let mut effects = Vec::new();
        let (owner, valid) = match (
            p.take("DefinedPlayer").as_deref(),
            p.take("Chooser").as_deref(),
        ) {
            (Some("ChosenPlayer"), Some("ChosenPlayer"))
                if self.zones_prints(&["choose an opponent. that player returns "])
                    && self.zones_prints(&["from their graveyard to their hand"]) =>
            {
                (
                    "PlayerRel::Chosen",
                    raw.strip_suffix(".ChosenCtrl")?.to_string(),
                )
            }
            (None | Some("You"), Some("Opponent"))
                if self.zones_prints(&["of an opponent's choice from your graveyard"]) =>
            {
                effects.push(
                    "Effect::ChoosePlayerFrom { among: PlayerRel::EachOpponent }".to_string(),
                );
                ("PlayerRel::You", Self::strip_your_graveyard_owner(&raw)?)
            }
            _ => return None,
        };
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        effects.push(format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::Chosen, zone: ChooseZone::Graveyard({owner}), \
             filter: &{name}, min: {count}, max: Amount::Fixed({count}), \
             movement: ChooseMove::Hand, then: &[] }}"
        ));
        Some(effects)
    }

    /// "Sacrifice it unless you return an enchantment to its owner's hand."
    fn zones_bounce_or_sacrifice(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || line.target.is_some()
            || p.take("Hidden").as_deref() != Some("True")
            || p.take("RememberChanged").as_deref() != Some("True")
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !self.zones_prints(&["sacrifice it unless you return a"])
        {
            return None;
        }
        let valid = p.take("ChangeType")?;
        let (api, mut own) = self.named_step(sub.take().as_deref())?;
        let compare = own.take("ConditionSVarCompare")?;
        let counted = own.take("ConditionCheckSVar")?;
        if api != "Sacrifice"
            || !matches!(own.take("Defined").as_deref(), None | Some("Self"))
            || !matches!(compare.as_str(), "LT1" | "EQ0")
            || self.svars.get(counted.trim())?.trim() != "Remembered$Amount"
        {
            return None;
        }
        *sub = own.take("SubAbility");
        if !own.exhausted() {
            return None;
        }
        let filter = self.filter_expr(&valid)?;
        let name = self.body.filter_static("CHOOSE", &filter);
        Some(vec![
            format!(
                "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::Battlefield, \
                 filter: &{name}, min: 0, max: Amount::Fixed(1), movement: ChooseMove::Hand, \
                 then: &[] }}"
            ),
            "Effect::IfCondition { condition: Condition::AmountAtLeast(\
             Amount::ThisWay(ThisWay::ReturnedToHand(&Filter::Any)), 1), then: &[], \
             otherwise: &[Effect::SacrificeSelf] }"
                .to_string(),
        ])
    }

    /// "Exile target creature you control, then return it to the battlefield
    /// under its owner's control. If a Pirate was exiled this way, draw a
    /// card." The card is asked as it was where the script remembers it that
    /// way, and as it came back otherwise.
    fn zones_blink_then(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        let target = line.target.filter(|t| {
            line.targets_here && line.one_target && t.starts_with("TargetSpec::Object(")
        })?;
        let as_it_was = p.has("RememberLKI");
        let (remember, back_as) = if as_it_was {
            if p.take("Imprint").as_deref() != Some("True") {
                return None;
            }
            ("RememberLKI", "Imprinted")
        } else {
            ("RememberTargets", "Remembered")
        };
        if p.take(remember).as_deref() != Some("True") {
            return None;
        }
        let (api, mut back) = self.named_step(sub.take().as_deref())?;
        if api != "ChangeZone"
            || back.take("Defined")? != back_as
            || !matches!(back.take("Origin")?.as_str(), "Exile" | "All")
            || back.take("Destination")? != "Battlefield"
            || !self.zones_prints(&["to the battlefield under its owner's control"])
        {
            return None;
        }
        // The returned card is the one card the next step asks about.
        if back.has("RememberChanged") || back.has("ForgetOtherRemembered") {
            if back.take("RememberChanged").as_deref() != Some("True")
                || back.take("ForgetOtherRemembered").as_deref() != Some("True")
            {
                return None;
            }
        } else if !as_it_was {
            return None;
        }
        let (api, mut then) = self.named_step(back.take("SubAbility").as_deref())?;
        let asked = if as_it_was {
            "RememberedLKI"
        } else {
            "Remembered"
        };
        if !back.exhausted() || then.take("ConditionDefined")? != asked {
            return None;
        }
        let valid = then.take("ConditionPresent")?;
        then.take("ConditionDescription");
        *sub = then.take("SubAbility");
        self.zones_ends(sub);
        let filter = self.filter_expr(&valid)?;
        let mut apart = Chain::default();
        self.chain(&spec_of(&api, &then), &mut apart)?;
        if apart.target.is_some() || apart.effects.is_empty() {
            return None;
        }
        let name = self.body.filter_static("WAS", &filter);
        let then = apart.effects.join(", ");
        if !as_it_was {
            // The new object is asked, which no target names any more.
            let blink = Self::format_move_and_modify(
                &format!("MoveSubject::Target({target})"),
                Some("ZoneRef::Battlefield"),
                true,
                true,
                false,
                None,
                None,
                &[],
                "Duration::Indefinitely",
            );
            return (!then.contains("TargetSpec::")).then(|| {
                vec![captured(
                    &blink,
                    &format!("Effect::ForEachRemembered {{ filter: &{name}, effects: &[{then}] }}"),
                )]
            });
        }
        let blink = format!("Effect::Blink {{ target: {target}, owner_control: true }}");
        Some(vec![format!(
            "Effect::IfTargetMatchesElse {{ filter: &{name}, then: &[{blink}, {then}], \
             otherwise: &[{blink}] }}"
        )])
    }

    /// "Look at the top card of your library. If it's a land card, you may
    /// put it onto the battlefield."
    fn zones_look_and_put(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if line.target.is_some()
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || p.take("PeekAmount").is_some_and(|n| n != "1")
            || p.take("NoReveal").as_deref() != Some("True")
            || p.take("RememberPeeked").as_deref() != Some("True")
            || !self.zones_prints(&["you may put it onto the battlefield"])
        {
            return None;
        }
        let (api, mut put) = self.named_step(sub.take().as_deref())?;
        if api != "ChangeZone"
            || put.take("Defined")? != "Remembered"
            || put.take("Origin")? != "Library"
            || put.take("Destination")? != "Battlefield"
            || put.take("Optional")? != "True"
            || put.take("ConditionDefined")? != "Remembered"
            || !matches!(put.take("ConditionCompare").as_deref(), None | Some("GE1"))
        {
            return None;
        }
        let tapped = match put.take("Tapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let valid = put.take("ConditionPresent")?;
        *sub = put.take("SubAbility");
        // "If you don't put the card onto the battlefield, put it into your
        // hand.": what is still remembered did not move.
        let mut rest = "PeekRestDest::StayInOrder";
        if put.take("ForgetChanged").as_deref() == Some("True") {
            let (api, mut hand) = self.named_step(sub.take().as_deref())?;
            if api != "ChangeZone"
                || hand.take("Defined")? != "Remembered"
                || hand.take("Origin")? != "Library"
                || hand.take("Destination")? != "Hand"
                || !self.zones_prints(&[
                    "if you don't put the card onto the battlefield, put it into your hand",
                    "if you don't put it onto the battlefield, put it into your hand",
                ])
            {
                return None;
            }
            *sub = hand.take("SubAbility");
            self.zones_ends(sub);
            if !hand.exhausted() {
                return None;
            }
            rest = "PeekRestDest::Hand";
        }
        if !put.exhausted() || !Self::is_permanent_card_filter(&valid) {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("PEEK", &filter);
        Some(vec![format!(
            "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed(1), \
             reveal_all: false, reveal_chosen: false, filter: &{name}, min_pick: 0, max_pick: 1, \
             picked: PeekPickDest::Battlefield {{ tapped: {tapped} }}, \
             rest: {rest}, if_picked: &[] }}"
        )])
    }

    /// "Then that player mills X cards", of the owner of the targeted card.
    fn zones_owner_mills(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if line.targets_here
            || !line.one_target
            || !line.target.is_some_and(|t| {
                t.starts_with("TargetSpec::Object(")
                    || t.starts_with("TargetSpec::CardInGraveyard(")
            })
            || p.take("Defined").as_deref() != Some("TargetedOwner")
        {
            return None;
        }
        let amount = self.amount_or_count_ext(p.take("NumCards").as_deref().unwrap_or("1"))?;
        Some(vec![format!(
            "Effect::Mill {{ amount: {amount}, target: PlayerRel::OwnerOfTarget }}"
        )])
    }

    /// "Each player may discard their hand and draw seven cards.", and what
    /// then happens to each opponent who did. Everybody decides first, then
    /// all hands go and all cards are drawn (CR 101.4).
    fn zones_each_may_discard_and_draw(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("Mode")? != "Hand"
            || p.take("Defined")? != "Player"
            || p.take("Optional")? != "True"
            || p.take("RememberDiscardingPlayers")? != "True"
            || !self.zones_prints(&["each player may discard their hand and draw "])
        {
            return None;
        }
        let (api, mut draw) = self.named_step(sub.take().as_deref())?;
        if api != "Draw" || draw.take("Defined")? != "Remembered" {
            return None;
        }
        let count = self.plain_num(&draw.take("NumCards")?)?;
        let mut then = vec![
            "Effect::DiscardHand { who: PlayerRel::RememberedPlayer }".to_string(),
            format!(
                "Effect::DrawCardsFor {{ amount: Amount::Fixed({count}), \
                 who: PlayerRel::RememberedPlayer }}"
            ),
        ];
        *sub = draw.take("SubAbility");
        if !draw.exhausted() {
            return None;
        }
        if let Some((api, mut hurt)) = self.named_step(sub.as_deref())
            && api == "DamageAll"
        {
            if hurt.take("ValidPlayers")? != "Opponent.IsRemembered"
                || !self
                    .zones_prints(&[" damage to each opponent who discarded their hand this way"])
            {
                return None;
            }
            let damage = self.plain_num(&hurt.take("NumDmg")?)?;
            *sub = hurt.take("SubAbility");
            if !hurt.exhausted() {
                return None;
            }
            then.push(format!(
                "Effect::DealDamage {{ amount: Amount::Fixed({damage}), \
                 target: TargetSpec::Player(PlayerRel::RememberedOpponent) }}"
            ));
        }
        self.zones_ends(sub);
        Some(vec![captured(
            &asks("EachPlayer", "Nothing"),
            &then.join(", "),
        )])
    }

    /// "Each opponent may scry 1.": each decides, then each who said yes
    /// looks at their own library.
    fn zones_players_may_scry(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if line.targets_here || p.take("Optional")? != "True" {
            return None;
        }
        let (players, printed) = match p.take("Defined")?.as_str() {
            "Player" => ("EachPlayer", "each player may scry "),
            "Opponent" | "Player.Opponent" => ("EachOpponent", "each opponent may scry "),
            _ => return None,
        };
        if !self.zones_prints(&[printed]) {
            return None;
        }
        let count = self.plain_num(p.take("ScryNum").as_deref().unwrap_or("1"))?;
        Some(vec![captured(
            &asks(players, "Nothing"),
            &format!(
                "Effect::ForEachPlayer {{ players: PlayerRel::RememberedPlayer, effects: \
                 &[Effect::PlayerScries {{ player: PlayerRel::EventPlayer, \
                 amount: Amount::Fixed({count}) }}] }}"
            ),
        )])
    }

    fn zones_repeat_each(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let (api, _) = self.named_step(p.peek("RepeatSubAbility"))?;
        match api.as_str() {
            "Discard" => self.zones_each_discards_hand_then(p),
            "Dig" => self.zones_each_reveals_and_loses(p),
            _ => self.zones_each_player_puts_any_number(p),
        }
    }

    /// "Each player discards all the cards in their hand, then creates that
    /// many 2/2 black Zombie creature tokens." All hands go first (CR 101.4).
    fn zones_each_discards_hand_then(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if p.take("RepeatPlayers")? != "Player"
            || !self.zones_prints(&["each player discards all the cards in their hand, then "])
        {
            return None;
        }
        let (_, mut discard) = self.named_step(p.take("RepeatSubAbility").as_deref())?;
        if discard.take("Mode")? != "Hand"
            || discard.take("Defined")? != "Player.IsRemembered"
            || discard.take("RememberDiscarded")? != "True"
        {
            return None;
        }
        let (api, mut then) = self.named_step(discard.take("SubAbility").as_deref())?;
        let (count, who) = match api.as_str() {
            "Draw" => ("NumCards", "Defined"),
            "Token" => ("TokenAmount", "TokenOwner"),
            _ => return None,
        };
        if !discard.exhausted() || then.take(who)? != "Player.IsRemembered" {
            return None;
        }
        let counted = self.svars.get(then.take(count)?.trim())?.trim().to_string();
        let discarded =
            "Amount::ThisWayBy { what: ThisWay::Discarded, who: PlayerRel::EventPlayer }";
        let amount = match counted.strip_prefix("Remembered$Amount")? {
            "" => discarded.to_string(),
            minus => {
                let less: u32 = minus.strip_prefix("/Minus.")?.parse().ok()?;
                format!("Amount::SaturatingSub {{ base: &{discarded}, subtract: {less} }}")
            }
        };
        let token = then.take("TokenScript");
        let (api_end, mut end) = self.named_step(then.take("SubAbility").as_deref())?;
        if !then.exhausted()
            || api_end != "Cleanup"
            || end.take("ClearRemembered")? != "True"
            || !end.exhausted()
        {
            return None;
        }
        let effect = if let Some(stem) = token {
            let token = self.tokens?.body_fixed(&stem, self.cats)?.constant;
            format!(
                "Effect::CreateTokensFor {{ player: PlayerRel::EventPlayer, \
                 token: &generated_tokens::{token}, amount: {amount} }}"
            )
        } else {
            format!("Effect::DrawCardsFor {{ amount: {amount}, who: PlayerRel::EventPlayer }}")
        };
        Some(vec![
            "Effect::DiscardHand { who: PlayerRel::EachPlayer }".to_string(),
            format!(
                "Effect::ForEachPlayer {{ players: PlayerRel::EachPlayer, effects: &[{effect}] }}"
            ),
        ])
    }

    /// A pick from a revealed hand, less the word that says it was revealed.
    fn zones_revealed_pick(&mut self, step: &mut Params) -> Option<String> {
        let raw = step.take("Choices")?;
        let alts: Option<Vec<String>> = raw
            .split(',')
            .map(|alt| {
                let (base, atoms) = alt.trim().split_once('.')?;
                let kept: Vec<&str> = atoms
                    .split('+')
                    .filter(|atom| !matches!(*atom, "IsRemembered" | "IsImprinted"))
                    .collect();
                if kept.len() == atoms.split('+').count() {
                    return None;
                }
                Some(if kept.is_empty() {
                    base.to_string()
                } else {
                    format!("{base}.{}", kept.join("+"))
                })
            })
            .collect();
        step.take("ChoiceTitle");
        step.take("ChoiceDesc");
        step.take("FromDesc");
        if !matches!(step.take("Defined").as_deref(), None | Some("You"))
            || !matches!(step.take("Amount").as_deref(), None | Some("1"))
        {
            return None;
        }
        self.filter_expr_in_zone(&alts?.join(","), true)
    }

    /// What is chosen from a hand the targeted player just revealed.
    fn zones_reveal_then_choose(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if !line.targets_one_player() {
            return None;
        }
        p.take("RememberRevealed");
        p.take("ImprintRevealed");
        let (api, mut first) = self.named_step(sub.take().as_deref())?;
        if api != "ChooseCard" || first.take("ChoiceZone")? != "Hand" {
            return None;
        }
        let mandatory = first.take("Mandatory").as_deref() == Some("True");
        let filter = self.zones_revealed_pick(&mut first)?;
        let (api, mut next) = self.named_step(first.take("SubAbility").as_deref())?;
        let mut effects = vec!["Effect::RevealHand { who: PlayerRel::Chosen }".to_string()];
        match api.as_str() {
            "Branch" if !mandatory && first.exhausted() => {
                effects.extend(self.zones_discard_or_else(&filter, &mut next, sub, chain)?);
            }
            "ChooseCard" if mandatory && p.take("RememberTargets").as_deref() == Some("True") => {
                if first.take("RememberChosen")? != "True" || !first.exhausted() {
                    return None;
                }
                effects.extend(self.zones_exile_from_hand_and_graveyard(&filter, &mut next, sub)?);
            }
            "ChooseCard" if mandatory => {
                if first.take("ForgetChosen")? != "True" || !first.exhausted() {
                    return None;
                }
                effects.extend(self.zones_discard_one_of_each(&filter, &mut next, sub)?);
            }
            _ => return None,
        }
        self.zones_ends(sub);
        Some(effects)
    }

    /// "You may choose a nonland card from it. If you do, that player
    /// discards that card. If you don't, that player discards two cards."
    fn zones_discard_or_else(
        &mut self,
        filter: &str,
        branch: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if branch.take("BranchConditionSVar")? != "Count$ChosenSize"
            || !matches!(
                branch.take("BranchConditionSVarCompare").as_deref(),
                None | Some("GE1")
            )
            || !self.zones_prints(&[
                "if you do, that player discards that card. if you don't, ",
                "if you do, they discard that card. if you don't, ",
            ])
        {
            return None;
        }
        let (api, mut chosen) = self.named_step(branch.take("TrueSubAbility").as_deref())?;
        if api != "Discard"
            || chosen.take("Mode")? != "Defined"
            || chosen.take("DefinedCards")? != "ChosenCard"
            || chosen.take("Defined")? != "Targeted"
        {
            return None;
        }
        let end = chosen.take("SubAbility");
        let (api, mut other) = self.named_step(branch.take("FalseSubAbility").as_deref())?;
        if !chosen.exhausted() || other.take("SubAbility") != end {
            return None;
        }
        *sub = branch.take("SubAbility").or(end);
        if !branch.exhausted() {
            return None;
        }
        let otherwise = self.zones_apart(&spec_of(&api, &other), chain)?;
        if otherwise.is_empty() {
            return None;
        }
        let name = self.body.filter_static("DISCARD", filter);
        Some(vec![
            format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::Chosen), filter: &{name}, min: 0, \
                 max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::None, \
                 not_chosen_movement: ChooseMove::None, \
                 then: &[Effect::DiscardDefined {{ cards: DefinedObjects::Found }}], \
                 for_unchosen: &[] }}"
            ),
            format!(
                "Effect::IfCondition {{ condition: Condition::AmountAtLeast(\
                 Amount::ThisWay(ThisWay::Discarded), 1), then: &[], otherwise: &[{}] }}",
                otherwise.join(", ")
            ),
        ])
    }

    /// "You choose an artifact or creature card from it, then choose an
    /// artifact or creature card from their graveyard. Exile the chosen
    /// cards."
    fn zones_exile_from_hand_and_graveyard(
        &mut self,
        filter: &str,
        second: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if second.take("ChoiceZone")? != "Graveyard"
            || second.take("Mandatory")? != "True"
            || second.take("RememberChosen")? != "True"
            || !matches!(second.take("Amount").as_deref(), None | Some("1"))
            || !self.zones_prints(&["exile the chosen cards"])
        {
            return None;
        }
        second.take("ChoiceTitle");
        let raw = second.take("Choices")?;
        let alts: Option<Vec<&str>> = raw
            .split(',')
            .map(|alt| alt.trim().strip_suffix(".RememberedPlayerOwn"))
            .collect();
        let buried = self.filter_expr_in_zone(&alts?.join(","), true)?;
        let (api, mut exile) = self.named_step(second.take("SubAbility").as_deref())?;
        if !second.exhausted()
            || api != "ChangeZone"
            || exile.take("Defined")? != "RememberedCard"
            || !matches!(
                exile.take("Origin")?.as_str(),
                "Graveyard,Hand" | "Hand,Graveyard"
            )
            || exile.take("Destination")? != "Exile"
        {
            return None;
        }
        *sub = exile.take("SubAbility");
        if !exile.exhausted() {
            return None;
        }
        let mut pick = |zone: &str, filter: &str| {
            let name = self.body.filter_static("CHOOSE", filter);
            format!(
                "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::{zone}(PlayerRel::Chosen), \
                 filter: &{name}, min: 1, max: Amount::Fixed(1), movement: ChooseMove::Exile, \
                 then: &[] }}"
            )
        };
        Some(vec![pick("Hand", filter), pick("Graveyard", &buried)])
    }

    /// "You choose from it a nonland card with mana value 3 or less and a
    /// card with mana value 4 or greater. That player discards those cards."
    fn zones_discard_one_of_each(
        &mut self,
        filter: &str,
        second: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if second.take("ChoiceZone")? != "Hand"
            || second.take("Mandatory")? != "True"
            || second.take("ForgetChosen")? != "True"
            || !self.zones_prints(&["that player discards those cards"])
        {
            return None;
        }
        let other = self.zones_revealed_pick(second)?;
        let (api, mut discard) = self.named_step(second.take("SubAbility").as_deref())?;
        if !second.exhausted()
            || api != "Discard"
            || discard.take("Mode")? != "Defined"
            || discard.take("Defined")? != "Targeted"
            || discard.take("DefinedCards")? != "ValidHand Card.!IsRemembered+OwnedBy Targeted"
        {
            return None;
        }
        *sub = discard.take("SubAbility");
        if !discard.exhausted() {
            return None;
        }
        let mut pick = |filter: &str| {
            let name = self.body.filter_static(
                "DISCARD",
                &format!("Filter::And(&[{filter}, Filter::Not(&Filter::IsRemembered)])"),
            );
            format!(
                "Effect::ChooseCard {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::Chosen), filter: &{name}, min: 1, \
                 max: Amount::Fixed(1), movement: ChooseMove::None, then: &[] }}"
            )
        };
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{}, {}], then: &[Effect::DiscardDefined {{ \
             cards: DefinedObjects::AllInZone {{ zone: ZoneSel::HandOf(PlayerRel::Chosen), \
             filter: &Filter::IsRemembered }} }}] }}",
            pick(filter),
            pick(&other)
        )])
    }

    /// "You may put a creature card from among them onto the battlefield
    /// tapped and attacking. Put the rest on the bottom of your library in a
    /// random order."
    fn zones_dig_attacker(&mut self, p: &mut Params, count: u8) -> Option<Vec<String>> {
        if !self
            .trigger_mode
            .as_deref()
            .is_some_and(|mode| mode.starts_with("Attack"))
            || p.take("Attacking").as_deref() != Some("True")
            || p.take("Tapped").as_deref() != Some("True")
            || p.take("DestinationZone").as_deref() != Some("Battlefield")
            || p.take("Optional").as_deref() != Some("True")
            || p.take("ChangeNum").as_deref() != Some("1")
            || p.take("RestRandomOrder").as_deref() != Some("True")
            || !matches!(
                p.take("DestinationZone2").as_deref(),
                None | Some("Library")
            )
            || !matches!(p.take("LibraryPosition").as_deref(), None | Some("-1"))
            || !matches!(p.take("LibraryPosition2").as_deref(), None | Some("-1"))
            || !self.zones_prints(&["onto the battlefield tapped and attacking"])
            || !self.zones_prints(&["look at the top "])
        {
            return None;
        }
        let filter = self.filter_expr_in_zone(&p.take("ChangeValid")?, true)?;
        let name = self.body.filter_static("DIG", &filter);
        Some(vec![format!(
            "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed({count}), \
             reveal_all: false, reveal_chosen: false, filter: &{name}, min_pick: 0, max_pick: 1, \
             picked: PeekPickDest::StayOnTop, rest: PeekRestDest::BottomOfLibrary {{ random: true }}, \
             if_picked: &[Effect::PutOntoBattlefieldAttacking {{ \
             subject: DefinedObjects::Spec(TargetSpec::EventObject), owner_control: false, \
             tapped: true }}] }}"
        )])
    }

    // ----- what the next steps speak of ---------------------------------

    /// A step whose cards the following ones speak of, where only the step
    /// itself is worded in a way the reader does not know. The rest is read
    /// by the reader of captured cards.
    fn zones_remembering(
        &mut self,
        api: &str,
        p: &Params,
        sub: &mut Option<String>,
        line: Line<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if self.capture_scope.is_some() {
            return None;
        }
        // "If you cast a spell this way": the offer itself remembers what
        // was played, which no other reader of a capture knows.
        let flag = if api == "Play" && p.peek("RememberPlayed") == Some("True") {
            "RememberPlayed"
        } else {
            Self::wave27c_capture_flag(api, p)?
        };
        let before = self.mark(chain);
        let sub_before = sub.clone();
        let mut step = p.clone();
        step.take(flag);
        let either = matches!(p.peek("Origin"), Some("Hand,Graveyard" | "Graveyard,Hand"));
        let read = if either && api == "ChangeZone" {
            self.zones_captured_steps(api, p, sub, line, chain)
                .and_then(|then| {
                    step.take("Origin");
                    step.take("IsCurse");
                    let destination = step.take("Destination")?;
                    self.zones_from_either(&mut step, &destination, &then, line)
                })
                .filter(|_| step.exhausted())
        } else {
            self.zones_first(api, &mut step, sub.as_deref(), line)
                .filter(|_| step.exhausted())
                .and_then(|(seen, first)| {
                    let captured = self.zones_captured(api, p, &first, sub, line, chain)?;
                    Some(seen.into_iter().chain([captured]).collect())
                })
        };
        if read.is_none() {
            self.put_back(&before, chain);
            *sub = sub_before;
        }
        read
    }

    /// The effects of such a step: what only shows cards, and what moves the
    /// ones the next steps speak of.
    fn zones_first(
        &mut self,
        api: &str,
        p: &mut Params,
        next: Option<&str>,
        line: Line<'_>,
    ) -> Option<(Vec<String>, Vec<String>)> {
        if api == "Discard" {
            let mut effects = self.zones_discard(p, line)?;
            let first = effects.split_off(1);
            return Some((effects, first));
        }
        if api == "Play" {
            return Some((vec![], vec![self.zones_offer(p, line)?]));
        }
        if api == "ChooseCard" && p.peek("ChoiceZone") == Some("Hand") {
            return Some((vec![], self.zones_chooses_from_their_hand(p)?));
        }
        if api != "ChangeZone" {
            return None;
        }
        p.take("IsCurse");
        p.take("SelectPrompt");
        p.claim_label("ChangeTypeDesc", "ChangeType");
        match (p.peek("Origin")?, p.peek("Destination")?) {
            ("Hand", "Exile") if line.targets_here && line.targets_one_player() => {
                p.take("Origin");
                p.take("Destination");
                self.zones_exiles_from_their_hand(p)
            }
            ("Graveyard", "Exile") if p.has("Defined") => {
                p.take("Origin");
                p.take("Destination");
                Some((vec![], self.zones_exile_the_dead(p)?))
            }
            ("Graveyard", "Battlefield") if p.has("Optional") => {
                Some((vec![], self.zones_may_return_if(p, line)?))
            }
            ("Hand", "Exile") if p.peek("Chooser") == Some("TriggeredTarget") => {
                Some((vec![], self.zones_player_exiles_own(p, line)?))
            }
            ("Hand", "Exile") if line.target.is_none() => {
                p.take("Origin");
                p.take("Destination");
                Some((vec![], self.zones_own_hand_to_exile(p)?))
            }
            ("Hand", "Battlefield") if line.targets_one_player() => {
                self.zones_put_from_their_hand(p)
            }
            // "That player may exile it", of a spell.
            ("Stack", "Exile")
                if p.peek("Chooser") == Some("TargetedController")
                    && line
                        .target
                        .is_some_and(|target| target.starts_with("TargetSpec::Spell(")) =>
            {
                p.take("Origin");
                p.take("Destination");
                p.take("Chooser");
                if p.take("Defined").as_deref() != Some("Targeted")
                    || p.take("DefinedPlayer").as_deref() != Some("TargetedController")
                    || p.take("Optional").as_deref() != Some("True")
                {
                    return None;
                }
                let exile = format!(
                    "Effect::MayDoFor {{ player: PlayerRel::ControllerOfTarget, \
                     effects: &[Effect::exile({})] }}",
                    line.target?
                );
                Some((vec![], vec![exile]))
            }
            ("Battlefield", "Library") if p.peek("Chooser") == Some("TargetedOwner") => {
                Some((vec![], self.zones_owner_may_keep_on_top(p, line)?))
            }
            ("Stack", "Exile") => Some((vec![], self.zones_may_exile_own_spell(p, line)?)),
            ("Battlefield", "Exile") if line.one_target && self.zones_speaks_of_exiled(next) => {
                p.take("Origin");
                p.take("Destination");
                Some((vec![], vec![format!("Effect::exile({})", line.target?)]))
            }
            _ => None,
        }
    }

    /// Whether the step behind an exile lets somebody play the card on terms
    /// of its own, or searches for the others with its name.
    fn zones_speaks_of_exiled(&self, next: Option<&str>) -> bool {
        self.named_step(next)
            .is_some_and(|(api, step)| api == "Effect" && self.zones_has_play_terms(&step))
            || self.zones_are_by_name_steps(next)
    }

    /// "You may cast a permanent spell from your hand. If you don't, …": the
    /// offer asks by itself, and a question before it would take the second
    /// sentence away from the player who says no to it.
    /// A card from outside the game is offered in one question too, and so
    /// are cards of a hand.
    pub(super) fn zones_asks_by_itself(effects: &[String]) -> bool {
        let [offer] = effects else {
            return false;
        };
        if offer.starts_with("Effect::WishFromOutside {") {
            return offer.contains("may: true");
        }
        // Each pick may be left, and nothing else happens.
        if offer.starts_with("Effect::PickEach { from: PickFrom::Zone(") {
            return offer.contains("], rest: ChooseMove::None }");
        }
        offer
            .strip_prefix("Effect::CaptureAffected { first: &[Effect::Play {")
            .and_then(|offer| offer.split_once(" }], then: &["))
            .is_some_and(|(play, then)| {
                play.contains("optional: true")
                    && !play.contains("Effect::")
                    && then.starts_with(
                        "Effect::IfCondition { condition: Condition::AmountCompare { \
                         left: &Amount::RememberedCount, op: AmountCmp::Equal, \
                         right: &Amount::Fixed(0) }",
                    )
            })
    }

    /// One offer to play cards, and nothing beside it: only then does the
    /// ability remember what was played, and no cost paid for it.
    fn zones_offer(&mut self, p: &mut Params, line: Line<'_>) -> Option<String> {
        let mut played =
            self.play_effect(p, line.target, line.targets_here, line.targets_one_player())?;
        (played.len() == 1 && played[0].starts_with("Effect::Play {")).then(|| played.remove(0))
    }

    /// "You may cast an artifact, instant, or sorcery spell from your
    /// graveyard. If an instant or sorcery spell cast this way would be put
    /// into your graveyard, exile it instead."
    fn zones_offer_with_detour(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if p.take("ReplaceGraveyard")? != "Exile" {
            return None;
        }
        let kinds = p.take("ReplaceGraveyardValid")?;
        if !self.zones_prints(&[
            " spell cast this way would be put into your graveyard, exile it instead",
            " spell cast this way would be put into a graveyard, exile it instead",
        ]) {
            return None;
        }
        let filter = self.filter_expr_in_zone(&kinds, true)?;
        let name = self.body.filter_static("SPELLS", &filter);
        let offer = self.zones_offer(p, line)?;
        Some(vec![captured(
            &offer,
            &format!(
                "Effect::ForEachRemembered {{ filter: &{name}, effects: \
                 &[{}] }}",
                detour("Exile")
            ),
        )])
    }

    /// Whether a step sends the spell just cast elsewhere than a graveyard.
    pub(super) fn zones_is_detour(&self, p: &Params) -> bool {
        self.capture_scope.is_some()
            && p.has("ReplacementEffects")
            && p.peek("RememberObjects") == Some("Remembered")
            && !["StaticAbilities", "Triggers", "Abilities"]
                .iter()
                .any(|key| p.has(key))
    }

    /// "If that spell would be put into a graveyard, put it on the bottom of
    /// its owner's library instead."
    fn zones_detour(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        p.take("RememberObjects");
        let (event, mut moved) = self.named_step(p.take("ReplacementEffects").as_deref())?;
        let (api, mut put) = self.named_step(moved.take("ReplaceWith").as_deref())?;
        let sub = p.take("SubAbility");
        if !matches!(p.take("ExileOnMoved").as_deref(), None | Some("Stack"))
            || !p.exhausted()
            || event != "Moved"
            || moved.take("ValidLKI").or_else(|| moved.take("ValidCard"))? != "Card.IsRemembered"
            || moved.take("Origin")? != "Stack"
            || moved.take("Destination")? != "Graveyard"
            || !moved.exhausted()
            || api != "ChangeZone"
            || put.take("Defined")? != "ReplacedCard"
            || put.take("Origin")? != "Stack"
        {
            return None;
        }
        let to = match (
            put.take("Destination")?.as_str(),
            put.take("LibraryPosition"),
        ) {
            ("Library", Some(at))
                if at == "-1"
                    && self
                        .zones_prints(&["put it on the bottom of its owner's library instead"]) =>
            {
                "LibraryBottom"
            }
            ("Exile", None) if self.zones_prints(&["exile it instead"]) => "Exile",
            _ => return None,
        };
        // The effect ends itself once it has acted.
        if let Some(next) = put.take("SubAbility") {
            let (api, mut ends) = self.named_step(Some(&next))?;
            if api != "ChangeZone"
                || ends.take("Defined")? != "Self"
                || ends.take("Origin")? != "Command"
                || ends.take("Destination")? != "Exile"
                || !ends.exhausted()
            {
                return None;
            }
        }
        if !put.exhausted() {
            return None;
        }
        chain.effects.push(for_each_remembered(&detour(to)));
        self.chain_sub_ability(sub, chain)
    }

    /// "Choose target spell an opponent controls. That player may exile it."
    fn zones_may_exile_own_spell(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if !line.one_target
            || !self.zones_prints(&["that player may exile it"])
            || p.take("Defined").as_deref() != Some("Targeted")
            || p.take("DefinedPlayer").as_deref() != Some("TargetedController")
            || p.take("Chooser").as_deref() != Some("TargetedController")
            || p.take("Optional").as_deref() != Some("True")
        {
            return None;
        }
        p.take("Origin");
        p.take("Destination");
        let spell = line
            .target
            .filter(|target| target.starts_with("TargetSpec::Spell"))?;
        Some(vec![format!(
            "Effect::MayDoFor {{ player: PlayerRel::ControllerOfTarget, \
             effects: &[Effect::exile({spell})] }}"
        )])
    }

    /// The zones an activated ability works from, "your graveyard or exile"
    /// among them, which the script says in two words.
    pub(super) fn zones_activation_zone(p: &mut Params) -> Option<String> {
        let zone = p.take("ActivationZone");
        if zone.as_deref() == Some("Graveyard")
            && p.peek("AdditionalActivationZone") == Some("Exile")
        {
            p.take("AdditionalActivationZone");
            return Some("Graveyard,Exile".to_string());
        }
        zone
    }

    /// "Return this card from your graveyard or from exile to the
    /// battlefield tapped."
    fn zones_self_from_exile(p: &mut Params, from: &str) -> Option<Vec<String>> {
        match p.take("Defined").as_deref() {
            Some("Self") => {}
            None if !SUBJECT_KEYS.iter().any(|key| p.has(key)) => {}
            _ => return None,
        }
        let tapped = match p.take("Tapped").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let origin = (from == "Exile").then_some("ZoneRef::Exile");
        Some(vec![Self::format_move_and_modify(
            "MoveSubject::Target(TargetSpec::ThisObject)",
            origin,
            false,
            false,
            tapped,
            None,
            None,
            &[],
            "Duration::Indefinitely",
        )])
    }

    /// Whether this step lets somebody play the cards the ability remembers
    /// on terms a plain [`ExilePermission`](super::effects) does not have: a
    /// number of uses, a price of its own, or terms for lands.
    pub(super) fn zones_is_play_remembered(&self, p: &Params) -> bool {
        self.capture_scope.is_some() && self.zones_has_play_terms(p)
    }

    fn zones_has_play_terms(&self, p: &Params) -> bool {
        if self.has_linked_exile_reader()
            || p.has("Abilities")
            || !matches!(
                p.peek("RememberObjects"),
                Some("Remembered" | "RememberedCard")
            )
        {
            return false;
        }
        let Some(statics) = p.peek("StaticAbilities") else {
            return false;
        };
        statics.contains(',')
            || p.has("Triggers")
            || self.svars.get(statics.trim()).is_some_and(|body| {
                body.contains("MayPlayLimit$")
                    || body.contains("MayPlayAltManaCost$")
                    // A card milled this way is played from the graveyard.
                    || body.contains("AffectedZone$ Graveyard,Exile")
            })
    }

    /// The same with the card imprinted instead of remembered: "You may exile
    /// a nonland card from it. For as long as that card remains exiled, its
    /// owner may play it."
    fn zones_exile_and_let_play(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        p.take("Imprint");
        let (api, mut step) = self.named_step(p.take("SubAbility").as_deref())?;
        if api != "Effect"
            || p.peek("Destination") != Some("Exile")
            || step.take("RememberObjects").as_deref() != Some("Imprinted")
        {
            return None;
        }
        set(&mut step, "RememberObjects", "Remembered");
        if !self.zones_has_play_terms(&step) {
            return None;
        }
        let start = chain.effects.len();
        self.chain(&spec_of("ChangeZone", p), chain)?;
        let first = chain.effects.split_off(start);
        let then = self.zones_play_remembered(&mut step)?;
        let sub = step.take("SubAbility");
        if first.is_empty() || !step.exhausted() {
            return None;
        }
        chain
            .effects
            .push(captured(&first.join(", "), &then.join(", ")));
        self.chain_sub_ability(sub, chain)
    }

    /// "You may play one of those cards", "its owner may play it. A spell
    /// cast this way costs {2} more to cast.": reads the whole permission.
    fn zones_play_remembered(&mut self, p: &mut Params) -> Option<Vec<String>> {
        p.take("RememberObjects");
        p.take("Name");
        if !matches!(
            p.take("ForgetOnMoved")
                .or_else(|| p.take("ExileOnMoved"))
                .as_deref(),
            None | Some("Exile" | "Graveyard,Exile")
        ) {
            return None;
        }
        let duration = match p.take("Duration").as_deref() {
            None | Some("EndOfTurn" | "UntilEndOfTurn") => "Duration::UntilEndOfTurn",
            Some("UntilTheEndOfYourNextTurn") => "Duration::UntilEndOfYourNextTurn",
            Some("UntilYourNextTurn") => "Duration::UntilYourNextTurn",
            Some("AsLongAsControl") if !self.on_a_spell => "Duration::WhileYouControlSource",
            Some("Permanent") if self.zones_prints(&["remains exiled", "remain exiled"]) => {
                "Duration::Indefinitely"
            }
            Some(_) => return None,
        };
        let names = p.take("StaticAbilities")?;
        let mut names = names.split(',').map(str::trim);
        let (mut terms, own_limit) = self.zones_play_terms(names.next()?)?;
        let mut surcharge = None;
        if let Some(name) = names.next() {
            surcharge = Some(self.zones_play_surcharge(name)?);
        }
        if names.next().is_some() {
            return None;
        }
        let limit = match (own_limit, p.take("Triggers")) {
            (limit, None) => limit,
            (None, Some(triggers)) if self.zones_ends_when_played(&triggers) => Some(1),
            _ => return None,
        };
        // The number is printed as a word, and has to agree.
        if limit.is_some_and(|limit| !match limit {
            1 => self.zones_prints(&[
                "one of those cards",
                "one of these cards",
                "one of the exiled cards",
                "a spell from among",
                "an instant or sorcery spell from among",
                "an artifact spell from among",
                "a creature spell from among",
            ]),
            2 => self.zones_prints(&["up to two of those cards", "up to two spells"]),
            _ => false,
        }) {
            return None;
        }
        if let Some(replacements) = p.take("ReplacementEffects") {
            if !self.zones_played_lands_tapped(&replacements) {
                return None;
            }
            terms
                .grant
                .push_str(".riding(ZonePlayCastRider::LandsEnterTapped)");
        }
        let limit = limit.map_or("None".to_string(), |n| format!("Some({n})"));
        let play = |grant: &str| {
            format!(
                "Effect::PlayRemembered {{ filter: {}, grant: {grant}, duration: {duration}, \
                 limit: {limit} }}",
                terms.filter
            )
        };
        let Some((more, by_opponents)) = surcharge else {
            let owners = if terms.owners {
                ".to_owners(PlayerRel::EachPlayer)"
            } else {
                ""
            };
            return Some(vec![play(&format!("{}{owners}", terms.grant))]);
        };
        if terms.priced || !terms.owners && by_opponents {
            return None;
        }
        let priced = format!(
            "{}.priced(AltCastPrice::NormalPlus(Cost {{ mana: mana!(\"{{{more}}}\"), parts: &[] }}))",
            terms.grant
        );
        Some(match (terms.owners, by_opponents) {
            (false, _) => vec![play(&priced)],
            (true, false) => vec![play(&format!("{priced}.to_owners(PlayerRel::EachPlayer)"))],
            (true, true) => vec![
                play(&format!("{}.to_owners(PlayerRel::You)", terms.grant)),
                play(&format!("{priced}.to_owners(PlayerRel::EachOpponent)")),
            ],
        })
    }

    /// The permission itself, and how many of the cards it opens.
    fn zones_play_terms(&mut self, name: &str) -> Option<(PlayTerms, Option<u8>)> {
        let body = self.svars.get(name)?.clone();
        let (mode, mut s) = Params::parse(&body)?;
        s.drop_prose();
        s.take("Secondary");
        if mode != "Continuous"
            || s.take("MayPlay").as_deref() != Some("True")
            || !matches!(s.take("EffectZone").as_deref(), None | Some("Command"))
        {
            return None;
        }
        let zones = match s.take("AffectedZone")?.as_str() {
            "Exile" | "Exile,Stack" => "",
            "Graveyard,Exile" => {
                ".from_zones(AltCastZones::Zones(&[ZoneRef::Graveyard, ZoneRef::Exile]))"
            }
            _ => return None,
        };
        let (filter, lands) = self.zones_played_cards(&s.take("Affected")?)?;
        let mut grant = String::from("ZonePlayGrant::exiled()");
        if lands {
            if self.zones_only_casts() {
                return None;
            }
            grant.push_str(".with_lands()");
        }
        grant.push_str(zones);
        let free = match s.take("MayPlayWithoutManaCost").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let life = match s.take("MayPlayAltManaCost").as_deref() {
            None => false,
            Some("PayLife<ConvertedManaCost>") if !free => self
                .zones_prints(&[
                    "pay life equal to its mana value rather than",
                    "pay life equal to that spell's mana value rather than",
                ])
                .then_some(true)?,
            Some(_) => return None,
        };
        if free {
            grant.push_str(".priced(AltCastPrice::Mana(ManaCost::ZERO))");
        } else if life {
            grant.push_str(".priced(AltCastPrice::PayLifeEqualToManaValue)");
        }
        let any_type = s.take("MayPlayIgnoreType").is_some();
        let any_color = s.take("MayPlayIgnoreColor").is_some();
        match (any_type, any_color) {
            (false, false) => {}
            (true, false) if self.zones_prints(&["mana of any type"]) => {
                grant.push_str(".spending(ZonePlayManaSpending::AnyType)");
            }
            (false, true) if self.zones_prints(&["mana of any color"]) => {
                grant.push_str(".spending(ZonePlayManaSpending::AnyColor)");
            }
            _ => return None,
        }
        let owners = match s.take("MayPlayPlayer").as_deref() {
            None | Some("You") => false,
            Some("CardOwner") => self
                .zones_prints(&["its owner may", "may play that card"])
                .then_some(true)?,
            Some(_) => return None,
        };
        let limit = match s.take("MayPlayLimit") {
            None => None,
            Some(n) => Some(n.trim().parse::<u8>().ok().filter(|n| *n > 0)?),
        };
        s.exhausted().then_some((
            PlayTerms {
                filter,
                grant,
                priced: free || life,
                owners,
            },
            limit,
        ))
    }

    /// Which of the remembered cards: the filter, and whether lands count.
    fn zones_played_cards(&mut self, affected: &str) -> Option<(String, bool)> {
        let mut kinds = Vec::new();
        let mut lands = true;
        for card in affected.split(',') {
            let mut parts = card.split(['.', '+']).map(str::trim);
            let base = parts.next()?;
            let (mut marked, mut rest) = (false, Vec::new());
            for part in parts {
                match part {
                    "IsRemembered" => marked = true,
                    "nonLand" | "!Land" => lands = false,
                    other if other.contains("Remembered") => return None,
                    other => rest.push(other),
                }
            }
            if !marked {
                return None;
            }
            if base != "Card" {
                lands = false;
            }
            if base != "Card" || !rest.is_empty() {
                kinds.push(if rest.is_empty() {
                    base.to_string()
                } else {
                    format!("{base}.{}", rest.join("+"))
                });
            } else if affected.contains(',') {
                return None;
            }
        }
        if kinds.is_empty() {
            return Some(("&Filter::Any".to_string(), lands));
        }
        // "An artifact spell": a land is none, whatever else it is.
        if lands {
            return None;
        }
        let kind = self.filter_expr_in_zone(&kinds.join(","), true)?;
        let filter = format!("Filter::And(&[Filter::Reference, {kind}])");
        let name = self.body.filter_static("PLAY", &filter);
        Some((format!("&{name}"), false))
    }

    /// "A spell cast this way costs {2} more to cast."
    fn zones_play_surcharge(&self, name: &str) -> Option<(u8, bool)> {
        let (mode, mut s) = Params::parse(self.svars.get(name)?)?;
        s.drop_prose();
        s.take("Secondary");
        if mode != "RaiseCost"
            || s.take("ValidCard").as_deref()
                != Some("Card.IsRemembered+CastSa Spell.MayPlaySource")
            || s.take("Type").as_deref() != Some("Spell")
            || !matches!(s.take("AffectedZone").as_deref(), None | Some("Exile"))
            || !self.zones_prints(&["this way costs {"])
        {
            return None;
        }
        let by_opponents = match s.take("Activator").as_deref() {
            None => false,
            Some("Opponent") => true,
            Some(_) => return None,
        };
        let more = s.take("Amount")?.trim().parse().ok().filter(|n| *n > 0)?;
        s.exhausted().then_some((more, by_opponents))
    }

    /// The two silent triggers that end a permission once a card was cast or
    /// played as a land with it.
    fn zones_ends_when_played(&self, triggers: &str) -> bool {
        let (mut cast, mut played) = (false, false);
        for name in triggers.split(',') {
            let Some((mode, mut t)) = self
                .svars
                .get(name.trim())
                .and_then(|body| Params::parse(body))
            else {
                return false;
            };
            t.drop_prose();
            let valid = match mode.as_str() {
                "SpellCast" => {
                    cast = true;
                    matches!(
                        t.take("ValidActivatingPlayer").as_deref(),
                        None | Some("You")
                    ) && t.take("ValidCard").as_deref() == Some("Card.IsRemembered")
                }
                "LandPlayed" => {
                    played = true;
                    t.take("ValidCard").as_deref() == Some("Land.IsRemembered")
                }
                _ => false,
            };
            let ends = t
                .take("Execute")
                .and_then(|step| self.named_step(Some(&step)))
                .is_some_and(|(api, mut step)| {
                    api == "ChangeZone"
                        && matches!(step.take("Defined").as_deref(), None | Some("Self"))
                        && step.take("Origin").as_deref() == Some("Command")
                        && step.take("Destination").as_deref() == Some("Exile")
                        && step.exhausted()
                });
            t.take("Static");
            if !valid
                || !ends
                || t.take("TriggerZones").as_deref() != Some("Command")
                || !t.exhausted()
            {
                return false;
            }
        }
        cast && played
    }

    /// "Each land played this way enters tapped."
    fn zones_played_lands_tapped(&self, name: &str) -> bool {
        let Some((event, mut r)) = self
            .svars
            .get(name.trim())
            .and_then(|body| Params::parse(body))
        else {
            return false;
        };
        r.drop_prose();
        r.take("ReplacementResult");
        event == "Moved"
            && self.zones_prints(&["played this way enters tapped"])
            && r.take("ValidCard").as_deref() == Some("Land.IsRemembered")
            && r.take("ValidCause").as_deref() == Some("LandAbility.MayPlaySource")
            && r.take("Destination").as_deref() == Some("Battlefield")
            && r.take("ReplaceWith")
                .and_then(|step| self.named_step(Some(&step)))
                .is_some_and(|(api, mut step)| {
                    api == "Tap"
                        && step.take("ETB").as_deref() == Some("True")
                        && step.take("Defined").as_deref() == Some("ReplacedCard")
                        && step.exhausted()
                })
            && r.exhausted()
    }

    /// Whether a step of this card gives suspend to cards in exile.
    fn zones_grants_suspend(&self) -> bool {
        self.zones_prints(&["gains suspend"])
            && self
                .svars
                .values()
                .any(|body| body.contains("KW$ Suspend") && body.contains("PumpZone$ Exile"))
    }

    /// "Exile that card with three time counters on it. If it doesn't have
    /// suspend, it gains suspend.": takes the counters off the exile, for the
    /// next step to give them with suspend.
    fn zones_time_counters_apart(&self, api: &str, p: &mut Params) -> Option<String> {
        if api != "ChangeZone"
            || p.peek("Destination") != Some("Exile")
            || p.peek("WithCountersType") != Some("TIME")
            || p.peek("RememberChanged") != Some("True")
            || !self.zones_grants_suspend()
            || !self
                .named_step(p.peek("SubAbility"))
                .is_some_and(|(api, step)| {
                    matches!(api.as_str(), "Pump" | "PumpAll") && step.peek("KW") == Some("Suspend")
                })
        {
            return None;
        }
        p.take("WithCountersType");
        Some(
            p.take("WithCountersAmount")
                .unwrap_or_else(|| "1".to_string()),
        )
    }

    /// "Put three time counters on it", where "it" is a card this
    /// resolution exiled.
    fn zones_counters_in_exile(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if !self.zones_captured_in_exile() || p.take("Defined")? != "Remembered" {
            return None;
        }
        let kind = super::counter_kind(&p.take("CounterType")?)?;
        let count = p.take("CounterNum").unwrap_or_else(|| "1".to_string());
        let counters = self.zones_counters_on_exiled(&kind, &count)?;
        Some(vec![for_each_remembered(&counters)])
    }

    /// Whether what the ability remembers lies in exile.
    fn zones_captured_in_exile(&self) -> bool {
        self.capture_scope.as_ref().is_some_and(|scope| {
            scope.captured_zone == Some("ZoneSel::ExileAll") || self.zones_grants_suspend()
        })
    }

    /// Whether the line puts counters on cards the ability has exiled.
    fn zones_counts_on_exiled(&self, spec: &str) -> bool {
        self.zones_captured_in_exile()
            && Params::parse(spec).is_some_and(|(api, p)| {
                api == "PutCounter" && p.peek("Defined") == Some("Remembered")
            })
    }

    fn zones_counters_on_exiled(&mut self, kind: &str, count: &str) -> Option<String> {
        let its_mana_value = self
            .svars
            .get(count.trim())
            .is_some_and(|body| body.trim() == "Remembered$CardManaCost");
        let amount = if its_mana_value {
            "Amount::EventManaValue".to_string()
        } else {
            self.amount_or_count_ext(count)?
        };
        Some(format!(
            "Effect::CountersInExile {{ card: TargetSpec::EventObject, kind: {kind}, \
             amount: {amount} }}"
        ))
    }

    /// "If it doesn't have suspend, it gains suspend."
    fn zones_gains_suspend(&mut self, p: &mut Params) -> Option<Vec<String>> {
        self.capture_scope.as_ref()?;
        if p.take("KW")? != "Suspend"
            || p.take("PumpZone")? != "Exile"
            || p.take("Duration")? != "Permanent"
            || !self.zones_prints(&["gains suspend"])
        {
            return None;
        }
        let named = match p.take("ValidCards") {
            Some(valid) => valid == "Card.IsRemembered+withoutSuspend",
            None => matches!(
                p.take("Defined")?.as_str(),
                "Remembered" | "Remembered.withoutSuspend"
            ),
        };
        // Giving it to a card that has it changes nothing.
        if !named
            || !matches!(
                p.take("ConditionDefined").as_deref(),
                None | Some("Remembered")
            )
            || !matches!(
                p.take("ConditionPresent").as_deref(),
                None | Some("Card.withoutSuspend")
            )
        {
            return None;
        }
        let mut effects = Vec::new();
        if let Some(count) = self.time_counters.clone() {
            effects.push(self.zones_counters_on_exiled("CounterKind::Time", &count)?);
        }
        effects.push("Effect::GainSuspend { card: TargetSpec::EventObject }".to_string());
        Some(vec![for_each_remembered(&effects.join(", "))])
    }

    /// Reads the steps behind `first` with its cards remembered.
    fn zones_captured(
        &mut self,
        api: &str,
        said: &Params,
        first: &[String],
        sub: &mut Option<String>,
        line: Line<'_>,
        chain: &mut Chain,
    ) -> Option<String> {
        let then = self.zones_captured_steps(api, said, sub, line, chain)?;
        Some(captured(&first.join(", "), &then.join(", ")))
    }

    /// The steps that speak of the cards of the line `said`.
    fn zones_captured_steps(
        &mut self,
        api: &str,
        said: &Params,
        sub: &mut Option<String>,
        line: Line<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let next = sub.take()?;
        let flags = LineFlags {
            targets_here: line.targets_here,
            targets_a_player: line.one_player(),
            single_target: line.one_target,
            prior_target_used: !line.targets_here && !chain.effects.is_empty(),
        };
        let scope =
            Self::compute_capture_scope(api, said, line.target, flags, chain, self.in_delayed);
        let mut then = chain.clone();
        then.effects.clear();
        let mut seen = BTreeSet::new();
        let outer = self.capture_scope.replace(scope);
        let walked = self.wave27c_walk_capture_then(next.trim(), &mut then, &mut seen);
        self.capture_scope = outer;
        let (forgets, after) = walked?;
        // What an ability remembers and never forgets would still be there
        // the next time it resolves.
        let ends =
            forgets || api == "Play" && self.zones_prints(&["if that spell would be put into "]);
        if then.effects.is_empty()
            || (!ends
                && ((!self.on_a_spell && !self.preceded_by_cleanup)
                    || self.wave27c_has_unvisited_remembered(&seen)))
        {
            return None;
        }
        let effects = std::mem::replace(&mut then.effects, chain.effects.clone());
        *chain = then;
        *sub = after;
        Some(effects)
    }

    /// "Whenever a creature dies, exile it": the card that went to the
    /// graveyard, and no other object it became since (CR 400.7).
    fn zones_exile_the_dead(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if !self.trigger_changes_zone_to_graveyard
            || !matches!(
                p.take("Defined")?.as_str(),
                "TriggeredNewCardLKICopy" | "TriggeredCard" | "TriggeredNewCard"
            )
            || self.zones_card_links_exile()
            || !self.zones_prints(&["exile it", "exile that card"])
        {
            return None;
        }
        self.exiled_the_event_card = Some(false);
        Some(vec![
            "Effect::exile_linked(TargetSpec::EventObject)".to_string(),
        ])
    }

    /// "Create a token that's a copy of that creature", about one that died
    /// and whose card is in exile by now.
    pub(super) fn zones_copies_what_died(&self) -> bool {
        self.trigger_changes_zone_to_graveyard
            && !self.is_own_burial_trigger
            && self.zones_prints(&[" dies, "])
            && self.zones_prints(&["create a token that's a copy of that creature"])
    }

    /// "If it has mana value 3 or less, you may put it onto the
    /// battlefield."
    fn zones_may_return_if(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        if p.take("Optional").as_deref() != Some("True")
            || p.take("ConditionDefined").as_deref() != Some("Targeted")
            || !line.targets_here
            || !line.one_target
            || !self.zones_prints(&["you may put it onto the battlefield"])
        {
            return None;
        }
        let filter = self.filter_expr_in_zone(&p.take("ConditionPresent")?, true)?;
        p.take("ConditionDescription");
        let back = self.effect_of_inner(
            "ChangeZone",
            p,
            line.target,
            LineFlags {
                targets_here: true,
                targets_a_player: false,
                single_target: true,
                prior_target_used: false,
            },
        )?;
        let name = self.body.filter_static("IS", &filter);
        Some(vec![format!(
            "Effect::IfTargetMatchesElse {{ filter: &{name}, \
             then: &[Effect::MayDo {{ effects: &[{}] }}], otherwise: &[] }}",
            back.join(", ")
        )])
    }

    /// "That player exiles a card from their hand."
    fn zones_player_exiles_own(&self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        p.take("Origin");
        p.take("Destination");
        let player = self.zones_struck_player(p, line)?;
        if p.take("DefinedPlayer").as_deref() != Some("TriggeredTarget")
            || p.take("Mandatory").as_deref() != Some("True")
            || !matches!(p.take("Hidden").as_deref(), None | Some("True"))
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !matches!(p.take("ChangeType").as_deref(), None | Some("Card"))
            || self.zones_card_links_exile()
            || !self.zones_prints(&["that player exiles a card from their hand"])
        {
            return None;
        }
        Some(vec![format!(
            "Effect::ChooseCard {{ chooser: {player}, zone: ChooseZone::Hand({player}), \
             filter: &Filter::Any, min: 1, max: Amount::Fixed(1), movement: ChooseMove::Exile, \
             then: &[] }}"
        )])
    }

    /// The player this ability's damage was dealt to, who chooses.
    fn zones_struck_player(&self, p: &mut Params, line: Line<'_>) -> Option<&'static str> {
        let who = p.take("Chooser")?;
        if line.target.is_some() {
            return None;
        }
        self.wave11_player_of_line(Some(&who), None, false)
            .filter(|who| *who == "PlayerRel::DamagedPlayer")
    }

    /// "Target opponent reveals their hand. You may put a creature card from
    /// it onto the battlefield under your control."
    fn zones_put_from_their_hand(&mut self, p: &mut Params) -> Option<(Vec<String>, Vec<String>)> {
        p.take("Origin");
        p.take("Destination");
        if p.take("GainControl").as_deref() != Some("True")
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !matches!(p.take("Optional").as_deref(), None | Some("True"))
            || !matches!(p.take("Chooser").as_deref(), None | Some("You"))
            || !self.zones_prints(&["reveals their hand. you may put a"])
            || !self.zones_prints(&["card from it onto the battlefield under your control"])
        {
            return None;
        }
        let valid = p.take("ChangeType")?;
        if !Self::is_permanent_card_filter(&valid) {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("PUT", &filter);
        Some((
            vec!["Effect::RevealHand { who: PlayerRel::Chosen }".to_string()],
            vec![format!(
                "Effect::ChooseCard {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::Chosen), filter: &{name}, min: 0, \
                 max: Amount::Fixed(1), movement: ChooseMove::Battlefield {{ tapped: false }}, \
                 then: &[] }}"
            )],
        ))
    }

    /// "Return target card from your graveyard to the battlefield. If a
    /// creature enters this way, it enters with an additional +1/+1 counter
    /// on it."
    fn zones_return_with_more(&mut self, p: &mut Params, chain: &mut Chain) -> Option<()> {
        if chain.target.is_some()
            || !matches!(
                p.take("RememberObjects")?.as_str(),
                "Targeted" | "Targeted & Self"
            )
            || !p.take("ExileOnMoved")?.starts_with("Graveyard")
            || !self.zones_prints(&["it enters with "])
        {
            return None;
        }
        let (event, mut enters) = self.named_step(p.take("ReplacementEffects").as_deref())?;
        let (api, mut put) = self.named_step(enters.take("ReplaceWith").as_deref())?;
        let (moves, mut back) = self.named_step(p.take("SubAbility").as_deref())?;
        let valid = enters.take("ValidCard")?;
        let (base, atoms) = valid.split_once('.')?;
        if !p.exhausted()
            || event != "Moved"
            || atoms != "IsRemembered"
            || enters.take("Destination")? != "Battlefield"
            || enters.take("ReplacementResult")? != "Updated"
            || !enters.exhausted()
            || api != "PutCounter"
            || put.take("Defined")? != "ReplacedCard"
            || put.take("ETB")? != "True"
            || moves != "ChangeZone"
            || back.take("Origin")? != "Graveyard"
            || back.take("Destination")? != "Battlefield"
        {
            return None;
        }
        let kind = counter_kind(put.take("CounterType")?.trim())?;
        let count = self
            .plain_num(put.take("CounterNum").as_deref().unwrap_or("1"))
            .filter(|n| (1..=9).contains(n))?;
        let next = back.take("SubAbility");
        back.claim_label("ValidTgtsDesc", "ValidTgts");
        let valid = back.take("ValidTgts")?;
        set(&mut back, "Origin", "Graveyard");
        self.chain_target("ChangeZone", &mut back, &valid, chain, None)?;
        back.take("Origin");
        if !put.exhausted() || !back.exhausted() || !Self::zones_aims_at_one(chain) {
            return None;
        }
        let target = chain
            .target
            .clone()
            .filter(|t| t.starts_with("TargetSpec::CardInGraveyard("))?;
        // What it is on the battlefield decides, not the card (CR 614.12).
        let filter = self.filter_expr(base)?;
        let name = self.body.filter_static("IS", &filter);
        chain.effects.push(format!(
            "Effect::EntersWith {{ filter: &{name}, kind: {kind}, amount: Amount::Fixed({count}), \
             effects: &[{}] }}",
            Self::zones_enter_from_graveyard(&target, None),
        ));
        self.chain_sub_ability(next, chain)
    }

    fn zones_enter_from_graveyard(target: &str, counters: Option<&(String, String)>) -> String {
        Self::format_move_and_modify(
            &format!("MoveSubject::Target({target})"),
            Some("ZoneRef::Graveyard"),
            false,
            false,
            false,
            None,
            counters,
            &[],
            "Duration::Indefinitely",
        )
    }

    /// "If {G} was spent to cast this spell, that creature enters with an
    /// additional +1/+1 counter on it."
    fn zones_return_by_color(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        let target = line
            .target
            .filter(|t| line.one_target && t.starts_with("TargetSpec::CardInGraveyard("))?;
        let color = p.take("ConditionManaNotSpent")?;
        let paid = super::mana_color_const(&color)?;
        let (api, mut more) = self.named_step(sub.take().as_deref())?;
        if !line.targets_here
            || !self.on_a_spell
            || api != "ChangeZone"
            || more.take("Defined")? != "Targeted"
            || more.take("Origin")? != "Graveyard"
            || more.take("Destination")? != "Battlefield"
            || more.take("ConditionManaSpent")? != color
            || !self.zones_prints(&["enters with an additional "])
        {
            return None;
        }
        let counters = self.take_with_counters_amount(&mut more).ok()??;
        *sub = more.take("SubAbility");
        if !more.exhausted() {
            return None;
        }
        Some(vec![format!(
            "Effect::IfCondition {{ condition: \
             Condition::AmountAtLeast(Amount::ManaColorSpentToCast({paid}), 1), then: &[{}], \
             otherwise: &[{}] }}",
            Self::zones_enter_from_graveyard(target, Some(&counters)),
            Self::zones_enter_from_graveyard(target, None),
        )])
    }

    /// "That player returns a permanent they control to its owner's hand."
    fn zones_player_bounces_own(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        let player = self.zones_struck_player(p, line)?;
        let valid = p.take("ChangeType")?;
        let base = valid.strip_suffix(".ControlledBy TriggeredTarget")?;
        if p.take("Hidden").as_deref() != Some("True")
            || p.take("Mandatory").as_deref() != Some("True")
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !self.zones_prints(&["that player returns a"])
        {
            return None;
        }
        let filter = self.filter_expr(base)?;
        let name = self.body.filter_static(
            "CHOOSE",
            &format!("Filter::And(&[{filter}, Filter::ControlledByChooser])"),
        );
        Some(vec![format!(
            "Effect::ChooseCard {{ chooser: {player}, zone: ChooseZone::Battlefield, \
             filter: &{name}, min: 1, max: Amount::Fixed(1), movement: ChooseMove::Hand, \
             then: &[] }}"
        )])
    }

    /// "Mill three cards. You may put a creature card from among the cards
    /// milled this way into your hand. If you don't, …"
    fn zones_mill_and_take(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if p.take("Imprint").as_deref() != Some("True")
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || self.capture_scope.is_some()
            || !self.zones_prints(&["you may put a"])
            || !self.zones_prints(&[
                "from among the cards milled this way into your hand. if you don't, ",
            ])
        {
            return None;
        }
        let count = u8::try_from(self.plain_num(p.take("NumCards").as_deref().unwrap_or("1"))?)
            .ok()
            .filter(|n| *n > 0)?;
        let (api, mut take) = self.named_step(sub.take().as_deref())?;
        if api != "ChangeZone"
            || !take
                .take("Origin")?
                .split(',')
                .any(|zone| zone == "Graveyard")
            || take.take("Destination")? != "Hand"
            || take.take("RememberChanged")? != "True"
            || take.take("Hidden")? != "True"
            || take.take("Optional")? != "True"
            || !matches!(take.take("ChangeNum").as_deref(), None | Some("1"))
        {
            return None;
        }
        let valid = take.take("ChangeType")?;
        let (base, atoms) = valid.split_once('.')?;
        let kept: Vec<&str> = atoms
            .split('+')
            .filter(|atom| !matches!(*atom, "IsImprinted" | "YouOwn"))
            .collect();
        if !atoms.split('+').any(|atom| atom == "IsImprinted") {
            return None;
        }
        let valid = if kept.is_empty() {
            base.to_string()
        } else {
            format!("{base}.{}", kept.join("+"))
        };
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let (api, mut other) = self.named_step(take.take("SubAbility").as_deref())?;
        if !take.exhausted()
            || other.take("ConditionDefined")? != "Remembered"
            || other.take("ConditionNotPresent")? != "Card"
        {
            return None;
        }
        *sub = other.take("SubAbility");
        self.zones_ends(sub);
        let otherwise = self.zones_apart(&spec_of(&api, &other), chain)?;
        if otherwise.is_empty() {
            return None;
        }
        let name = self.body.filter_static("TAKE", &filter);
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::Mill {{ amount: Amount::Fixed({count}), \
             target: PlayerRel::You }}], then: &[Effect::CaptureAffected {{ \
             first: &[Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
             filter: &{name}, min: 0, max: Amount::Fixed(1), movement: ChooseMove::Hand, \
             then: &[] }}], then: &[Effect::IfCondition {{ \
             condition: Condition::AmountAtLeast(Amount::RememberedCount, 1), then: &[], \
             otherwise: &[{}] }}] }}] }}",
            otherwise.join(", ")
        )])
    }

    /// "That player puts the cards in their hand on the bottom of their
    /// library in any order, then draws that many cards."
    fn zones_hand_to_bottom_and_draw(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let who = p.take("DefinedPlayer")?;
        if p.take("Defined").as_ref() != Some(&who)
            || p.take("Origin")? != "Hand"
            || p.take("Destination")? != "Library"
            || p.take("LibraryPosition")? != "-1"
            || p.take("RememberChanged")? != "True"
            || !matches!(
                p.take("ForgetOtherRemembered").as_deref(),
                None | Some("True")
            )
            || !matches!(p.take("ChangeType").as_deref(), None | Some("Card"))
            || !self.zones_prints(&[
                "puts the cards in their hand on the bottom of their library in any order, \
                 then draws that many cards",
            ])
        {
            return None;
        }
        let player = self
            .wave11_player_of_line(Some(&who), None, false)
            .filter(|who| Self::is_single_player_rel(who))?;
        let (api, mut draw) = self.named_step(sub.take().as_deref())?;
        if api != "Draw"
            || draw.take("Defined").as_ref() != Some(&who)
            || self.svars.get(draw.take("NumCards")?.trim())?.trim() != "Remembered$Amount"
        {
            return None;
        }
        *sub = draw.take("SubAbility");
        self.zones_ends(sub);
        if !draw.exhausted() {
            return None;
        }
        Some(vec![
            format!(
                "Effect::ChooseCardEx {{ chooser: {player}, zone: ChooseZone::Hand({player}), \
                 filter: &Filter::Any, min: 0, max: Amount::Fixed(0), reveal_chosen: false, \
                 movement: ChooseMove::None, \
                 not_chosen_movement: ChooseMove::BottomOfLibraryChosenOrder, then: &[], \
                 for_unchosen: &[] }}"
            ),
            format!(
                "Effect::DrawCardsFor {{ amount: \
                 Amount::ThisWay(ThisWay::PutIntoLibraryFromHand), who: {player} }}"
            ),
        ])
    }

    /// "Put any number of cards from your hand on the bottom of your
    /// library, then draw that many cards plus one."
    fn zones_any_to_bottom_and_draw(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if line.target.is_some()
            || p.take("LibraryPosition")? != "-1"
            || p.take("RememberChanged")? != "True"
            || p.take("ChangeType")? != "Card"
            || p.take("ChangeNum")? != "Count$ValidHand Card.YouOwn"
        {
            return None;
        }
        let (api, mut draw) = self.named_step(sub.take().as_deref())?;
        let (words, amount) = match draw.take("NumCards")?.as_str() {
            "Count$RememberedSize" => (
                "then draw that many cards.",
                "Amount::ThisWay(ThisWay::PutIntoLibraryFromHand)",
            ),
            "Count$RememberedSize/Plus.1" => (
                "then draw that many cards plus one.",
                "Amount::Plus { base: &Amount::ThisWay(ThisWay::PutIntoLibraryFromHand), \
                 offset: 1 }",
            ),
            _ => return None,
        };
        if api != "Draw"
            || !matches!(draw.take("Defined").as_deref(), None | Some("You"))
            || !self.zones_prints(&[&format!(
                "put any number of cards from your hand on the bottom of your library, {words}"
            )])
        {
            return None;
        }
        *sub = draw.take("SubAbility");
        self.zones_ends(sub);
        draw.exhausted().then(|| {
            vec![
                "Effect::PutAnyFromHandOnBottom".to_string(),
                format!("Effect::DrawCards {{ amount: {amount} }}"),
            ]
        })
    }

    /// "Counter target spell. If that spell is countered this way, its
    /// controller may put a creature card from their hand onto the
    /// battlefield."
    fn zones_countered_then(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if !line.targets_here
            || !line.one_target
            || p.take("RememberCountered").as_deref() != Some("True")
            || !self
                .zones_prints(&["if that spell is countered this way, its controller may put a"])
        {
            return None;
        }
        let counter = self.effect_of_inner(
            "Counter",
            p,
            line.target,
            LineFlags {
                targets_here: true,
                targets_a_player: false,
                single_target: true,
                prior_target_used: false,
            },
        )?;
        let (api, mut put) = self.named_step(sub.take().as_deref())?;
        if api != "ChangeZone"
            || put.take("Origin")? != "Hand"
            || put.take("Destination")? != "Battlefield"
            || put.take("DefinedPlayer")? != "TargetedController"
            || put.take("ConditionDefined")? != "Remembered"
            || put.take("ConditionPresent")? != "Card"
            || !matches!(put.take("ConditionCompare").as_deref(), None | Some("GE1"))
            || !matches!(put.take("ChangeNum").as_deref(), None | Some("1"))
        {
            return None;
        }
        let valid = put.take("ChangeType")?;
        if !Self::is_permanent_card_filter(&valid) {
            return None;
        }
        *sub = put.take("SubAbility");
        self.zones_ends(sub);
        if !put.exhausted() {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("PUT", &filter);
        let enter = Self::format_move_and_modify(
            "MoveSubject::Target(TargetSpec::EventObject)",
            Some("ZoneRef::Hand"),
            false,
            true,
            false,
            None,
            None,
            &[],
            "Duration::Indefinitely",
        );
        let mut effects = counter;
        effects.push(format!(
            "Effect::IfCondition {{ condition: \
             Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Countered), 1), \
             then: &[Effect::ChooseCard {{ chooser: PlayerRel::ControllerOfTarget, \
             zone: ChooseZone::Hand(PlayerRel::ControllerOfTarget), filter: &{name}, min: 0, \
             max: Amount::Fixed(1), movement: ChooseMove::None, then: &[{enter}] }}], \
             otherwise: &[] }}"
        ));
        Some(effects)
    }

    /// The chain has one target, and no more.
    pub(super) fn zones_aims_at_one(chain: &Chain) -> bool {
        chain.target_exact.is_none()
            && chain.target_range.is_none()
            && chain.second_target.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && !chain.has_times_kicked_target()
            && chain.target_constraint.is_none()
            && chain.target_up_to.is_none_or(|n| n <= 1)
    }

    /// The step after an exile returns the card only if the target was of a
    /// kind.
    fn zones_asks_before_return(&self, sub: Option<&str>) -> bool {
        self.named_step(sub).is_some_and(|(api, back)| {
            api == "ChangeZone"
                && back.peek("ConditionDefined") == Some("Targeted")
                && back.peek("Defined") == Some("Remembered")
        })
    }

    /// "Exile target creature. If its mana value was 3 or less, return it to
    /// the battlefield tapped under your control. Exile it at the beginning
    /// of the next end step.", and "If you controlled it, return it to the
    /// battlefield tapped. Otherwise, …".
    fn zones_blink_if(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        let target = line.target.filter(|t| {
            line.targets_here && line.one_target && t.starts_with("TargetSpec::Object(")
        })?;
        let remember = if p.has("RememberTargets") {
            "RememberTargets"
        } else {
            "RememberChanged"
        };
        if p.take(remember).as_deref() != Some("True") {
            return None;
        }
        let (_, mut back) = self.named_step(sub.take().as_deref())?;
        back.take("Defined");
        back.take("ConditionDefined");
        let valid = back.take("ConditionPresent")?;
        let tapped = self.zones_prints(&["return it to the battlefield tapped"]);
        if !matches!(back.take("Origin")?.as_str(), "Exile" | "All")
            || back.take("Destination")? != "Battlefield"
            || back.take("GainControl")? != "True"
            || back
                .take("Tapped")
                .is_some_and(|word| word != "True" || !tapped)
            || !(self.zones_prints(&["return it to the battlefield"])
                && self.zones_prints(&["under your control", "if you controlled it, return it"]))
        {
            return None;
        }
        let mut returned = Self::format_move_and_modify(
            &format!("MoveSubject::Target({target})"),
            Some("ZoneRef::Battlefield"),
            true,
            false,
            tapped,
            None,
            None,
            &[],
            "Duration::Indefinitely",
        );
        if let Some(later) = back.take("AtEOT") {
            if later != "Exile"
                || !self.zones_prints(&["exile it at the beginning of the next end step"])
            {
                return None;
            }
            returned = format!(
                "Effect::CaptureAffected {{ first: &[{returned}], then: &[Effect::ForEachRemembered \
                 {{ filter: &Filter::Any, effects: &[Effect::RegisterDelayedTrigger {{ \
                 when: DelayedTriggerWhen::AtStep {{ step: DelayedStep::EndStep, whose: None, \
                 this_turn_only: false, recurring: false }}, condition: None, targets: None, \
                 remember: TriggerRemember::EventObject, \
                 effects: &[Effect::exile(TargetSpec::EventObject)] }}] }}] }}"
            );
        }
        *sub = back.take("SubAbility");
        if !back.exhausted() {
            return None;
        }
        let mut otherwise = vec![format!("Effect::exile({target})")];
        if let Some((api, mut other)) = self.named_step(sub.as_deref())
            && other.has("ConditionPresent")
        {
            if other.take("ConditionDefined")? != "Targeted"
                || other.take("ConditionPresent")? != valid
                || other.take("ConditionCompare")? != "EQ0"
                || !self.zones_prints(&["otherwise, "])
            {
                return None;
            }
            *sub = other.take("SubAbility");
            otherwise.extend(self.zones_apart(&spec_of(&api, &other), chain)?);
        }
        self.zones_ends(sub);
        let filter = self.filter_expr(&valid)?;
        let name = self.body.filter_static("WAS", &filter);
        Some(vec![format!(
            "Effect::IfTargetMatchesElse {{ filter: &{name}, then: &[{returned}], \
             otherwise: &[{}] }}",
            otherwise.join(", ")
        )])
    }

    /// "Reveal the top three cards of your library and put one of them into
    /// your hand. You gain life equal to that card's mana value. Put all
    /// other cards revealed this way into your graveyard."
    fn zones_dig_for_life(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        let count = u8::try_from(self.plain_num(&p.take("DigNum")?)?)
            .ok()
            .filter(|n| *n > 1)?;
        p.take("SkipReorder");
        if line.target.is_some()
            || p.take("Imprint")? != "True"
            || p.take("Reveal")? != "True"
            || p.take("RememberRevealed")? != "True"
            || p.take("ChangeNum")? != "1"
            || p.take("ChangeValid")? != "Card"
            || p.take("LibraryPosition2")? != "0"
            || !self.zones_prints(&[
                "and put one of them into your hand. you gain life equal to that card's mana \
                 value. put all other cards revealed this way into your graveyard",
            ])
        {
            return None;
        }
        let (api, mut life) = self.named_step(sub.take().as_deref())?;
        let (next, mut rest) = self.named_step(life.take("SubAbility").as_deref())?;
        if api != "GainLife"
            || !self.zones_is_imprinted_cost(life.take("LifeAmount").as_deref())
            || !life.exhausted()
            || next != "ChangeZoneAll"
            || !matches!(rest.take("Defined").as_deref(), None | Some("You"))
            || rest.take("ChangeType")? != "Card.IsRemembered"
            || rest.take("Origin")? != "Library"
            || rest.take("Destination")? != "Graveyard"
        {
            return None;
        }
        *sub = rest.take("SubAbility");
        self.zones_ends(sub);
        rest.exhausted().then(|| {
            vec![format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed({count}), \
                 reveal_all: true, reveal_chosen: false, filter: &Filter::Any, min_pick: 1, \
                 max_pick: 1, picked: PeekPickDest::Hand, rest: PeekRestDest::Graveyard, \
                 if_picked: &[Effect::GainLife {{ amount: Amount::EventManaValue }}] }}"
            )]
        })
    }

    fn zones_is_imprinted_cost(&self, name: Option<&str>) -> bool {
        name.and_then(|name| self.svars.get(name.trim()))
            .is_some_and(|value| value.trim() == "Imprinted$CardManaCost")
    }

    /// "Each player reveals the top card of their library, loses life equal
    /// to that card's mana value, then puts it into their hand."
    fn zones_each_reveals_and_loses(&self, p: &mut Params) -> Option<Vec<String>> {
        let (_, mut dig) = self.named_step(p.take("RepeatSubAbility").as_deref())?;
        if p.take("RepeatPlayers")? != "Player"
            || dig.take("Defined")? != "Remembered"
            || dig.take("DigNum")? != "1"
            || dig.take("Reveal")? != "True"
            || dig.take("ChangeNum")? != "All"
            || !matches!(dig.take("ChangeValid").as_deref(), None | Some("Card"))
            || dig.take("DestinationZone")? != "Hand"
            || dig.take("Imprint")? != "True"
            || !self.zones_prints(&[
                "each player reveals the top card of their library, loses life equal to that \
                 card's mana value, then puts it into their hand",
            ])
        {
            return None;
        }
        let (api, mut loss) = self.named_step(dig.take("SubAbility").as_deref())?;
        let mut last = loss.take("SubAbility");
        self.zones_ends(&mut last);
        if !dig.exhausted()
            || api != "LoseLife"
            || loss.take("Defined")? != "Remembered"
            || !self.zones_is_imprinted_cost(loss.take("LifeAmount").as_deref())
            || !loss.exhausted()
            || last.is_some()
        {
            return None;
        }
        Some(vec![
            "Effect::ForEachPlayer { players: PlayerRel::EachPlayer, effects: \
             &[Effect::PeekAndReveal { library: PlayerRel::EventPlayer, count: Amount::Fixed(1), \
             reveal_all: true, reveal_chosen: false, filter: &Filter::Any, min_pick: 1, \
             max_pick: 1, picked: PeekPickDest::Hand, rest: PeekRestDest::StayInOrder, \
             if_picked: &[Effect::LoseLife { amount: Amount::EventManaValue, \
             target: PlayerRel::EventPlayer }] }] }"
                .to_string(),
        ])
    }

    /// A bare subtype no instant or sorcery has. A creature type is not one:
    /// a kindred instant has it too.
    fn zones_is_permanent_subtype(&self, kind: &str) -> bool {
        let base = kind.split('.').next().unwrap_or(kind);
        [&self.cats.artifact, &self.cats.enchantment, &self.cats.land]
            .into_iter()
            .any(|known| known.iter().any(|name| name == base))
    }

    /// Whether a card you may put from your hand or graveyard enters tapped,
    /// and with which counters.
    fn zones_either_enters(
        &mut self,
        p: &mut Params,
        line: Line<'_>,
    ) -> Option<(bool, Option<(String, String)>)> {
        if line.targets_here
            || !matches!(p.take("Optional").as_deref(), None | Some("True" | "You"))
            || !self.zones_prints(&["you may put a"])
            || !self.zones_prints(&["from your hand or graveyard"])
        {
            return None;
        }
        let tapped = match p.take("Tapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        Some((tapped, self.take_with_counters_amount(p).ok()?))
    }

    /// Whether you choose the card out of the targeted opponent's hand and
    /// graveyard.
    fn zones_either_is_theirs(&self, p: &mut Params, line: Line<'_>) -> bool {
        line.one_player()
            && p.take("DefinedPlayer").as_deref() == Some("Targeted")
            && p.take("Chooser").as_deref() == Some("You")
            && self.zones_prints(&["opponent reveals their hand. you choose a"])
            && self.zones_prints(&[
                "from that player's graveyard or hand and exile it",
                "from it or a card from their graveyard. exile that card",
            ])
    }

    /// "You may put a land card from your hand or graveyard onto the
    /// battlefield" and "You choose a nonland card from that player's
    /// graveyard or hand and exile it": one card of two zones the chooser
    /// sees, so one zone is asked after the other and the second only if
    /// nothing came from the first. `then` is what speaks of that card.
    fn zones_from_either(
        &mut self,
        p: &mut Params,
        destination: &str,
        then: &[String],
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if self.capture_scope.is_some()
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
        {
            return None;
        }
        p.take("Hidden");
        p.take("SelectPrompt");
        p.claim_label("ChangeTypeDesc", "ChangeType");
        let mandatory = p.take("Mandatory").as_deref() == Some("True");
        let valid = p.take("ChangeType")?;
        let (hand, graveyard) = (
            in_one_zone(&valid, "inZoneHand", "inZoneGraveyard")?,
            in_one_zone(&valid, "inZoneGraveyard", "inZoneHand")?,
        );
        if mandatory && destination == "Battlefield" {
            return None;
        }
        let mut effects = Vec::new();
        let (owner, movement) = if destination == "Battlefield" {
            let permanents = [&hand, &graveyard].into_iter().all(|valid| {
                valid.split(',').all(|kind| {
                    Self::is_permanent_card_filter(kind) || self.zones_is_permanent_subtype(kind)
                })
            });
            let entering = self.zones_either_enters(p, line).filter(|_| permanents)?;
            ("PlayerRel::You", Some(entering))
        } else if destination == "Exile" && self.zones_either_is_theirs(p, line) {
            if line.targets_here {
                effects.push("Effect::RevealHand { who: PlayerRel::Chosen }".to_string());
            }
            ("PlayerRel::Chosen", None)
        } else {
            return None;
        };
        let hand = self.filter_expr_in_zone(&hand, true)?;
        let hand = self.body.filter_static("HAND", &hand);
        let graveyard = self.filter_expr_in_zone(&graveyard, true)?;
        let graveyard = self.body.filter_static("GRAVE", &graveyard);
        let choose = |zone: &str, filter: &str, min: u8| {
            let (movement, inner) = match &movement {
                None => ("ChooseMove::Exile".to_string(), String::new()),
                Some((tapped, None)) => (
                    format!("ChooseMove::Battlefield {{ tapped: {tapped} }}"),
                    String::new(),
                ),
                Some((tapped, counters)) => (
                    "ChooseMove::None".to_string(),
                    Self::format_move_and_modify(
                        "MoveSubject::Target(TargetSpec::EventObject)",
                        Some(&format!("ZoneRef::{zone}")),
                        false,
                        false,
                        *tapped,
                        None,
                        counters.as_ref(),
                        &[],
                        "Duration::Indefinitely",
                    ),
                ),
            };
            format!(
                "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::{zone}({owner}), \
                 filter: &{filter}, min: {min}, max: Amount::Fixed(1), movement: {movement}, \
                 then: &[{inner}] }}"
            )
        };
        let then = then.join(", ");
        let alone = |choice: String| {
            if then.is_empty() {
                choice
            } else {
                captured(&choice, &then)
            }
        };
        let hand_first = |min: u8| {
            captured(
                &choose("Hand", &hand, 0),
                &format!(
                    "Effect::IfCondition {{ \
                     condition: Condition::AmountAtLeast(Amount::RememberedCount, 1), \
                     then: &[{then}], otherwise: &[{}] }}",
                    alone(choose("Graveyard", &graveyard, min))
                ),
            )
        };
        effects.push(if movement.is_some() {
            hand_first(0)
        } else {
            // One of them must go: the hand may be passed over only for a
            // graveyard that has one.
            format!(
                "Effect::IfCondition {{ condition: Condition::AmountAtLeast(Amount::CountOf {{ \
                 filter: &{graveyard}, zone: ZoneSel::GraveyardOf({owner}) }}, 1), then: &[{}], \
                 otherwise: &[{}] }}",
                hand_first(1),
                alone(choose("Hand", &hand, 1))
            )
        });
        Some(effects)
    }

    /// "Its owner may put it on the top of their library."
    fn zones_owner_may_keep_on_top(&self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        p.take("Origin");
        p.take("Destination");
        p.take("Chooser");
        if !line.targets_here
            || !line.one_target
            || !line
                .target
                .is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || p.take("Optional")? != "True"
            || p.take("DefinedPlayer")? != "TargetedOwner"
            || p.take("LibraryPosition")? != "0"
            || !self.zones_prints(&["its owner may put it on the top of their library"])
        {
            return None;
        }
        Some(vec![
            "Effect::MayDoFor { player: PlayerRel::OwnerOfTarget, \
             effects: &[Effect::PutTargetOnTopOfLibrary] }"
                .to_string(),
        ])
    }

    /// "Exile each creature you control. Return those cards to the
    /// battlefield under their owner's control at the beginning of the next
    /// end step.": the exiled cards are held by their link to the source and
    /// come back together.
    fn zones_exile_all_for_now(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        if p.peek("Destination") != Some("Exile")
            || p.take("RememberChanged")? != "True"
            || self.zones_card_links_exile()
            || self.capture_scope.is_some()
        {
            return None;
        }
        let exile = self.effect_of_inner(
            "ChangeZoneAll",
            p,
            line.target,
            LineFlags {
                targets_here: line.targets_here,
                targets_a_player: line.one_player(),
                single_target: line.one_target,
                prior_target_used: false,
            },
        )?;
        let [exile] = exile.as_slice() else {
            return None;
        };
        if !exile.starts_with("Effect::ExileAll {") || exile.matches("linked: false").count() != 1 {
            return None;
        }
        let exile = exile.replace("linked: false", "linked: true");
        let (api, mut later) = self.named_step(sub.take().as_deref())?;
        if api != "DelayedTrigger"
            || later.take("Mode")? != "Phase"
            || !matches!(later.take("ValidPlayer").as_deref(), None | Some("Player"))
            || !later.take("RememberObjects")?.starts_with("Remembered")
        {
            return None;
        }
        let (step, printed) = match later.take("Phase")?.to_ascii_lowercase().as_str() {
            "end of turn" => ("EndStep", "at the beginning of the next end step"),
            "begincombat" => ("CombatBegin", "at the beginning of the next combat"),
            _ => return None,
        };
        if !self.zones_prints(&[printed])
            || !self.zones_prints(&["cards to the battlefield under their owner's control"])
        {
            return None;
        }
        let (api, mut back) = self.named_step(later.take("Execute").as_deref())?;
        let whose = match api.as_str() {
            "ChangeZone" => back.take("Defined")?,
            "ChangeZoneAll" => back.take("ChangeType")?,
            _ => return None,
        };
        if !matches!(
            whose.as_str(),
            "DelayTriggerRemembered" | "DelayTriggerRememberedLKI" | "Card.IsTriggerRemembered"
        ) || back.take("Origin")? != "Exile"
            || back.take("Destination")? != "Battlefield"
        {
            return None;
        }
        let mut returned = "Effect::ReturnLinkedToBattlefield".to_string();
        let mut after = back.take("SubAbility");
        if back.take("RememberChanged").as_deref() == Some("True") {
            let (api, mut haste) = self.named_step(after.take().as_deref())?;
            after = haste.take("SubAbility");
            if api != "PumpAll"
                || haste.take("ValidCards")? != "Card.IsRemembered"
                || haste.take("KW")? != "Haste"
                || !haste.exhausted()
                || !self.zones_prints(&["and those creatures gain haste until end of turn"])
            {
                return None;
            }
            returned = captured(
                &returned,
                "Effect::PumpFilter { filter: &Filter::IsRemembered, controlled_by: None, \
                 power: Amount::Fixed(0), toughness: Amount::Fixed(0), \
                 keywords: KeywordSet::HASTE, duration: Duration::UntilEndOfTurn }",
            );
        }
        self.zones_ends(&mut after);
        *sub = later.take("SubAbility");
        self.zones_ends(sub);
        if after.is_some() || !back.exhausted() || !later.exhausted() {
            return None;
        }
        Some(vec![
            exile,
            format!(
                "Effect::RegisterDelayedTrigger {{ when: DelayedTriggerWhen::AtStep {{ \
                 step: DelayedStep::{step}, whose: None, this_turn_only: false, \
                 recurring: false }}, condition: None, targets: None, \
                 remember: TriggerRemember::None, effects: &[{returned}] }}"
            ),
        ])
    }

    /// "Search your graveyard, hand, and/or library for a card named … and
    /// put it onto the battlefield. If you search your library this way,
    /// shuffle.": you see your hand, so it is asked first, and the other two
    /// zones only if nothing came from it.
    fn zones_search_hand_too(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        let mut zones: Vec<String> = p
            .take("OriginAlternative")?
            .split(',')
            .map(str::to_string)
            .collect();
        zones.sort();
        p.take("Hidden");
        let shuffles_anyway = self.zones_prints(&[", then shuffle"]);
        if zones != ["Graveyard", "Hand"]
            || line.target.is_some()
            || self.capture_scope.is_some()
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !matches!(
                p.take("ShuffleNonMandatory").as_deref(),
                None | Some("True")
            )
            || !self.zones_prints(&[
                "earch your graveyard, hand, and/or library for a card named ",
                "earch your graveyard, hand, and library for a card named ",
            ])
            || !(shuffles_anyway
                || self.zones_prints(&["if you search your library this way, shuffle"]))
        {
            return None;
        }
        let valid = in_one_zone(&p.take("ChangeType")?, "", "")?;
        if !valid.starts_with("Card.named") || valid.contains(',') {
            return None;
        }
        let filter = self.filter_expr_in_zone(&valid, true)?;
        let name = self.body.filter_static("SEARCH", &filter);
        let (search, shuffle) = if shuffles_anyway {
            (
                "SearchLibraryAndGraveyard",
                "Effect::ShuffleLibrary { who: PlayerRel::You }",
            )
        } else {
            ("SearchLibraryOrGraveyard", "")
        };
        Some(vec![captured(
            &format!(
                "Effect::ChooseCard {{ chooser: PlayerRel::You, \
                 zone: ChooseZone::Hand(PlayerRel::You), filter: &{name}, min: 0, \
                 max: Amount::Fixed(1), movement: ChooseMove::Battlefield {{ tapped: false }}, \
                 then: &[] }}"
            ),
            &format!(
                "Effect::IfCondition {{ \
                 condition: Condition::AmountAtLeast(Amount::RememberedCount, 1), \
                 then: &[{shuffle}], otherwise: &[Effect::{search} {{ filter: &{name}, \
                 find: &Find::BATTLEFIELD }}] }}"
            ),
        )])
    }

    /// "Reveal the top five cards of your library. You may put a creature
    /// card and/or an enchantment card from among them into your hand. Put
    /// the rest into your graveyard.": one card may be taken for each kind.
    fn zones_reveal_one_of_each(&mut self, p: &mut Params, line: Line<'_>) -> Option<Vec<String>> {
        let library = |zone: Option<String>| matches!(zone.as_deref(), None | Some("Library"));
        if line.target.is_some()
            || p.take("Optional")? != "True"
            || !library(p.take("SourceZone"))
            || !matches!(p.take("DestinationZone").as_deref(), None | Some("Hand"))
        {
            return None;
        }
        let reveals = match p.take("Reveal").as_deref() {
            None => false,
            Some("True") => true,
            _ => return None,
        };
        let random = p.take("RestRandomOrder").as_deref() == Some("True");
        let rest = match p.take("DestinationZone2").as_deref() {
            None | Some("Library")
                if matches!(p.take("LibraryPosition").as_deref(), None | Some("-1")) =>
            {
                if random {
                    "ChooseMove::BottomOfLibraryRandom"
                } else {
                    "ChooseMove::BottomOfLibraryChosenOrder"
                }
            }
            Some("Graveyard") if !random => "ChooseMove::Graveyard",
            _ => return None,
        };
        let count = self.amount_or_count_ext(&p.take("DigNum")?)?;
        let kinds = p.take("ChangeValid")?;
        let kinds: Vec<&str> = kinds.split(',').collect();
        let (named, put) = self.zones_printed_kinds()?;
        let left = match rest {
            "ChooseMove::Graveyard" => "put the rest into your graveyard",
            "ChooseMove::BottomOfLibraryRandom" => {
                "put the rest on the bottom of your library in a random order"
            }
            _ => "put the rest on the bottom of your library in any order",
        };
        if kinds.len() < 2
            || named != kinds.len()
            || !self.zones_prints(&[left])
            || !self.zones_prints(&[
                "from among them into your hand",
                "from among them and put them into your hand",
                "from among them and put those cards into your hand",
                "from among them and put the revealed cards into your hand",
            ])
            || !self.zones_prints(&[if reveals {
                "reveal the top "
            } else {
                "look at the top "
            }])
        {
            return None;
        }
        let from = if reveals {
            format!("PickFrom::RevealedTop({count})")
        } else {
            format!(
                "PickFrom::LookedTop {{ count: {count}, reveal_picked: {} }}",
                !put
            )
        };
        let picks: Vec<(&str, &str)> = kinds
            .into_iter()
            .map(|kind| (kind, "ChooseMove::Hand"))
            .collect();
        self.zones_pick_each(&from, &picks, rest)
    }

    /// How many cards "you may reveal a Cleric card, a Rogue card, and/or a
    /// Wizard card from among them" names, and whether they are put
    /// somewhere without being shown first.
    fn zones_printed_kinds(&self) -> Option<(usize, bool)> {
        let oracle = self.zones_oracle();
        let (before, _) = oracle.split_once(" from among them ")?;
        let (start, put) = match (
            before.rfind("you may reveal "),
            before.rfind("you may put "),
        ) {
            (Some(at), None) => (at + "you may reveal ".len(), false),
            (None, Some(at)) => (at + "you may put ".len(), true),
            _ => return None,
        };
        let list = before[start..]
            .replace(", and/or ", ", ")
            .replace(" and/or ", ", ");
        let named: Vec<&str> = list.split(", ").collect();
        named
            .iter()
            .all(|kind| {
                (kind.starts_with("a ") || kind.starts_with("an ")) && kind.ends_with(" card")
            })
            .then_some((named.len(), put))
    }

    /// Up to one card for each pick, all of them and the rest moved at once.
    pub(super) fn zones_pick_each(
        &mut self,
        from: &str,
        picks: &[(&str, &str)],
        rest: &str,
    ) -> Option<Vec<String>> {
        let mut each = Vec::new();
        for (kind, movement) in picks {
            let mut filter = self.filter_expr_in_zone(kind, true)?;
            // A "Goblin card" can be an instant, which stays where it is
            // (CR 304.4, 307.4): like one nobody picked.
            if movement.starts_with("ChooseMove::Battlefield")
                && !Self::is_permanent_card_filter(kind)
            {
                filter = format!(
                    "Filter::And(&[{filter}, Filter::Not(&Filter::HasType(TypeSet::INSTANT)), \
                     Filter::Not(&Filter::HasType(TypeSet::SORCERY))])"
                );
            }
            let name = self.body.filter_static("PICK", &filter);
            each.push(format!("CardPick {{ filter: &{name}, to: {movement} }}"));
        }
        Some(vec![format!(
            "Effect::PickEach {{ from: {from}, picks: &[{}], rest: {rest} }}",
            each.join(", ")
        )])
    }

    /// "Reveal the top six cards of your library. You may put a land card
    /// from among them onto the battlefield tapped and an Elf card from among
    /// them into your hand.": the script looks a second time, at one card
    /// fewer if the first was taken.
    fn zones_reveal_a_land_and_another(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        let count = u8::try_from(self.plain_num(&p.take("DigNum")?)?)
            .ok()
            .filter(|n| *n > 1)?;
        p.take("SkipReorder");
        p.take("RememberChanged");
        let first = p.take("ChangeValid")?;
        if line.target.is_some()
            || p.take("Reveal")? != "True"
            || p.take("ChangeNum")? != "1"
            || p.take("Optional")? != "True"
            || p.take("DestinationZone")? != "Battlefield"
            || p.take("Tapped")? != "True"
            || p.take("DestinationZone2")? != "Library"
            || p.take("LibraryPosition2")? != "0"
            || !Self::is_permanent_card_filter(&first)
            || !self.zones_prints(&["from among them onto the battlefield tapped and a"])
            || !self.zones_prints(&[
                "from among them into your hand. put the rest on the bottom of your library in a \
                 random order",
            ])
        {
            return None;
        }
        let (api, mut again) = self.named_step(sub.take().as_deref())?;
        let left = again.take("DigNum")?;
        let compared = self.svars.get(left.trim())?.trim().to_string();
        let taken = compared
            .strip_prefix("Count$Compare ")?
            .strip_suffix(&format!(" GE1.{}.{count}", count - 1))?;
        if api != "Dig"
            || self.svars.get(taken)?.trim() != "Remembered$Amount"
            || again.take("ChangeNum")? != "1"
            || again.take("Optional")? != "True"
            || again.take("RestRandomOrder")? != "True"
        {
            return None;
        }
        let second = again.take("ChangeValid")?;
        *sub = again.take("SubAbility");
        self.zones_ends(sub);
        if !again.exhausted() {
            return None;
        }
        self.zones_pick_each(
            &format!("PickFrom::RevealedTop(Amount::Fixed({count}))"),
            &[
                (&first, "ChooseMove::Battlefield { tapped: true }"),
                (&second, "ChooseMove::Hand"),
            ],
            "ChooseMove::BottomOfLibraryRandom",
        )
    }
}

/// What a line's instruction aims at.
#[derive(Clone, Copy)]
pub(super) struct Line<'a> {
    pub(super) target: Option<&'a str>,
    pub(super) targets_here: bool,
    pub(super) one_target: bool,
}

impl<'a> Line<'a> {
    /// The target as an effect names it: a targeted player is the chosen one.
    fn aimed(self) -> Option<&'a str> {
        match self.target {
            Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent") => {
                Some("TargetSpec::Player(PlayerRel::Chosen)")
            }
            target => target,
        }
    }

    /// One player is the target, of this line or of one before it.
    fn one_player(self) -> bool {
        self.one_target
            && matches!(
                self.target,
                Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
            )
    }

    /// This line targets one player and nothing else.
    fn targets_one_player(self) -> bool {
        self.targets_here && self.one_player()
    }
}

/// The question to every player who has what it takes (`AskNeeds`).
fn asks(players: &str, needs: &str) -> String {
    format!("Effect::AskPlayers {{ players: PlayerRel::{players}, needs: AskNeeds::{needs} }}")
}

/// What a permission to play remembered cards says, but for its surcharge.
struct PlayTerms {
    filter: String,
    grant: String,
    /// The grant already has a price of its own.
    priced: bool,
    /// The owners of the cards may play them, not the ability's controller.
    owners: bool,
}

/// The spell the loop is at goes there instead of a graveyard.
fn detour(to: &str) -> String {
    format!(
        "Effect::InsteadOfGraveyard {{ spell: TargetSpec::EventObject, to: SpellDetour::{to} }}"
    )
}

fn for_each_remembered(effects: &str) -> String {
    format!("Effect::ForEachRemembered {{ filter: &Filter::Any, effects: &[{effects}] }}")
}

pub(super) fn captured(first: &str, then: &str) -> String {
    format!("Effect::CaptureAffected {{ first: &[{first}], then: &[{then}] }}")
}

/// The alternatives of a filter over two zones that hold for the zone named
/// `here`, without the owner the zone already says.
fn in_one_zone(valid: &str, here: &str, there: &str) -> Option<String> {
    let kept: Vec<String> = valid
        .split(',')
        .filter_map(|alternative| {
            let (base, atoms) = alternative.split_once('.').unwrap_or((alternative, ""));
            let atoms: Vec<&str> = atoms.split('+').filter(|atom| !atom.is_empty()).collect();
            if atoms.contains(&there) {
                return None;
            }
            let atoms: Vec<&str> = atoms
                .into_iter()
                .filter(|atom| *atom != here && !matches!(*atom, "YouOwn" | "YouCtrl"))
                .collect();
            Some(if atoms.is_empty() {
                base.to_string()
            } else {
                format!("{base}.{}", atoms.join("+"))
            })
        })
        .collect();
    (!kept.is_empty()).then(|| kept.join(","))
}
