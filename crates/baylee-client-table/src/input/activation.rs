//! Activating a card: what a press on it means, arming, firing an armed deed.

#[allow(clippy::wildcard_imports)] // the input module's shared vocabulary
use super::*;

/// Where a card on the felt lies on the screen, in logical pixels.
///
/// The four corners of its printed face, projected and boxed — not the
/// centre and a guess at a width. A card is a quad on a table seen at
/// `CAMERA_LEAN`, so what it covers on the screen depends on where at the
/// table it is and on whether it is tapped, and both of those are already in
/// its `GlobalTransform`. The mesh is built in local XY with the face on +Z
/// ([`rounded_slab_mesh`](crate::table)), so the corners are
/// `(±width/2, ±height/2, 0)` whatever the transform then does with them.
///
/// `None` when there is no table camera yet, when the entity has no place, or
/// when any corner projects behind the lens — a partly visible box is worse
/// than none, because the panel would open at an edge that is not the card's.
pub(crate) fn card_on_screen(
    card: Entity,
    places: &Query<&GlobalTransform>,
    camera: &Query<(&Camera, &GlobalTransform), With<crate::table::TableCamera>>,
) -> Option<Rect> {
    use baylee_client_core::layout::{CARD_HEIGHT, CARD_WIDTH};

    let (cam, eye) = camera.iter().next()?;
    let place = places.get(card).ok()?;
    let (hw, hh) = (CARD_WIDTH / 2.0, CARD_HEIGHT / 2.0);
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = Vec2::splat(f32::NEG_INFINITY);
    for (x, y) in [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)] {
        let at = cam
            .world_to_viewport(eye, place.transform_point(Vec3::new(x, y, 0.0)))
            .ok()?;
        min = min.min(at);
        max = max.max(at);
    }
    Some(Rect { min, max })
}

/// Arms suspend on a hand card: at once when the engine offers it now, else
/// behind the taps that pay its suspend cost. Says whether it armed anything.
pub(super) fn arm_suspend(duel: &mut Duel, object: ObjectId) -> bool {
    if duel
        .interaction
        .as_ref()
        .is_some_and(|i| i.suspend(object).is_some())
    {
        duel.cast_answer = None;
        arm(duel, object, Deed::Suspend);
        return true;
    }
    if let Some(plan) = crate::suspend_mana_for(duel, object) {
        duel.cast_answer = None;
        duel.last_error = None;
        arm(
            duel,
            object,
            Deed::Run {
                plan,
                then: crate::RunEnd::Suspend,
            },
        );
        return true;
    }
    false
}

/// Arms foretell's special action on a hand card (CR 702.143a): at once when
/// the engine offers it now, else behind the taps that pay its {2}. Says
/// whether it armed anything.
fn arm_foretell(duel: &mut Duel, object: ObjectId) -> bool {
    if duel
        .interaction
        .as_ref()
        .is_some_and(|i| i.foretell(object).is_some())
    {
        duel.cast_answer = None;
        arm(duel, object, Deed::Foretell);
        return true;
    }
    if let Some(plan) = crate::foretell_mana_for(duel, object) {
        duel.cast_answer = None;
        duel.last_error = None;
        arm(
            duel,
            object,
            Deed::Run {
                plan,
                then: crate::RunEnd::Foretell,
            },
        );
        return true;
    }
    false
}

/// Fires an armed foretell against the current offer and mana sources, or
/// with the taps the player corrected (`edited`).
fn fire_foretell(
    duel: &mut Duel,
    object: ObjectId,
    edited: Option<baylee_client_core::manaplan::Plan>,
) {
    if let Some(action) = duel.interaction.as_ref().and_then(|i| i.foretell(object)) {
        duel.submit(action);
    } else if let Some(plan) = edited.or_else(|| crate::foretell_mana_for(duel, object)) {
        duel.last_error = None;
        duel.mana_run = Some(crate::ManaRun::new(plan, object, crate::RunEnd::Foretell));
    } else {
        duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn));
    }
}

/// Whether the card `entity` belongs to is still gliding towards its mark.
///
/// Asked of an `Out`, and the hover lift is why. Hovering raises a card by
/// `HOVER_LIFT` and grows it by `HOVER_SCALE`; the growth is self-correcting,
/// the rise is not, so a pointer resting near a card's lower edge ends up
/// outside it a few frames after the hover starts. Bevy fires `Out`, the hover
/// clears, the card falls back, `Over` fires, and the card blinks for as long
/// as the pointer stays where it is.
///
/// The `grace` window below already drops events from cards sliding around —
/// but only while the pointer is *still*, and it is rearmed by every
/// `CursorMoved`. A player moving the mouse slowly across their own lands
/// therefore holds it permanently open, which is precisely the case this was
/// reported in.
///
/// So: a card that has not finished moving cannot testify that the pointer
/// went anywhere, because it is the thing that moved. A settled card's `Out`
/// is evidence and is honoured. `glide` snaps the transform onto its target
/// once inside `SETTLED`, so the comparison is exact rather than a second
/// threshold that could disagree with the first.
/// A press on a card of the table while a question waits for this seat.
fn press_in_a_question(duel: &mut Duel, object: ObjectId) -> Answer {
    duel.cast_menu = None;
    duel.ability_menu = None;
    if answer_with(duel, object) || open_pile(duel, object) {
        return Answer::Took;
    }
    if duel.browser.is_open() && duel.browser.answering() {
        // A press beside the dialog puts it aside.
        duel.put_the_sheet_down();
        return Answer::Took;
    }
    // Why this very card is no answer says more than that one is due.
    if let Some(reason) = super::range::rejected_card(duel, object) {
        duel.last_error = Some(baylee_client_core::i18n::Refusal::Said(reason));
    } else if let Some(held) = duel.standing().at_rest() {
        duel.say_held(held);
    }
    Answer::Refused
}

/// A press on a card in the dialog. In a question it answers or does nothing:
/// a card that is not offered is no press beside the dialog.
pub(super) fn activate_row(duel: &mut Duel, object: ObjectId) -> Answer {
    if !duel.standing().needs_an_answer() {
        return activate_card(duel, object);
    }
    if press_the_line(duel, object) {
        return Answer::Took;
    }
    if let Takes::No(held @ baylee_client_core::guard::Held::Full) = takes(duel, object) {
        duel.say_held(held);
        return Answer::Refused;
    }
    if answer_with(duel, object) {
        return Answer::Took;
    }
    let offered = duel
        .interaction
        .as_ref()
        .is_some_and(|i| i.selectable().contains(&object));
    if !offered {
        duel.say_held(baylee_client_core::guard::Held::NotOffered);
    }
    Answer::Refused
}

/// The cards that share a line of the list with `card`, and are the same to
/// whoever reads them.
fn copies_of(duel: &Duel, card: ObjectId) -> Vec<ObjectId> {
    duel.view.as_ref().map_or_else(
        || vec![card],
        |view| duel.browser.copies(view, duel.interaction.as_ref(), card),
    )
}

/// Whether the answer holds `card` or another on its line.
pub(super) fn line_is_taken(duel: &Duel, card: ObjectId) -> bool {
    duel.interaction.as_ref().is_some_and(|asked| {
        copies_of(duel, card)
            .iter()
            .any(|id| asked.is_selected(*id))
    })
}

