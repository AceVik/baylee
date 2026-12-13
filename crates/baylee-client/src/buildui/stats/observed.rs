//! Real results are scoped to one saved deck, across versions. The game
//! turn in a visible log entry includes opponents' turns as well.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::lobby::observations::{Card, Report};
use std::cmp::Reverse;

const PAGE: usize = 8;

pub(super) fn draw(commands: &mut Commands, env: &Env) -> Option<Entity> {
    let deck = env.deck().editing()?;
    let report = env.state.lobby.observed_plays(deck);
    let kit = env.kit;
    let lang = env.lang();
    let title = format!("{} · {}", Phrase::LabSeen.text(lang), report.games);
    let mut items = vec![wrapping(commands, kit, &title, kit.m.text, tokens::INK)];
    if report.games == 0 {
        items.push(wrapping(
            commands,
            kit,
            Phrase::LabNone.text(lang),
            kit.m.small,
            tokens::MUTED,
        ));
    }
    if !report.matchups.is_empty() {
        items.push(wrapping(
            commands,
            kit,
            Phrase::LabRecord.text(lang),
            kit.m.small,
            tokens::MUTED,
        ));
        for group in &report.matchups {
            let style = group.style.label().unwrap_or(Phrase::LabUnknown);
            let name = cell(
                commands,
                kit,
                style.text(lang),
                kit.m.small,
                tokens::INK,
                true,
            );
            commands
                .entity(name)
                .entry::<Node>()
                .and_modify(|mut n| n.flex_grow = 1.0);
            let [wins, losses, draws] = group.outcomes;
            let score = format!("{wins} / {losses} / {draws}");
            let record = words(commands, kit, &score, kit.m.small, tokens::GOLD);
            items.push(line(commands, kit, &[name, record]));
        }
    }
    cards(commands, env, report, &mut items);
    Some(stat_card(commands, kit, &items))
}

fn cards(commands: &mut Commands, env: &Env, report: Report, items: &mut Vec<Entity>) {
    let kit = env.kit;
    let mut rows: Vec<_> = report
        .cards
        .into_iter()
        .filter_map(|(id, card)| env.deck().slot_of_index(id.get()).map(|slot| (slot, card)))
        .collect();
    if rows.is_empty() {
        return;
    }
    rows.sort_by_key(|&(slot, card)| (Reverse(card.plays), Reverse(card.left), slot));
    items.push(wrapping(
        commands,
        kit,
        Phrase::LabCards.text(env.lang()),
        kit.m.small,
        tokens::MUTED,
    ));
    let pages = rows.len().div_ceil(PAGE);
    let page = env.ui().observed_page.min(pages - 1);
    if pages > 1 {
        items.push(pager(commands, env, page, pages));
    }
    for (at, &(slot, card)) in (0_u8..).zip(rows[page * PAGE..].iter().take(PAGE)) {
        let stop = Stop::item(scope(env), "observed-card", at);
        items.push(lab::card_link(commands, env, slot, &detail(card), stop));
    }
}

fn detail(card: Card) -> String {
    let average = if card.plays == 0 {
        "—".to_string()
    } else {
        format!("{:.1}", card.turns as f64 / card.plays as f64)
    };
    format!("{} / {average} / {}", card.plays, card.left)
}

fn pager(commands: &mut Commands, env: &Env, page: usize, pages: usize) -> Entity {
    let kit = env.kit;
    let button = |commands: &mut Commands, at, glyph, phrase: Phrase, target| {
        let action = (
            Press::Build(BuildPress::ObservedPage(target)),
            Stop::item(scope(env), "observed-page", at),
        );
        let button = icon_button(commands, kit, glyph, false, action);
        controls::attach_tooltip(commands, button, kit, phrase.text(env.lang()));
        button
    };
    let before = button(
        commands,
        0_u8,
        crate::hud::glyph::ARROW_LEFT,
        Phrase::RankedPrevPage,
        (page + pages - 1) % pages,
    );
    let after = button(
        commands,
        1_u8,
        crate::hud::glyph::ARROW_RIGHT,
        Phrase::RankedNextPage,
        (page + 1) % pages,
    );
    let label = cell(
        commands,
        kit,
        &format!("{} / {pages}", page + 1),
        kit.m.small,
        tokens::GOLD,
        true,
    );
    commands.entity(label).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.0;
        n.justify_content = JustifyContent::Center;
    });
    line(commands, kit, &[before, label, after])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_only_has_no_spurious_average_turn() {
        assert_eq!(
            detail(Card {
                left: 2,
                ..Card::default()
            }),
            "0 / — / 2"
        );
        assert_eq!(
            detail(Card {
                plays: 2,
                turns: 9,
                left: 1
            }),
            "2 / 4.5 / 1"
        );
    }
}
