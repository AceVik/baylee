//! What this machine has, at the foot of the chair's sheet.

#[allow(clippy::wildcard_imports)] // the sheet's vocabulary
use super::*;

/// What this machine has: every agent CLI this build speaks, as the look
/// for it came back, and the way to look again.
pub(super) fn found(commands: &mut Commands, state: &LobbyState, kit: Kit, index: usize) -> Entity {
    let lang = state.lobby.lang();
    let llm = &state.llm;
    let card = form::inset(commands, kit);
    let head = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let caption = parts::caption(commands, kit, Phrase::ChairOnThisComputer.text(lang));
    let looking = llm.cli_look() == CliLook::Asking;
    let again = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::REFRESH,
        Phrase::ChairRecheck.text(lang),
        Weight::Ghost,
        if looking {
            Live::No(Phrase::ChairLooking.text(lang))
        } else {
            Live::Yes
        },
        None,
        Press::Room(RoomPress::Chair(index, ChairPress::Recheck)),
    );
    orders::stop(commands, again, &orders::CHAIR, "recheck");
    commands.entity(head).add_children(&[caption, again]);
    let tools = parts::row(commands, kit, true);
    commands
        .entity(tools)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.column_gap = kit.m.px(6.0);
            node.row_gap = kit.m.px(6.0);
        });
    for tool in CliTool::ALL {
        let name = tool_label(tool);
        let badge = match llm.cli(tool) {
            Some(seen) if seen.found.is_some() => {
                let label = seen
                    .version
                    .as_deref()
                    .map_or_else(|| name.to_string(), |version| format!("{name} {version}"));
                parts::badge_with(
                    commands,
                    kit,
                    crate::hud::glyph::CHECK,
                    &label,
                    tokens::GAIN,
                )
            }
            None if looking => parts::badge_with(
                commands,
                kit,
                crate::hud::glyph::HOURGLASS,
                name,
                tokens::MUTED,
            ),
            _ => parts::badge_with(
                commands,
                kit,
                crate::hud::glyph::CLOSE,
                name,
                tokens::DISABLED,
            ),
        };
        commands.entity(tools).add_child(badge);
    }
    commands.entity(card).add_children(&[head, tools]);
    card
}