/// What becomes of a card of the list that is carried to the chosen ones.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Takes {
    /// It is chosen, or one more of the equal cards on its line.
    One,
    /// The answer holds it, and every other on its line.
    Already,
    /// It may not be chosen, and why.
    No(baylee_client_core::guard::Held),
}

/// Whether the answer takes `card`, or another on its line.
pub(crate) fn takes(duel: &Duel, card: ObjectId) -> Takes {
    use baylee_client_core::guard::Held;
    let Some(asked) = duel.interaction.as_ref() else {
        return Takes::No(Held::NothingAsked);
    };
    let copies = copies_of(duel, card);
    let free = |id: &ObjectId| asked.is_selectable(*id) && !asked.is_selected(*id);
    if !copies.iter().any(free) {
        return if copies.iter().any(|id| asked.is_selected(*id)) {
            Takes::Already
        } else {
            Takes::No(Held::NotOffered)
        };
    }
    // Where one is the whole answer, another takes its place.
    let full = asked
        .bounds()
        .is_some_and(|(_, most)| most > 1 && asked.pick_count() >= most);
    if full {
        Takes::No(Held::Full)
    } else {
        Takes::One
    }
}

/// Chooses `card`, or one more of the equal ones on its line, where the
/// answer takes one ([`takes`]).
pub(crate) fn take_one(duel: &mut Duel, card: ObjectId) {
    step_the_line(duel, card, true);
}

/// Takes one `more` of the equal cards on a line, or gives the last one taken
/// back. Whether the answer is another now.
pub(super) fn step_the_line(duel: &mut Duel, card: ObjectId, more: bool) -> bool {
    let copies = copies_of(duel, card);
    let Some(asked) = duel.building() else {
        return false;
    };
    let one = if more {
        let free = |id: &&ObjectId| asked.selectable().contains(id) && !asked.is_selected(**id);
        copies.iter().find(free).copied()
    } else {
        asked.selected().filter(|id| copies.contains(id)).last()
    };
    one.is_some_and(|id| {
        matches!(
            asked.toggle(id),
            SelectionOutcome::Added | SelectionOutcome::Removed
        )
    })
}

/// A press on a line of several equal cards takes one more of them. Where the
/// answer has no room for another, or holds them all, it gives one back.
fn press_the_line(duel: &mut Duel, card: ObjectId) -> bool {
    let several = duel.browser.answers_here(duel.interaction.as_ref())
        && duel
            .interaction
            .as_ref()
            .is_some_and(|it| !it.is_ordering())
        && copies_of(duel, card).len() > 1;
    let full = duel.interaction.as_ref().is_some_and(|asked| {
        asked
            .bounds()
            .is_some_and(|(_, most)| asked.pick_count() >= most)
    });
    several && (!full && step_the_line(duel, card, true) || step_the_line(duel, card, false))
}

/// The one way a card becomes an action: play it when the engine offers
/// that, otherwise select it for the pending choice. Clicks and the
/// keyboard cursor both end here, so they can never disagree.
///
/// Between those two there is now a third answer. A spell the engine has not
/// offered because the mana is not floating yet is not a card with nothing to
/// do — it is a card that wants two lands tapped first, which is what a player
/// at a table would do without thinking about it. [`crate::mana_for`] works
/// out which lands; the run in [`crate::ManaRun`] taps them and then casts.
///
/// It answers whether the tap **did** anything, because the drawing needs to
/// know and this is the one place that can say. A tap nothing claimed is not
/// an error and is not rare — on an opponent's turn most of a hand is
/// sorceries — but it was indistinguishable from a dead button, and
/// reconstructing the answer from what changed in `Duel` would be a second
/// reading of these branches, kept in step with them by hand. See
/// [`baylee_client_core::touch`].
pub fn activate_card(duel: &mut Duel, object: ObjectId) -> Answer {
    // A dungeon is no permanent and no question asks for one: a press on its
    // card is the map's and moves nothing in the game.
    if super::dungeon::press_card(duel, object) || select_stack_stop(duel, object) {
        return Answer::Took;
    }
    // A second tap on the same card is the send. A tap on a different one is
    // a change of mind and not a confirmation, so it disarms and arms afresh
    // — unless it is a mana source of the payment being drafted, which the
    // tap corrects instead of tapping it.
    if duel.armed.as_ref().is_some_and(|a| a.object == object) {
        fire_armed(duel);
        return Answer::Took;
    }
    if edit_draft_on_click(duel, object) {
        return Answer::Took;
    }
    duel.armed = None;
    // While a question waits a card is an answer to it, a pile is opened to
    // look at, and nothing is played: no chooser opens and no plan is laid
    // that would stand there until it could be sent.
    if duel.standing().needs_an_answer() {
        return press_in_a_question(duel, object);
    }
    // A card with more than one way to be cast is asked about **first**, and
    // that ordering is the whole of AZ. Both branches under this one commit
    // to a way without saying so: the engine offers a card in `castable` only
    // for the ways the *current* pool pays for — which for Solitude with an
    // empty pool is the free evoke and nothing else — and the run below
    // floats exactly the printed cost, after which the evoke is the way that
    // has become unaffordable. Either way the player was told nothing.
    // [`crate::castmodes`] is what may be asked about.
    if duel.cast_menu.as_ref().is_some_and(|m| m.card == object) {
        // A second tap on the card whose chooser is already open does
        // nothing, the same as the ability sheet's: it is the player's own
        // question standing, not a button that failed.
        return Answer::Took;
    }
    // A tap on a *different* card puts the chooser away, which is the same
    // change of mind that disarmed above. Every branch below reaches a card
    // that opens no chooser of its own — a land, a permanent with abilities,
    // a spell with one way — and each of them left the old card's question
    // standing over the new card's deed: one headline asking how to cast
    // Solitude, one row offering to play Reveillark, and a row press that
    // armed the card the player had stopped looking at.
    duel.cast_menu = None;
    // And the way chosen for that other card goes with it. The answer
    // deliberately outlives the run that spends it — a free alternative has
    // no run at all — so the gestures that *are* a player leaving a card have
    // to say so, or the engine's next `ChooseCastMode` about it is answered
    // by a decision that was walked away from.
    if duel.cast_answer.is_some_and(|(card, _)| card != object) {
        duel.cast_answer = None;
    }
    if let Some(menu) = cast_menu_for(duel, object) {
        duel.ability_menu = None;
        duel.cast_menu = Some(menu);
        // A chooser opened afresh starts with nothing ticked.
        duel.mode_ticks = baylee_client_core::modepick::Ticks::default();
        // The chooser's foot says "A digit picks": the browser's filter box
        // lets go of the keyboard, or the digit went into the box and the
        // row stood unanswered (QA 06.12.2026, #26).
        duel.browser.stop_typing();
        return Answer::Took;
    }
    // The one way in reach is not the printed cost (`sole_way`): it is
    // armed as the chooser's row would arm it, remembered for the engine's
    // question and paid at its own price.
    if let Some(mode) = sole_way(duel, object) {
        duel.ability_menu = None;
        duel.last_error = None;
        duel.cast_answer = Some((object, mode.kind));
        duel.cast_price = Some(mode.cost);
        let then = crate::RunEnd::Cast;
        let plan = mode.plan;
        arm(duel, object, Deed::Run { plan, then });
        return Answer::Took;
    }
    if let Some(plan) = draft_to_cast(duel, object) {
        duel.last_error = None;
        let then = crate::RunEnd::Cast;
        arm(duel, object, Deed::Run { plan, then });
        return Answer::Took;
    }
    if let Some(action) = duel.interaction.as_ref().and_then(|i| i.play_card(object)) {
        // A land plays on the click (`Interaction::plays_only_as_a_land`
        // draws the line: a modal card with a spell side opens a chooser),
        // and on the second tap of a finger, which is less sure of its card.
        if !duel.lands_take_two
            && duel
                .interaction
                .as_ref()
                .is_some_and(|i| i.plays_only_as_a_land(object))
        {
            duel.submit(action);
        } else {
            arm(duel, object, Deed::Play);
        }
        return Answer::Took;
    }
    // The chooser above has already handled combinations of casts, land
    // plays and special actions. Arm a single hand special action directly.
    if arm_suspend(duel, object) || arm_foretell(duel, object) {
        return Answer::Took;
    }
    // Mana and tap-only actions retain their one-click path. A costly
    // ability opens its sentence while armed, even when it is the only row.
    if let Some(options) = abilities_of(duel, object) {
        match options.len() {
            0 => {}
            1 => {
                duel.ability_menu = None;
                if !arm_ability(duel, object, &options[0]) && !options[0].mana {
                    open_ability_sheet(duel, object);
                }
                return Answer::Took;
            }
            _ => {
                // A second tap on the card whose sheet is already open does
                // **nothing**, rather than putting the cursor and the page
                // back to the top of a list the player is reading. The card
                // is one of the two places a click does not close the sheet
                // (see `close_the_sheet_on_a_press_outside_it`), so without
                // this it would be the one place that answers a click by
                // losing the reader's place.
                if duel.ability_menu != Some(object) {
                    duel.ability_menu = Some(object);
                    duel.ability_pick = 0;
                    duel.ability_page = 0;
                    // A fresh sheet is the whole list, never a tap somebody
                    // stepped into on the card before it.
                    duel.ability_tap = None;
                }
                return Answer::Took;
            }
        }
    }
    duel.ability_menu = None;
    if answer_with(duel, object) || open_pile(duel, object) {
        Answer::Took
    } else {
        if let Some(reason) = hand_refusal(duel, object) {
            duel.last_error = Some(baylee_client_core::i18n::Refusal::Said(reason));
        }
        Answer::Refused
    }
}

