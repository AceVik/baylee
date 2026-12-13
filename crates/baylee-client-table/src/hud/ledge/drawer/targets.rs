//! The legal target list and its chosen cards.
#[allow(clippy::wildcard_imports)] // the drawer's vocabulary
use super::*;

/// Whether a target list is long enough to page, or filtered already: the
/// lists that stand under the seats' filter.
fn filterable(duel: &Duel, pending: &Pending) -> bool {
    baylee_client_core::targeting::options(pending).len() > baylee_client_core::targeting::PAGE_SIZE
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
    for seat in &view.seats {
        if !targeting::filtered(i.pending(), view, Some(seat.player)).is_empty() {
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
    use baylee_client_core::images::ArtSize;
    let Some((i, view)) = duel.interaction.as_ref().zip(duel.view.as_ref()) else {
        return Vec::new();
    };
    if !matches!(i.pending(), Pending::ChooseTargets { .. }) {
        return Vec::new();
    }
    i.selected()
        .filter_map(|id| {
            let object = view.object(id)?;
            Some(SelectedTarget {
                object: id,
                name: crate::face::name_in(object, view, texts, lang),
                art: baylee_client_core::board::art_in(
                    object,
                    ArtSize::Small,
                    crate::cardart::registry(),
                    view,
                ),
                art_ready: false,
                colors: object.colors,
                pt: object.power.zip(object.toughness),
            })
        })
        .collect()
}

/// One target's row in the target list: a seat's name, or a card's name and
/// its controller's. Where `among` (every option's plain label) holds the
/// same words twice, the card says what tells it apart on the table: a 3/2
/// attacking beside an untapped 1/1 both read "Optimistic Scavenger — You"
/// (QA 06.12.2026, #21).
fn target_label(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    target: baylee_client_core::targeting::Target,
    among: Option<&[String]>,
) -> String {
    use baylee_client_core::targeting::Target;
    let Some(view) = duel.view.as_ref() else {
        return String::new();
    };
    let id = match target {
        Target::Player(p) => return target_seat_name(duel, lang, p),
        Target::Object(id) => id,
    };
    let Some(o) = view.object(id) else {
        return format!("#{id:?}");
    };
    let name = crate::face::name_in(o, view, texts, lang);
    let seat = target_seat_name(duel, lang, o.controller);
    let plain = format!("{name} — {seat}");
    let twins = among.is_some_and(|all| all.iter().filter(|p| **p == plain).count() > 1);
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
    let mut say = |text: String| {
        lines.push(Line {
            text,
            size: LINE_PT,
            ink: palette::DOCK_INK,
        });
    };
    // Under a sheet's head the source and its sentence are the head's.
    if !headed {
        for line in crate::choices::target_question(i, view, lang, texts, duel.display_statics()) {
            say(line);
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
        say(Phrase::TargetingSecond.text(lang).to_string());
    }
    let options = targeting::options(i.pending());
    let plains: Vec<String> = options
        .iter()
        .map(|t| target_label(duel, lang, texts, *t, None))
        .collect();
    let label = |target: Target| target_label(duel, lang, texts, target, Some(&plains));
    let selected = |target: Target| match target {
        Target::Player(p) => i.is_seat_selected(p),
        Target::Object(o) => i.is_selected(o),
    };
    let chosen = options
        .iter()
        .copied()
        .filter(|t| selected(*t))
        .map(label)
        .collect::<Vec<_>>();
    let tally = if min == max {
        Phrase::TargetingExactly
    } else {
        Phrase::TargetingChoices
    };
    if !matches!(
        i.pending(),
        Pending::ChooseTargets {
            reason: baylee_engine::choice::TargetPrompt::Retarget { .. },
            ..
        }
    ) {
        say(tally.fill(
            lang,
            &[
                &min.to_string(),
                &max.to_string(),
                &options.len().to_string(),
                &chosen.len().to_string(),
            ],
        ));
    }
    let visible = targeting::filtered(i.pending(), view, duel.target_filter);
    let page = crate::choices::Page::of(visible.len(), duel.target_page, targeting::PAGE_SIZE);
    if !chosen.is_empty() {
        // A chosen row on this page is drawn taken and says so itself; the
        // names are written only for a choice the page does not show.
        let shown = &visible[page.start..page.end];
        let unseen = options
            .iter()
            .any(|t| selected(*t) && !shown.iter().any(|(_, s)| s == t));
        if unseen {
            say(Phrase::TargetingSelected.fill(lang, &[&chosen.join("; ")]));
        }
        if let Some(context) = &view.targeting
            && context.batch_count > 1
        {
            say(Phrase::TargetingBatchHint.fill(lang, &[&context.batch_count.to_string()]));
        }
    }
    if page.count > 1 {
        say(Phrase::TargetingPage.fill(
            lang,
            &[
                &(page.start + 1).to_string(),
                &page.end.to_string(),
                &visible.len().to_string(),
            ],
        ));
    }
    *rows = visible[page.start..page.end]
        .iter()
        .map(|&(index, target)| {
            use baylee_core::types::TypeSet;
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
            crate::choices::ChoiceOption::text(index, label(target))
                .marked(icon, None)
                .chosen(selected(target))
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
    crate::choices::page_arrows(rows, lang, page.earlier(), page.later());
}
