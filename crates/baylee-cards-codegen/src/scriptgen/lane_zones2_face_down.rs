//! Cards put onto the battlefield face down: a cloak, a manifest of other
//! cards than the top ones of your library, and cards that only come face
//! down (`Effect::PutFaceDown`).
use super::lane_zones2::Aim;
use super::{Params, Tx};

const MANIFESTED: &str = "FaceDownAs::Manifested";
const CLOAKED: &str = "FaceDownAs::Cloaked";

/// The top card of one player's library, as a script names it.
fn owner_of_the_top_card(defined: &str) -> Option<&str> {
    let whose = defined.strip_prefix("ValidLibrary Card.TopLibrary+")?;
    whose
        .strip_prefix("OwnedBy ")
        .or_else(|| whose.strip_prefix("ControlledBy "))
}

fn put(cards: &str, only: &str, under: &str, how: &str, tapped: bool) -> String {
    format!(
        "Effect::PutFaceDown {{ cards: {cards}, only: &{only}, under: {under}, how: {how}, \
         tapped: {tapped} }}"
    )
}

/// `effect` for the cards `chooser` picks from their hand.
fn from_hand(filter: &str, min: u8, max: &str, effect: &str) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Hand(PlayerRel::You), \
         filter: &{filter}, min: {min}, max: {max}, reveal_chosen: false, \
         movement: ChooseMove::None, not_chosen_movement: ChooseMove::None, then: &[{effect}], \
         for_unchosen: &[] }}"
    )
}

/// A choice among the cards just looked at that are still in the library.
fn looked_at(min: i64, max: i64, movement: &str, rest: &str, then: &str) -> String {
    format!(
        "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Remembered, \
         filter: &Filter::InZone(ZoneRef::Library), min: {min}, max: Amount::Fixed({max}), \
         reveal_chosen: false, movement: {movement}, not_chosen_movement: {rest}, \
         then: &[{then}], for_unchosen: &[] }}"
    )
}

