//! What the shelf says: the rows of answers for each kind of question.

#[allow(clippy::wildcard_imports)] // the ledge's shared vocabulary
use super::*;

/// The card names and the account's memory, for the rows that say them;
/// `None` before either is there.
pub(super) type Known<'a> = Option<(
    &'a crate::cardtext::CardTexts,
    &'a baylee_client_core::recall::Kept,
)>;

/// What one button in the middle sends.
///
/// Two mechanisms wearing one shape, which is the honest way round: an
/// [`Answer`](Says::Answer) replies to the question the engine asked and rides
/// a [`PromptButton`]; a [`Command`](Says::Command) states a condition and
/// rides a [`MenuButton`], reaching the game by the road that button's key
/// already takes.
///
/// §10.1 item 7 of the design is about the one command there is: "resolve the
/// stack" is a condition rather than a reply, and stands in the row of replies
/// anyway, because while there *is* a stack it answers the question above it —
/// no, to none of that.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::hud) enum Says {
    /// An answer to the engine's question.
    Answer(PromptAction),
    /// Something done to the game beside answering it.
    Command(super::MenuAction),
}

/// Which answers this question takes, in the order they are offered.
///
/// Lifted out of `sync_overlay` with the two suppressions that are easy to
/// read as bugs intact. `cast_menu` takes the answers away because the
/// engine's window *behind* the client's own chooser is an ordinary priority,
/// and "Pass priority" under "Choose how it is cast" is two primary answers
/// saying opposite things. `elsewhere` takes the Confirm away because the zone
/// browser's footer already draws one, and a player ticking a fetchland's
/// target saw the same word twice on one screen.
///
/// What did not come from `sync_overlay` is the middle button of a priority,
/// which had no button at all before the shelf: see [`Says`].
/// The answers to a combat declaration, with `commit` named for the side of
/// it this seat is on: the commit once something is declared, the aim's next
/// target where there is more than one, and declaring nothing.
///
/// Its own function because both arms of [`answers_for`] need the same
/// guard and differ only in one word. The guard is
/// [`crate::input::empty_combat_declaration`] rather than a second reading
/// of the same two fields, so the button and the key cannot disagree about
/// when the answer exists.
///
/// The commit leads, so the candle is on it: "Aim next" led and wore the
/// candle, the shelf's invitation, also where one defender or one attacker
/// left it nothing to aim at (played 30.10.2026). Its key `C` still moves
/// the aim wherever there is one.
fn combat_row(duel: &Duel, lang: Lang, commit: Phrase) -> Vec<(Says, String)> {
    let mut row = Vec::new();
    let Some(i) = duel.interaction.as_ref() else {
        return row;
    };
    if !crate::input::empty_combat_declaration(i) {
        row.push((
            Says::Answer(PromptAction::Confirm),
            commit.text(lang).to_string(),
        ));
    }
    if aims(i) > 1 {
        row.push((
            Says::Answer(PromptAction::AimNext),
            Phrase::AimNext.text(lang).to_string(),
        ));
    }
    row.push((
        Says::Answer(PromptAction::DeclareNothing),
        Phrase::DeclareNone.text(lang).to_string(),
    ));
    row
}

/// How many things a combat declaration can aim at: the defenders an attack
/// may choose between, the attackers a block may.
fn aims(i: &baylee_client_core::Interaction) -> usize {
    use baylee_client_core::interaction::{AttackOption, BlockRow};
    use baylee_engine::choice::Pending;
    match i.pending() {
        Pending::ChooseAttackers { .. } => i
            .attack_options()
            .iter()
            .filter(|o| matches!(o, AttackOption::Aim(_)))
            .count(),
        Pending::ChooseBlockers { .. } => i
            .block_rows()
            .iter()
            .filter(|o| matches!(o, BlockRow::Aim(_)))
            .count(),
        _ => 0,
    }
}

