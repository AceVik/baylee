//! Categorised defender buttons and bounded, named reversible assignments.
use super::{Duel, HINT_PT, Lang, Line, Phrase, glyph, palette, target_seat_name};
use baylee_client_core::{
    interaction::{AttackOption, CombatFocus},
    targeting,
};
use baylee_core::ids::Defender;

#[allow(clippy::too_many_lines)] // one reading in visual order
pub(super) fn reading(
    duel: &Duel,
    lang: Lang,
    texts: &crate::cardtext::CardTexts,
    lines: &mut Vec<Line>,
    rows: &mut Vec<crate::choices::ChoiceOption>,
) {
    let (Some(i), Some(view)) = (&duel.interaction, &duel.view) else {
        return;
    };
    let options = i.attack_options();
    if options.is_empty() {
        return;
    }
    let card = |id| {
        view.object(id).map_or_else(
            || Phrase::NounCards.fill_count(lang, 1, &[]),
            |o| crate::face::name_in(o, view, texts, lang),
        )
    };
    let defender = |d| match d {
        Defender::Player(p) => target_seat_name(duel, lang, p),
        Defender::Planeswalker(id) | Defender::Battle(id) => card(id),
    };
    let CombatFocus::Defender(aim) = i.combat_focus() else {
        return;
    };
    let aim_name = defender(aim);
    lines.push(Line {
        text: Phrase::AttackDraftHint.text(lang).into(),
        size: HINT_PT,
        ink: palette::DOCK_INK,
    });
    if duel.attack_list_folded {
        return;
    }

    let offers = i.offers(Some(view), None);
    let page_count = offers.pages();
    let page = duel.target_page.min(page_count - 1);
    if page_count > 1 {
        lines.push(Line {
            text: Phrase::AttackPage
                .fill(lang, &[&(page + 1).to_string(), &page_count.to_string()]),
            size: HINT_PT,
            ink: palette::DOCK_INK,
        });
    }
    let defenders: Vec<(usize, Defender)> = options
        .iter()
        .enumerate()
        .filter_map(|(index, option)| match *option {
            AttackOption::Aim(defender) => Some((index, defender)),
            _ => None,
        })
        .collect();
    // Each group clamps to its own last page.
    let shown = crate::choices::Page::of(defenders.len(), page, targeting::PAGE_SIZE);
    let mut groups: Vec<(String, char, Vec<crate::choices::ChoiceOption>)> = Vec::new();
    for &(index, d) in &defenders[shown.start..shown.end] {
        let count = i
            .assignments()
            .iter()
            .filter(|(_, f)| *f == CombatFocus::Defender(d))
            .count();
        let name = defender(d);
        let (category, icon) = match d {
            Defender::Player(_) => (Phrase::SheetPlayers.text(lang).to_string(), glyph::FRIENDS),
            Defender::Planeswalker(id) | Defender::Battle(id) => {
                let kind = if matches!(d, Defender::Planeswalker(_)) {
                    Phrase::GroupPlaneswalkers.text(lang)
                } else {
                    Phrase::GroupBattles.text(lang)
                };
                let icon = if matches!(d, Defender::Planeswalker(_)) {
                    glyph::CROWN
                } else {
                    glyph::COMMANDER_DAMAGE
                };
                let owner = view
                    .object(id)
                    .map(|object| target_seat_name(duel, lang, object.controller));
                (
                    owner.map_or_else(|| kind.to_string(), |owner| format!("{kind} · {owner}")),
                    icon,
                )
            }
        };
        let mut option = crate::choices::ChoiceOption::text(
            index,
            Phrase::AttackAim.fill(lang, &[&name, &count.to_string()]),
        )
        .marked(
            if matches!(d, Defender::Player(_)) {
                glyph::PERSON
            } else {
                icon
            },
            Some(format!("{name} · {count}")),
        )
        .chosen(d == aim);
        if let Defender::Planeswalker(id) | Defender::Battle(id) = d {
            option = option.pictured(id, 1, format!("→ {count}"));
        }
        if let Some((_, _, group)) = groups.iter_mut().find(|(heading, group_icon, _)| {
            heading.as_str() == category.as_str() && *group_icon == icon
        }) {
            group.push(option);
        } else {
            groups.push((category, icon, vec![option]));
        }
    }
    rows.clear();
    for (category, icon, mut group) in groups {
        group[0].heading = Some(crate::choices::ChoiceHeading {
            label: category,
            icon,
        });
        rows.extend(group);
    }

    let creatures = &offers.choices;
    let sent = crate::choices::Page::of(creatures.len(), page, targeting::PAGE_SIZE);
    let creature_heading = crate::choices::ChoiceHeading {
        label: if sent.count > 1 {
            format!(
                "{} · {}–{}/{}",
                Phrase::GroupCreatures.text(lang),
                sent.start + 1,
                sent.end,
                creatures.len()
            )
        } else {
            Phrase::GroupCreatures.text(lang).to_string()
        },
        icon: glyph::CREATURE,
    };
    let remaining = match i.pending() {
        baylee_engine::choice::Pending::ChooseAttackers { attackers, .. } => attackers
            .iter()
            .filter(|&&id| !i.is_selected(id) && i.is_selectable(id))
            .count(),
        _ => 0,
    };
    let mut creature_headed = false;

    for (index, option) in options.iter().enumerate().filter(|(_, option)| {
        matches!(
            option,
            AttackOption::AddRemaining | AttackOption::WithdrawAll
        )
    }) {
        let (label, icon, caption) = match option {
            AttackOption::AddRemaining => (
                Phrase::AttackRemaining.fill(lang, &[&aim_name]),
                glyph::SEND,
                format!("{} · {remaining}", Phrase::BrowseAll.text(lang)),
            ),
            AttackOption::WithdrawAll => (
                Phrase::AttackWithdrawAll.text(lang).into(),
                glyph::ARROW_LEFT,
                i.declared().to_string(),
            ),
            AttackOption::Aim(_) | AttackOption::Toggle(_) => unreachable!(),
        };
        let row = crate::choices::ChoiceOption::text(index, label).marked(icon, Some(caption));
        rows.push(if creature_headed {
            row
        } else {
            creature_headed = true;
            row.headed(creature_heading.clone())
        });
    }

    for offer in &creatures[sent.start..sent.end] {
        let targeting::Target::Object(id) = offer.target else {
            continue;
        };
        let assigned = i.assignment(id).is_some();
        let name = card(id);
        let (label, destination) = if let Some(CombatFocus::Defender(d)) = i.assignment(id) {
            let destination = defender(d);
            (
                Phrase::AttackWithdraw.fill(lang, &[&name, &destination]),
                destination,
            )
        } else {
            (
                Phrase::AttackSend.fill(lang, &[&name, &aim_name]),
                aim_name.clone(),
            )
        };
        let row = crate::choices::ChoiceOption::text(offer.index, label)
            .marked(glyph::CREATURE, None)
            .assigned(assigned)
            .pictured(id, offer.copies, format!("→ {destination}"));
        rows.push(if creature_headed {
            row
        } else {
            creature_headed = true;
            row.headed(creature_heading.clone())
        });
    }
    super::chooser::detail_switch(rows, lang, offers.switch, i.choice_detail());
    crate::choices::page_arrows(rows, lang, page > 0, page + 1 < page_count);
}

