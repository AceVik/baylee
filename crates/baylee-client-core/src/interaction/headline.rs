//! What a question says: its headline, and the lines that build it.

#[allow(clippy::wildcard_imports)] // the interaction's own vocabulary
use super::*;

/// Whether the roster says the house is answering for that chair.
///
/// Read off the flag rather than from anything the seat is doing, for the
/// reason `SeatRole` gives: a held chair keeps its player's name, life total
/// and hand, so there is nothing else about it to recognise. A client with no
/// roster yet says no and prints the name alone, which is what it said
/// before this existed.
fn held_by_the_house(statics: Option<&GameStatic>, player: PlayerId) -> bool {
    statics.is_some_and(|s| {
        s.seats
            .iter()
            .find(|seat| seat.player == player)
            .is_some_and(|seat| crate::board::SeatRole::of(seat) == crate::board::SeatRole::Away)
    })
}

fn waiting_line(lang: Lang, statics: Option<&GameStatic>, player: PlayerId) -> String {
    let name = seat_name(lang, statics, player);
    let phrase = if held_by_the_house(statics, player) {
        Phrase::WaitingForHeldSeat
    } else {
        Phrase::WaitingForPlayer
    };
    phrase.fill(lang, &[&name])
}

impl Prompt {
    /// What the bar says to a seat that has kept its opening hand while
    /// others are still deciding theirs (#257), or `None`.
    ///
    /// Read off the view because there is no question to read it off: a host
    /// sends each seat only its own, so from its keep until turn 1 this seat
    /// holds none, and the shelf stood empty over a hand that could not be
    /// played. `None` while this seat is still deciding (its own question is
    /// the sentence then) and from turn 1 on, when `deciding` is empty.
    #[must_use]
    pub fn after_keeping(view: &PlayerView) -> Option<Self> {
        let others = view.deciding;
        (!others.is_empty() && !others.contains(view.seat)).then_some(Self::Deciding { others })
    }

    /// The keep question as the engine asks it: what keeping costs is
    /// known before the first mulligan and while the next one is free (none
    /// then, CR 103.5); otherwise [`Self::with_mulligans`] reads it.
    #[must_use]
    pub const fn mulligan(taken: u8, free: bool, can_take: bool) -> Self {
        Self::Mulligan {
            taken,
            free,
            bottom: if free || taken == 0 { Some(0) } else { None },
            can_take,
        }
    }

    /// The keep question with what keeping costs, where `tally` has seen
    /// this seat's questions from its first one; every other prompt as it
    /// stands.
    #[must_use]
    pub fn with_mulligans(self, tally: &MulliganTally) -> Self {
        match self {
            Self::Mulligan {
                taken,
                free,
                bottom: None,
                can_take,
            } => Self::Mulligan {
                taken,
                free,
                bottom: tally.bottom(taken),
                can_take,
            },
            other => other,
        }
    }

    /// A short line for the prompt bar.
    ///
    /// `statics` is the roster, and it is here for the two lines that are
    /// about **somebody else**: the one that says whose answer the table is
    /// waiting for, and the one that says who offered a draw. Both had the
    /// seat and printed it as a number — "Warte auf Platz 1", "ein Remis
    /// wurde angeboten" — which is answerable at a duel by knowing there is
    /// only one other chair, and is not a question at all at a table of four.
    /// [`crate::i18n::seat_name`] numbers a seat the roster does not describe,
    /// so a frame drawn before `GameStatic` arrives says what it used to.
    #[must_use]
    pub fn headline(
        &self,
        lang: Lang,
        turn: Turn,
        statics: Option<&GameStatic>,
        owing: bool,
    ) -> String {
        self.headline_naming(lang, turn, statics, owing, &|_| None)
    }

    /// [`Self::headline`], naming the creatures a question is about where
    /// the line has room for them: the two a share of combat damage passes
    /// between, and the attacker a band forms around. Without their names
    /// both are counts ("creature 1 of 2", "the band"), which is no
    /// question at a table with two Bears on it.
    ///
    /// `name` is the renderer's: what an object on the table is called in
    /// the reader's language, `None` for one it cannot name, which keeps
    /// the count.
    #[must_use]
    pub fn headline_naming(
        &self,
        lang: Lang,
        turn: Turn,
        statics: Option<&GameStatic>,
        owing: bool,
        name: &dyn Fn(ObjectId) -> Option<String>,
    ) -> String {
        self.headline_naming_targets(lang, turn, statics, owing, name, &|_| None)
    }

    /// The question for targets, with the one player it is about when it
    /// comes once for each.
    fn targets_headline(
        &self,
        lang: Lang,
        statics: Option<&GameStatic>,
        target_name: &dyn Fn(baylee_core::ids::DamageSourceRef) -> Option<String>,
    ) -> String {
        let Self::ChooseTargets {
            reason,
            min,
            max,
            whose,
        } = self
        else {
            return String::new();
        };
        let question = targets_line(lang, reason, *min, *max, statics, target_name);
        match whose {
            Some(player) => {
                let player = seat_name(lang, statics, *player);
                Phrase::TargetForPlayer.fill(lang, &[&player, &question])
            }
            None => question,
        }
    }