/// [`answers_in`] for a caller with no card names and no memory at hand.
#[cfg(test)]
pub(super) fn answers_for(
    duel: &Duel,
    lang: Lang,
    over: bool,
    waiting: bool,
    elsewhere: bool,
) -> Vec<(Says, String)> {
    answers_in(duel, lang, (over, waiting, elsewhere), None)
}

/// The answers on the shelf: `over` the game's end, `waiting` for somebody
/// else, `elsewhere` in the zone dialog.
pub(super) fn answers_in(
    duel: &Duel,
    lang: Lang,
    (over, waiting, elsewhere): (bool, bool, bool),
    known: Known<'_>,
) -> Vec<(Says, String)> {
    // Above the suppression and not below it: the hold exists **only** while
    // this seat is not being asked, so a branch under that `return` would be
    // dead code that looked like a feature.
    if holding(duel, over, waiting) {
        return vec![(
            Says::Command(super::MenuAction::ReleaseHold),
            Phrase::HoldRelease.text(lang).to_string(),
        )];
    }
    if !over && duel.my_seat_eliminated() {
        let mut row = Vec::with_capacity(2);
        if duel.offer_to_watch() {
            row.push((
                Says::Command(super::MenuAction::KeepWatching),
                Phrase::SeatKeepWatching.text(lang).to_owned(),
            ));
        }
        let exit = if duel.stayed_after_loss {
            Phrase::StopWatching
        } else {
            Phrase::LeaveTable
        };
        row.push((
            Says::Command(super::MenuAction::LeaveGame),
            exit.text(lang).to_owned(),
        ));
        return row;
    }
    if over || waiting {
        return Vec::new();
    }
    let mut row = if duel.cast_menu.is_some() {
        Vec::new()
    } else {
        question_row(duel, lang, elsewhere, known)
    };
    // A cast in its questions or its payment window can be taken back
    // (CR 734): the last answer, and `Esc`'s last rung.
    if duel.cancellable_cast().is_some() {
        row.push((
            Says::Command(super::MenuAction::CancelCast),
            Phrase::CancelCast.text(lang).to_string(),
        ));
    }
    row
}

/// The row of a question that offers cards none of which has to be taken:
/// picking a card is the yes, so the confirm waits for one, and taking none is
/// an answer of its own (`Interaction::nothing_answer`).
fn optional_cards_row(duel: &Duel, lang: Lang) -> Option<Vec<(Says, String)>> {
    let asked = duel.interaction.as_ref()?;
    let none = asked.nothing_answer()?;
    let mut row = if asked.pick_count() > 0 && asked.can_confirm() {
        confirmation_row(duel, lang)
    } else {
        Vec::new()
    };
    row.push((Says::Answer(PromptAction::No), none.text(lang).to_string()));
    Some(row)
}

fn granted_button(duel: &Duel, lang: Lang) -> Option<(Says, String)> {
    use baylee_engine::choice::GrantedActionKind;
    let offers = super::granted_offers(duel);
    if offers.is_empty() {
        return None;
    }
    let label = if offers
        .iter()
        .any(|o| matches!(o.effect, GrantedActionKind::ForcedTraitor { .. }))
    {
        Phrase::ForcedTraitor
    } else if offers
        .iter()
        .any(|o| matches!(o.effect, GrantedActionKind::RevealTraitor { .. }))
    {
        Phrase::RevealTraitor
    } else {
        Phrase::GrantedActions
    };
    Some((
        Says::Command(super::MenuAction::ToggleGrantedActions),
        label.text(lang).to_owned(),
    ))
}