impl Tx<'_> {
    /// Whether [`Self::zones2_face_down`] is for this line.
    pub(super) fn zones2_is_face_down(api: &str, p: &Params) -> bool {
        match api {
            "Cloak" | "Manifest" | "ManifestDread" => true,
            "ChangeZone" | "ChangeZoneAll" => {
                p.peek("FaceDown") == Some("True") && p.peek("Destination") == Some("Battlefield")
            }
            "Dig" => {
                p.peek("FaceDown") == Some("True")
                    && p.peek("DestinationZone") == Some("Battlefield")
            }
            _ => false,
        }
    }

    pub(super) fn zones2_face_down(
        &mut self,
        api: &str,
        p: &mut Params,
        aim: Aim<'_>,
    ) -> Option<Vec<String>> {
        match api {
            "Cloak" => self.zones2_manifests(p, CLOAKED, aim),
            "Manifest" => self.zones2_manifests(p, MANIFESTED, aim),
            "ManifestDread" if aim.is_nobody() => self.zones2_manifests_dread_x_times(p),
            "Dig" => self.zones2_top_cards_face_down(p, aim),
            "ChangeZone" | "ChangeZoneAll" => self.zones2_moves_face_down(p, aim),
            _ => None,
        }
    }

    /// "Cloak the top card of that player's library", "cloak a card from
    /// your hand", "manifest those cards".
    fn zones2_manifests(&mut self, p: &mut Params, how: &str, aim: Aim<'_>) -> Option<Vec<String>> {
        let count = match p.take("Amount") {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => self.zones2_amount(&raw)?,
        };
        if let Some(choices) = p.take("Choices") {
            if !matches!(p.take("ChoiceZone").as_deref(), None | Some("Hand"))
                || !matches!(choices.as_str(), "Card.YouCtrl" | "Card.YouOwn" | "Card")
                || count != "Amount::Fixed(1)"
                || p.has("Defined")
                || !matches!(p.take("DefinedPlayer").as_deref(), None | Some("You"))
                || !self.zones2_prints(&["a card from your hand"])
            {
                return None;
            }
            let effect = put(
                "FaceDownCards::Of(DefinedObjects::Found)",
                "Filter::Any",
                "Some(PlayerRel::You)",
                how,
                false,
            );
            return Some(vec![from_hand(
                "Filter::Any",
                1,
                "Amount::Fixed(1)",
                &effect,
            )]);
        }
        let defined = p.take("Defined");
        let player = p.take("DefinedPlayer");
        let (cards, under) = match defined.as_deref() {
            None | Some("TopOfLibrary") => {
                let library =
                    self.wave11_player_of_line(player.as_deref(), aim.named(), aim.is_here())?;
                // Each player manifests the top cards of their own library.
                let under = if library == "PlayerRel::You" {
                    "Some(PlayerRel::You)"
                } else {
                    "None"
                };
                (
                    format!("FaceDownCards::Top {{ library: {library}, count: {count} }}"),
                    under,
                )
            }
            Some("Remembered") if player.is_none() => (
                "FaceDownCards::Remembered".to_string(),
                "Some(PlayerRel::You)",
            ),
            Some(defined) if player.is_none() && count == "Amount::Fixed(1)" => {
                let whose = owner_of_the_top_card(defined)?;
                let library = self.wave11_player_of_line(Some(whose), aim.named(), false)?;
                (
                    format!("FaceDownCards::Top {{ library: {library}, count: {count} }}"),
                    "Some(PlayerRel::You)",
                )
            }
            Some(_) => return None,
        };
        Some(vec![put(&cards, "Filter::Any", under, how, false)])
    }

    /// "Manifest dread X times": each time after the one before.
    fn zones2_manifests_dread_x_times(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if !matches!(p.take("DefinedPlayer").as_deref(), None | Some("You")) {
            return None;
        }
        let raw = p.take("Amount")?;
        if self.plain_num(&raw).is_some() || !self.zones2_prints(&["manifest dread x times"]) {
            return None;
        }
        let times = self.zones2_amount(&raw)?;
        Some(vec![format!(
            "Effect::RepeatProcess {{ effects: &[Effect::ManifestDread], \
             max_times: Some({times}), pre_condition: None, post_condition: None, \
             optional: false, optional_before_first: false, per_pass_this_way: false }}"
        )])
    }

    /// What the card is there, where a line says so itself. A permanent that
    /// is no creature has no power or toughness (CR 208.3).
    fn zones2_face_down_form(&self, p: &mut Params) -> Option<String> {
        let form = self.parse_face_down_spec(p)?;
        let form = if form.contains("TypeSet::") && !form.contains("TypeSet::CREATURE") {
            form.replace(
                "power: Some(2), toughness: Some(2)",
                "power: None, toughness: None",
            )
        } else {
            form
        };
        if form.contains("TypeSet::")
            && !form.contains("TypeSet::CREATURE")
            && !form.contains("power: None")
        {
            return None;
        }
        Some(format!("FaceDownAs::Plain({form})"))
    }

    fn zones2_under_whom(p: &mut Params) -> Option<&'static str> {
        match p.take("GainControl").as_deref() {
            None => Some("None"),
            Some("True" | "You") => Some("Some(PlayerRel::You)"),
            Some(_) => None,
        }
    }

    /// "Put the top two cards of that player's library onto the battlefield
    /// face down under your control. They're 2/2 Cyberman artifact
    /// creatures."
    fn zones2_top_cards_face_down(&mut self, p: &mut Params, aim: Aim<'_>) -> Option<Vec<String>> {
        p.take("DestinationZone");
        p.take("FaceDown");
        if p.take("ChangeNum")? != "All" {
            return None;
        }
        let defined = p.take("Defined");
        let library = self.wave11_player_of_line(defined.as_deref(), aim.named(), aim.is_here())?;
        let raw = p.take("DigNum")?;
        let count = self.zones2_amount(&raw)?;
        let under = Self::zones2_under_whom(p)?;
        let form = self.zones2_face_down_form(p)?;
        let tapped = p.take("Tapped").as_deref() == Some("True");
        Some(vec![put(
            &format!("FaceDownCards::Top {{ library: {library}, count: {count} }}"),
            "Filter::Any",
            under,
            &form,
            tapped,
        )])
    }

    /// "Return it to the battlefield face down", "put all creature cards
    /// milled this way onto the battlefield face down", "put any number of
    /// cards from your hand onto the battlefield face down".
    fn zones2_moves_face_down(&mut self, p: &mut Params, aim: Aim<'_>) -> Option<Vec<String>> {
        p.take("Destination");
        p.take("FaceDown");
        if !aim.is_nobody() {
            return None;
        }
        let origin = p.take("Origin")?;
        let under = Self::zones2_under_whom(p)?;
        let form = self.zones2_face_down_form(p)?;
        let tapped = match p.take("Tapped").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let Some(defined) = p.take("Defined") else {
            return self.zones2_chosen_or_linked_face_down(p, &origin, under, &form, tapped);
        };
        let (cards, only) = match defined.as_str() {
            "TriggeredCard" | "TriggeredNewCard" | "TriggeredNewCardLKICopy"
                if origin == "Graveyard"
                    && self.zones2_prints(&["return it to the battlefield"]) =>
            {
                let only = if p.peek("ConditionDefined") == Some("TriggeredCard") {
                    p.take("ConditionDefined");
                    let valid = p.take("ConditionPresent")?;
                    if !self.zones2_prints(&["if it's a permanent card"])
                        || valid != "Card.Permanent"
                    {
                        return None;
                    }
                    self.zones2_only_these(&valid)?
                } else {
                    "Filter::Any".to_string()
                };
                (
                    "FaceDownCards::Of(DefinedObjects::Spec(TargetSpec::EventObject))",
                    only,
                )
            }
            "Remembered" => ("FaceDownCards::Remembered", "Filter::Any".to_string()),
            some => {
                let kind = some.strip_prefix("Remembered.")?;
                if !matches!(origin.as_str(), "Graveyard" | "Graveyard,Exile" | "Exile") {
                    return None;
                }
                ("FaceDownCards::Remembered", self.zones2_only_these(kind)?)
            }
        };
        Some(vec![put(cards, &only, under, &form, tapped)])
    }

    /// "Look at the top five cards of your library, cloak two of them, and put
    /// the rest on the bottom of your library in a random order"; "manifest
    /// one of those cards, then put the other on the top or bottom of your
    /// library".
    pub(super) fn zones2_looks_and_puts_face_down(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let caught = Self::zones2_says(
            p,
            &[
                ("DigNum", "*"),
                ("ChangeNum", "*"),
                ("?RestRandomOrder", "*"),
                ("?LibraryPosition2", "*"),
                ("?PrimaryPrompt", "*"),
                ("SkipReorder", "True"),
                ("RememberChanged", "True"),
                ("DestinationZone", "Library"),
                ("LibraryPosition", "0"),
            ],
        )?;
        let (seen, taken) = (self.plain_num(&caught[0])?, self.plain_num(&caught[1])?);
        let word = match taken {
            1 => "one",
            2 => "two",
            _ => return None,
        };
        let (verb, how) = match self.named_step(sub.as_deref())?.0.as_str() {
            "Cloak" => ("Cloak", CLOAKED),
            "Manifest" => ("Manifest", MANIFESTED),
            _ => return None,
        };
        let put_there: &[(&str, &str)] = &[("Defined", "Remembered"), ("?Amount", "1")];
        let said = format!("{} {word} of th", verb.to_ascii_lowercase());
        if !self.zones2_prints(&[&said]) {
            return None;
        }
        let (rest, last) = match (caught[2].as_str(), caught[3].as_str()) {
            ("True", "")
                if self.zones2_prints(&[
                    "put the rest on the bottom of your library in a random order",
                ]) =>
            {
                self.zones2_goes_on(sub, &[(verb, put_there)])?;
                ("ChooseMove::BottomOfLibraryRandom", None)
            }
            ("", "0")
                if (seen, taken) == (2, 1)
                    && self
                        .zones2_prints(&["put the other on the top or bottom of your library"]) =>
            {
                self.zones2_goes_on(
                    sub,
                    &[
                        (verb, put_there),
                        (
                            "Dig",
                            &[
                                ("DigNum", "1"),
                                ("ChangeNum", "1"),
                                ("?NoReveal", "True"),
                                ("NoLooking", "True"),
                                ("Optional", "True"),
                                ("DestinationZone", "Library"),
                                ("LibraryPosition", "0"),
                            ],
                        ),
                    ],
                )?;
                (
                    "ChooseMove::None",
                    Some(looked_at(
                        0,
                        1,
                        "ChooseMove::TopOfLibrary",
                        "ChooseMove::BottomOfLibrary",
                        "",
                    )),
                )
            }
            _ => return None,
        };
        let effect = put(
            "FaceDownCards::Of(DefinedObjects::Found)",
            "Filter::Any",
            "Some(PlayerRel::You)",
            how,
            false,
        );
        let mut then = vec![looked_at(taken, taken, "ChooseMove::None", rest, &effect)];
        then.extend(last);
        Some(vec![Self::zones2_captured(
            format!(
                "Effect::PeekAndReveal {{ library: PlayerRel::You, count: Amount::Fixed({seen}), \
                 reveal_all: false, reveal_chosen: false, filter: &Filter::Any, min_pick: 0, \
                 max_pick: 0, picked: PeekPickDest::StayOnTop, rest: PeekRestDest::StayInOrder, \
                 if_picked: &[] }}"
            ),
            &then,
        )])
    }

    /// "Exiles their graveyard", and where the card later speaks of what was
    /// exiled with it, exiled so that it is found again (CR 607.2a).
    pub(super) fn zones2_exiled_graveyard(&self, player: &str) -> String {
        if matches!(player, "PlayerRel::Chosen" | "PlayerRel::You")
            && self.has_linked_exile_reader()
        {
            format!(
                "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: \
                 ChooseZone::Graveyard({player}), filter: &Filter::Any, min: 0, \
                 max: Amount::Fixed(0), reveal_chosen: false, movement: ChooseMove::None, \
                 not_chosen_movement: ChooseMove::ExileLinked, then: &[], for_unchosen: &[] }}"
            )
        } else {
            format!("Effect::ExileGraveyard {{ player: {player} }}")
        }
    }

    fn zones2_only_these(&mut self, valid: &str) -> Option<String> {
        let expr = self.filter_expr_in_zone(valid, true)?;
        Some(self.body.filter_static("FACE_DOWN", &expr))
    }

    fn zones2_chosen_or_linked_face_down(
        &mut self,
        p: &mut Params,
        origin: &str,
        under: &str,
        form: &str,
        tapped: bool,
    ) -> Option<Vec<String>> {
        let valid = p.take("ChangeType")?;
        match origin {
            "Exile" => {
                let kind: Vec<&str> = valid
                    .split(['.', '+'])
                    .filter(|atom| *atom != "ExiledWithSource")
                    .collect();
                if kind.len() + 1 != valid.split(['.', '+']).count() {
                    return None;
                }
                let kind = match kind.as_slice() {
                    ["Card"] => "Filter::Any".to_string(),
                    ["Card", rest @ ..] => {
                        self.zones2_only_these(&format!("Card.{}", rest.join("+")))?
                    }
                    [one] => self.zones2_only_these(one)?,
                    _ => return None,
                };
                let cards = format!(
                    "FaceDownCards::Of(DefinedObjects::AllInZone {{ zone: ZoneSel::LinkedExile, \
                     filter: &{kind} }})"
                );
                Some(vec![put(&cards, "Filter::Any", under, form, tapped)])
            }
            "Hand" => {
                let number = p.take("ChangeNum")?;
                let all = self.svars.get(number.trim())?.trim() == "Count$ValidHand Card.YouOwn";
                if !all
                    || valid != "Card"
                    || !self.zones2_prints(&["put any number of cards from your hand"])
                {
                    return None;
                }
                let effect = put(
                    "FaceDownCards::Of(DefinedObjects::Found)",
                    "Filter::Any",
                    "Some(PlayerRel::You)",
                    form,
                    tapped,
                );
                Some(vec![from_hand(
                    "Filter::Any",
                    0,
                    "Amount::Fixed(255)",
                    &effect,
                )])
            }
            _ => None,
        }
    }
}