/// The payment a click on `object` drafts: the taps that reach it, or, for a
/// card castable as it stands whose price has Phyrexian symbols, the draft
/// whose pay row asks how each is paid ([`crate::phyrexian`]).
///
/// Reachable before castable: a card is both only when the engine offers it
/// for Phyrexian life alone and lands could pay the mana instead (`reachable`
/// in lib.rs), and then those lands are the suggestion.
fn draft_to_cast(duel: &Duel, object: ObjectId) -> Option<baylee_client_core::manaplan::Plan> {
    duel.reachable
        .contains(&object)
        .then(|| crate::mana_ai::to_play(duel, object))
        .flatten()
        .or_else(|| crate::phyrexian::draft_for_spell(duel, object))
}

/// Puts a card into the answer being built, or takes it out.
///
/// A card on the table can stand for several, and a click on it means one
/// more of them — or one fewer, on a card of ones already chosen — rather
/// than the one it happens to be drawn as. Until #210 this toggled the drawn
/// one only, so the second click on twelve Soldiers took back the first
/// instead of sending a second.
fn answer_with(duel: &mut Duel, object: ObjectId) -> bool {
    let members = members_of(duel, object);
    if duel
        .building()
        .is_some_and(|i| i.toggle_group(&members) != SelectionOutcome::Rejected)
    {
        return true;
    }
    // A card lies tucked under its host (#305) and shows a sliver of itself
    // or nothing: an Equipment under its creature was a target a few pixels
    // wide. Where the question does not ask for the host but asks for one
    // card under it, a click on the host is a click on that card. Two under
    // one host are told apart in the question's own list (`Browser::wanted`).
    let under: Vec<Vec<ObjectId>> = tucked_under(duel, object)
        .into_iter()
        .filter(|card| {
            duel.interaction
                .as_ref()
                .is_some_and(|i| card.iter().any(|id| i.selectable().contains(id)))
        })
        .collect();
    match under.as_slice() {
        [only] => duel
            .building()
            .is_some_and(|i| i.toggle_group(only) != SelectionOutcome::Rejected),
        _ => false,
    }
}

/// The cards tucked under the card `object` is drawn in, each as the
/// objects it stands for (#305, `CardGroup::attached`).
fn tucked_under(duel: &Duel, object: ObjectId) -> Vec<Vec<ObjectId>> {
    duel.board
        .as_ref()
        .and_then(|board| board.group(object))
        .map_or_else(Vec::new, |group| {
            group
                .attached
                .iter()
                .map(|card| card.members.clone())
                .collect()
        })
}

/// Everything a card on the table stands for, or the object alone when it
/// is not a battlefield card (a hand card, a pile's top, a stack entry).
fn members_of(duel: &Duel, object: ObjectId) -> Vec<ObjectId> {
    duel.board
        .as_ref()
        .and_then(|board| board.group(object))
        .map_or_else(|| vec![object], |group| group.members.clone())
}

/// [`activate_card`], or with `whole` the same gesture meant for the whole
/// card: every permanent it stands for, at once (`Interaction::toggle_all`).
///
/// Only a choice being answered has a whole card to take — a declaration,
/// targets, a sacrifice. Anywhere else a card is one card, and the gesture
/// is an ordinary tap on it.
pub fn activate(duel: &mut Duel, object: ObjectId, whole: bool) -> Answer {
    if !whole {
        return activate_card(duel, object);
    }
    let members = duel
        .permanent_fan
        .as_ref()
        .and_then(|fan| fan.whole(duel.board.as_ref()?, object))
        .unwrap_or_else(|| members_of(duel, object));
    let answered = members.len() > 1
        && duel.building().is_some_and(|i| {
            i.legal_actions().is_none() && i.toggle_all(&members) != SelectionOutcome::Rejected
        });
    if answered {
        duel.ability_menu = None;
        return Answer::Took;
    }
    activate_card(duel, object)
}

/// Plays `object` out of the hand by a gesture that is its own confirmation:
/// a land goes down at once, and a spell is armed and shows its payment.
pub fn play_from_the_hand(duel: &mut Duel, object: ObjectId) {
    let two = std::mem::take(&mut duel.lands_take_two);
    if activate_card(duel, object) == Answer::Took {
        duel.hand_drawer.swipe(false);
    }
    duel.lands_take_two = two;
}