/// The answers the engine's question itself takes.
fn question_row(duel: &Duel, lang: Lang, elsewhere: bool, known: Known<'_>) -> Vec<(Says, String)> {
    use baylee_engine::choice::Pending;
    let say = |action: PromptAction, phrase: Phrase| {
        (Says::Answer(action), phrase.text(lang).to_string())
    };
    // A remembered answer goes out in a moment: the one thing to say to it.
    if duel.recall.is_answering() {
        return vec![say(PromptAction::StopRemembered, Phrase::RecallStop)];
    }
    if !elsewhere && let Some(row) = optional_cards_row(duel, lang) {
        return row;
    }
    match duel
        .interaction
        .as_ref()
        .map(baylee_client_core::Interaction::pending)
    {
        // No further mulligan once the hand would open with zero cards
        // (CR 103.5): the question says so, and the button goes with it.
        Some(Pending::Mulligan { can_take, .. }) => {
            let mut row = vec![say(PromptAction::Keep, Phrase::KeepHand)];
            if *can_take {
                row.push(say(PromptAction::Mulligan, Phrase::TakeMulligan));
            }
            row
        }
        Some(pending @ Pending::YesNo { .. }) => {
            if let Some([first, second]) =
                baylee_client_core::interaction::cost_choice_labels(pending, lang)
                    .or_else(|| baylee_client_core::interaction::luck_offer_labels(pending, lang))
            {
                return vec![
                    (Says::Answer(PromptAction::Yes), first),
                    (Says::Answer(PromptAction::No), second),
                ];
            }
            let mut row = vec![
                say(PromptAction::Yes, Phrase::ActAnswerYes),
                say(PromptAction::No, Phrase::ActAnswerNo),
            ];
            let count = duel.view.as_ref().map_or(0, |v| {
                baylee_client_core::recall::mays::candidates(v, pending).len()
            });
            if count > 1 {
                for (action, phrase) in [
                    (PromptAction::YesBatch, Phrase::AnswerYesBatch),
                    (PromptAction::NoBatch, Phrase::RunNoAll),
                ] {
                    row.push((
                        Says::Answer(action),
                        phrase.fill(lang, &[&count.to_string()]),
                    ));
                }
            }
            row.extend(remember(duel, lang, known));
            row
        }
        // Priority is not confirmed, it is *passed*, and the two words are
        // not interchangeable on a button: "OK" acknowledges something that
        // has already happened. "Skip turn" beside it is the same decision at
        // the larger size, and is where the phase rail's fast-forward went.
        //
        // Between them, and only while there is a stack to let go: three
        // buttons, three mechanisms — the engine's own answer, an engine hold,
        // and a client-side autopilot that never reaches the wire at all. They
        // look alike on purpose; what they have in common is that each of them
        // is a way of saying "not now".
        // A payment window (CR 605.3a) is answered on the pay row
        // (`ledge/payrow.rs`), the one row every payment shares: Pay, the
        // way out, the reset and the granted actions are drawn there.
        Some(Pending::Priority { .. }) if duel.paying() => Vec::new(),
        Some(Pending::Priority { .. }) => {
            let mut row = vec![say(PromptAction::Confirm, Phrase::PassPriority)];
            if duel.can_hold_for_stack() {
                row.push((
                    Says::Command(super::MenuAction::HoldForStack),
                    Phrase::ResolveTheStack.text(lang).to_string(),
                ));
            }
            row.push(say(PromptAction::SkipTurn, Phrase::SkipTheTurn));
            row.extend(granted_button(duel, lang));
            row
        }
        // Combat offers three answers and shows the middle one only once
        // there is something to send. "None" is a real answer and the step
        // does not end without one, so both of the others stand whatever is
        // declared — but the confirm key is the key a player is already
        // pressing to walk the turn forward, and while nothing is declared
        // "Attack" and "None" do the same thing by two different names, one
        // of them wearing that key. A row that offered both was the legend
        // that taught the mistake; `crate::input::committed_answer` is the
        // half that stops the key, and this is the half that stops
        // advertising it.
        Some(Pending::ChooseAttackers { .. }) => combat_row(duel, lang, Phrase::Attack),
        Some(Pending::ChooseBlockers { .. }) => combat_row(duel, lang, Phrase::Block),
        Some(Pending::DiscardChoice { count, .. })
            if duel
                .interaction
                .as_ref()
                .is_some_and(baylee_client_core::Interaction::can_confirm) =>
        {
            vec![(
                Says::Answer(PromptAction::Confirm),
                Phrase::DiscardCards.fill_count(lang, usize::from(*count), &[]),
            )]
        }
        Some(Pending::ChooseTargets { .. }) if !elsewhere && duel.recall.asked.is_some() => {
            trigger_row(duel, lang, known)
        }
        Some(_)
            if !elsewhere
                && duel
                    .interaction
                    .as_ref()
                    .is_some_and(baylee_client_core::Interaction::can_confirm) =>
        {
            confirmation_row(duel, lang)
        }
        _ => Vec::new(),
    }
}