    /// Names historical retargets only through an exact-incarnation callback.
    #[must_use]
    #[allow(clippy::too_many_lines)] // One line per question.
    pub fn headline_naming_targets(
        &self,
        lang: Lang,
        turn: Turn,
        statics: Option<&GameStatic>,
        owing: bool,
        name: &dyn Fn(ObjectId) -> Option<String>,
        target_name: &dyn Fn(baylee_core::ids::DamageSourceRef) -> Option<String>,
    ) -> String {
        let name = |id: ObjectId| name(id).filter(|n| !n.trim().is_empty());
        match self {
            Self::TextReplacement { .. }
            | Self::ChooseManaAbility { .. }
            | Self::ChooseDamageSource { .. }
            | Self::ChooseDamageEffect { .. }
            | Self::AllocatePrevention { .. }
            | Self::ChooseCards {
                reason: ChoicePrompt::CastFaceDown { .. } | ChoicePrompt::CommandCard,
                ..
            } => self.resolution_headline(lang),
            Self::Waiting { on: Some(p) } => waiting_line(lang, statics, *p),
            Self::Waiting { on: None } => Phrase::JustWaiting.text(lang).to_string(),
            // One seat by name, as any other wait; several by count, because
            // eight names do not fit the shelf and the carets already point
            // at each of them.
            Self::Deciding { others } => match others.len() {
                0 => Phrase::JustWaiting.text(lang).to_string(),
                1 => Self::Waiting {
                    on: others.iter().next(),
                }
                .headline_naming(lang, turn, statics, owing, &name),
                n => Phrase::WaitingForPlayers.fill(lang, &[&n.to_string()]),
            },
            Self::Mulligan {
                taken,
                free,
                bottom,
                can_take,
            } => mulligan_headline(lang, *taken, *free, *bottom, *can_take),
            Self::BottomCards { count } => {
                Phrase::PutOnBottom.fill_count(lang, usize::from(*count), &[])
            }
            // Not "You have priority". A priority window is an invitation, and
            // stating the rules term for it — next to a button labelled OK —
            // read as a modal that had to be dismissed before play could go on.
            //
            // And not "Your move" on an opponent's turn, which is the same
            // invitation and a different sentence: a player reads "Du bist
            // dran" over the Pass button as *it is your turn*, and then reads
            // the phase rail and the seat bars as disagreeing with it.
            //
            // A payment window is the one priority round where neither of
            // those is true. It is deliberately shaped like nothing — mana
            // abilities and no plays — so it arrives here as an ordinary
            // `Priority` and said "Your move" over a board with nothing to
            // move. `owing` is the caller reading `PlayerView::owed`, which
            // exists precisely because this is not derivable: an offer of
            // mana abilities with nothing castable is also every quiet
            // window in the game.
            Self::Priority { .. } if owing => Phrase::PayOrPass.text(lang).to_string(),
            Self::Priority { .. } => priority_line(lang, turn),
            Self::DeclareAttackers => Phrase::DeclareAttackers.text(lang).to_string(),
            Self::DeclareBlockers { .. } => Phrase::DeclareBlockers.text(lang).to_string(),
            Self::Discard { count } => {
                Phrase::DiscardCards.fill_count(lang, usize::from(*count), &[])
            }
            Self::LegendRule => Phrase::LegendRule.text(lang).to_string(),
            Self::ChooseCards {
                reason: ChoicePrompt::ChooseRingBearer,
                ..
            } => Phrase::ChooseRingBearer.text(lang).to_string(),
            // How many creatures is not the question; their total power is.
            Self::ChooseCards {
                reason: ChoicePrompt::CostTap,
                power: Some(power),
                ..
            } => Phrase::TapWithPower.fill(lang, &[&power.to_string()]),
            // Nor how many cards here: the mana symbols on them are.
            Self::ChooseCards {
                symbols: Some(price),
                ..
            } => price.line(lang),
            Self::ChooseCards {
                reason,
                min,
                max,
                library,
                rest_to_graveyard,
                ..
            } => {
                let line = choose_cards_line(lang, *reason, *min, *max, *library, statics, &name);
                if *rest_to_graveyard {
                    Phrase::RestToYourGraveyard.fill(lang, &[&line])
                } else {
                    line
                }
            }
            Self::ChooseTargets { .. } => self.targets_headline(lang, statics, target_name),
            // Landwalk choices may offer nonbasic land subtypes too. Keep
            // their question distinct from creature-type choices.
            Self::ChooseSubtype { options }
                if !options.is_empty()
                    && options
                        .iter()
                        .all(|s| baylee_core::types::SubtypeSet::BASIC_LANDS.contains(*s)) =>
            {
                Phrase::ChooseBasicLandType.text(lang).to_string()
            }
            Self::ChooseSubtype { options }
                if !options.is_empty()
                    && options
                        .iter()
                        .all(|s| baylee_core::generated::subtypes::ALL_LAND_TYPES.contains(*s)) =>
            {
                Phrase::ChooseLandType.text(lang).to_string()
            }
            Self::ChooseSubtype { .. } => Phrase::ChooseCreatureType.text(lang).to_string(),
            Self::ChooseCardType { .. } => Phrase::ChooseCardType.text(lang).to_string(),
            Self::ChooseCounterKind { .. } => Phrase::ChooseCounterKind.text(lang).to_string(),
            Self::ChooseCardName { .. } => Phrase::ChooseCardName.text(lang).to_string(),
            Self::ChooseColor { .. } => Phrase::ChooseColour.text(lang).to_string(),
            Self::ChooseNumber { min, max, reason } => open_number(lang, *min, *max, *reason)
                .unwrap_or_else(|| number_line(lang, *min, *max, *reason, &name)),
            Self::PreventionShare { min, max, reason } => {
                prevention_line(lang, *min, *max, *reason, &name)
            }
            Self::ChoosePlayer { .. } => Phrase::ChoosePlayer.text(lang).to_string(),
            Self::CastMode { options, .. } => cast_choice_headline(options, lang),
            Self::ChoosePile { label: None, .. } => Phrase::ChooseOnePile.text(lang).to_string(),
            // Raging River asks once per attacker, and the question can only
            // be answered when it says which attacker it is about.
            Self::ChoosePile {
                label: Some(attacker),
                ..
            } => name(*attacker).map_or_else(
                || Phrase::ChooseRiverLabel.text(lang).to_string(),
                |attacker| Phrase::ChooseRiverLabelFor.fill(lang, &[&attacker]),
            ),
            Self::Arrange {
                split_library: true,
                ..
            } => Phrase::OrderBothEnds.text(lang).to_owned(),
            Self::Arrange {
                reason,
                onto,
                library,
                ..
            } => arrange_line(lang, *reason, *onto, *library, statics),
            Self::CostChoice => Phrase::CostChoiceHeading.text(lang).to_owned(),
            Self::LuckOffer { card } => super::opening_hand::luck_offer_line(card, lang),
            Self::Reselect(about) => match about {
                Reselect::Creature => Phrase::ReselectCreature,
                Reselect::Attacked => Phrase::ReselectAttacked,
            }
            .text(lang)
            .to_string(),
            Self::FaceDownPile { min, max } => choose_line(
                lang,
                Phrase::NounCardsForFaceDownPile,
                u32::from(*min),
                u32::from(*max),
            ),
            Self::TakePile(used) => pile_line(lang, *used, statics),
            Self::ReplaceDestruction { card } => Phrase::ReplaceDestructionBy.fill(lang, &[card]),
            Self::UnspentMana { card } => Phrase::UnspentManaBy.fill(lang, &[card]),
            Self::AttackInstead => Phrase::AttackInstead.text(lang).to_string(),
            Self::ReturningCommander => Phrase::ReturningCommanderToCommandZone
                .text(lang)
                .to_string(),
            Self::MayDoWithCounters { counters } => {
                let counters: Vec<_> = counters
                    .iter()
                    .map(|entry| {
                        let n = usize::from(entry.count);
                        format!("{n} {}", view_counter_label_counted(entry.kind, lang, n))
                    })
                    .collect();
                let question = Phrase::UseTheOptionalAbility.text(lang);
                format!("{question} ({})", counters.join(", "))
            }
            Self::MayPay { cost } => format!(
                "{} ({})",
                Phrase::UseTheOptionalAbility.text(lang),
                super::whole_price(lang, cost)
            ),
            Self::YesNo { question, whose } => yes_no_line(lang, *question, *whose, statics, &name),
            Self::GameOver => Phrase::TheGameIsOver.text(lang).to_string(),
        }
    }
}

