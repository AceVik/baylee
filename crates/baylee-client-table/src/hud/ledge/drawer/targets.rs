//! The legal target list and its chosen cards.
#[allow(clippy::wildcard_imports)] // the drawer's vocabulary
use super::*;
use baylee_client_core::recall::verdict::Kind;

/// Whether a target list is long enough to page, or filtered already: the
/// lists that stand under the seats' filter.
fn filterable(duel: &Duel, pending: &Pending) -> bool {
    matches!(pending, Pending::ChooseTargets { options, player_options, .. }
        if options.len() + player_options.len() > baylee_client_core::targeting::PAGE_SIZE)
        || duel.target_filter.is_some()
}

/// Seat filters change only the visible list, preserving all chosen targets.
pub(super) fn target_filters(duel: &Duel, lang: Lang) -> Vec<crate::choices::ChoiceOption> {
    use baylee_client_core::targeting;
    let Some((i, view)) = duel.interaction.as_ref().zip(duel.view.as_ref()) else {
        return Vec::new();
    };
    if !matches!(i.pending(), Pending::ChooseTargets { .. }) || !filterable(duel, i.pending()) {
        return Vec::new();
    }
    // The seat the list is filtered to is drawn chosen, "All seats" when
    // none is: nothing said which one was in force.
    let row = |player, label| {
        crate::choices::ChoiceOption::text(targeting::filter_index(player), label)
            .marked(
                if player.is_some() {
                    glyph::PERSON
                } else {
                    glyph::FRIENDS
                },
                None,
            )
            .chosen(duel.target_filter == player)
    };
    // Under a caption of their own: the seats' chips looked like the seat
    // rows of the list under them, and read as the list said twice.
    let mut rows = vec![
        row(None, Phrase::TargetingAllSeats.text(lang).to_string()).headed(
            crate::choices::ChoiceHeading {
                label: Phrase::TargetingShowFrom.text(lang).into(),
                icon: glyph::MAGNIFIER,
            },
        ),
    ];
    let lookup = baylee_client_core::board::Lookup::new(view);
    let controllers: std::collections::HashSet<_> = targeting::options(i.pending())
        .into_iter()
        .filter_map(|target| match target {
            targeting::Target::Player(player) => Some(player),
            targeting::Target::Object(id) => lookup.object(id).map(|o| o.controller),
        })
        .collect();
    for seat in &view.seats {
        if controllers.contains(&seat.player) {
            rows.push(row(
                Some(seat.player),
                target_seat_name(duel, lang, seat.player),
            ));
        }
    }
    rows
}

/// Every selected object, not only those on the visible target page.
pub(super) fn selected_target_cards(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
) -> Vec<SelectedTarget> {
    let Some((i, view)) = duel.interaction.as_ref().zip(duel.view.as_ref()) else {
        return Vec::new();
    };
    i.selected_piles(view)
        .into_iter()
        .filter_map(|offer| {
            let baylee_client_core::targeting::Target::Object(id) = offer.target else {
                return None;
            };
            SelectedTarget::of(view, id, offer.copies, texts, lang)
        })
        .collect()
}

/// One target's row in the target list: a seat's name, or a card's name and
/// its controller's. Where `among` (the offered objects) holds the
/// same words twice, the card says what tells it apart on the table: a 3/2
/// attacking beside an untapped 1/1 both read "Optimistic Scavenger — You"
/// (QA 06.12.2026, #21).
fn target_label(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    target: baylee_client_core::targeting::Target,
    among: &[baylee_client_core::targeting::Target],
    lookup: &baylee_client_core::board::Lookup<'_>,
) -> String {
    use baylee_client_core::targeting::Target;
    let Some(view) = duel.view.as_ref() else {
        return String::new();
    };
    let id = match target {
        Target::Player(p) => return target_seat_name(duel, lang, p),
        Target::Object(id) => id,
    };
    let Some(o) = lookup.object(id) else {
        return format!("#{id:?}");
    };
    let name = crate::face::name_in(o, view, texts, lang);
    let seat = target_seat_name(duel, lang, o.controller);
    let plain = format!("{name} — {seat}");
    let twins = among.iter().any(|target| {
        matches!(*target, Target::Object(other) if other != id
        && lookup.object(other).is_some_and(|p| p.name == o.name && p.controller == o.controller))
    });
    match twins.then(|| twin_details(o, view, lang)).flatten() {
        Some(details) => format!("{name} ({details}) — {seat}"),
        None => plain,
    }
}