/// The answers to a trigger's one target, and to a run of equal ones
/// (`crate::recall`).
///
/// Nothing picked, there is no confirm: picking the target is the yes, and
/// "don't" is an answer of its own rather than a confirm with nothing in it.
/// In a run, one named target answers the whole of it with the confirm
/// wherever hits add up (`Duel::send_all_at_one`): "all four at it".
fn trigger_row(duel: &Duel, lang: Lang, known: Known<'_>) -> Vec<(Says, String)> {
    use baylee_client_core::recall::{verdict::Kind, words};
    let Some((i, asked)) = duel.interaction.as_ref().zip(duel.recall.asked) else {
        return Vec::new();
    };
    let names = crate::recall::TableNames {
        duel,
        lang,
        texts: known.map(|(texts, _)| texts),
    };
    let called = || {
        duel.drafted()
            .map(|given| words::given(given, true, lang, &names))
    };
    let waiting = i.series().map_or(1, |series| series.waiting);
    let picked = i.pick_count();
    let left = waiting.saturating_sub(picked);
    let mut row = Vec::new();
    let mut say = |action, text: String| row.push((Says::Answer(action), text));
    if picked > 0 {
        let send = match (waiting, left) {
            _ if i.is_suggested() => {
                Phrase::RecallAsBefore.fill(lang, &[&called().unwrap_or_default()])
            }
            (1, _) => Phrase::ConfirmOk.text(lang).to_owned(),
            (_, 0) => Phrase::RunSendAll.fill(lang, &[&waiting.to_string()]),
            _ => match called().filter(|_| duel.fills_the_run()) {
                Some(target) => Phrase::RunAllAt.fill(lang, &[&waiting.to_string(), &target]),
                None => Phrase::RunSend.fill(lang, &[&picked.to_string(), &waiting.to_string()]),
            },
        };
        say(PromptAction::Confirm, send);
    }
    if matches!(asked.question.kind, Kind::Target { optional: true }) {
        let untouched = picked == 0 || i.is_suggested();
        if waiting == 1 || untouched || left > 0 {
            let dont = match (waiting, untouched) {
                (1, _) => Phrase::RunDont.text(lang).to_owned(),
                (_, true) => Phrase::RunDontAll.fill(lang, &[&waiting.to_string()]),
                (_, false) => Phrase::RunDontRest.fill(lang, &[&left.to_string()]),
            };
            say(PromptAction::No, dont);
        }
    }
    row.extend(remember(duel, lang, known));
    row
}

/// The switch beside the answers: remember what is answered here. Away
/// while the picks of a run differ, which is no one answer.
fn remember(duel: &Duel, lang: Lang, known: Known<'_>) -> Option<(Says, String)> {
    let (_, kept) = known?;
    let i = duel.interaction.as_ref()?;
    if duel.spans_offered().is_empty() || (i.pick_count() > 0 && i.only_pick().is_none()) {
        return None;
    }
    let name = Phrase::RecallChip.text(lang);
    let label = duel.remembering(kept).map_or_else(
        || name.to_owned(),
        |span| {
            format!(
                "{name}: {}",
                baylee_client_core::recall::words::span(span).text(lang)
            )
        },
    );
    Some((Says::Answer(PromptAction::Remember), label))
}