/// Explain a refused hand-card gesture using facts visible to this seat.
pub(crate) fn hand_refusal(duel: &Duel, object: ObjectId) -> Option<Phrase> {
    use baylee_client_core::perspective::ControlLine;
    let view = duel.view.as_ref()?;
    // Whoever decides for this seat is why, and not the card's timing or its
    // cost (CR 724.5).
    if matches!(ControlLine::of(view), Some(ControlLine::DecidedBy { .. })) {
        return Some(Phrase::CardDecidedForYou);
    }
    let card = baylee_client_core::decision::hand(view)
        .iter()
        .find(|card| card.id == object)?;
    if crate::targeting::provably_targetless_from(view, card.card, Some(card.id)) {
        return Some(Phrase::CardHasNoTarget);
    }
    // A "choose one" spell whose mode at its printed price has no legal
    // target, leaving the mode with a price of its own (Cyclonic Rift with
    // no nonland permanent to bounce leaves only overload, `{6}{U}`), which
    // the mana in reach does not pay (#00). Saying "the resources are not
    // available" about a `{1}{U}` card with five lands open reads as a
    // defect; this says which way is left and why it is out of reach.
    if crate::targeting::only_a_dearer_mode_is_left(view, card.card) {
        return Some(Phrase::OnlyDearerModeLeft);
    }
    // The deciding player's priority: this seat's, or the controlled
    // player's whose card this is (CR 724.5).
    let priority = duel.interaction.as_ref().is_some_and(|i| {
        matches!(
        i.pending(), baylee_engine::choice::Pending::Priority { player, .. }
            if *player == baylee_client_core::decision::resource_player(view))
    });
    let flash = baylee_cards::by_index(card.card.index).is_some_and(|def| {
        def.keywords.contains(baylee_cards_dsl::KeywordSet::FLASH)
            || def
                .faces
                .get(usize::from(card.card.face))
                .is_some_and(|face| face.keywords.contains(baylee_cards_dsl::KeywordSet::FLASH))
    });
    // A card the engine offers now is not at the wrong time, whatever it
    // prints: flash granted by a filter (Sigarda's Aid) rides on no field
    // of the view, and only the mana is then out of reach.
    let offered = duel
        .interaction
        .as_ref()
        .and_then(|i| i.legal_actions())
        .is_some_and(|legal| baylee_client_core::timing::offered_ordinary(view, legal, card.id));
    Some(
        if !priority || !(offered || baylee_client_core::timing::allows(view, card.types, flash)) {
            Phrase::CardWrongTime
        } else {
            Phrase::CardCostsUnavailable
        },
    )
}

/// A tap that meant nothing else, on a card lying on top of a pile or on the
/// one a hover leaves there, opens that pile ([`opens_its_pile`]).
///
/// Last of all the branches above, and that ordering is the rule rather than
/// an accident: while the engine is asking a player to choose a card out of
/// their graveyard, a tap on the top of it must *answer the question*, not
/// drop a panel over the board they are answering it from. Only a tap that
/// nothing else claimed is a request to look through the pile.
///
/// Answers whether it opened anything, which is the last word on whether the
/// tap did: everything above this has already said no.
fn open_pile(duel: &mut Duel, object: ObjectId) -> bool {
    let Some(board) = duel.board.as_ref() else {
        return false;
    };
    let opening = board.pods.iter().find_map(|pod| {
        pod.piles
            .iter()
            .find(|pile| pile.is_browsable() && opens_its_pile(pile).any(|card| card == object))
            .and_then(|pile| baylee_client_core::BrowseZone::of_pile(pile.kind, pod.player))
    });
    let opening = opening.or_else(|| {
        crate::reach::outside_doors(duel)
            .contains(&object)
            .then_some(baylee_client_core::BrowseZone::Looking)
    });
    if let Some(zone) = opening {
        duel.browser.open_at(zone);
        duel.hovered = None;
        duel.hovered_at = None;
        return true;
    }
    false
}

/// Current rows for a hand-card chooser, even if only one row remains.
pub(super) fn cast_rows_for(duel: &Duel, object: ObjectId) -> Option<crate::CastMenu> {
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    let ordinary = legal.castable.contains(&object)
        || legal.lands.contains(&object)
        || duel.reachable.contains(&object);
    let suspend_cost = crate::castmodes::suspend_cost(duel, view, legal, object);
    let modes = if ordinary {
        crate::castmodes::reachable_modes(view, legal, object)
    } else {
        // Foretell is legal in combat and over a nonempty stack; an ordinary
        // sorcery-speed row computed beside it must not become clickable too.
        crate::castmodes::foretell_mode(view, legal, object)
            .into_iter()
            .collect()
    };
    Some(crate::CastMenu {
        card: object,
        modes,
        suspend_cost,
        pick: 0,
    })
}

/// The one way a card the lands reach can be cast, where that way is not
/// its printed cost and the chooser does not name it alone
/// ([`cast_menu_for`]): a price the turn lowers (spectacle's `{R}` after an
/// opponent lost life, CR 702.137a, beside a `{2}{R}` the lands do not pay),
/// a mode with a price of its own (a Cyclonic Rift with nothing to bounce,
/// overloaded).
///
/// The click armed the printed cost (`mana_for`), found no plan for it and
/// refused a card it had lit (report 01a263cb: Skewer the Critics, two
/// Mountains, the engine naming `{2}{R}` and spectacle `{R}`). A card the
/// engine already casts off the pool keeps its own path, and so does a land
/// face or a foretell.
pub(crate) fn sole_way(duel: &Duel, object: ObjectId) -> Option<crate::castmodes::ReachableMode> {
    if !duel.reachable.contains(&object) {
        return None;
    }
    let menu = cast_rows_for(duel, object)?;
    if menu.suspend_cost.is_some() {
        return None;
    }
    match menu.modes.as_slice() {
        [mode]
            if !matches!(
                mode.kind,
                baylee_engine::choice::CastModeKind::Normal
                    | baylee_engine::choice::CastModeKind::PlayLandFace(_)
                    | baylee_engine::choice::CastModeKind::Foretell
            ) =>
        {
            Some(mode.clone())
        }
        _ => None,
    }
}

/// Opens a chooser when there are competing plays or the sole route needs
/// to be named before confirmation.
pub(crate) fn cast_menu_for(duel: &Duel, object: ObjectId) -> Option<crate::CastMenu> {
    let menu = cast_rows_for(duel, object)?;
    (menu.row_count() > 1
        || menu.modes.first().is_some_and(|m| {
            matches!(
                m.kind,
                baylee_engine::choice::CastModeKind::Kicked
                    | baylee_engine::choice::CastModeKind::OptionalCost
                    | baylee_engine::choice::CastModeKind::Prototype
                    | baylee_engine::choice::CastModeKind::Disguise
                    | baylee_engine::choice::CastModeKind::Dash
                    | baylee_engine::choice::CastModeKind::Blitz
                    | baylee_engine::choice::CastModeKind::Warp
                    | baylee_engine::choice::CastModeKind::Sneak
                    | baylee_engine::choice::CastModeKind::Modes(_)
                    | baylee_engine::choice::CastModeKind::RepeatedModes(_)
                    | baylee_engine::choice::CastModeKind::Emerge
                    | baylee_engine::choice::CastModeKind::Mutate
                    | baylee_engine::choice::CastModeKind::Bestow
                    // An Adventure or a back face alone in reach: the row
                    // names which spell the click casts.
                    | baylee_engine::choice::CastModeKind::Face(_)
                    | baylee_engine::choice::CastModeKind::Fused
                    | baylee_engine::choice::CastModeKind::Plot
                    | baylee_engine::choice::CastModeKind::Impending
                    | baylee_engine::choice::CastModeKind::Awaken
                    // Even one library-life route must be remembered: its
                    // face, modes and kicker are the answer to the engine's
                    // later question, not an ordinary cast from the hand.
                    | baylee_engine::choice::CastModeKind::LibraryTopLife { .. }
            ) || named_before_the_taps(duel, object, m.kind)
        }))
    .then_some(menu)
}

