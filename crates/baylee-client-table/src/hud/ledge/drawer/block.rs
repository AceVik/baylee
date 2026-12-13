//! The block declaration as a named list (report 31): every attacker, and the
//! creatures that may block the one in aim, each a row the table's own click
//! answers ([`baylee_client_core::interaction::BlockRow`]).
use super::{Duel, HINT_PT, Lang, Line, Phrase, glyph, palette};
use baylee_client_core::{interaction::CombatFocus, targeting};
use baylee_core::ids::ObjectId;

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
    let Some(aim) = i.block_aim() else {
        return;
    };
    let offers = i.offers(Some(view), None);
    if offers.incoming.is_empty() {
        return;
    }
    let card = |id| {
        view.object(id).map_or_else(
            || Phrase::NounCards.fill_count(lang, 1, &[]),
            |o| crate::face::name_in(o, view, texts, lang),
        )
    };
    lines.push(Line {
        text: Phrase::BlockDraftHint.text(lang).into(),
        size: HINT_PT,
        ink: palette::DOCK_INK,
    });
    let count = offers.pages();
    let current = duel.target_page.min(count - 1);
    let incoming = crate::choices::Page::of(offers.incoming.len(), current, targeting::PAGE_SIZE);
    let page = crate::choices::Page::of(offers.choices.len(), current, targeting::PAGE_SIZE);
    let assignments = i.assignments();
    rows.clear();
    for offer in &offers.incoming[incoming.start..incoming.end] {
        let targeting::Target::Object(attacker) = offer.target else {
            continue;
        };
        let blocks = assignments
            .iter()
            .filter(|(_, target)| *target == CombatFocus::Attacker(attacker))
            .count();
        rows.push(
            crate::choices::ChoiceOption::text(
                offer.index,
                Phrase::BlockAim.fill(lang, &[&card(attacker), &blocks.to_string()]),
            )
            .marked(glyph::BULLSEYE, None)
            .chosen(attacker == aim)
            .pictured(
                attacker,
                offer.copies,
                format!("#{} ← {blocks}", offer.index + 1),
            ),
        );
    }
    let controls = rows.len();
    for offer in &offers.choices[page.start..page.end] {
        let targeting::Target::Object(blocker) = offer.target else {
            continue;
        };
        let assigned = i.blocking(blocker);
        let aimed = assignments.contains(&(blocker, CombatFocus::Attacker(aim)));
        let withdraw = aimed || (assigned.is_some() && !i.is_selectable(blocker));
        let attacker = card(if withdraw && !aimed {
            assigned.unwrap_or(aim)
        } else {
            aim
        });
        let phrase = if withdraw {
            Phrase::BlockWithdraw
        } else {
            Phrase::BlockSend
        };
        let to = assigned.unwrap_or(aim);
        let detail = destination(&offers.incoming, &assignments, blocker, to, &card(to));
        rows.push(
            crate::choices::ChoiceOption::text(
                offer.index,
                phrase.fill(lang, &[&card(blocker), &attacker]),
            )
            .marked(glyph::SHIELD, None)
            .assigned(assigned.is_some())
            .pictured(blocker, offer.copies, detail),
        );
    }
    // Grouped as the attack list is: the attackers, then the creatures that
    // may block the one in aim, each under its caption (they ran on in one
    // wrap, an attacker beside a blocker).
    if let Some(first) = rows.first_mut() {
        first.heading = Some(crate::choices::ChoiceHeading {
            label: section(lang, Phrase::RailAttackers, incoming, offers.incoming.len()),
            icon: glyph::SEND,
        });
    }
    if let Some(first) = rows.get_mut(controls) {
        first.heading = Some(crate::choices::ChoiceHeading {
            label: section(lang, Phrase::RailBlockers, page, offers.choices.len()),
            icon: glyph::SHIELD,
        });
    }
    super::chooser::detail_switch(rows, lang, offers.switch, i.choice_detail());
    crate::choices::page_arrows(rows, lang, current > 0, current + 1 < count);
}