/// Retarget identity and instructions live in the wrapping drawer above the shelf.
///
/// A question asked of a player this seat controls (CR 724.5) is named for
/// them before it is asked: "For Mia: choose targets" (`Phrase::ForPlayer`),
/// whichever chair the table is shown from.
pub(super) fn shelf_headline(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
) -> Option<String> {
    if let Some(answer) = duel.answering() {
        let names = crate::recall::TableNames {
            duel,
            lang,
            texts: Some(texts),
        };
        let mut said = baylee_client_core::recall::words::given(answer, true, lang, &names);
        if let baylee_client_core::recall::verdict::Given::Target(pick) = answer
            && let Some(hit) = crate::recall::total(duel, pick.into())
        {
            said = format!("{said} · {} → {}", hit.before, hit.after());
        }
        return Some(Phrase::RecallAnswering.fill(lang, &[&said]));
    }
    let headline = base_shelf_headline(duel, lang, texts)?;
    if let Some(player) = duel.deciding_for() {
        let who = baylee_client_core::i18n::seat_name(lang, duel.told_statics(), player);
        return Some(Phrase::ForPlayer.fill(lang, &[&who, &headline]));
    }
    if let Some(roles) = duel.view.as_ref().and_then(|v| v.table?.roles)
        && roles.truce > 0
    {
        let truce = Phrase::TruceRounds.fill(lang, &[&roles.truce.to_string()]);
        return Some(format!("{headline} · {truce}"));
    }
    Some(headline)
}

pub(super) fn base_shelf_headline(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
) -> Option<String> {
    if !super::granted_offers(duel).is_empty()
        && duel
            .view
            .as_ref()
            .is_some_and(|view| matches!(view.owed, Some(baylee_core::mana::ManaPayment::Fixed(_))))
    {
        return Some(Phrase::GrantedPaymentHint.text(lang).to_string());
    }

    // A copy's new targets are asked one target at a time (report 10): the
    // question says which of how many, and whether it may be kept.
    if let Some(baylee_engine::choice::Pending::ChooseTargets {
        min,
        reason: baylee_engine::choice::TargetPrompt::Retarget { index, of, .. },
        ..
    }) = duel
        .interaction
        .as_ref()
        .map(baylee_client_core::Interaction::pending)
    {
        let (at, of) = ((u64::from(*index) + 1).to_string(), of.to_string());
        let phrase = if *min == 0 {
            Phrase::RetargetKeepOrChange
        } else {
            Phrase::RetargetMustChange
        };
        Some(phrase.fill(lang, &[&at, &of]))
    } else {
        duel.headline(lang, texts)
    }
}

