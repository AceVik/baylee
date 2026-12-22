//! Zone moves whose script says the same thing as one this reader knows, in
//! other words, or leaves a word to the printed sentence.
//!
//! These rules run only where [`Tx::chain_once`] refused a line, so a line
//! that already reads keeps its reading. A rule either respells the line as
//! an equivalent one and hands that back to the reader, or writes the effect
//! itself. Neither may drop a parameter: what a rule does not name stays on
//! the line and refuses it.

use super::trace::{self, Reader};
use super::{Chain, Params, Tx};

/// What a refused line left behind, put back before the next attempt.
struct Mark {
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

/// How many rules [`Tx::zones_respell`] knows.
const RESPELLINGS: usize = 4;

fn spec_of(api: &str, p: &Params) -> String {
    let mut spec = format!("DB$ {api}");
    for (key, value) in &p.entries {
        spec.push_str(" | ");
        spec.push_str(key);
        spec.push_str("$ ");
        spec.push_str(value);
    }
    spec
}

fn set(p: &mut Params, key: &str, value: &str) {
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
            let before = self.mark(chain);
            if self.chain_once(spec, chain).is_some() {
                return Some(());
            }
            let refused = self.mark(chain);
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
            if self.zones_line(spec, chain).is_some() {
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

    fn mark(&self, chain: &Chain) -> Mark {
        Mark {
            chain: chain.clone(),
            statics: self.body.statics.clone(),
            unclaimed: self.unclaimed.borrow().clone(),
        }
    }

    fn put_back(&mut self, mark: &Mark, chain: &mut Chain) {
        chain.clone_from(&mark.chain);
        self.body.statics.clone_from(&mark.statics);
        self.unclaimed.borrow_mut().clone_from(&mark.unclaimed);
    }

    fn zones_oracle(&self) -> String {
        self.oracle.to_ascii_lowercase()
    }

    /// Whether the card prints one of these words. A rule that settles what a
    /// script leaves open asks the sentence, and does not run without one.
    fn zones_prints(&self, any: &[&str]) -> bool {
        let oracle = self.zones_oracle();
        any.iter().any(|words| oracle.contains(words))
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
            // The prompt of the first pick, beside the filter it describes.
            "Dig" if p.has("ChangeValid") => {
                p.take("PrimaryPrompt");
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
        if oracle.contains("you may reveal a") || oracle.contains("you may put a") {
            set(p, "Optional", "True");
            return true;
        }
        false
    }

    // ----- effects ----------------------------------------------------

    /// Reads one line with the rules below and hands the rest of the chain
    /// back to the reader.
    fn zones_line(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(spec)?;
        p.drop_prose();
        let targets_here = p.has("ValidTgts");
        if targets_here {
            if chain.target.is_some() || self.line_is_gated_on_kicking(&p) {
                return None;
            }
            p.claim_label("ValidTgtsDesc", "ValidTgts");
            let valid = p.take("ValidTgts")?;
            self.chain_target(&api, &mut p, &valid, chain, None)?;
        }
        let target = chain.target.clone();
        let one_target = chain.target_exact.is_none()
            && chain.target_range.is_none()
            && chain.second_target.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && !chain.has_times_kicked_target()
            && chain.target_constraint.is_none()
            && chain.target_up_to.is_none_or(|n| n <= 1);
        let mut sub = p.take("SubAbility");
        let line = Line {
            target: target.as_deref(),
            targets_here,
            one_target,
        };
        let effects = match api.as_str() {
            "ChangeZone" => self.zones_change_zone(&mut p, &mut sub, line)?,
            "Dig" => self.zones_dig(&mut p, line)?,
            "Discard" => self.zones_discard(&mut p, line)?,
            "Sacrifice" => self.zones_sacrifice(&mut p, line)?,
            "RevealHand" => self.zones_look_at_hand(&mut p, line)?,
            "RearrangeTopOfLibrary" => self.zones_rearrange(&mut p)?,
            "RepeatEach" => self.zones_each_player_puts_any_number(&mut p)?,
            _ => return None,
        };
        let effects = self.wrap_line_condition(&api, &mut p, &mut sub, line.aimed(), effects)?;
        if !p.exhausted() {
            return None;
        }
        chain.effects.extend(effects);
        self.chain_sub_ability(sub, chain)
    }

    fn zones_change_zone(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        line: Line<'_>,
    ) -> Option<Vec<String>> {
        // Who the script expects to be hurt, the noun beside the filter and
        // the prompt say nothing the rules below do not ask the sentence.
        p.take("IsCurse");
        p.take("SelectPrompt");
        p.claim_label("ChangeTypeDesc", "ChangeType");
        let origin = p.take("Origin")?;
        let destination = p.take("Destination")?;
        match (origin.as_str(), destination.as_str()) {
            ("Graveyard", "Library") if p.peek("Defined") == Some("Self") => {
                self.zones_self_to_library(p, line)
            }
            ("Hand" | "Graveyard", "Battlefield") if p.has("DefinedPlayer") => {
                self.zones_each_player_puts(p, &origin)
            }
            ("Hand", "Library") => self.zones_hand_to_library(p, line),
            ("Hand", "Exile") => self.zones_hand_to_exile(p, line),
            ("Library", _) if p.peek("ChangeType").is_some_and(|c| c.starts_with("EACH ")) => {
                self.zones_search_each(p, &destination)
            }
            ("Library", "Library") => self.zones_search_to_top(p, line),
            ("Library", "Hand" | "Battlefield")
                if p.peek("DefinedPlayer") == Some("Player.Other") =>
            {
                self.zones_each_other_player_searches(p, &destination)
            }
            ("Library", "Exile") => self.zones_search_another_library(p, line),
            ("Graveyard", _) => self.zones_graveyard_choice(p, &destination, line),
            ("Battlefield", "Hand") => self.zones_bounce_chosen(p, line),
            ("Exile", _) => self.zones_linked_exile_choice(p, &destination, line),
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
    /// that card onto the battlefield."
    fn zones_each_other_player_searches(
        &mut self,
        p: &mut Params,
        destination: &str,
    ) -> Option<Vec<String>> {
        p.take("DefinedPlayer");
        if p.take("Optional").as_deref() != Some("True")
            || !matches!(
                p.take("ShuffleNonMandatory").as_deref(),
                None | Some("True")
            )
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !self
                .zones_oracle()
                .contains("each other player may search their library for ")
        {
            return None;
        }
        let find = match (destination, p.take("Tapped").as_deref()) {
            ("Battlefield", None) => "Find::BATTLEFIELD",
            ("Battlefield", Some("True")) => "Find::BATTLEFIELD_TAPPED",
            ("Hand", None) => "Find::HAND",
            _ => return None,
        };
        let filter = self.filter_expr_in_zone(&p.take("ChangeType")?, true)?;
        let name = self.body.filter_static("SEARCH", &filter);
        Some(vec![format!(
            "Effect::ForEachPlayer {{ players: PlayerRel::EachOtherPlayer, effects: \
             &[Effect::SearchLibraryOf {{ library: PlayerRel::EventPlayer, owner_searches: true, \
             filter: &{name}, mana_value: None, finds: &[{find}], optional: true }}] }}"
        )])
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
        if filter == "Filter::Any" && !self.zones_oracle().contains("library for up to ") {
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
            .filter(|_| {
                !each
                    && line.one_target
                    && matches!(
                        line.target,
                        Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
                    )
            })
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
            || self.zones_exiles_a_graveyard_unlinked()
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

    /// A whole graveyard is exiled without a link to its source, so nothing
    /// is found "exiled with" it.
    fn zones_exiles_a_graveyard_unlinked(&self) -> bool {
        self.body
            .abilities
            .iter()
            .any(|ability| ability.contains("Effect::ExileGraveyard"))
            || self.svars.values().any(|body| {
                body.contains("ChangeZoneAll")
                    && body.contains("Origin$ Graveyard")
                    && body.contains("Destination$ Exile")
            })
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
        if p.take("RememberChanged").as_deref() != Some("True") {
            return None;
        }
        let (api, mut delayed) = self.named_step(sub.take().as_deref())?;
        if api != "DelayedTrigger"
            || delayed.take("Mode")? != "Phase"
            || delayed.take("Phase")? != "End of Turn"
            || !matches!(
                delayed.take("RememberObjects")?.as_str(),
                "Remembered" | "RememberedLKI"
            )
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
            || !matches!(
                back.take("Defined")?.as_str(),
                "DelayTriggerRemembered" | "DelayTriggerRememberedLKI"
            )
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
        // The bookkeeping that follows ends with the resolution.
        while let Some((api, mut cleanup)) = self.named_step(sub.as_deref()) {
            if api != "Cleanup" || cleanup.take("ClearRemembered").as_deref() != Some("True") {
                break;
            }
            *sub = cleanup.take("SubAbility");
            if !cleanup.exhausted() {
                return None;
            }
        }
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
            || p.has("ValidTgts")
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
}

/// What a line's instruction aims at.
#[derive(Clone, Copy)]
struct Line<'a> {
    target: Option<&'a str>,
    targets_here: bool,
    one_target: bool,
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

    /// This line targets one player and nothing else.
    fn targets_one_player(self) -> bool {
        self.targets_here
            && self.one_target
            && matches!(
                self.target,
                Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
            )
    }
}