/// Distinguish assignments to different copies, including multi-blocks.
fn destination(
    incoming: &[baylee_client_core::interaction::piles::Offer],
    assignments: &[(ObjectId, CombatFocus)],
    blocker: ObjectId,
    to: ObjectId,
    name: &str,
) -> String {
    let number = |id| {
        incoming
            .iter()
            .find(|r| r.target == targeting::Target::Object(id))
            .map(|r| format!("#{}", r.index + 1))
    };
    let mut ids = assignments.iter().filter_map(|&(id, target)| match target {
        CombatFocus::Attacker(attacker) if id == blocker => number(attacker),
        _ => None,
    });
    if let (Some(first), Some(second)) = (ids.next(), ids.next()) {
        return match ids.count() {
            0 => format!("→ {first}, {second}"),
            more => format!("→ {first}, {second} +{more}"),
        };
    }
    number(to).map_or_else(|| format!("→ {name}"), |id| format!("→ {id} {name}"))
}

fn section(lang: Lang, title: Phrase, page: crate::choices::Page, total: usize) -> String {
    let text = title.text(lang);
    if page.count > 1 {
        format!("{text} · {}–{}/{total}", page.start + 1, page.end)
    } else {
        text.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::{
        Interaction,
        test_support::{ViewBuilder, token},
    };
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::{BlockOption, Pending, PlayerAction};

    fn obj(slot: u32) -> ObjectId {
        ObjectId::new(slot, 0)
    }

    /// The opponent's Earth Elemental (1) and Sky Drake (2) attack; my Wall
    /// (10) may block only the first, my Archer (11) either, my Hawk (12)
    /// only the second.
    fn duel() -> Duel {
        duel_with(vec![
            BlockOption {
                blocker: obj(10),
                attackers: vec![obj(1)],
            },
            BlockOption {
                blocker: obj(11),
                attackers: vec![obj(1), obj(2)],
            },
            BlockOption {
                blocker: obj(12),
                attackers: vec![obj(2)],
            },
        ])
    }

    fn duel_with(blockers: Vec<BlockOption>) -> Duel {
        let view = ViewBuilder::new(2)
            .with_battlefield(
                0,
                vec![
                    token(10, 0, "Wall", 0, 4),
                    token(11, 0, "Archer", 1, 1),
                    token(12, 0, "Hawk", 1, 1),
                ],
            )
            .with_battlefield(
                1,
                vec![
                    token(1, 1, "Earth Elemental", 4, 4),
                    token(2, 1, "Sky Drake", 2, 2),
                ],
            )
            .build();
        let pending = Pending::ChooseBlockers {
            demands: Vec::new(),
            player: view.seat,
            attacker: PlayerId::new(1),
            blockers,
            capacity: Vec::new(),
            obeying: Vec::new(),
            bounds: Vec::new(),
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

    /// The rows as read, a chosen one marked `[x] ` here (it is drawn taken,
    /// never written so).
    fn labels(duel: &Duel) -> Vec<String> {
        rows(duel, Lang::En)
            .into_iter()
            .map(|r| {
                assert!(!r.label.starts_with("[x]"), "the mark is in the words");
                if r.chosen {
                    format!("[x] {}", r.label)
                } else {
                    r.label
                }
            })
            .collect()
    }

    /// The list is what the player reads: every attacker with the aimed one
    /// marked, then a "Block" row for each creature that may block it.
    #[test]
    fn the_block_list_names_the_attackers_and_who_may_block_the_aimed_one() {
        let duel = duel();
        assert_eq!(
            labels(&duel),
            vec![
                "[x] Attacker: Earth Elemental · 0 blocking",
                "Attacker: Sky Drake · 0 blocking",
                "Block: Wall → Earth Elemental",
                "Block: Archer → Earth Elemental",
            ],
            "Hawk may only block the Drake and has no row while the Elemental is aimed"
        );
        assert_eq!(
            rows(&duel, Lang::En)
                .iter()
                .map(|r| r.index)
                .collect::<Vec<_>>(),
            vec![0, 1, 2, 3],
            "a row's index is its place in block_rows()"
        );
        assert_eq!(
            rows(&duel, Lang::De)[2].label,
            "Blocken: Wall → Earth Elemental"
        );
        let captions: Vec<Option<String>> = rows(&duel, Lang::En)
            .into_iter()
            .map(|r| r.heading.map(|h| h.label))
            .collect();
        assert_eq!(
            captions,
            [
                Some("Attackers".into()),
                None,
                Some("Blockers".into()),
                None
            ],
            "the attackers and the blockers each open under their caption"
        );
    }

    /// Choosing a "Block" row blocks, the same row then reads "Take back",
    /// and neither sends anything: the confirmation is the only send.
    #[test]
    fn picking_a_block_row_blocks_then_reads_take_back_and_sends_nothing() {
        let mut duel = duel();
        crate::input::pick_choice(&mut duel, 2);
        assert_eq!(
            duel.interaction.as_ref().unwrap().blocking(obj(10)),
            Some(obj(1)),
            "the Wall should block the Elemental"
        );
        assert_eq!(
            labels(&duel),
            vec![
                "[x] Attacker: Earth Elemental · 1 blocking",
                "Attacker: Sky Drake · 0 blocking",
                "Take back: Wall → Earth Elemental",
                "Block: Archer → Earth Elemental",
            ]
        );
        assert!(duel.outbox.is_empty(), "a row must not send the block");

        crate::input::pick_choice(&mut duel, 2);
        assert_eq!(
            duel.interaction.as_ref().unwrap().blocking(obj(10)),
            None,
            "the Take back row should have undone the block"
        );
        assert_eq!(labels(&duel)[2], "Block: Wall → Earth Elemental");
        assert!(duel.outbox.is_empty());
        assert_eq!(
            duel.interaction.as_ref().unwrap().confirm(),
            Some(PlayerAction::DeclareBlockers { blockers: vec![] })
        );
    }

    /// Choosing an attacker row moves the aim: the marker, the blockers
    /// offered and the new block's target follow it, and a creature already
    /// blocking keeps its "Take back" row.
    #[test]
    fn picking_an_attacker_row_moves_the_aim_and_keeps_the_take_back_row() {
        let mut duel = duel();
        crate::input::pick_choice(&mut duel, 2); // Wall blocks the Elemental
        crate::input::pick_choice(&mut duel, 1); // aim at the Drake
        assert_eq!(
            labels(&duel),
            vec![
                "Attacker: Earth Elemental · 1 blocking",
                "[x] Attacker: Sky Drake · 0 blocking",
                "Take back: Wall → Earth Elemental",
                "Block: Archer → Sky Drake",
                "Block: Hawk → Sky Drake",
            ],
            "the Wall cannot block the Drake but must stay takeable"
        );
        crate::input::pick_choice(&mut duel, 4); // Hawk blocks the Drake
        assert_eq!(
            duel.interaction.as_ref().unwrap().blocking(obj(12)),
            Some(obj(2))
        );
        assert!(duel.outbox.is_empty());
        assert_eq!(
            duel.interaction.as_ref().unwrap().confirm(),
            Some(PlayerAction::DeclareBlockers {
                blockers: vec![(obj(10), obj(1)), (obj(12), obj(2))]
            })
        );
    }

    #[test]
    fn large_block_drafts_preserve_the_aim_and_every_individual_pair() {
        use baylee_client_core::{interaction::piles::TOGGLE, targeting::NEXT};
        let view = ViewBuilder::new(2)
            .with_battlefield(0, (101..=200).map(|id| token(id, 0, "Wall", 0, 4)))
            .with_battlefield(1, (1..=100).map(|id| token(id, 1, "Soldier", 1, 1)))
            .build();
        let pending = Pending::ChooseBlockers {
            player: view.seat,
            attacker: PlayerId::new(1),
            blockers: (101..=200)
                .map(|id| BlockOption {
                    blocker: obj(id),
                    attackers: (1..=100).map(obj).collect(),
                })
                .collect(),
            capacity: vec![],
            bounds: vec![],
            demands: vec![],
            obeying: vec![],
        };
        let mut duel = Duel {
            interaction: Some(Interaction::new(pending, view.seat)),
            view: Some(view),
            ..Duel::default()
        };
        let first = rows(&duel, Lang::En);
        assert_eq!(first.len(), 4);
        assert!(first[0].chosen);
        assert_eq!(first[1].picture.as_ref().unwrap().copies, 99);
        assert_eq!(first[2].picture.as_ref().unwrap().copies, 100);
        let defender = first[2].picture.as_ref().unwrap().object;
        crate::input::pick_choice(&mut duel, first[2].index);
        crate::input::pick_choice(&mut duel, first[1].index);
        let focus = first[1].picture.as_ref().unwrap().object;
        assert_eq!(duel.interaction.as_ref().unwrap().block_aim(), Some(focus));
        let second = rows(&duel, Lang::En);
        let open = second
            .iter()
            .find(|row| row.index >= 100 && !row.assigned)
            .unwrap();
        assert_eq!(open.picture.as_ref().unwrap().copies, 99);
        crate::input::pick_choice(&mut duel, open.index);
        let draft = duel.interaction.as_ref().unwrap();
        assert_eq!(draft.blocking(defender), Some(obj(1)));
        assert_eq!(
            draft.blocking(open.picture.as_ref().unwrap().object),
            Some(focus)
        );
        let before = draft.confirm();
        crate::input::pick_choice(&mut duel, TOGGLE);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..13 {
            let page = rows(&duel, Lang::De);
            seen.extend(
                page.iter()
                    .filter(|row| row.picture.is_some())
                    .map(|r| r.index),
            );
            crate::input::pick_choice(&mut duel, NEXT);
        }
        assert!(seen.into_iter().eq(0..200));
        crate::input::pick_choice(&mut duel, TOGGLE);
        assert_eq!(duel.target_page, 0);
        assert_eq!(duel.interaction.as_ref().unwrap().confirm(), before);
        assert!(duel.outbox.is_empty());
    }

    /// A pick past the end of the list is the click of a row that is not
    /// there any more (the aim moved under it): it changes nothing.
    #[test]
    fn picking_a_row_that_is_not_listed_changes_nothing() {
        let mut duel = duel();
        crate::input::pick_choice(&mut duel, 99);
        let i = duel.interaction.as_ref().unwrap();
        assert_eq!(i.declared(), 0, "nothing should be blocking");
        assert_eq!(i.block_aim(), Some(obj(1)), "the aim should not move");
        assert!(duel.outbox.is_empty());
    }

    /// Past a page of blockers the list pages, the attackers stay on every
    /// page, and a row on the second page still means its place in the whole
    /// list.
    #[test]
    fn a_long_list_pages_its_blockers_and_keeps_the_attackers_on_every_page() {
        let mut duel = duel_with(
            (100..120)
                .map(|id| BlockOption {
                    blocker: obj(id),
                    attackers: vec![obj(1)],
                })
                .collect(),
        );
        let first = rows(&duel, Lang::En);
        let page = baylee_client_core::targeting::PAGE_SIZE;
        assert_eq!(
            first.iter().filter(|r| r.index < 1).count(),
            1,
            "the one attacker on the first page"
        );
        assert_eq!(
            first.len(),
            1 + page + 1,
            "attackers, a page, and a next arrow"
        );
        assert!(
            first
                .iter()
                .any(|r| r.index == baylee_client_core::targeting::NEXT)
        );

        crate::input::pick_choice(&mut duel, baylee_client_core::targeting::NEXT);
        let second = rows(&duel, Lang::En);
        assert_eq!(
            second.iter().filter(|r| r.index < 1).count(),
            1,
            "the attackers stay on the second page"
        );
        let creature = second
            .iter()
            .find(|r| (1..usize::MAX - 1).contains(&r.index) && r.label.starts_with("Block:"))
            .expect("the second page lists blockers");
        assert!(
            creature.index > page,
            "a second-page row keeps its place in the whole list, not in the page: {}",
            creature.index
        );
        crate::input::pick_choice(&mut duel, creature.index);
        assert_eq!(
            duel.interaction.as_ref().unwrap().declared(),
            1,
            "the row picked should have blocked exactly one creature"
        );
        assert!(duel.outbox.is_empty());
    }
}