/// The manual answer and explicit batch choices for the current decision.
pub(super) fn confirmation_row(duel: &Duel, lang: Lang) -> Vec<(Says, String)> {
    use baylee_engine::choice::Pending;
    let Some(interaction) = duel.interaction.as_ref() else {
        return Vec::new();
    };
    let say = |action, phrase: Phrase| (Says::Answer(action), phrase.text(lang).to_string());
    let confirm = if matches!(
        interaction.pending(),
        Pending::ChooseTargets {
            reason: baylee_engine::choice::TargetPrompt::Retarget { .. },
            ..
        }
    ) {
        if interaction.selected().next().is_none()
            && interaction.selected_players().next().is_none()
        {
            Phrase::KeepCurrentTarget
        } else {
            Phrase::ChangeTarget
        }
    } else if matches!(
        interaction.pending(),
        Pending::ChooseNumber {
            reason: baylee_engine::choice::NumberPrompt::CombatDamage { .. },
            ..
        }
    ) {
        Phrase::CombatShareConfirm
    } else {
        Phrase::ConfirmOk
    };
    let mut answers = vec![say(PromptAction::Confirm, confirm)];
    // Under a dungeon's map folded away the button says where it leads; the
    // open map has it on its paper.
    if let Some((_, question)) =
        baylee_client_core::dungeonmap::Question::asked(interaction.pending())
        && let Some(place) = interaction.chosen_index().and_then(|at| question.place(at))
    {
        answers[0].1 = Phrase::DungeonEnter.fill(lang, &[place]);
    }
    // Keep this target and the rest of the copy's run (report 10): only where
    // the engine's question may be kept and more of it follow.
    if let Some(left) = duel.view.as_ref().and_then(|v| {
        baylee_client_core::keep_targets::KeepTargets::offered(v, interaction.pending())
    }) {
        answers.push((
            Says::Answer(PromptAction::KeepTargets),
            Phrase::KeepRemainingTargets.fill(lang, &[&left.to_string()]),
        ));
    }
    // Keep this copy's targets and every later copy's of the same batch
    // (#25): a storm's copies ask one at a time, each about its own targets.
    if duel.view.as_ref().is_some_and(|v| {
        baylee_client_core::keep_targets::KeepTargets::offered_for_copies(v, interaction.pending())
    }) {
        answers.push(say(
            PromptAction::KeepCopies,
            Phrase::KeepTargetsForAllCopies,
        ));
    }
    if matches!(
        interaction.pending(),
        Pending::ChooseNumber {
            reason: baylee_engine::choice::NumberPrompt::CombatDamage { .. },
            ..
        }
    ) {
        answers.push(say(PromptAction::AutoDamage, Phrase::AutoCombatDamage));
    }
    if let Some((i, v)) = duel.interaction.as_ref().zip(duel.view.as_ref())
        && let Some(baylee_engine::choice::PlayerAction::ChooseTargetBatch { count, .. }) =
            baylee_client_core::targeting::batch_answer(i, v)
    {
        answers.push((
            Says::Answer(PromptAction::TargetBatch),
            Phrase::TargetingBatch.fill(lang, &[&count.to_string()]),
        ));
    }
    answers
}

/// Whether the shelf is showing a running hold instead of a question.
///
/// A hold is the one game state with **no other symptom**: the middle is
/// empty precisely *because* the seat is not being asked, which is exactly
/// what an idle shelf looks like. A player who set one two turns ago and
/// forgot would watch the game play itself with nothing on screen to blame.
///
/// Two mechanisms, one picture (§4.4): the engine's own hold, which a view
/// reports, and the client's autopilot, which never reaches the wire at all.
/// They differ in one thing only and it is the keycap — see [`keys_for`].
///
/// `cast_menu` takes it away for the reason it takes the answers away: the
/// engine's window behind the client's own chooser is an ordinary priority,
/// and the chooser is a question this seat is very much being asked.
pub(super) fn holding(duel: &Duel, over: bool, waiting: bool) -> bool {
    !over
        && waiting
        && !duel.my_seat_eliminated()
        && duel.cast_menu.is_none()
        && (duel.priority_held() || duel.autopilot.is_some())
}