/// The line a choice of cards gets: the few reasons whose line is no count
/// of cards, another player's library named, and every other reason said by
/// the noun it counts ([`cards_line`]).
fn choose_cards_line(
    lang: Lang,
    reason: ChoicePrompt,
    min: u8,
    max: u8,
    library: Option<PlayerId>,
    statics: Option<&GameStatic>,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> String {
    match reason {
        // Delve and convoke are not selections of cards or of targets:
        // both are "spend what you have to help pay", and a line saying
        // so is the difference between a question and a puzzle.
        ChoicePrompt::Delve => Phrase::DelveToHelpPay.text(lang).to_string(),
        ChoicePrompt::OpeningHandAction => if max == 0 {
            Phrase::OpeningPass
        } else {
            Phrase::OpeningAction
        }
        .text(lang)
        .to_string(),
        // Crew is not "choose between one and three": the number that
        // decides is the creatures' total power, and the engine refuses
        // an answer short of it, so the line says the total.
        ChoicePrompt::CostCrew { power } => Phrase::CrewWithPower.fill(lang, &[&power.to_string()]),
        ChoicePrompt::CostSaddle { power } => {
            Phrase::SaddleWithPower.fill(lang, &[&power.to_string()])
        }
        ChoicePrompt::CollectEvidence { mana_value } => {
            Phrase::CollectEvidenceWithManaValue.fill(lang, &[&mana_value.to_string()])
        }
        // One card type at a time, and the type is the whole question:
        // the menu is that type's cards, and the next question is the
        // next type's.
        ChoicePrompt::OneOfType { card_type } => {
            Phrase::TakeOneOfType.fill(lang, &[card_type_name(card_type).text(lang)])
        }
        // Every other reason is said by the noun that is counted, which is
        // the one place in this sentence where it fits: "Wähle bis zu 2
        // Karten, die nach unten gehen". Without it a tutor, a scry, a
        // put-back and a wish all read "Wähle 1 Karte", and two of those
        // four decide the turn.
        _ => foreign_library_line(lang, reason, min, max, library, statics)
            .unwrap_or_else(|| cards_line(lang, reason, min, max, statics, name)),
    }
}

/// A choice of one of two piles, said by what becomes of it.
fn pile_line(lang: Lang, used: PileUse, statics: Option<&GameStatic>) -> String {
    match used {
        PileUse::Hand { of: Some(player) } => {
            return Phrase::ChoosePileForHandOf.fill(lang, &[&seat_name(lang, statics, player)]);
        }
        PileUse::Hand { of: None } => Phrase::ChoosePileForHand,
        PileUse::Destroyed => Phrase::ChoosePileDestroyed,
        PileUse::Sacrificed => Phrase::ChoosePileSacrificed,
        PileUse::Exiled => Phrase::ChoosePileExiled,
        PileUse::Other => Phrase::ChooseOnePile,
    }
    .text(lang)
    .to_string()
}

/// A choice of cards from or onto another player's library, said with whose
/// it is: Bribery searches an opponent's. `None` for every other choice, and
/// for the deciding player's own library, which the plain noun says.
fn foreign_library_line(
    lang: Lang,
    reason: ChoicePrompt,
    min: u8,
    max: u8,
    library: Option<PlayerId>,
    statics: Option<&GameStatic>,
) -> Option<String> {
    let noun = match reason {
        ChoicePrompt::SearchLibrary | ChoicePrompt::SearchLibraryTappedAndHand => {
            Phrase::NounCardsFromLibraryOf
        }
        ChoicePrompt::SearchLibraryOrGraveyard => Phrase::NounCardsFromLibraryOrGraveyardOf,
        ChoicePrompt::PutBackOnTop => Phrase::NounCardsToTopOf,
        ChoicePrompt::PutOnBottom => Phrase::NounCardsToBottomOf,
        ChoicePrompt::PutIntoHand => Phrase::NounCardsToHandOf,
        _ => return None,
    };
    let owner = seat_name(lang, statics, library?);
    let noun = noun.fill_count(lang, usize::from(max), &[&owner]);
    Some(choose_line_of(lang, &noun, u32::from(min), u32::from(max)))
}

/// The headline of an arrangement: why the cards are being placed, and for
/// a plain order, where. `library` is the owner of the library they go
/// back into when it is another player's (Architects of Will aimed at
/// them, Jace's +2), whom the line then names.
fn arrange_line(
    lang: Lang,
    reason: ArrangePrompt,
    onto: Option<ArrangePlace>,
    library: Option<PlayerId>,
    statics: Option<&GameStatic>,
) -> String {
    if let Some(owner) = library.map(|owner| seat_name(lang, statics, owner)) {
        let theirs = match (reason, onto) {
            (ArrangePrompt::Order, Some(ArrangePlace::LibraryTop)) => Some(Phrase::OrderOnTopOf),
            (ArrangePrompt::Order, Some(ArrangePlace::LibraryBottom)) => {
                Some(Phrase::OrderOnBottomOf)
            }
            // The scry's shape about another player's library is no scry.
            (ArrangePrompt::Scry, _) => Some(Phrase::LookAtTopOf),
            _ => None,
        };
        if let Some(phrase) = theirs {
            return phrase.fill(lang, &[&owner]);
        }
    }
    let phrase = match (reason, onto) {
        (ArrangePrompt::Order, Some(ArrangePlace::LibraryTop)) => Phrase::OrderOnTop,
        (ArrangePrompt::Order, Some(ArrangePlace::LibraryBottom)) => Phrase::OrderOnBottom,
        (ArrangePrompt::Order, Some(ArrangePlace::Graveyard)) => Phrase::OrderGraveyard,
        (ArrangePrompt::Order, None) => Phrase::PutInOrder,
        (ArrangePrompt::Scry, _) => Phrase::ScryPrompt,
        (ArrangePrompt::Surveil, _) => Phrase::SurveilPrompt,
        (ArrangePrompt::DiscardToLibrary, _) => Phrase::DiscardToLibraryPrompt,
        (ArrangePrompt::TriggerOrder, _) | (ArrangePrompt::Order, Some(ArrangePlace::Stack)) => {
            Phrase::TriggerOrderPrompt
        }
    };
    phrase.text(lang).to_string()
}

/// What a card choice is *for*, as the noun it counts — both forms.
///
/// [`ChoicePrompt`] has twelve variants and the prompt bar used to read one of
/// them. A library search, a scry, a put-back and a wish are four different
/// decisions and were four copies of the same sentence, so a player could not
/// tell whether they were fetching something, burying it or bringing it in
/// from outside. `Delve` is answered a line earlier (it is part of a cost,
/// not a selection) and `Generic` is the plain noun, which is honest: the
/// engine did not say what it was for either.
///
/// These prompts describe what happens to each selected payment object: `CostSacrifice`,
/// `CostDiscard`, `CostTap`, `CostReturn` and `CostExile` arrive while
/// CR 601.2h is being paid, so each
/// gets a noun that says what happens to the card rather than sharing delve's
/// "spend what you have" line. A player who is told only "choose 1 card"
/// while paying for Survival of the Fittest cannot tell the discard from the
/// creature it fetches — and the tap and the return are the two whose card
/// *survives*, which nobody would guess from a sacrifice's wording. Those
/// two are not one noun either: Quirion Ranger's Forest may already be
/// tapped, and a player reading "untapped permanent to tap" over their own
/// lands would look for the wrong one. `CostExile` names its pile for the
/// same kind of reason: delve exiles from the graveyard too, but a player
/// told "card to discard" over Moorland Haunt's menu would look in their
/// hand.
///
/// `LeaveTapped` is the one that is neither: the untap step asking the
/// active player which of their permanents stay tapped (CR 502.3). Its noun
/// says what *not* choosing does, because the empty answer is the whole
/// board untapping and a player shown "permanent to untap" over a menu of
/// one would read the question backwards. `Untap` is the same step under a
/// limit (Smoke, Winter Orb), where the menu is what may untap and at least
/// one must, so its noun says what choosing does.
///
/// `Band` is the attacking player naming the creatures that attack in a
/// band with one that has banding (CR 702.22c). Its noun says what choosing
/// does; naming none attacks without a band.
///
/// `Dredge` and `DrawReplacement` are asked about one card draw at a time
/// (CR 121.2) and are whole sentences in [`cards_line`], as the entry
/// replacements are; their arm here only keeps the match exhaustive. The
/// question a draw can also raise through `Discard` (Chains of Mephistopheles)
/// and `PutOnBottom` (Aladdin's Lamp's top cards, the one left is drawn) is
/// said by those prompts' own nouns, which read true there.
///
/// `RevealOrEnterTapped` is a reveal land asking which card from hand to
/// show, and a whole sentence in [`cards_line`]: "up to 1 card to reveal"
/// left out what the showing is for, and the land came in tapped.
fn choice_noun(reason: ChoicePrompt) -> Phrase {
    match reason {
        ChoicePrompt::RemoveLandCounters => Phrase::NounLandsToRemoveCounters,
        ChoicePrompt::Keep => Phrase::NounCardsToKeep,
        ChoicePrompt::KeepLands => Phrase::NounLandsToKeep,
        ChoicePrompt::KeepCreatures => Phrase::NounCreaturesToKeep,
        ChoicePrompt::KeepPermanents => Phrase::NounPermanentsToKeep,
        ChoicePrompt::SearchLibrary => Phrase::NounCardsFromLibrary,
        ChoicePrompt::SearchLibraryOrGraveyard => Phrase::NounCardsFromLibraryOrGraveyard,
        ChoicePrompt::SearchLibraryTappedAndHand => Phrase::NounCardsFromLibraryTappedAndHand,
        ChoicePrompt::PutBackOnTop => Phrase::NounCardsToTop,
        ChoicePrompt::Wish => Phrase::NounCardsOutside,
        ChoicePrompt::CostSacrifice | ChoicePrompt::SacrificeFor { .. } => {
            Phrase::NounPermanentsToSacrifice
        }
        ChoicePrompt::CostDiscard | ChoicePrompt::Discard | ChoicePrompt::LookAtHand => {
            Phrase::NounCardsToDiscard
        }
        ChoicePrompt::CostTap
        | ChoicePrompt::CostTapExactlyOrNone { .. }
        | ChoicePrompt::CostCrew { .. }
        | ChoicePrompt::CostSaddle { .. }
        | ChoicePrompt::Waterbend => Phrase::NounPermanentsToTap,
        ChoicePrompt::CostReturn => Phrase::NounPermanentsToReturn,
        ChoicePrompt::CostExile | ChoicePrompt::CollectEvidence { .. } => Phrase::NounCardsToExile,
        ChoicePrompt::CostRemoveCounter => Phrase::NounPermanentsToRemoveCounter,
        ChoicePrompt::LeaveTapped => Phrase::NounPermanentsToLeaveTapped,
        ChoicePrompt::Untap => Phrase::NounPermanentsToUntap,
        ChoicePrompt::Band { .. } => Phrase::NounAttackersToBand,
        ChoicePrompt::BlockWith { .. } => Phrase::NounAttackersToBlock,
        ChoicePrompt::LeftPile => Phrase::NounCreaturesForLeft,
        ChoicePrompt::CamouflagePile { .. } => Phrase::NounCreaturesForPile,
        // Time travel gives time counters to what has them, tapped or not.
        ChoicePrompt::TappedForCounters {
            kind: baylee_cards_dsl::CounterKind::Time,
        } => Phrase::NounForTimeCounter,
        ChoicePrompt::TappedForCounters { .. } => Phrase::NounTappedForCounters,
        ChoicePrompt::Amass => Phrase::NounArmiesToAmass,
        ChoicePrompt::Proliferate => Phrase::NounProliferatePermanents,
        ChoicePrompt::RevealDiscard => Phrase::NounDiscardsToReveal,
        ChoicePrompt::RevealOrEnterTapped => Phrase::NounCardsToReveal,
        ChoicePrompt::Amplify => Phrase::NounCardsToAmplify,
        ChoicePrompt::Devour { .. } => Phrase::NounCreaturesToDevour,
        ChoicePrompt::ManifestDread => Phrase::NounCardsToManifest,
        ChoicePrompt::ChooseRingBearer => Phrase::NounCreaturesForRingBearer,
        ChoicePrompt::Splice => Phrase::NounCardsToSplice,
        ChoicePrompt::CipherEncode => Phrase::NounCreatureForCipher,
        ChoicePrompt::Champion => Phrase::NounPermanentToChampion,
        ChoicePrompt::PutIntoHand => Phrase::NounCardsToHand,
        ChoicePrompt::PutOnBottom => Phrase::NounCardsToBottom,
        ChoicePrompt::PlayFromExile => Phrase::NounCardsToPlay,
        ChoicePrompt::PutOntoBattlefield => Phrase::NounCardsToBattlefield,
        ChoicePrompt::PutIntoGraveyard => Phrase::NounCardsToGraveyard,
        ChoicePrompt::FirstPile => Phrase::NounCardsForFirstPile,
        ChoicePrompt::FromGraveyard => Phrase::NounCardsFromGraveyard,
        ChoicePrompt::NewHost { .. } => Phrase::NounNewHostsFor,
        ChoicePrompt::Behold
        | ChoicePrompt::BeholdOrPay { .. }
        | ChoicePrompt::LookAtLibrary
        | ChoicePrompt::Delve
        | ChoicePrompt::OneOfType { .. }
        | ChoicePrompt::CastFaceDown { .. }
        | ChoicePrompt::CommandCard
        | ChoicePrompt::EntryOrder
        | ChoicePrompt::EntryReplacement
        | ChoicePrompt::Dredge
        | ChoicePrompt::DrawReplacement
        | ChoicePrompt::LifeGainReplacement
        | ChoicePrompt::Vote
        | ChoicePrompt::OpeningHandAction
        | ChoicePrompt::Generic => Phrase::NounCards,
    }
}

/// The line a choice of cards gets, said by the noun that is counted.
///
/// The band is the leader's, and a table of banding creatures is a table of
/// them: that line says which one it forms around, where it can be named.
fn cards_line(
    lang: Lang,
    reason: ChoicePrompt,
    min: u8,
    max: u8,
    statics: Option<&GameStatic>,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> String {
    // Whole sentences, not counted nouns: the question is which of several
    // rules applies (CR 616.1) or whether a draw is replaced at all
    // (CR 702.52a), and "up to 1 card" says neither.
    let sentence = match reason {
        ChoicePrompt::EntryOrder => Some(Phrase::ChooseEntryOrder),
        ChoicePrompt::EntryReplacement => Some(Phrase::ChooseEntryReplacement),
        ChoicePrompt::Dredge => Some(Phrase::ChooseDredge),
        ChoicePrompt::DrawReplacement => Some(Phrase::ChooseDrawReplacement),
        ChoicePrompt::LifeGainReplacement => Some(Phrase::ChooseLifeGainReplacement),
        ChoicePrompt::RevealOrEnterTapped => Some(Phrase::RevealToEnterUntapped),
        // A vote is not "choose 1 card": the answer is a ballot the table is
        // told (CR 701.38a), and the tally stands beside it (`ballots_line`).
        ChoicePrompt::Vote => Some(Phrase::CastYourVote),
        _ => None,
    };
    if let Some(phrase) = sentence {
        return phrase.text(lang).to_owned();
    }
    if let ChoicePrompt::CostTapExactlyOrNone { count } = reason {
        return Phrase::ChooseExactlyOrNoTaps.fill(lang, &[&count.to_string()]);
    }
    if reason == ChoicePrompt::LookAtLibrary {
        return Phrase::InspectLibrary.text(lang).to_owned();
    }
    if let ChoicePrompt::BeholdOrPay { mana } = reason {
        return if min == 0 {
            Phrase::BeholdOrPayInstructions.fill(lang, &[&mana.to_string()])
        } else {
            Phrase::BeholdInstructions.text(lang).to_owned()
        };
    }
    if reason == ChoicePrompt::Behold {
        return if min == 0 {
            Phrase::BeholdOptionalInstructions
        } else {
            Phrase::BeholdInstructions
        }
        .text(lang)
        .to_owned();
    }
    if reason == ChoicePrompt::LookAtHand && max == 0 {
        return Phrase::InspectHand.text(lang).to_owned();
    }
    if let ChoicePrompt::Band { with } = reason
        && let Some(leader) = name(with)
    {
        let noun = Phrase::NounAttackersToBandWith.fill_count(lang, usize::from(max), &[&leader]);
        return choose_line_of(lang, &noun, u32::from(min), u32::from(max));
    }
    if let ChoicePrompt::CamouflagePile { pile, of } = reason {
        let noun = Phrase::NounCreaturesForPileOf.fill_count(
            lang,
            usize::from(max),
            &[&pile.to_string(), &of.to_string()],
        );
        return choose_line_of(lang, &noun, u32::from(min), u32::from(max));
    }
    // An Aura's new host names the Aura (09.10.: Kudzu asked for "up to 1
    // card").
    if let ChoicePrompt::NewHost { aura } = reason {
        let aura = name(aura).unwrap_or_else(|| Phrase::NounTheAura.text(lang).to_owned());
        let noun = Phrase::NounNewHostsFor.fill_count(lang, usize::from(max), &[&aura]);
        return choose_line_of(lang, &noun, u32::from(min), u32::from(max));
    }
    if let ChoicePrompt::BlockWith { blocker } = reason
        && let Some(blocker) = name(blocker)
    {
        let noun = Phrase::NounAttackersForBlocker.fill_count(lang, usize::from(max), &[&blocker]);
        return choose_line_of(lang, &noun, u32::from(min), u32::from(max));
    }
    let selection = choose_line(lang, choice_noun(reason), u32::from(min), u32::from(max));
    if let ChoicePrompt::SacrificeFor { player } = reason {
        Phrase::SacrificeForPlayer.fill(lang, &[&seat_name(lang, statics, player), &selection])
    } else {
        selection
    }
}

/// Payment instructions distinguish a fixed debt from an optional amount.
#[must_use]
pub fn payment_line(lang: Lang, payment: baylee_core::mana::ManaPayment) -> String {
    match payment {
        baylee_core::mana::ManaPayment::Fixed(_) => Phrase::PayOrPass.text(lang).to_owned(),
        baylee_core::mana::ManaPayment::AnyAmount { preventable_damage } => {
            Phrase::PrepareManaPayment.fill(lang, &[&preventable_damage.to_string()])
        }
        baylee_core::mana::ManaPayment::Variable { min, max } => {
            Phrase::PrepareVariableMana.fill(lang, &[&min.to_string(), &max.to_string()])
        }
    }
}

/// A target question, including which existing target a retarget may replace.
fn targets_line(
    lang: Lang,
    reason: &TargetPrompt,
    min: u32,
    max: u32,
    statics: Option<&GameStatic>,
    name: &dyn Fn(baylee_core::ids::DamageSourceRef) -> Option<String>,
) -> String {
    match reason {
        TargetPrompt::Convoke => Phrase::TapToHelpPay.text(lang).to_string(),
        // Entering as a copy chooses; it does not target.
        TargetPrompt::CopyOf => choose_line(lang, Phrase::NounPermanentsToCopy, min, max),
        TargetPrompt::Targets => choose_line(lang, Phrase::NounTargets, min, max),
        TargetPrompt::DistinctManaValues(_) => Phrase::DifferentManaValues.text(lang).to_string(),
        TargetPrompt::Retarget { current, index, of } => {
            let target = match current {
                baylee_engine::choice::TargetRef::Object(id) => {
                    name(*id).unwrap_or_else(|| Phrase::PreviousTarget.text(lang).to_string())
                }
                baylee_engine::choice::TargetRef::Player(id) => seat_name(lang, statics, *id),
            };
            let question = if min == 0 {
                Phrase::ChooseNewTargetOrKeep
            } else {
                Phrase::ChooseNewTarget
            };
            Phrase::RetargetContext.fill(
                lang,
                &[
                    &(u64::from(*index) + 1).to_string(),
                    &of.to_string(),
                    &target,
                    question.text(lang),
                ],
            )
        }
    }
}

/// A plain number whose bound the engine left open (`u32::MAX`, where
/// nothing the engine knows caps it), said as open: "from 0 to 4294967295"
/// read as a technical fault over an X the board pays seven for (QA
/// 06.12.2026, #5). The table caps an X by what the seat can pay wherever it
/// can work that out.
fn open_number(lang: Lang, min: u32, max: u32, reason: NumberPrompt) -> Option<String> {
    (max == u32::MAX
        && matches!(
            reason,
            NumberPrompt::X | NumberPrompt::Choice | NumberPrompt::Assist
        ))
    .then(|| Phrase::ChooseNumberFrom.fill(lang, &[&min.to_string()]))
}

/// The line a number question gets: the range to choose from, or, for one
/// target's share of a division, that target by its place in the order the
/// player chose them (the order the stack shows) and what is still to give.
fn number_line(
    lang: Lang,
    min: u32,
    max: u32,
    reason: NumberPrompt,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> String {
    let (min, max) = (min.to_string(), max.to_string());
    // Which creature's damage, and which creature this share is for: the
    // attacker's controller divides it among its blockers (CR 510.1c), and
    // "creature 1 of 2" names neither.
    if let NumberPrompt::CombatDamage {
        source,
        recipient,
        index,
        of,
        left,
        lethal,
    } = reason
        && let (Some(source), Some(recipient)) = (name(source), name(recipient))
    {
        let share = Phrase::CombatDamageShareNamed.fill(
            lang,
            &[
                &source,
                &recipient,
                &(u64::from(index) + 1).to_string(),
                &of.to_string(),
                &left.to_string(),
                &min,
                &max,
            ],
        );
        return with_trample(lang, share, lethal);
    }
    match reason {
        NumberPrompt::Sacrifices => Phrase::ChooseSacrificeCount.fill(lang, &[&min, &max]),
        NumberPrompt::EnergyPayment { candidates } => {
            Phrase::ChooseEnergyPayment.fill(lang, &[&min, &max, &candidates.to_string()])
        }
        NumberPrompt::TextReplacement { .. } => {
            Phrase::ChooseTextReplacement.text(lang).to_string()
        }
        NumberPrompt::Counters { target, kind } => {
            let label = counter_label(kind, lang);
            name(target).map_or_else(
                || Phrase::ChooseCounters.fill(lang, &[&label, &min, &max]),
                |target| Phrase::ChooseCountersNamed.fill(lang, &[&label, &target, &min, &max]),
            )
        }
        NumberPrompt::X | NumberPrompt::Choice | NumberPrompt::Assist => {
            Phrase::ChooseNumberIn.fill(lang, &[&min, &max])
        }
        NumberPrompt::ManaPayment { preventable_damage } => {
            Phrase::ChooseManaPayment.fill(lang, &[&min, &max, &preventable_damage.to_string()])
        }
        NumberPrompt::VariableManaPayment => Phrase::ChooseVariableMana.fill(lang, &[&min, &max]),
        NumberPrompt::VariableEnergyPayment => {
            Phrase::ChooseVariableEnergy.fill(lang, &[&min, &max])
        }
        NumberPrompt::VariableLifePayment => Phrase::ChooseVariableLife.fill(lang, &[&min, &max]),
        NumberPrompt::Replicate { cost } => {
            Phrase::ReplicateHowOften.fill(lang, &[&cost.to_string(), &min, &max])
        }
        NumberPrompt::Multikicker { cost } => {
            Phrase::MultikickerHowOften.fill(lang, &[&cost.to_string(), &min, &max])
        }
        NumberPrompt::Squad { cost, parts } => {
            Phrase::SquadHowOften.fill(lang, &[&buyback_price(lang, cost, parts), &min, &max])
        }
        NumberPrompt::ReadAhead { saga } => name(saga).map_or_else(
            || Phrase::ChooseReadAheadChapter.fill(lang, &[&min, &max]),
            |target| Phrase::ChooseReadAheadChapterNamed.fill(lang, &[&target, &min, &max]),
        ),
        NumberPrompt::CombatDamage {
            index,
            of,
            left,
            lethal,
            ..
        } => with_trample(
            lang,
            Phrase::CombatDamageShare.fill(
                lang,
                &[
                    &(u64::from(index) + 1).to_string(),
                    &of.to_string(),
                    &left.to_string(),
                    &min,
                    &max,
                ],
            ),
            lethal,
        ),
        NumberPrompt::DivideDamage {
            index, of, left, ..
        } => Phrase::DamageShare.fill(
            lang,
            &[
                &(u64::from(index) + 1).to_string(),
                &of.to_string(),
                &left.to_string(),
                &min,
                &max,
            ],
        ),
        NumberPrompt::DivideCounters { .. } => counter_share_line(lang, &min, &max, reason, name),
    }
}

/// One target's share of prevented damage, which is asked as a share of
/// damage is.
fn prevention_line(
    lang: Lang,
    min: u32,
    max: u32,
    reason: NumberPrompt,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> String {
    let NumberPrompt::DivideDamage {
        index, of, left, ..
    } = reason
    else {
        return number_line(lang, min, max, reason, name);
    };
    Phrase::DividedShieldShare.fill(
        lang,
        &[
            &(u64::from(index) + 1).to_string(),
            &of.to_string(),
            &left.to_string(),
            &min.to_string(),
            &max.to_string(),
        ],
    )
}

fn counter_share_line(
    lang: Lang,
    min: &str,
    max: &str,
    reason: NumberPrompt,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> String {
    let NumberPrompt::DivideCounters {
        kind,
        target,
        index,
        of,
        left,
    } = reason
    else {
        return String::new();
    };
    let label = counter_label(kind, lang);
    let pos = (u64::from(index) + 1).to_string();
    let total = of.to_string();
    let remaining = left.to_string();
    let named = match target {
        baylee_core::ids::TargetRef::Object(reference) => name(reference.object),
        baylee_core::ids::TargetRef::Player(_) => None,
    };
    named.map_or_else(
        || Phrase::CounterShare.fill(lang, &[&label, &pos, &total, &remaining, min, max]),
        |target_name| {
            Phrase::CounterShareNamed.fill(
                lang,
                &[&label, &target_name, &pos, &total, &remaining, min, max],
            )
        },
    )
}

/// A share of a trampler's damage, with what its number decides: what is
/// lethal here, and that what the blockers leave over goes on (CR 702.19b).
fn with_trample(lang: Lang, share: String, lethal: Option<u32>) -> String {
    match lethal {
        Some(lethal) => {
            let note = Phrase::CombatDamageTrample.fill(lang, &[&lethal.to_string()]);
            format!("{share} {note}")
        }
        None => share,
    }
}

/// Localized plural name for counters offered by an engine choice.
#[must_use]
pub fn counter_label(kind: baylee_engine::object::CounterKind, lang: Lang) -> String {
    counters_named(kind, lang, None)
}

/// As [`counter_label`], in the form `n` counters take ("1 +1/+1 counter").
#[must_use]
pub fn counter_label_counted(
    kind: baylee_engine::object::CounterKind,
    lang: Lang,
    n: usize,
) -> String {
    counters_named(kind, lang, Some(n))
}

/// [`counter_label_counted`] for a counter as the view carries it.
#[must_use]
pub fn view_counter_label_counted(kind: baylee_view::CounterKind, lang: Lang, n: usize) -> String {
    counter_label_counted(engine_counter(kind), lang, n)
}

/// The rules' counter kind a view's stands for: the same list, the view's
/// custom id wider on the wire.
fn engine_counter(kind: baylee_view::CounterKind) -> baylee_engine::object::CounterKind {
    use baylee_engine::object::CounterKind as E;
    use baylee_view::CounterKind as V;
    match kind {
        V::Plus { power, toughness } => E::Plus { power, toughness },
        V::Minus { power, toughness } => E::Minus { power, toughness },
        V::Loyalty => E::Loyalty,
        V::Lore => E::Lore,
        V::Time => E::Time,
        V::Charge => E::Charge,
        V::Poison => E::Poison,
        V::Energy => E::Energy,
        V::Rad => E::Rad,
        V::Lifelink => E::Lifelink,
        V::Level => E::Level,
        V::Flying => E::Flying,
        V::Shadow => E::Shadow,
        V::Indestructible => E::Indestructible,
        V::Hone => E::Hone,
        V::Stun => E::Stun,
        V::Finality => E::Finality,
        V::Custom(id) => E::Custom(u16::try_from(id).unwrap_or(u16::MAX)),
        V::Bore => E::Bore,
        V::Shield => E::Shield,
        V::Defense => E::Defense,
        V::Deathtouch => E::Deathtouch,
        V::FirstStrike => E::FirstStrike,
        V::DoubleStrike => E::DoubleStrike,
        V::Haste => E::Haste,
        V::Hexproof => E::Hexproof,
        V::Menace => E::Menace,
        V::Reach => E::Reach,
        V::Trample => E::Trample,
        V::Vigilance => E::Vigilance,
    }
}

/// A counter kind's name; with no count, the plural.
fn counters_named(
    kind: baylee_engine::object::CounterKind,
    lang: Lang,
    n: Option<usize>,
) -> String {
    use baylee_engine::object::CounterKind;
    let say = |phrase: Phrase, args: &[&str]| match n {
        Some(n) => phrase.fill_count(lang, n, args),
        None => phrase.fill(lang, args),
    };
    match kind {
        CounterKind::Plus { power, toughness } => say(
            Phrase::LogCountersPlus,
            &[&power.to_string(), &toughness.to_string()],
        ),
        CounterKind::Minus { power, toughness } => say(
            Phrase::LogCountersMinus,
            &[&power.to_string(), &toughness.to_string()],
        ),
        CounterKind::Loyalty => say(Phrase::LogCountersLoyalty, &[]),
        CounterKind::Lore => say(Phrase::LogCountersLore, &[]),
        CounterKind::Bore => say(Phrase::LogCountersBore, &[]),
        CounterKind::Shield => say(Phrase::LogCountersShield, &[]),
        CounterKind::Defense => say(Phrase::LogCountersDefense, &[]),
        CounterKind::Time => say(Phrase::LogCountersTime, &[]),
        CounterKind::Charge => say(Phrase::LogCountersCharge, &[]),
        CounterKind::Poison => say(Phrase::LogCountersPoison, &[]),
        CounterKind::Energy => say(Phrase::LogCountersEnergy, &[]),
        CounterKind::Rad => say(Phrase::LogCountersRad, &[]),
        CounterKind::Lifelink => say(Phrase::LogCountersLifelink, &[]),
        CounterKind::Deathtouch => say(Phrase::LogCountersDeathtouch, &[]),
        CounterKind::Level => say(Phrase::LogCountersLevel, &[]),
        CounterKind::Hone => say(Phrase::LogCountersHone, &[]),
        CounterKind::Stun => say(Phrase::LogCountersStun, &[]),
        CounterKind::Finality => say(Phrase::LogCountersFinality, &[]),
        CounterKind::Flying => say(Phrase::LogCountersFlying, &[]),
        CounterKind::Shadow => say(Phrase::LogCountersShadow, &[]),
        CounterKind::Indestructible => say(Phrase::LogCountersIndestructible, &[]),
        CounterKind::FirstStrike => say(Phrase::LogCountersFirstStrike, &[]),
        CounterKind::DoubleStrike => say(Phrase::LogCountersDoubleStrike, &[]),
        CounterKind::Haste => say(Phrase::LogCountersHaste, &[]),
        CounterKind::Hexproof => say(Phrase::LogCountersHexproof, &[]),
        CounterKind::Menace => say(Phrase::LogCountersMenace, &[]),
        CounterKind::Reach => say(Phrase::LogCountersReach, &[]),
        CounterKind::Trample => say(Phrase::LogCountersTrample, &[]),
        CounterKind::Vigilance => say(Phrase::LogCountersVigilance, &[]),
        baylee_cards_dsl::counters::AGE => say(Phrase::LogCountersAge, &[]),
        CounterKind::Custom(id) => {
            let noun = say(Phrase::LogCountersOther, &[]);
            baylee_cards_dsl::counters::ASSIGNED
                .iter()
                .find(|(_, assigned)| *assigned == kind)
                .map_or_else(
                    || format!("{noun} ({id})"),
                    |(name, _)| format!("{name} {noun}"),
                )
        }
    }
}

/// The name of one card type, for a question asked about it or a permanent's
/// chosen card type (CR 205.2a).
#[must_use]
pub fn card_type_phrase(card_type: baylee_core::types::TypeSet) -> Phrase {
    use baylee_core::types::TypeSet;
    [
        (TypeSet::ARTIFACT, Phrase::KindArtifact),
        (TypeSet::BATTLE, Phrase::KindBattle),
        (TypeSet::CREATURE, Phrase::KindCreature),
        (TypeSet::ENCHANTMENT, Phrase::KindEnchantment),
        (TypeSet::INSTANT, Phrase::KindInstant),
        (TypeSet::KINDRED, Phrase::KindKindred),
        (TypeSet::LAND, Phrase::KindLand),
        (TypeSet::PLANESWALKER, Phrase::KindPlaneswalker),
        (TypeSet::SORCERY, Phrase::KindSorcery),
    ]
    .into_iter()
    .find_map(|(t, name)| card_type.contains(t).then_some(name))
    .unwrap_or(Phrase::KindOther)
}

fn card_type_name(card_type: baylee_core::types::TypeSet) -> Phrase {
    card_type_phrase(card_type)
}

/// "Choose two cards", with the noun as an argument rather than glued on.
///
/// A count and a noun agree differently in different languages, so the whole
/// sentence has to be one phrase — pasting a translated noun onto a
/// translated "choose up to" is how a translation ends up ungrammatical.
///
/// The noun is a counted phrase and **`max` picks its form**, because
/// `max` is the number the noun stands next to in all three frames: "up to
/// 2 cards", "1 card", "1–3 cards". A range whose top is more than one is
/// plural however low it starts.
fn choose_line(lang: Lang, noun: Phrase, min: u32, max: u32) -> String {
    choose_line_of(
        lang,
        &noun.fill_count(lang, usize::try_from(max).unwrap_or(usize::MAX), &[]),
        min,
        max,
    )
}

/// [`choose_line`] with the counted noun already written.
fn choose_line_of(lang: Lang, noun: &str, min: u32, max: u32) -> String {
    match (min, max) {
        // A search that finds nothing is asked all the same: the player looks
        // through the library and says so.
        (0, 0) => Phrase::BrowseNothingHere.text(lang).to_string(),
        (0, m) => Phrase::ChooseUpTo.fill(lang, &[&m.to_string(), noun]),
        (a, b) if a == b => Phrase::ChooseExactly.fill(lang, &[&a.to_string(), noun]),
        (a, b) => Phrase::ChooseBetween.fill(lang, &[&a.to_string(), &b.to_string(), noun]),
    }
}

/// A buyback cost in full, its mana and then what else it asks, in the order
/// the cards print them: "{3}", "sacrifice a permanent", "pay 3 life, discard
/// a card at random". The whole price, because the question is where the
/// player decides it and nothing after it says the rest.
pub fn buyback_price(
    lang: Lang,
    cost: baylee_core::mana::ManaCost,
    parts: baylee_engine::choice::BuybackParts,
) -> String {
    let counted =
        |phrase: Phrase, n: u8| (n > 0).then(|| phrase.fill_count(lang, usize::from(n), &[]));
    let pieces = [
        (cost != baylee_core::mana::ManaCost::ZERO).then(|| cost.to_string()),
        (parts.life > 0).then(|| Phrase::BuybackPriceLife.fill(lang, &[&parts.life.to_string()])),
        counted(Phrase::BuybackPriceSacrifice, parts.sacrifices),
        counted(Phrase::BuybackPriceDiscard, parts.discards),
        counted(Phrase::BuybackPriceDiscardRandom, parts.random_discards),
    ];
    pieces.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

/// The roster is taken for the questions that are about another player, and
/// `name` for a life payment that is for one permanent; `whose` is that
/// permanent's player where it is not the deciding one
/// ([`Interaction::prompt_in`]).
const fn gift_ask_phrase(kind: baylee_cards::dsl::GiftKind) -> Phrase {
    match kind {
        baylee_cards::dsl::GiftKind::Card => Phrase::GiftAskCard,
        baylee_cards::dsl::GiftKind::Food => Phrase::GiftAskFood,
        baylee_cards::dsl::GiftKind::TappedFish => Phrase::GiftAskTappedFish,
        baylee_cards::dsl::GiftKind::Treasure => Phrase::GiftAskTreasure,
        baylee_cards::dsl::GiftKind::Octopus => Phrase::GiftAskOctopus,
        baylee_cards::dsl::GiftKind::ExtraTurn => Phrase::GiftAskExtraTurn,
    }
}

fn assign_unblocked_line(
    lang: Lang,
    attacker: ObjectId,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> String {
    let text = Phrase::AssignDamageAsThoughUnblocked.text(lang);
    match name(attacker) {
        Some(card) => format!("{card} — {text}"),
        None => text.to_string(),
    }
}

fn counted_counter_prompt_line(
    phrase: Phrase,
    lang: Lang,
    kind: baylee_cards_dsl::CounterKind,
    count: u16,
) -> String {
    phrase.fill(
        lang,
        &[
            &count.to_string(),
            &counter_label_counted(kind, lang, usize::from(count)),
        ],
    )
}

fn tribute_ask_line(lang: Lang, counters: u16) -> String {
    Phrase::TributeAsk.fill(
        lang,
        &[
            &counters.to_string(),
            &counter_label_counted(
                baylee_cards_dsl::CounterKind::P1P1,
                lang,
                usize::from(counters),
            ),
        ],
    )
}

#[allow(clippy::too_many_lines)] // one arm per `YesNoPrompt` variant
fn yes_no_line(
    lang: Lang,
    question: YesNoPrompt,
    whose: Option<PlayerId>,
    statics: Option<&GameStatic>,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> String {
    match question {
        YesNoPrompt::SacrificeToEnter { count } => {
            Phrase::SacrificeToEnter.fill(lang, &[&count.to_string()])
        }
        YesNoPrompt::EnterTappedForCounters { kind, amount } => {
            counted_counter_prompt_line(Phrase::EnterTappedForCounters, lang, kind, amount)
        }
        YesNoPrompt::PayLifeOrEnterTapped { amount } => {
            Phrase::PayLifeOrTapped.fill(lang, &[&amount.to_string()])
        }
        YesNoPrompt::PayEnergy { amount } => Phrase::PayEnergy.fill(lang, &[&amount.to_string()]),
        YesNoPrompt::ProliferatePlayer { player } => {
            Phrase::ProliferatePlayer.fill(lang, &[&seat_name(lang, statics, player)])
        }
        YesNoPrompt::ManaAnyType => Phrase::UseManaAnyType.text(lang).to_string(),
        YesNoPrompt::Kicker => Phrase::PayAdditionalCost.text(lang).to_string(),
        YesNoPrompt::Bargain => Phrase::BargainAsk.text(lang).to_string(),
        YesNoPrompt::Offspring { cost, parts } => {
            Phrase::OffspringAsk.fill(lang, &[&buyback_price(lang, cost, parts)])
        }
        YesNoPrompt::Casualty { min_power } => {
            Phrase::CasualtyAsk.fill(lang, &[&min_power.to_string()])
        }
        YesNoPrompt::Conspire => Phrase::ConspireAsk.text(lang).to_string(),
        YesNoPrompt::Tribute { counters, .. } => tribute_ask_line(lang, counters),
        YesNoPrompt::Gift { kind } => gift_ask_phrase(kind).text(lang).to_string(),
        YesNoPrompt::Riot { permanent } => entry_keyword_line(lang, permanent, true, name),
        YesNoPrompt::Unleash { permanent } => entry_keyword_line(lang, permanent, false, name),
        YesNoPrompt::ChooseFirstCostBranch { .. } => {
            Phrase::ChooseFirstCostBranchAsk.text(lang).to_string()
        }
        YesNoPrompt::AdditionalVote => Phrase::AdditionalVoteAsk.text(lang).to_string(),
        YesNoPrompt::SearchLibrary => Phrase::SearchLibraryAsk.text(lang).to_string(),
        YesNoPrompt::SearchAndShuffle => Phrase::SearchAndShuffleAsk.text(lang).to_string(),
        YesNoPrompt::OpeningHandBattlefield => {
            Phrase::OpeningHandBattlefieldAsk.text(lang).to_string()
        }
        YesNoPrompt::OpeningHandReveal => Phrase::OpeningHandRevealAsk.text(lang).to_string(),
        YesNoPrompt::AssignDamageAsThoughUnblocked { attacker } => {
            assign_unblocked_line(lang, attacker, name)
        }
        YesNoPrompt::Endure(n) => {
            Phrase::EndureAsk.fill_count(lang, usize::try_from(n).unwrap_or(usize::MAX), &[])
        }
        YesNoPrompt::KickerOption { cost, parts, .. } => {
            Phrase::KickerOptionAsk.fill(lang, &[&buyback_price(lang, cost, parts)])
        }
        YesNoPrompt::Buyback { cost, parts } => {
            Phrase::BuybackAsk.fill(lang, &[&buyback_price(lang, cost, parts)])
        }
        // Cleansing asks land by land whether to pay for that land (CR
        // 608.2d): the question names it, and whose it is where it is
        // another player's, or it cannot be answered.
        YesNoPrompt::PayLife { amount, permanent } => {
            pay_life_line(lang, amount, permanent, whose, statics, name)
        }
        YesNoPrompt::PayTax { mana } | YesNoPrompt::PayWaterbend { mana } => {
            Phrase::PayTax.fill(lang, &[&mana.to_string()])
        }
        YesNoPrompt::PayMana { cost } => Phrase::PayMana.fill(lang, &[&cost.to_string()]),
        YesNoPrompt::PayManaAndLife { cost, life } => {
            Phrase::PayManaAndLife.fill(lang, &[&cost.to_string(), &life.to_string()])
        }
        YesNoPrompt::PayPact { cost } => Phrase::PayPact.fill(lang, &[&cost.to_string()]),
        YesNoPrompt::Miracle { .. } => Phrase::CastForMiracle.text(lang).to_string(),
        YesNoPrompt::Exert { attacker } => name(attacker).map_or_else(
            || Phrase::ExertAttacker.text(lang).to_string(),
            |name| Phrase::ExertNamedAttacker.fill(lang, &[&name]),
        ),
        YesNoPrompt::RevealForMiracle { card } => name(card).map_or_else(
            || Phrase::RevealForMiracle.text(lang).to_string(),
            |name| Phrase::RevealNamedForMiracle.fill(lang, &[&name]),
        ),
        YesNoPrompt::Madness { .. } => Phrase::CastForMadness.text(lang).to_string(),
        YesNoPrompt::CastWithoutPaying { .. } => Phrase::CastWithoutPaying.text(lang).to_string(),
        YesNoPrompt::CastPaying { .. } => Phrase::CastPaying.text(lang).to_string(),
        // The `..` here is what the whole repair was: `proposer` travels with
        // the question and was dropped one line short of the sentence.
        YesNoPrompt::DrawOffer { proposer } => {
            Phrase::DrawOfferedBy.fill(lang, &[&seat_name(lang, statics, proposer)])
        }
        YesNoPrompt::CommanderZone { .. } => Phrase::CommanderToCommandZone.text(lang).to_string(),
        // The destination is the whole of the decision (CR 903.8 taxes only
        // the command zone), so the line has to name it rather than ask the
        // same question twice.
        YesNoPrompt::CommanderReplace { to_library, .. } => if to_library {
            Phrase::CommanderInsteadOfLibrary
        } else {
            Phrase::CommanderInsteadOfHand
        }
        .text(lang)
        .to_string(),
        // The line says *that* it is optional and not what the clause does:
        // the ability's own text belongs on the stack entry beside it, and
        // a second rendering of it here would be a translation of a
        // translation.
        YesNoPrompt::UseRegenerationShield { .. } => {
            Phrase::UseRegenerationShield.text(lang).to_string()
        }
        YesNoPrompt::UseShieldCounter { .. } => Phrase::UseShieldCounter.text(lang).to_string(),
        YesNoPrompt::UseDamageClearingReplacement { .. } => {
            Phrase::UseDamageClearingReplacement.text(lang).to_string()
        }
        YesNoPrompt::RemoveCountersInsteadOfUntapping { kind, count, .. } => {
            counted_counter_prompt_line(Phrase::RemoveCountersInsteadOfUntapping, lang, kind, count)
        }
        YesNoPrompt::ApplyAdditionalCountersNext {
            additional, kind, ..
        } => apply_additional_counters_line(lang, additional, kind),
        YesNoPrompt::ContinueRemovingCounters { remaining, .. } => {
            Phrase::ContinueRemovingCounters.fill_count(lang, usize::from(remaining), &[])
        }
        YesNoPrompt::MayDo => Phrase::UseTheOptionalAbility.text(lang).to_string(),
        // The owner answers, about a card that may be somebody else's
        // spell's target: the answer names both ends, so "no" is not read
        // as "no" = "leave it where it is".
        YesNoPrompt::TopOfLibrary { .. } => Phrase::TopOfLibraryOrBottom.text(lang).to_string(),
        YesNoPrompt::ClashBottom { .. } => Phrase::ClashPutOnBottom.text(lang).to_string(),
        // "No" is not "nothing": the card still leaves exile, for the hand.
        YesNoPrompt::Discover { .. } => Phrase::CastDiscovered.text(lang).to_string(),
        YesNoPrompt::SkipTurn { .. } => Phrase::SkipTurnToUntap.text(lang).to_string(),
        YesNoPrompt::GuessNamedCardInHand { holder, .. } => {
            Phrase::GuessNamedCardInHand.fill(lang, &[&seat_name(lang, statics, holder)])
        }
        YesNoPrompt::RevealHandForGuess {
            guesser,
            guessed_in_hand,
            ..
        } => reveal_hand_for_guess_line(lang, statics, guesser, guessed_in_hand),
        YesNoPrompt::Generic | YesNoPrompt::Assist => Phrase::YesOrNo.text(lang).to_string(),
    }
}

fn entry_keyword_line(
    lang: Lang,
    permanent: ObjectId,
    riot: bool,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> String {
    match (riot, name(permanent)) {
        (true, Some(named)) => Phrase::RiotAskNamed.fill(lang, &[&named]),
        (true, None) => Phrase::RiotAsk.text(lang).to_string(),
        (false, Some(named)) => Phrase::UnleashAskNamed.fill(lang, &[&named]),
        (false, None) => Phrase::UnleashAsk.text(lang).to_string(),
    }
}

fn pay_life_line(
    lang: Lang,
    amount: u32,
    permanent: Option<ObjectId>,
    whose: Option<PlayerId>,
    statics: Option<&GameStatic>,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> String {
    let amount = amount.to_string();
    match (permanent.and_then(name), whose) {
        (None, _) => Phrase::PayLife.fill(lang, &[&amount]),
        (Some(permanent), None) => Phrase::PayLifeFor.fill(lang, &[&amount, &permanent]),
        (Some(permanent), Some(player)) => Phrase::PayLifeForTheirs.fill(
            lang,
            &[&amount, &permanent, &seat_name(lang, statics, player)],
        ),
    }
}

fn apply_additional_counters_line(
    lang: Lang,
    additional: u16,
    kind: Option<baylee_cards_dsl::CounterKind>,
) -> String {
    if let Some(kind) = kind {
        Phrase::ApplyAdditionalCountersOfKindNext.fill(
            lang,
            &[
                &additional.to_string(),
                &counter_label_counted(kind, lang, usize::from(additional)),
            ],
        )
    } else {
        Phrase::ApplyAdditionalCountersNext.fill(lang, &[&additional.to_string()])
    }
}

fn reveal_hand_for_guess_line(
    lang: Lang,
    statics: Option<&GameStatic>,
    guesser: PlayerId,
    guessed_in_hand: bool,
) -> String {
    let phrase = if guessed_in_hand {
        Phrase::RevealHandForGuessInHand
    } else {
        Phrase::RevealHandForGuessNotInHand
    };
    phrase.fill(lang, &[&seat_name(lang, statics, guesser)])
}

fn priority_line(lang: Lang, turn: Turn) -> String {
    match turn {
        Turn::Mine => Phrase::YourMove.text(lang).to_string(),
        Turn::Theirs => Phrase::YouMayRespond.text(lang).to_string(),
    }
}

/// The vote in progress, as the line beside the question or the wait:
/// "Votes so far: Ada for Sol Ring, you for Juzám Djinn". `None` outside a
/// vote and before its first ballot.
///
/// Every ballot, the reading seat's own and every other seat's, in the order
/// cast, for every seat alike: each vote is announced as it is cast (CR
/// 608.2d) and the next player votes knowing it (CR 701.38a). `name` is the
/// renderer's name of a permanent on the table; one it cannot name is "a
/// permanent".
#[must_use]
pub fn ballots_line(
    lang: Lang,
    reader: Option<PlayerId>,
    view: &PlayerView,
    statics: Option<&GameStatic>,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> Option<String> {
    if view.ballots.is_empty() {
        return None;
    }
    let ballots: Vec<String> = view
        .ballots
        .iter()
        .map(|ballot| {
            let voter = if Some(ballot.voter) == reader {
                Phrase::You.text(lang).to_owned()
            } else {
                seat_name(lang, statics, ballot.voter)
            };
            let choice = name(ballot.choice)
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| Phrase::APermanent.text(lang).to_owned());
            Phrase::BallotFor.fill(lang, &[&voter, &choice])
        })
        .collect();
    Some(Phrase::VotesSoFar.fill(lang, &[&ballots.join(", ")]))
}

/// Earlier APNAP choices held for a simultaneous action (CR 101.4b, CR 101.4d),
/// shown beside the prompt or wait: "Choices so far: Ada to sacrifice Sol Ring,
/// Bo to discard a card". `None` when no simultaneous choices are being held.
#[must_use]
pub fn held_choices_line(
    lang: Lang,
    reader: Option<PlayerId>,
    view: &PlayerView,
    statics: Option<&GameStatic>,
    name: &dyn Fn(ObjectId) -> Option<String>,
) -> Option<String> {
    if view.held_choices.is_empty() {
        return None;
    }
    let choices: Vec<String> = view
        .held_choices
        .iter()
        .map(|choice| {
            let who = if Some(choice.player) == reader {
                Phrase::You.text(lang).to_owned()
            } else {
                seat_name(lang, statics, choice.player)
            };
            let object = match choice.object {
                Some(id) => name(id)
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| Phrase::APermanent.text(lang).to_owned()),
                None => Phrase::LogACard.text(lang).to_owned(),
            };
            let phrase = match choice.action {
                baylee_view::ChosenAction::Sacrifice => Phrase::ChoiceToSacrifice,
                baylee_view::ChosenAction::Discard => Phrase::ChoiceToDiscard,
                baylee_view::ChosenAction::Destroy => Phrase::ChoiceToDestroy,
                baylee_view::ChosenAction::ReturnToHand => Phrase::ChoiceToReturn,
                baylee_view::ChosenAction::ChangeControl => Phrase::ChoiceToGiveControl,
            };
            phrase.fill(lang, &[&who, &object])
        })
        .collect();
    Some(Phrase::ChoicesSoFar.fill(lang, &[&choices.join(", ")]))
}

/// The keep question's line: what keeping costs and what the next mulligan
/// does (CR 103.5), where `bottom` is known; "(2 taken)" left the player to
/// count the table's free mulligans themselves.
fn mulligan_headline(
    lang: Lang,
    taken: u8,
    free: bool,
    bottom: Option<u8>,
    can_take: bool,
) -> String {
    let Some(bottom) = bottom else {
        return if free {
            Phrase::MulliganFree.text(lang).to_string()
        } else {
            Phrase::MulliganTaken.fill(lang, &[&taken.to_string()])
        };
    };
    let keep =
        Phrase::MulliganKeepBottom.fill_count(lang, usize::from(bottom), &[&taken.to_string()]);
    if !can_take {
        return keep;
    }
    let next = if free {
        Phrase::MulliganNextFree
    } else {
        Phrase::MulliganNextCosts
    };
    format!("{keep} {}", next.text(lang))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn madness_names_both_the_cast_and_the_graveyard_fallback() {
        let question = YesNoPrompt::Madness {
            card: ObjectId::new(41, 0),
        };
        assert_eq!(
            yes_no_line(Lang::En, question, None, None, &|_| None),
            "Cast it for its madness cost, or put it into your graveyard?"
        );
        assert_eq!(
            yes_no_line(Lang::De, question, None, None, &|_| None),
            "Für die Wahnsinn-Kosten wirken oder auf deinen Friedhof legen?"
        );
    }
}