/// Whether an alternative cost alone in reach of a click that taps lands
/// first is named by a chooser of one row: every one but a price the turn
/// lowers and nothing else (spectacle, surge, prowl, the Assassins'
/// freerunning). An evoke sacrifices the creature, a pitch exiles a card
/// from the hand: the row says so before anything is tapped, as a dash's
/// does. A card the engine casts off the pool as it stands keeps its path.
fn named_before_the_taps(
    duel: &Duel,
    object: ObjectId,
    kind: baylee_engine::choice::CastModeKind,
) -> bool {
    let baylee_engine::choice::CastModeKind::Alternative(index) = kind else {
        return false;
    };
    let castable = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
        .is_some_and(|legal| legal.castable.contains(&object));
    !castable
        && duel.reachable.contains(&object)
        && duel
            .view
            .as_ref()
            .is_some_and(|view| !crate::castmodes::lowered_by_the_turn(view, object, index))
}

/// Arms a deed. The prompt bar draws what is armed, and the way out of it.
///
/// A deed that taps for its mana opens a payment's draft at once: its plan
/// is the suggestion, lit on the table, and the player corrects it before
/// saying Pay. Every arming starts a draft of its own, also of the deed
/// that was put down a moment ago: life is never still switched on from the
/// last time.
pub(super) fn arm(duel: &mut Duel, object: ObjectId, deed: Deed) {
    duel.forget_draft();
    duel.armed = Some(crate::Armed { object, deed });
    duel.refresh_owed_plan();
}

/// Re-read the chosen spell mode after any manual mana taps. A land face in
/// the same card must never stand in for the spell the player selected.
pub fn chosen_cast_plan(
    duel: &Duel,
    object: ObjectId,
) -> Option<baylee_client_core::manaplan::Plan> {
    let (card, kind) = duel.cast_answer?;
    if card != object {
        return None;
    }
    let mut modes = crate::castmodes::reachable_modes(
        duel.view.as_ref()?,
        duel.interaction.as_ref()?.legal_actions()?,
        object,
    );
    let at = crate::castmodes::way_at_price(
        modes.iter().map(|mode| (mode.kind, mode.cost)),
        kind,
        duel.cast_price,
    )?;
    Some(modes.swap_remove(at).plan)
}

/// One ability: sent outright when the whole cost is this permanent's own
/// tap, armed otherwise.
///
/// # The one-click line
///
/// `docs/history/2026-12-30-proposals/design.md` §2.5 had this as "mana abilities
/// only", on the grounds that floating mana is the cheap mistake. Playing the client
/// made the better statement of the same rule: an action is one click when **its
/// whole cost comes out of the card itself and the next untap step undoes it**, and
/// nothing else moves.
///
/// A mana ability passes that (and keeps its own CR 605.1 reason for being
/// one tap). So does `{T}: Draw a card` — the permanent is tapped, and being
/// tapped is over at the start of your next turn. Playing a land passes it
/// too, which is why [`activate_card`] sends one on the click: the worst case
/// is the wrong land in the one land drop.
///
/// What stays on the far side of the line is everything whose cost leaves the
/// card: a sacrifice, a discard, an exile, life, mana, and a loyalty ability,
/// whose counters no untap step gives back. Those are still arm-then-act,
/// because there is no undo in the engine and never will be.
///
/// Returns whether the ability was *sent*. The ability sheet stands open
/// while a row is armed — the keycap goes gilt and the same digit again
/// sends it — so the caller needs to know which of the two happened, and a
/// sheet that closed on the arming would take the digit away with it.
pub(super) fn arm_ability(
    duel: &mut Duel,
    object: ObjectId,
    option: &crate::abilities::AbilityOption,
) -> bool {
    if let Some(sent) = stage_in_window(duel, object, option) {
        return sent;
    }
    // A pip of a mana bubble, and this is the press the owner asked for. The
    // permanent has not been touched yet: the colour was chosen on a bubble
    // that cost nothing to open, and the two go out together as a one-step
    // run — the activation now, the engine's `ChooseColor` answered from
    // `ManaRun::asking` on the frame after. A `duel.submit` here would be the
    // old path exactly, which is tap first and ask second.
    if let Some(pour) = option.pour {
        duel.last_error = None;
        duel.armed = None;
        duel.mana_run = Some(crate::ManaRun::new(
            baylee_client_core::manaplan::Plan {
                steps: vec![pour.step],
                ..Default::default()
            },
            object,
            crate::RunEnd::Float,
        ));
        return true;
    }
    // A **written** mana row: the pips could not stand for this tap, because
    // what one press of it pours is a number this side cannot count. Sending
    // it would tap the card and hand the colour question to the engine's own
    // chooser; what the owner asked for is the mana dialog, so the press
    // steps into the tap and the sheet becomes that tap's bubble.
    //
    // Nothing is on the wire yet, which is the same bargain a bubble has
    // always struck: the card is tapped by the press that answers, not by the
    // press that asked.
    //
    // A step is only worth taking into a bubble that is a **question**, which
    // is why the pips are built here and counted before the sheet turns into
    // one. Two shapes would otherwise walk into a dead end: a tap that pours
    // an uncountable amount of *one* colour (`Effect::mana_dynamic` — "add
    // {G} for each Ally") has exactly one answer, and a tap whose colours no
    // board can resolve has none at all, so the sheet would become a bubble
    // with nothing in it to press. Neither is printed on a card in this pool
    // today; the rule `docs/client.md` states is general, and a row that
    // cannot ask anything is sent the way it always was.
    if option.mana
        && let PlayerAction::ActivateAbility {
            source,
            ability_index,
        } = option.action
        && source == object
        && let Some(view) = duel.view.as_ref()
        && let Some(interaction) = duel.interaction.as_ref()
        && !crate::manasources::countable(
            view,
            object,
            baylee_client_core::manaplan::Tap::Ability(ability_index),
        )
        && crate::abilities::options_for(
            baylee_client_core::Lang::En,
            view,
            interaction,
            object,
            Some(ability_index),
        )
        .len()
            > 1
    {
        duel.last_error = None;
        duel.armed = None;
        duel.ability_menu = Some(object);
        duel.ability_tap = Some(ability_index);
        duel.ability_pick = 0;
        duel.ability_page = 0;
        return false;
    }
    // Whether this row is armed already is never asked here: `fire_armed` is
    // the path for that, and it re-resolves the deed against the current
    // `LegalActions` rather than trusting a list drawn a frame ago.
    if let PlayerAction::ActivateAbility { ability_index, .. } = option.action
        && let (Some(view), Some(legal)) = (
            duel.view.as_ref(),
            duel.interaction
                .as_ref()
                .and_then(Interaction::legal_actions),
        )
        && let Some(plan) = crate::abilities::mana_for(view, legal, object, ability_index)
            .or_else(|| crate::phyrexian::draft_for_ability(duel, object, ability_index))
    {
        arm(
            duel,
            object,
            Deed::Run {
                plan,
                then: crate::RunEnd::Ability(ability_index),
            },
        );
        return false;
    }
    match abilitysheet::press(option.mana || option.tap_only, false) {
        abilitysheet::Press::Send => {
            duel.submit(option.action.clone());
            true
        }
        abilitysheet::Press::Arm | abilitysheet::Press::Fire => {
            arm(duel, object, Deed::Ability(option.action.clone()));
            false
        }
    }
}