/// The legend on each answer's keycap, or `None` where the answer has no key.
///
/// **Always out of the keymap**, never out of a string in the code: a player
/// who rebinds `Space` sees the new chord on the next frame.
/// [`baylee_client_core::ledge::shortcut_for`] is the bridge from an answer to
/// the action that sends it, and `chords` is the account's own binding of
/// that action. `first` and not `[0]`, because an action a player has unbound
/// is an answer with no cap rather than a panic.
///
/// A [`Says::Command`] names its action here rather than through that bridge,
/// which reaches `PromptAction` alone. That is one line per command and the
/// alternative is worse: `shortcut_for` lives in client-core, where
/// `MenuAction` is a renderer type it does not know and should not learn.
///
/// `held` is the one cap that depends on the *game* and not on the button:
/// the way out of an engine hold wears `F6`, because `F6` is what cancels a
/// running hold, and the way out of the **autopilot** wears nothing, because
/// no key ends that one (§4.4). One button, two mechanisms behind it, and a
/// cap that promised what its key does not do would be worse than no cap.
pub(super) fn keys_for(
    prefs: &crate::prefs::Prefs,
    answers: &[(Says, String)],
    armed: bool,
    held: bool,
) -> Vec<Option<String>> {
    let legend = |action| {
        prefs
            .keymap()
            .chords(action)
            .first()
            .map(baylee_client_core::prefs::Chord::display)
    };
    if armed {
        // Not a `PromptAction` between them: an armed deed is the client's
        // own two-stage commit, fired by `Action::Primary` and taken back by
        // `Action::Cancel` (`input::armed_keys`), so the bridge does not
        // reach it and these two are named directly.
        return vec![
            legend(baylee_client_core::prefs::Action::Primary),
            legend(baylee_client_core::prefs::Action::Cancel),
        ];
    }
    answers
        .iter()
        .map(|(says, _)| action_of(says, held).and_then(legend))
        .collect()
}

/// The same while a chooser's box has the keyboard ("Choose a creature
/// type", "Name a card"): a key that writes into the box answers nothing, so
/// no button may wear it. Both confirming keys take the picked row there
/// (`input::subtype_keys`), and the button wears the one that is not Space.
pub(super) fn keys_beside_a_box(
    prefs: &crate::prefs::Prefs,
    answers: &[(Says, String)],
    held: bool,
) -> Vec<Option<String>> {
    use baylee_client_core::prefs::{Action, Chord};
    let free = |action| {
        let mut chords = prefs.keymap().chords(action).iter();
        chords.find(|chord| !chord.writes()).map(Chord::display)
    };
    answers
        .iter()
        .map(|(says, _)| match action_of(says, held)? {
            Action::Confirm => free(Action::Primary).or_else(|| free(Action::Confirm)),
            action => free(action),
        })
        .collect()
}

/// The same for a controller ([`crate::pad::sign`]).
pub(super) fn signs_for(
    pad: crate::pad::Signs,
    actions: impl IntoIterator<Item = Option<baylee_client_core::prefs::Action>>,
) -> Vec<Option<String>> {
    actions
        .into_iter()
        .map(|action| crate::pad::sign(pad, action?))
        .collect()
}

/// What a button does, as the action whose key does it too.
pub(super) const fn action_of(
    says: &Says,
    held: bool,
) -> Option<baylee_client_core::prefs::Action> {
    match says {
        Says::Answer(action) => baylee_client_core::ledge::shortcut_for(*action),
        Says::Command(super::MenuAction::KeepWatching) => {
            Some(baylee_client_core::prefs::Action::Primary)
        }
        // The same key the button's own press takes: `menu_click` and the
        // key handler both go through `Duel::hold_action`, so the cap is
        // the truth about what the button does and not merely about what
        // else would do it.
        Says::Command(super::MenuAction::ToggleGrantedActions) => {
            Some(baylee_client_core::prefs::Action::GrantedActions)
        }
        Says::Command(super::MenuAction::HoldForStack) => {
            Some(baylee_client_core::prefs::Action::HoldForStack)
        }
        // The same key again, and the same reason: `Duel::hold_action`
        // answers `PriorityHold::Always` while a hold is running, so F6
        // and this button send one thing. The autopilot has no key and
        // gets no cap.
        Says::Command(super::MenuAction::ReleaseHold) => {
            if held {
                Some(baylee_client_core::prefs::Action::HoldForStack)
            } else {
                None
            }
        }
        // `Esc` reaches it once nothing nearer is left to take back
        // (`input::answering`'s ladder).
        Says::Command(super::MenuAction::CancelCast) => {
            Some(baylee_client_core::prefs::Action::Cancel)
        }
        Says::Command(_) => None,
    }
}
