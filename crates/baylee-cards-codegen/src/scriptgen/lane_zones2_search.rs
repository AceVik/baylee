//! "Search your library for … and reveal them. An opponent chooses …": the
//! cards found stay in the library while the lines after the search say what
//! becomes of them, and the shuffle is the last of those lines.

use super::lane_zones2::Aim;
use super::lane_zones2_among::Among;
use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// A search whose finds stay in the library and are spoken of afterwards.
    pub(super) fn zones2_search(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        aim: Aim<'_>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let graveyard = match p.take("Origin")?.as_str() {
            "Library" => false,
            "Library,Graveyard" | "Graveyard,Library" => true,
            _ => return None,
        };
        let library = match (p.take("DefinedPlayer").as_deref(), aim.is_nobody()) {
            (None | Some("You"), true) => "PlayerRel::You",
            (Some("Targeted"), false) => "PlayerRel::Chosen",
            _ => return None,
        };
        if p.take("Destination")? != "Library"
            || p.take("RememberChanged")? != "True"
            || p.take("Shuffle")? != "False"
            || !matches!(p.take("Chooser").as_deref(), None | Some("You"))
            || !matches!(p.take("LibraryPosition").as_deref(), None | Some("0"))
        {
            return None;
        }
        p.take("Hidden");
        let reveal = p.take("Reveal").as_deref() == Some("True");
        if reveal != self.zones2_prints(&["and reveal them", "reveal those cards"])
            && !self.zones2_prints(&["search target opponent's library"])
        {
            return None;
        }
        let distinct = match (
            p.take("DifferentNames").as_deref(),
            p.take("DifferentPower").as_deref(),
        ) {
            (None, None) => "SearchDistinct::Nothing",
            (Some("True"), None) => "SearchDistinct::Names",
            (None, Some("True")) => "SearchDistinct::Powers",
            _ => return None,
        };
        let number = u8::try_from(self.plain_num(&p.take("ChangeNum")?)?)
            .ok()
            .filter(|n| *n > 0)?;
        p.take("Mandatory");
        // The script does not say "up to"; the card does.
        let exactly = p.take("Exactly").as_deref() == Some("True");
        let up_to = self.zones2_prints(&["for up to "]);
        let count = match (exactly, up_to) {
            (true, false) => format!("SearchCount::Exactly({number})"),
            (false, true) => format!("SearchCount::UpTo({number})"),
            (false, false) => format!("SearchCount::Of({number})"),
            (true, true) => return None,
        };
        let expr = self.filter_expr_in_zone(&p.take("ChangeType")?, true)?;
        let filter = if expr == "Filter::Any" {
            expr
        } else {
            self.body.filter_static("SEARCH", &expr)
        };
        let search = format!(
            "Effect::SearchAndReveal {{ library: {library}, graveyard: {graveyard}, \
             filter: &{filter}, count: {count}, distinct: {distinct}, reveal: {reveal} }}"
        );
        if let Some(effects) = self.zones2_split_by_opponent(&search, graveyard, sub, chain) {
            return Some(effects);
        }
        if graveyard {
            return None;
        }
        self.zones2_then_among(search, &Among::searched(library), sub)
    }

    /// "Search your library for a card, put it into your hand or graveyard,
    /// then shuffle." Where it goes is decided once it is found.
    pub(super) fn zones2_search_for_hand_or_graveyard(
        &mut self,
        p: &mut Params,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        let caught = Self::zones2_says(
            p,
            &[
                ("Origin", "Library"),
                ("Destination", "Hand"),
                ("DestinationAlternative", "Graveyard"),
                ("ChangeType", "*"),
                ("?ChangeNum", "1"),
                ("?Mandatory", "True"),
                ("?DefinedPlayer", "You"),
                ("?Shuffle", "True"),
            ],
        )?;
        let reveal = self.zones2_prints(&["reveal it, put it into your hand or graveyard"]);
        if !aim.is_nobody()
            || !self.zones2_prints(&["put it into your hand or graveyard, then shuffle"])
        {
            return None;
        }
        let filter = self.zones2_cards(&caught[0], "SEARCH")?;
        Some(vec![Self::zones2_captured(
            format!(
                "Effect::SearchAndReveal {{ library: PlayerRel::You, graveyard: false, \
                 filter: &{filter}, count: SearchCount::Of(1), \
                 distinct: SearchDistinct::Nothing, reveal: {reveal} }}"
            ),
            &[
                "Effect::ChooseCardEx { chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
                 filter: &Filter::InZone(ZoneRef::Library), min: 0, max: Amount::Fixed(1), \
                 reveal_chosen: false, movement: ChooseMove::Hand, \
                 not_chosen_movement: ChooseMove::Graveyard, then: &[], for_unchosen: &[] }"
                    .to_string(),
                "Effect::ShuffleLibrary { who: PlayerRel::You }".to_string(),
            ],
        )])
    }

    /// "Target opponent chooses one. Put that card into your hand and the
    /// rest into your graveyard. Then shuffle."
    fn zones2_split_by_opponent(
        &mut self,
        search: &str,
        graveyard: bool,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let (mut api, mut pick) = self.named_step(sub.as_deref())?;
        let chosen_first = api == "ChoosePlayer";
        if chosen_first {
            if pick.take("Defined")? != "You" || pick.take("Choices")? != "Player.Opponent" {
                return None;
            }
            pick.take("ChoiceTitle");
            let next = pick.take("SubAbility");
            if !pick.exhausted() {
                return None;
            }
            (api, pick) = self.named_step(next.as_deref())?;
        }
        for prose in ["ChoiceTitle", "SelectPrompt", "Hidden", "NoLooking"] {
            pick.take(prose);
        }
        let next = pick.take("SubAbility");
        // Who chooses: the targeted opponent, or one its controller names.
        let who = pick.take(if api == "ChooseCard" {
            "Defined"
        } else {
            "Chooser"
        })?;
        let targeted = match who.as_str() {
            "Targeted" if !chosen_first && chain.target.is_none() => true,
            "ChosenPlayer" if chosen_first => false,
            "Opponent" if !chosen_first => false,
            _ => return None,
        };
        if targeted != self.zones2_prints(&["target opponent chooses"])
            || pick.take("Mandatory")? != "True"
        {
            return None;
        }
        let (number, movement) = match api.as_str() {
            "ChangeZone" => {
                if !matches!(pick.take("DefinedPlayer").as_deref(), None | Some("You"))
                    || pick.take("Origin")? != "Library"
                    || pick.take("ChangeType")? != "Card.IsRemembered"
                    || pick.take("Shuffle")? != "False"
                {
                    return None;
                }
                pick.take("ForgetChanged");
                let to = match pick.take("Destination")?.as_str() {
                    "Hand" => "ChooseMove::Hand",
                    "Graveyard" => "ChooseMove::Graveyard",
                    // Shuffled in at the end.
                    "Library" => "ChooseMove::TopOfLibrary",
                    _ => return None,
                };
                (pick.take("ChangeNum")?, to)
            }
            "ChooseCard" => {
                if pick.take("Choices")? != "Card.IsRemembered"
                    || pick.take("ChoiceZone")? != "Library"
                    || pick.take("ForgetChosen")? != "True"
                {
                    return None;
                }
                (pick.take("Amount")?, "ChooseMove::None")
            }
            _ => return None,
        };
        let number = u8::try_from(self.plain_num(&number)?)
            .ok()
            .filter(|n| *n > 0)?;
        if targeted {
            let valid = pick.take("ValidTgts").filter(|valid| valid == "Opponent")?;
            self.chain_target(&api, &mut pick, &valid, chain, None)?;
        }
        if !pick.exhausted() {
            return None;
        }
        let (rest, after) = self.zones2_rest_then_shuffle(next.as_deref())?;
        *sub = after;
        let zone = if graveyard {
            "Filter::Or(&[Filter::InZone(ZoneRef::Library), Filter::InZone(ZoneRef::Graveyard)])"
        } else {
            "Filter::InZone(ZoneRef::Library)"
        };
        let zone = self.body.filter_static("FOUND", zone);
        let choice = format!(
            "Effect::ChooseCardEx {{ chooser: PlayerRel::Chosen, zone: ChooseZone::Remembered, \
             filter: &{zone}, min: {number}, max: Amount::Fixed({number}), reveal_chosen: false, \
             movement: {movement}, not_chosen_movement: {rest}, then: &[], for_unchosen: &[] }}"
        );
        let choice = if targeted {
            choice
        } else {
            format!(
                "Effect::ChoosePlayerEx {{ chooser: PlayerRel::You, \
                 filter: PlayerFilter::Among(PlayerRel::EachOpponent), random: false, \
                 remember: false, if_none: &[], then: &[{choice}] }}"
            )
        };
        let shuffle = "Effect::ShuffleLibrary { who: PlayerRel::You }".to_string();
        Some(vec![Self::zones2_captured(
            search.to_string(),
            &[choice, shuffle],
        )])
    }

    /// Where the cards not chosen go, and the shuffle after them.
    fn zones2_rest_then_shuffle(
        &mut self,
        line: Option<&str>,
    ) -> Option<(&'static str, Option<String>)> {
        let (api, mut rest) = self.named_step(line)?;
        if rest.take("Origin")? != "Library" || rest.take("ChangeType")? != "Card.IsRemembered" {
            return None;
        }
        rest.take("NoLooking");
        rest.take("ForgetChanged");
        let place = match (
            rest.take("Destination")?.as_str(),
            rest.take("Tapped").as_deref(),
        ) {
            ("Hand", None) => "ChooseMove::Hand",
            ("Graveyard", None) => "ChooseMove::Graveyard",
            ("Battlefield", None) => "ChooseMove::Battlefield { tapped: false }",
            ("Battlefield", Some("True")) => "ChooseMove::Battlefield { tapped: true }",
            _ => return None,
        };
        // One that moves a number of them shuffles unless told not to; one
        // that moves all of them only when told to.
        let shuffle = rest.take("Shuffle");
        let shuffled = match api.as_str() {
            "ChangeZoneAll" => shuffle.as_deref() == Some("True"),
            "ChangeZone" => {
                rest.take("ChangeNum")?;
                rest.take("Mandatory").filter(|yes| yes == "True")?;
                shuffle.is_none()
            }
            _ => return None,
        };
        let mut after = rest.take("SubAbility");
        if !rest.exhausted() {
            return None;
        }
        if !shuffled {
            let (api, mut shuffle) = self.named_step(after.as_deref())?;
            after = shuffle.take("SubAbility");
            if api != "Shuffle"
                || !matches!(shuffle.take("Defined").as_deref(), None | Some("You"))
                || !shuffle.exhausted()
            {
                return None;
            }
        }
        if !self.zones2_prints(&["then shuffle", "shuffle the chosen cards into your library"]) {
            return None;
        }
        Some((place, after))
    }
}