/// While a payment is drafted — a deed armed that taps for its mana, or an
/// open window — a click on one of its mana sources corrects the draft
/// instead of tapping the source. Nothing was sent, so nothing has to be
/// undone:
///
/// - a source that taps in the draft (the suggestion's, or one the player
///   chose) is **struck**: it no longer taps, and the suggestion reaches
///   for another kind of source where one pays;
/// - any other source of the payment, struck before or never lit, is
///   **chosen**, in the colour [`choose_by_hand`] settles.
///
/// A pile stands for its members: the lit part strikes one that taps, the
/// dark part chooses one that does not. Anything that is no source of the
/// payment goes on down as before. Returns whether the click was spent.
pub(super) fn edit_draft_on_click(duel: &mut Duel, object: ObjectId) -> bool {
    if !duel.drafting() || duel.mana_run.is_some() {
        return false;
    }
    // The draft is corrected only as it stands for this payment: one kept
    // for another, or never planned, is planned now, so the click strikes
    // what the player sees lit.
    if duel.pay_for != duel.draft_owner() {
        duel.refresh_owed_plan();
    }
    let Some((cost, window)) = duel.payment_inputs() else {
        return false;
    };
    let members = members_of(duel, object);
    if let Some(&member) = members.iter().rev().find(|m| duel.will_tap(**m)) {
        duel.ability_menu = None;
        duel.pay_colours = None;
        return duel.strike(member);
    }
    // A source the draft does not tap that also offers a mana ability the
    // draft cannot stand for — Baldur's Gate's `{2}, {T}: Add X mana of any
    // one color`, which costs mana and makes a number no plan here counts —
    // opens its sheet rather than being chosen for the tap the planner
    // reads. Its pips choose that tap for the payment as the click did; its
    // written row is reachable from here too, where a click could only ever
    // choose the `{C}` (report 01a27b92c254). Only for an armed deed: that
    // row puts the deed down to make its mana first, and a window's spell
    // is already on the stack.
    if matches!(duel.draft_owner(), Some(crate::PayFor::Armed(..)))
        && let Some(&member) = members
            .iter()
            .find(|m| makes_mana_the_draft_cannot(duel, **m))
    {
        duel.pay_colours = None;
        duel.ability_menu = Some(member);
        duel.ability_tap = None;
        duel.ability_pick = 0;
        duel.ability_page = 0;
        return true;
    }
    let Some(source) = members
        .iter()
        .filter_map(|m| window.sources.iter().find(|s| s.id == *m))
        .min_by_key(|s| duel.pay_staged.is_struck(s.id))
        .cloned()
    else {
        return false;
    };
    choose_by_hand(duel, &cost, &window, &source)
}

/// Chooses `source` for the payment being drafted, settling its colour
/// without a question wherever one answer will do (`Staging::colour_for`):
/// the one colour the cost still misses, or, with none missing, the free
/// colour the rest of the hand wants most. Where several colours are still
/// missing, the permanent's own mana bubble opens with those and only those
/// ([`Duel::pay_colours`]). Returns whether the click was spent.
fn choose_by_hand(
    duel: &mut Duel,
    cost: &baylee_core::mana::ManaCost,
    window: &baylee_client_core::paystage::WindowMana,
    source: &baylee_client_core::manaplan::Source,
) -> bool {
    use baylee_client_core::paystage::{ColourAnswer, HandTap, hand_tap};
    duel.pay_colours = None;
    let taps = match hand_tap(source) {
        None => return false,
        Some(HandTap::Fixed(step)) => {
            duel.ability_menu = None;
            return duel.stage(step);
        }
        Some(HandTap::Colours(taps)) => taps,
    };
    let (Some(view), Some(legal)) = (
        duel.view.as_ref(),
        duel.interaction
            .as_ref()
            .and_then(Interaction::legal_actions),
    ) else {
        return false;
    };
    // What the rest of the hand wants is asked without the card being paid
    // for: its colours are the ones being paid now.
    let paying_for = match duel.draft_owner() {
        Some(crate::PayFor::Armed(card, _)) => Some(card),
        _ => view.casting,
    };
    let wanted = crate::manasources::wanted(view, legal, paying_for);
    // Mana that pays only generic is made by the free tap: a painland's
    // `{C}`, never its coloured damage for a colour no cost asks.
    let free: Vec<_> = taps
        .iter()
        .filter(|(_, _, free)| *free)
        .map(|(c, ..)| *c)
        .collect();
    let colors: Vec<_> = taps.iter().map(|(c, ..)| *c).collect();
    let step_for = |color| {
        taps.iter()
            .find(|(c, ..)| *c == color)
            .map_or(taps[0].1, |(_, step, _)| *step)
    };
    let hand = |offered: &[baylee_core::mana::ManaColor]| {
        let pool = if free.is_empty() { offered } else { &free };
        baylee_client_core::manaplan::colour_the_hand_wants(pool, &wanted, &window.sources)
    };
    match duel
        .pay_staged
        .colour_for(cost, window, &colors, &step_for, &hand)
    {
        None => false,
        Some(ColourAnswer::One(color)) => {
            duel.ability_menu = None;
            duel.stage(step_for(color))
        }
        Some(ColourAnswer::Ask(colors)) => {
            let tap = step_for(colors[0]).tap;
            duel.ability_menu = Some(source.id);
            duel.ability_tap = match tap {
                baylee_client_core::manaplan::Tap::Ability(index)
                    if colors.iter().all(|c| step_for(*c).tap == tap) =>
                {
                    Some(index)
                }
                _ => None,
            };
            duel.ability_pick = 0;
            duel.ability_page = 0;
            duel.pay_colours = Some((source.id, colors));
            true
        }
    }
}

/// Disarms whatever deed stands, unless it is the deed the payment being
/// drafted is for: a pip pressed in a bubble that a draft opened chooses a
/// tap of that payment and leaves its deed armed.
fn keep_the_armed_payment(duel: &mut Duel) {
    if !matches!(duel.draft_owner(), Some(crate::PayFor::Armed(..))) {
        duel.armed = None;
    }
}

/// Whether ability `index` of `object` is a mana ability a payment's draft
/// cannot stand for: one that costs mana itself and makes an amount this
/// side cannot count (Baldur's Gate's `{2}, {T}: Add X mana of any one
/// color`). The planner reads neither half, so a draft can only tap such a
/// permanent for its other mana; the ability is activated on its own, its
/// mana made before the deed is paid.
fn leaves_the_payment(view: &baylee_view::PlayerView, object: ObjectId, index: u32) -> bool {
    use baylee_cards_dsl::AbilityDef;
    // The amount is read off the printed effect: `manasources::countable`
    // answers "countable" for any tap that is no plain offer, which a tap
    // that costs mana never is.
    matches!(
        crate::manasources::ability_at(view, object, index),
        Some(
            AbilityDef::Activated { cost, effects, mana_ability: true, .. }
            | AbilityDef::ActivatedConditional { cost, effects, mana_ability: true, .. }
        ) if cost.mana != baylee_core::mana::ManaCost::ZERO
            && baylee_cards_dsl::mana_written(effects).is_some_and(|(_, amount, _)| amount.is_none())
    )
}