/// Legacy index retained so callers in `input::picking` route to the unified
/// decision sheet fold.
pub const FOLD: usize = usize::MAX - 64;

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::{
        Interaction,
        test_support::{ViewBuilder, token},
    };
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::{Pending, PlayerAction};

    fn duel() -> Duel {
        let view = ViewBuilder::new(3)
            .with_battlefield(
                0,
                (10..60)
                    .map(|id| token(id, 0, "Soldier", 1, 1))
                    .collect::<Vec<_>>(),
            )
            .build();
        let pending = Pending::ChooseAttackers {
            alone: Vec::new(),
            minimum_required: None,
            player: view.seat,
            attackers: view.battlefield.iter().map(|o| o.id).collect(),
            defenders: vec![
                Defender::Player(PlayerId::new(1)),
                Defender::Player(PlayerId::new(2)),
            ],
            required: Vec::new(),
            limits: Vec::new(),
        };
        Duel {
            interaction: Some(Interaction::new(pending, view.seat)),
            view: Some(view),
            ..Duel::default()
        }
    }
    fn rows(duel: &Duel, lang: Lang) -> Vec<crate::choices::ChoiceOption> {
        let mut rows = vec![];
        reading(
            duel,
            lang,
            &crate::cardtext::CardTexts::default(),
            &mut vec![],
            &mut rows,
        );
        rows
    }
    #[test]
    fn actual_choice_handler_edits_named_attacks_without_sending() {
        let mut duel = duel();
        let first = rows(&duel, Lang::En);
        assert!(first[0].chosen && first[0].label.starts_with("Aim:"));
        assert!(!first[1].chosen, "one defender is aimed at");
        // Two players to attack: the first aim is the engine's order until
        // it is chosen, and a creature sent before that waits for one.
        crate::input::pick_choice(&mut duel, 0); // aim the first defender
        crate::input::pick_choice(&mut duel, 4); // first creature, first defender
        crate::input::pick_choice(&mut duel, 1); // second defender
        crate::input::pick_choice(&mut duel, 2); // remaining creatures
        let i = duel.interaction.as_ref().unwrap();
        assert_eq!(i.declared(), 50);
        assert_eq!(
            i.assignment(ObjectId::new(10, 0)),
            Some(CombatFocus::Defender(Defender::Player(PlayerId::new(1))))
        );
        assert!(duel.outbox.is_empty());
        let after = rows(&duel, Lang::En);
        assert!(after[1].chosen && !after[0].chosen);
        assert!(after[1].label.starts_with("Aim:"));
        assert!(after[1].label.contains("49 assigned"));
        assert!(after[4].label.starts_with("Withdraw:"));
        assert!(rows(&duel, Lang::De)[4].label.starts_with("Zurückziehen:"));
        crate::input::pick_choice(&mut duel, 4); // withdraw first
        crate::input::pick_choice(&mut duel, 4); // send to selected second defender
        assert_eq!(
            duel.interaction
                .as_ref()
                .unwrap()
                .assignment(ObjectId::new(10, 0)),
            Some(CombatFocus::Defender(Defender::Player(PlayerId::new(2))))
        );
        crate::input::pick_choice(&mut duel, 3); // withdraw all
        assert_eq!(
            duel.interaction.as_ref().unwrap().confirm(),
            Some(PlayerAction::DeclareAttackers { attackers: vec![] })
        );
        assert!(duel.outbox.is_empty());
    }
    #[test]
    fn token_stack_exposes_the_count_bulk_icons_and_reversible_single_picks() {
        let mut duel = duel();
        let first = rows(&duel, Lang::De);
        assert_eq!(
            first.len(),
            6,
            "two seats, two bulk buttons, a stack and detail"
        );
        assert_eq!(first[2].glyph.as_ref().unwrap().glyph, glyph::SEND);
        assert_eq!(first[3].glyph.as_ref().unwrap().glyph, glyph::ARROW_LEFT);
        assert_eq!(first[4].picture.as_ref().unwrap().copies, 50);
        crate::input::pick_choice(&mut duel, first[4].index);
        let second = rows(&duel, Lang::De);
        assert_eq!(second[4].picture.as_ref().unwrap().copies, 49);
        assert!(!second[4].assigned);
        assert!(second[5].assigned);
        crate::input::pick_choice(&mut duel, second[5].index);
        assert_eq!(rows(&duel, Lang::De), first);
        crate::input::pick_choice(&mut duel, first[2].index);
        let all = rows(&duel, Lang::De);
        assert_eq!(all[4].picture.as_ref().unwrap().copies, 50);
        assert!(all[4].assigned);
        crate::input::pick_choice(&mut duel, all[4].index);
        assert_eq!(duel.interaction.as_ref().unwrap().declared(), 49);
        assert!(duel.outbox.is_empty());
    }

    #[test]
    fn pagination_reaches_all_fifty_creatures_and_invalid_rows_do_nothing() {
        let mut duel = duel();
        crate::input::pick_choice(&mut duel, baylee_client_core::interaction::piles::TOGGLE);
        let mut seen = Vec::new();
        loop {
            let page = rows(&duel, Lang::En);
            // Four controls, a page of creatures, two arrows and the detail switch.
            assert!(page.len() <= targeting::PAGE_SIZE + 7);
            assert_eq!(
                page.iter().take(4).map(|r| r.index).collect::<Vec<_>>(),
                vec![0, 1, 2, 3]
            );
            seen.extend(
                page.iter()
                    .filter(|r| (4..54).contains(&r.index))
                    .map(|r| r.index),
            );
            if !page.iter().any(|r| r.index == targeting::NEXT) {
                break;
            }
            crate::input::pick_choice(&mut duel, targeting::NEXT);
        }
        assert_eq!(seen, (4..54).collect::<Vec<_>>());
        crate::input::pick_choice(&mut duel, 2);
        assert_eq!(duel.interaction.as_ref().unwrap().declared(), 50);
        crate::input::pick_choice(&mut duel, 3);
        crate::input::pick_choice(&mut duel, 999);
        assert_eq!(duel.interaction.as_ref().unwrap().declared(), 0);
        assert!(duel.outbox.is_empty());
    }

    /// The attack report's mixed defenders: categories retain the engine's
    /// indices, planeswalkers and battles name their controllers, and defender
    /// pagination does not depend on there being a page of creatures.
    #[test]
    fn mixed_defenders_and_creatures_reach_every_original_index() {
        let own: Vec<_> = (10..12).map(|id| token(id, 0, "Soldier", 1, 1)).collect();
        let other: Vec<_> = (80..92)
            .map(|id| token(id, 1, "Walker", 0, 0))
            .chain([token(95, 2, "Siege", 0, 0)])
            .collect();
        let view = ViewBuilder::new(3)
            .with_battlefield(0, own)
            .with_battlefield(1, other)
            .build();
        let mut defenders = vec![
            Defender::Player(PlayerId::new(1)),
            Defender::Planeswalker(ObjectId::new(80, 0)),
            Defender::Battle(ObjectId::new(95, 0)),
            Defender::Player(PlayerId::new(2)),
        ];
        defenders.extend((81..92).map(|id| Defender::Planeswalker(ObjectId::new(id, 0))));
        let pending = Pending::ChooseAttackers {
            alone: Vec::new(),
            minimum_required: None,
            player: view.seat,
            attackers: view.battlefield.iter().map(|o| o.id).take(2).collect(),
            defenders,
            required: Vec::new(),
            limits: Vec::new(),
        };
        let mut duel = Duel {
            interaction: Some(Interaction::new(pending, view.seat)),
            view: Some(view),
            ..Duel::default()
        };
        let option_count = duel.interaction.as_ref().unwrap().attack_options().len();
        crate::input::pick_choice(&mut duel, baylee_client_core::interaction::piles::TOGGLE);
        let mut seen = Vec::new();
        let mut pages = 0;
        for _ in 0..4 {
            let page = rows(&duel, Lang::En);
            pages += 1;
            if pages == 1 {
                let headings: Vec<_> = page.iter().filter_map(|row| row.heading.as_ref()).collect();
                assert!(headings.iter().any(|h| h.label == "Players"));
                assert!(
                    headings
                        .iter()
                        .any(|h| h.label.starts_with("Planeswalkers · "))
                );
                assert!(headings.iter().any(|h| h.label.starts_with("Battles · ")));
                assert!(headings.iter().any(|h| h.label.starts_with("Creatures")));
            }
            seen.extend(
                page.iter()
                    .map(|row| row.index)
                    .filter(|index| *index < option_count),
            );
            if !page.iter().any(|row| row.index == targeting::NEXT) {
                break;
            }
            crate::input::pick_choice(&mut duel, targeting::NEXT);
        }
        assert_eq!(pages, 2, "fifteen defenders need two pages");
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen, (0..option_count).collect::<Vec<_>>());
        crate::input::pick_choice(&mut duel, option_count - 1);
        assert_eq!(duel.interaction.as_ref().unwrap().declared(), 1);
        assert!(duel.outbox.is_empty());
    }

    /// Combat uses the unified decision sheet fold (`[▾ X]` / `Action::FoldDecision`):
    /// folding collapses the sheet to its pill while keeping all declared
    /// attackers intact and sending nothing, and unfolding restores the list.
    #[test]
    fn the_list_folds_to_one_row_and_opens_again_without_sending_or_forgetting() {
        let mut duel = duel();
        crate::input::pick_choice(&mut duel, 4); // first creature at the aimed defender
        let open = rows(&duel, Lang::En);
        assert!(open[4].assigned, "assigned creature is marked assigned");
        assert!(!open[5].assigned, "unassigned creature is not marked");
        assert!(super::super::sheet_asked(&duel));
        assert!(super::super::sheet_up(&duel));

        crate::input::pick_choice(&mut duel, FOLD);
        assert!(!super::super::sheet_up(&duel), "folded to the sheet pill");
        assert!(
            super::super::sheet_asked(&duel),
            "the question still stands"
        );
        assert!(duel.outbox.is_empty(), "folding sends nothing");
        assert_eq!(
            duel.interaction.as_ref().unwrap().declared(),
            1,
            "and keeps what was assigned"
        );

        crate::input::pick_choice(&mut duel, FOLD);
        assert!(super::super::sheet_up(&duel), "unfolded again");
        assert_eq!(rows(&duel, Lang::En), open, "opened again as it was");
        assert!(duel.outbox.is_empty());
        assert_eq!(duel.interaction.as_ref().unwrap().declared(), 1);
    }
}
