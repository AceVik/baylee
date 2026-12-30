//! Always reachable with a thumb. The phone's controls used to extend past
//! the right edge of a strip which only handled vertical swipes.
#[allow(clippy::wildcard_imports)]
use super::*;

pub(super) fn draw(
    commands: &mut Commands,
    panel: Entity,
    head: Entity,
    kit: Kit,
    state: &LobbyState,
) -> Entity {
    let lang = kit.lang();
    let phone = kit.m.frame == ShellFrame::Phone;
    let chips = Chip::offered(state.lobby.games(), state.play.filter);
    let active = chips.iter().filter(|c| state.play.filter.on(**c)).count();
    let action = Press::Shared(SharedPress::OpenMenu(ShellMenu::TableSort));
    let label = Phrase::PlaySortBy.fill(lang, &[state.play.sort.phrase().text(lang)]);
    let sort = if phone {
        let toggle = controls::button_compact(
            commands,
            kit,
            Some('\u{f0b0}'),
            &active.to_string(),
            if active > 0 || state.play.filters_open {
                Weight::Primary
            } else {
                Weight::Secondary
            },
            Live::Yes,
            Press::Play(PlayPress::ToggleFilters),
        );
        let hint = if state.play.filters_open {
            Phrase::HideFilters
        } else {
            Phrase::ShowFilters
        };
        commands
            .entity(toggle)
            .insert(crate::lobby::hint::HoverHint(hint.text(lang).to_owned()));
        orders::item(commands, toggle, &orders::PLAY, "chips", 0);
        let sort = parts::icon_button(commands, kit, '\u{f0dc}', action);
        commands
            .entity(sort)
            .insert(crate::lobby::hint::HoverHint(label));
        commands.entity(head).add_children(&[toggle, sort]);
        sort
    } else {
        parts::menu_button_open(
            commands,
            kit,
            &label,
            Weight::Ghost,
            state.menu == Some(ShellMenu::TableSort),
            action,
        )
    };
    orders::stop(commands, sort, &orders::PLAY, "sort");
    if phone && !state.play.filters_open {
        return sort;
    }
    let row = parts::row(commands, kit, true);
    commands
        .entity(row)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.column_gap = kit.m.px(6.);
            n.row_gap = kit.m.px(2.);
            n.flex_shrink = 0.;
        });
    for (at, chip) in chips.into_iter().enumerate() {
        let button = controls::chip(
            commands,
            kit,
            chip.phrase().text(lang),
            state.play.filter.on(chip),
            None,
            false,
            Press::Play(PlayPress::Chip(chip)),
        );
        orders::item(
            commands,
            button,
            &orders::PLAY,
            "chips",
            at + usize::from(phone),
        );
        commands.entity(row).add_child(button);
    }
    if !phone {
        let gap = parts::grow(commands);
        commands.entity(row).add_children(&[gap, sort]);
    }
    commands.entity(panel).add_child(row);
    sort
}