/// Whether `object` offers, as a written row of its sheet, a mana ability
/// the draft cannot stand for ([`leaves_the_payment`]).
fn makes_mana_the_draft_cannot(duel: &Duel, object: ObjectId) -> bool {
    let Some(view) = duel.view.as_ref() else {
        return false;
    };
    abilities_of(duel, object).is_some_and(|options| {
        options.iter().any(|option| {
            option.mana
                && option.pour.is_none()
                && matches!(option.action, PlayerAction::ActivateAbility { source, ability_index }
                    if source == object && leaves_the_payment(view, object, ability_index))
        })
    })
}

/// [`arm_ability`]'s answer while a payment is drafted: `Some(whether the
/// sheet is done)` when the press chose a tap or stepped into a colour
/// bubble, `None` when it goes on as it does outside one.
fn stage_in_window(
    duel: &mut Duel,
    object: ObjectId,
    option: &crate::abilities::AbilityOption,
) -> Option<bool> {
    // A mana ability the draft cannot stand for is not one of its taps: the
    // armed deed is put down, and the row is armed as it is outside a
    // payment, so its mana is made first. The deed is one click away again,
    // and its next plan reads the mana now floating.
    if matches!(duel.draft_owner(), Some(crate::PayFor::Armed(..)))
        && duel.mana_run.is_none()
        && let PlayerAction::ActivateAbility {
            source,
            ability_index,
        } = option.action
        && source == object
        && duel
            .view
            .as_ref()
            .is_some_and(|view| leaves_the_payment(view, object, ability_index))
    {
        duel.armed = None;
        duel.refresh_owed_plan();
        return None;
    }
    // A payment window's mana is staged, not made: the tap waits for Go and
    // can be taken back until then (`client-core::paystage`). A pip carries
    // its colour already; a row stages only when its tap asks nothing, since
    // an unanswered colour would refuse the whole payment. Anything else
    // falls through and is sent as it always was, which the window still
    // takes one action at a time.
    if duel.drafting()
        && duel.mana_run.is_none()
        && let Some(step) = staging_step(duel, object, option)
    {
        keep_the_armed_payment(duel);
        duel.ability_tap = None;
        duel.stage(step);
        return Some(true);
    }
    // A written mana row whose tap asks a colour (a painland's "{W} or
    // {U}", 1 damage) steps into that tap's own bubble, whose pips carry
    // the colour and so stage: sent from here it would tap the land, and
    // deal its damage, before the player had said Go.
    if duel.drafting()
        && duel.mana_run.is_none()
        && duel.ability_tap.is_none()
        && let PlayerAction::ActivateAbility {
            source,
            ability_index,
        } = option.action
        && source == object
        && let Some(view) = duel.view.as_ref()
        && let Some(interaction) = duel.interaction.as_ref()
        && crate::abilities::options_for(
            baylee_client_core::Lang::En,
            view,
            interaction,
            object,
            Some(ability_index),
        )
        .iter()
        .any(|o| o.pour.is_some())
    {
        keep_the_armed_payment(duel);
        duel.ability_menu = Some(object);
        duel.ability_tap = Some(ability_index);
        duel.ability_pick = 0;
        duel.ability_page = 0;
        return Some(false);
    }
    None
}

/// The tap a row or pip of `object`'s sheet stages in a payment window, when
/// it can be staged: a pip (its colour is the answer the tap asks), or a
/// mana row whose tap asks no question by the planner's reading of the
/// source.
fn staging_step(
    duel: &Duel,
    object: ObjectId,
    option: &crate::abilities::AbilityOption,
) -> Option<baylee_client_core::manaplan::Step> {
    use baylee_client_core::manaplan::{Step, Tap};
    if let Some(pour) = option.pour {
        return Some(pour.step);
    }
    if !option.mana {
        return None;
    }
    let tap = match option.action {
        PlayerAction::ActivateManaAbility { source } if source == object => Tap::Intrinsic,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        } if source == object => Tap::Ability(ability_index),
        _ => return None,
    };
    let view = duel.view.as_ref()?;
    let legal = duel.interaction.as_ref()?.legal_actions()?;
    // Without the taps that ask (an Altar's sacrifice, Urza's artifact): a
    // window is paid in one action that has no answer for their question,
    // so they are sent on their own, as any other activation is.
    let asks_nothing = crate::manasources::sources_in(view, legal, false)
        .iter()
        .filter(|s| s.id == object)
        .any(|s| {
            (s.tap == tap && (s.bundle || s.colors.len() == 1))
                || s.dear
                    .as_ref()
                    .is_some_and(|d| d.tap == tap && d.colors.len() == 1)
        });
    asks_nothing.then_some(Step {
        source: object,
        tap,
        color: None,
        second: None,
    })
}

/// Confirm the chosen spell independently of any land play the same card offers.
fn fire_cast_payment(
    duel: &mut Duel,
    object: ObjectId,
    plan: baylee_client_core::manaplan::Plan,
    confirmed: Option<crate::Confirmed>,
    settled: Option<crate::phyrexian::Settled>,
) {
    // The short-circuit below is for the *manual* land tap that may
    // have happened between the two clicks, and it must not fire when
    // the player has chosen a way to cast: the engine's answer with
    // the pool as it stands is exactly the wrong one — a Solitude
    // whose printed cost the player picked is `castable` this whole
    // time, for its free evoke. Re-plan the chosen mode, then use
    // the run even with zero taps: its final action is explicitly a
    // cast, while `play_card` prefers a legal MDFC land face.
    let chosen = duel
        .cast_answer
        .as_ref()
        .is_some_and(|(card, _)| *card == object);
    // A card the pool cannot pay for yet is cast first and paid for in the
    // window its cast opens (CR 601.2g), so the mana's triggers wait until
    // it is cast (CR 601.2i). The plan that made it reachable is only the
    // promise that the window can be paid.
    let payable = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
        .is_some_and(|legal| legal.payable.contains(&object));
    // The taps the player corrected stand for the plan: tapped first, or
    // carried into the window the cast opens and paid there.
    let edited = confirmed
        .as_ref()
        .filter(|c| c.edited)
        .map(crate::Confirmed::plan);
    if let Some(settled) = settled {
        duel.last_error = None;
        let taps = edited
            .unwrap_or_else(|| duel.taps_for(object, crate::RunEnd::Cast, settled, plan.clone()));
        let asks = crate::manasources::plan_asks(duel.view.as_ref(), &taps);
        let run = if payable && !asks {
            crate::ManaRun::cast_first(object, confirmed).carrying(plan)
        } else {
            crate::ManaRun::new(taps, object, crate::RunEnd::Cast)
        };
        duel.mana_run = Some(run.settling(settled));
    } else if chosen {
        let Some(plan) = chosen_cast_plan(duel, object) else {
            duel.cast_answer = None;
            duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn));
            return;
        };
        duel.last_error = None;
        // The window pays what the player corrected where there is any, and
        // a tap in it that asks a question is refused with the whole payment.
        let asks =
            crate::manasources::plan_asks(duel.view.as_ref(), edited.as_ref().unwrap_or(&plan));
        duel.mana_run = Some(if payable && !asks {
            crate::ManaRun::cast_first(object, confirmed).carrying(plan)
        } else {
            crate::ManaRun::new(edited.unwrap_or(plan), object, crate::RunEnd::Cast)
        });
    } else if let Some(action) = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
        .filter(|legal| legal.castable.contains(&object))
        .map(|_| PlayerAction::CastSpell { card: object })
    {
        duel.submit(action);
    } else if duel.reachable.contains(&object) {
        duel.last_error = None;
        let asks =
            crate::manasources::plan_asks(duel.view.as_ref(), edited.as_ref().unwrap_or(&plan));
        duel.mana_run = Some(if payable && !asks {
            crate::ManaRun::cast_first(object, confirmed).carrying(plan)
        } else {
            crate::ManaRun::new(edited.unwrap_or(plan), object, crate::RunEnd::Cast)
        });
    } else {
        duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn));
    }
}

