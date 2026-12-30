//! The lead's name stays readable at whole-table scale. The full role
//! descriptions live on the seat hints, where they have room to wrap.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_view::ArchenemyTable;

pub(in crate::hud) fn role_label(table: ArchenemyTable, seat: PlayerId) -> Phrase {
    if table.boss == seat {
        Phrase::Archenemy
    } else if table.ally_primary == Some(seat) {
        Phrase::AllyLeader
    } else {
        Phrase::ArchenemyAlly
    }
}

pub(super) fn turn(
    commands: &mut Commands,
    root: Entity,
    duel: &Duel,
    fonts: &UiFonts,
    lang: Lang,
    table: ArchenemyTable,
) {
    let active = table.primary;
    let (side, mark) = if active == table.boss {
        (Phrase::ArchenemyTurn, glyph::CROWN)
    } else {
        (Phrase::AlliesTurn, glyph::SHIELD)
    };
    let name = called(
        lang,
        duel.reader(),
        duel.display_statics(),
        active,
        role_of(duel, active),
    );
    let name = crate::rank_art::table::name_parts(&name).0;
    let row = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(7.),
                left: percent(18.),
                width: percent(64.),
                justify_content: JustifyContent::Center,
                ..default()
            },
            ChildOf(root),
            Pickable::IGNORE,
        ))
        .id();
    let label = format!(
        "{}   ·   {}",
        side.text(lang),
        Phrase::DeclaresAttacks.text(lang)
    );
    commands.spawn((
        ChildOf(row),
        Node {
            max_width: percent(100.),
            padding: UiRect::axes(px(12.), px(4.)),
            column_gap: px(8.),
            align_items: AlignItems::Center,
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(6.)),
            ..default()
        },
        BorderColor::all(palette::BRASS.with_alpha(0.75)),
        BackgroundColor(palette::DOCK_GROUND.with_alpha(0.96)),
        Pickable::IGNORE,
        children![
            (
                Text::new(mark.to_string()),
                icon_tf(fonts, 14.),
                TextColor(palette::CANDLE),
                Pickable::IGNORE
            ),
            (
                Text::new(label),
                tf_bold(fonts, 16.),
                TextColor(palette::DOCK_INK),
                Pickable::IGNORE
            ),
            (
                baylee_client_kit::elide::ElideText::new(&name),
                Text::new(name),
                tf_bold(fonts, 16.),
                TextColor(palette::CANDLE),
                TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
                Node {
                    min_width: px(0.),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            )
        ],
    ));
}