/// What tells a target apart from another that reads the same: its power
/// and toughness, and whether it is attacking, blocking or tapped, as the
/// table shows them. `None` when it shows none of these.
fn twin_details(
    object: &baylee_view::PublicObject,
    view: &baylee_view::PlayerView,
    lang: Lang,
) -> Option<String> {
    let mut parts = Vec::new();
    if let (Some(power), Some(toughness)) = (object.power, object.toughness) {
        parts.push(format!("{power}/{toughness}"));
    }
    if view
        .combat
        .attackers
        .iter()
        .any(|a| a.creature == object.id)
    {
        parts.push(Phrase::TargetAttacking.text(lang).to_string());
    } else if view.combat.blockers.iter().any(|b| b.blocker == object.id) {
        parts.push(Phrase::TargetBlocking.text(lang).to_string());
    }
    if object.status.is_tapped() {
        parts.push(Phrase::TargetTapped.text(lang).to_string());
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// Whether a trigger asks for its target, which the run's words speak for.
pub(super) fn trigger_asks(duel: &Duel) -> bool {
    duel.recall
        .asked
        .is_some_and(|asked| matches!(asked.question.kind, Kind::Target { .. }))
}

/// How far a run of triggers is aimed, or that a single one's target is its
/// yes, and why the client asks about something it knows an answer to.
fn run_lines(
    duel: &Duel,
    i: &baylee_client_core::Interaction,
    lang: Lang,
) -> impl Iterator<Item = (String, bool)> {
    use baylee_client_core::recall::words;
    let picked = if i.is_suggested() { 0 } else { i.pick_count() };
    let doubt = i
        .only_pick()
        .filter(|_| i.series().is_none() && !i.is_suggested())
        .and_then(|pick| crate::recall::second_thought(duel, pick));
    let state = match i.series().map(|series| series.waiting.to_string()) {
        Some(waiting) if picked == 0 => Some(Phrase::RunHint.fill(lang, &[&waiting])),
        Some(waiting) => Some(Phrase::RunCounter.fill(lang, &[&picked.to_string(), &waiting])),
        None => {
            (picked == 0 && !i.is_suggested()).then(|| Phrase::RunClickSends.text(lang).to_owned())
        }
    };
    let why = duel
        .why_asked()
        .filter(|_| picked == 0)
        .map(words::why)
        .or(doubt)
        .map(|phrase| phrase.text(lang).to_owned());
    state
        .map(|line| (line, false))
        .into_iter()
        .chain(why.map(|line| (line, true)))
}

/// What a target's row says will happen: how many triggers are aimed at it,
/// and the life of whoever they reach, now and after everything of this
/// player's that is on its way there; and whether that is the end of them.
fn outcome(
    duel: &Duel,
    i: &baylee_client_core::Interaction,
    target: baylee_client_core::targeting::Target,
) -> Option<(String, bool)> {
    use baylee_client_core::interaction::Pick;
    use baylee_client_core::targeting::{Target, preview::Impact};
    let pick = match target {
        Target::Player(player) => Pick::Seat(player),
        Target::Object(id) => Pick::Object(id),
    };
    let times = i.times_picked(pick);
    // Everything aimed counts, and this target with it: in a run beside the
    // others, for a single trigger instead of the one picked.
    let mut all = if times > 0 || i.series().is_some() {
        i.picks().to_vec()
    } else {
        Vec::new()
    };
    if times == 0 {
        all.push(pick);
    }
    let who = match (target, crate::recall::impact(duel, target)) {
        (Target::Player(player), _) => Some(player),
        (_, Some(Impact::DestroyAndHit(hit))) => Some(hit.who),
        _ => None,
    };
    let (mut said, mut kills) = (Vec::new(), false);
    if times > 1 {
        said.push(format!("×{times}"));
    }
    if let Some(who) = who
        && let Some(hit) = crate::recall::sum(duel, &all)
            .into_iter()
            .find(|hit| hit.who == who)
    {
        let open = if times > 0 { "" } else { "?" };
        said.push(format!("{} → {}{open}", hit.before, hit.after()));
        kills = hit.kills();
    }
    (!said.is_empty()).then(|| (said.join(" "), kills))
}

/// Source, exact sentence, selected identities and every legal option.
#[allow(clippy::too_many_lines)] // one reading in visual order
pub(super) fn target_reading(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    headed: bool,
    lines: &mut Vec<Line>,
    rows: &mut Vec<crate::choices::ChoiceOption>,
) {
    use baylee_client_core::targeting::{self, Target};
    let Some(i) = duel.interaction.as_ref() else {
        return;
    };
    let Pending::ChooseTargets { min, max, .. } = i.pending() else {
        return;
    };
    let Some(view) = duel.view.as_ref() else {
        return;
    };
    let line = |text: String, ink: Color| Line {
        text,
        size: LINE_PT,
        ink,
    };
    let say = |lines: &mut Vec<Line>, text: String| lines.push(line(text, palette::DOCK_INK));
    // Under a sheet's head the source and its sentence are the head's.
    if !headed {
        for line in crate::choices::target_question(i, view, lang, texts, duel.display_statics()) {
            say(lines, line);
        }
    }
    if let Some(context) = &view.targeting
        && matches!(
            i.pending(),
            Pending::ChooseTargets {
                reason: baylee_engine::choice::TargetPrompt::Targets,
                ..
            }
        )
        && context.second
    {
        say(lines, Phrase::TargetingSecond.text(lang).to_string());
    }
    let options = targeting::options(i.pending());
    let lookup = baylee_client_core::board::Lookup::new(view);
    let label = |target: Target| target_label(duel, lang, texts, target, &options, &lookup);
    let selected = |target: Target| match target {
        Target::Player(p) => i.is_seat_selected(p),
        Target::Object(o) => i.is_selected(o),
    };
    // One target taken three times over is one name.
    let chosen = if i.series().is_some() {
        options.iter().filter(|target| selected(**target)).count()
    } else {
        i.pick_count()
    };
    let run = trigger_asks(duel);
    let tally = if min == max {
        Phrase::TargetingExactly
    } else {
        Phrase::TargetingChoices
    };
    if run {
        lines.extend(
            run_lines(duel, i, lang)
                .into_iter()
                .map(|(text, alarming)| {
                    line(
                        text,
                        if alarming {
                            palette::CANDLE
                        } else {
                            palette::DOCK_INK
                        },
                    )
                }),
        );
    } else if !matches!(
        i.pending(),
        Pending::ChooseTargets {
            reason: baylee_engine::choice::TargetPrompt::Retarget { .. },
            ..
        }
    ) {
        say(
            lines,
            tally.fill(
                lang,
                &[
                    &min.to_string(),
                    &max.to_string(),
                    &options.len().to_string(),
                    &chosen.to_string(),
                ],
            ),
        );
    }
    let offers = i.offers(Some(view), duel.target_filter);
    let visible = &offers.choices;
    let page = crate::choices::Page::of(visible.len(), duel.target_page, targeting::PAGE_SIZE);
    if chosen > 0 {
        // A chosen row on this page is drawn taken and says so itself; the
        // names are written only for a choice the page does not show.
        let shown = &visible[page.start..page.end];
        let present: usize = shown
            .iter()
            .filter(|o| selected(o.target))
            .map(|o| o.copies)
            .sum();
        if present < chosen {
            // The footer still has every selected card. Do not write a hundred
            // names over it when the player filters to another seat.
            let mut names = options
                .iter()
                .copied()
                .filter(|t| selected(*t))
                .take(2)
                .map(label)
                .collect::<Vec<_>>();
            if chosen > names.len() {
                names.push(format!("+{}", chosen - names.len()));
            }
            say(
                lines,
                Phrase::TargetingSelected.fill(lang, &[&names.join("; ")]),
            );
        }
        if let Some(context) = &view.targeting
            && context.batch_count > 1
            && !run
        {
            say(
                lines,
                Phrase::TargetingBatchHint.fill(lang, &[&context.batch_count.to_string()]),
            );
        }
    }
    if page.count > 1 {
        say(
            lines,
            Phrase::TargetingPage.fill(
                lang,
                &[
                    &(page.start + 1).to_string(),
                    &page.end.to_string(),
                    &visible.len().to_string(),
                ],
            ),
        );
    }
    *rows = visible[page.start..page.end]
        .iter()
        .map(|offer| {
            use baylee_core::types::TypeSet;
            let target = offer.target;
            let icon = match target {
                Target::Player(_) => glyph::PERSON,
                Target::Object(id) => view.object(id).map_or(glyph::BULLSEYE, |object| {
                    if object.types.contains(TypeSet::PLANESWALKER) {
                        glyph::CROWN
                    } else if object.types.contains(TypeSet::CREATURE) {
                        glyph::CREATURE
                    } else {
                        glyph::BULLSEYE
                    }
                }),
            };
            let outcome = outcome(duel, i, target);
            let mut title = label(target);
            if let Some((outcome, _)) = &outcome {
                title = format!("{title}  ·  {outcome}");
            }
            let row = crate::choices::ChoiceOption::text(offer.index, title)
                .marked(icon, None)
                .chosen(selected(target));
            if let Target::Object(id) = target
                && let Some(o) = lookup.object(id)
            {
                // Under a permanent's name stands its controller, whose life
                // the outcome is.
                row.pictured(id, offer.copies, target_seat_name(duel, lang, o.controller))
                    .foretelling(outcome)
            } else {
                row
            }
        })
        .collect();
    // Under the filter, the list has its caption too.
    if filterable(duel, i.pending())
        && let Some(first) = rows.first_mut()
    {
        first.heading = Some(crate::choices::ChoiceHeading {
            label: Phrase::TargetingTargets.text(lang).into(),
            icon: glyph::CHECK,
        });
    }
    super::chooser::detail_switch(rows, lang, offers.switch, i.choice_detail());
    crate::choices::page_arrows(rows, lang, page.earlier(), page.later());
}