/// Sends what is armed, or disarms when the engine no longer offers it.
///
/// Everything is resolved against the *current* `LegalActions` rather than
/// trusted from the tap that armed it — the rule the ability chooser and
/// [`crate::ManaRun`] both already follow. A deed that has gone stale leaves
/// nothing on the wire and says why.
pub fn fire_armed(duel: &mut Duel) {
    // A Phyrexian symbol neither its mana nor chosen life pays: the draft
    // stays as it is, and says so.
    let settled = match duel.settled() {
        Ok(settled) => settled,
        Err(short) => {
            duel.last_error = Some(Refusal::Said(short));
            return;
        }
    };
    // The draft the player said Pay to, read before its deed is taken: the
    // taps it makes and the sources it struck.
    let confirmed = duel.confirmed_draft();
    // The mana stream hears the Pay, with the taps the player chose (#574).
    duel.note_mana_pay(confirmed.as_ref().map_or(&[][..], |c| c.chosen.as_slice()));
    let edited = confirmed
        .as_ref()
        .filter(|c| c.edited)
        .map(crate::Confirmed::plan);
    let Some(armed) = duel.armed.take() else {
        return;
    };
    // The ability sheet stands open while a row is armed, because the digit
    // that armed it is the digit that sends it. Once it is sent the sheet has
    // been answered, and a list of things to do left standing over a card
    // whose ability is already on the stack is a list a player has to dismiss.
    duel.ability_menu = None;
    // The cast chooser is already closed by the press that picked a row; this
    // is the case where a deed was armed some other way while one stood.
    duel.cast_menu = None;
    match armed.deed {
        Deed::Play => {
            match duel
                .interaction
                .as_ref()
                .and_then(|i| i.play_card(armed.object))
            {
                Some(action) => {
                    duel.submit(action);
                }
                None => duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn)),
            }
        }
        Deed::Ability(action) => {
            let still_offered = abilities_of(duel, armed.object)
                .is_some_and(|options| options.iter().any(|o| o.action == action));
            if still_offered {
                duel.submit(action);
            } else {
                duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn));
            }
        }
        Deed::Run {
            plan,
            then: then @ crate::RunEnd::Ability(index),
        } => {
            if let Some(settled) = settled {
                duel.last_error = None;
                let taps =
                    edited.unwrap_or_else(|| duel.taps_for(armed.object, then, settled, plan));
                duel.mana_run =
                    Some(crate::ManaRun::new(taps, armed.object, then).settling(settled));
            } else {
                fire_ability_payment(duel, armed.object, index, edited);
            }
        }
        Deed::Run {
            plan,
            then: crate::RunEnd::Cast,
        } => fire_cast_payment(duel, armed.object, plan, confirmed, settled),
        // Manual taps between choosing and confirming can fund all or part
        // of the suspend. Pay only what remains.
        Deed::Suspend
        | Deed::Run {
            then: crate::RunEnd::Suspend,
            ..
        } => {
            if let Some(action) = duel
                .interaction
                .as_ref()
                .and_then(|i| i.suspend(armed.object))
            {
                duel.submit(action);
            } else if let Some(plan) =
                edited.or_else(|| crate::suspend_mana_for(duel, armed.object))
            {
                duel.last_error = None;
                duel.mana_run = Some(crate::ManaRun::new(
                    plan,
                    armed.object,
                    crate::RunEnd::Suspend,
                ));
            } else {
                duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn));
            }
        }
        Deed::Foretell
        | Deed::Run {
            then: crate::RunEnd::Foretell,
            ..
        } => fire_foretell(duel, armed.object, edited),
        // A pour is never armed — [`arm_ability`] starts its run on the press
        // that picks the colour, which is the whole of "the card taps once
        // the mana has been chosen". Nothing arranges this deed today; it
        // costs one line to do the right thing if something ever does, and
        // the run itself re-checks the tap against the current
        // `LegalActions` exactly as the two above do.
        Deed::Run {
            plan,
            then: then @ crate::RunEnd::Float,
        } => {
            duel.last_error = None;
            duel.mana_run = Some(crate::ManaRun::new(plan, armed.object, then));
        }
    }
}

fn open_ability_sheet(duel: &mut Duel, object: ObjectId) {
    duel.ability_menu = Some(object);
    duel.ability_pick = 0;
    duel.ability_page = 0;
    duel.ability_tap = None;
}

fn fire_ability_payment(
    duel: &mut Duel,
    object: ObjectId,
    index: u32,
    edited: Option<baylee_client_core::manaplan::Plan>,
) {
    let offered = duel
        .interaction
        .as_ref()
        .and_then(Interaction::legal_actions)
        .is_some_and(|legal| legal.abilities.contains(&(object, index)));
    if offered {
        duel.submit(PlayerAction::ActivateAbility {
            source: object,
            ability_index: index,
        });
    } else if let Some(plan) = edited.or_else(|| {
        let view = duel.view.as_ref()?;
        let legal = duel
            .interaction
            .as_ref()
            .and_then(Interaction::legal_actions)?;
        crate::abilities::mana_for(view, legal, object, index)
    }) {
        duel.last_error = None;
        duel.mana_run = Some(crate::ManaRun::new(
            plan,
            object,
            crate::RunEnd::Ability(index),
        ));
    } else {
        duel.last_error = Some(Refusal::Said(Phrase::DeedWithdrawn));
    }
}

/// What `object` is offering, if anything.
/// English deliberately: only the `action` on each option is read here —
/// what is drawn is [`crate::hud`]'s business, and this path picks an ability
/// by position or takes the only one there is.
pub(super) fn abilities_of(
    duel: &Duel,
    object: ObjectId,
) -> Option<Vec<crate::abilities::AbilityOption>> {
    let view = duel.view.as_ref()?;
    let interaction = duel.interaction.as_ref()?;
    Some(crate::abilities::only_colours(
        crate::abilities::options_for(
            baylee_client_core::Lang::En,
            view,
            interaction,
            object,
            // Only about the permanent whose sheet is standing. `activate_card`
            // asks this of whatever was clicked, and a sub-bubble opened over a
            // stranger would be the last sheet's question drawn on a new card.
            (duel.ability_menu == Some(object))
                .then(|| duel.asking_tap())
                .flatten(),
        ),
        // The same narrowing the sheet draws, so a pick by position picks
        // the pip that was drawn there.
        duel.bubble_colours(object),
    ))
}
