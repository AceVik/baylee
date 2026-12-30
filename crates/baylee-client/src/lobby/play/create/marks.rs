//! What a table shows of its rules wherever it is listed or waited at: a small
//! table of its type with its chairs, and a picture for every mode it adds.
#[allow(clippy::wildcard_imports)]
use super::*;
use client_core::lobby::GameSeat;
use client_core::lobby::play::MODES;

/// The table's type: its chairs round a small table, in their teams' colours.
pub(in crate::lobby) fn kind(commands: &mut Commands, kit: Kit, game: &GameSummary) -> Entity {
    let kind = Kind::of_game(game);
    let chairs = game.seats.len();
    let sides = if kind == Kind::Teams {
        let side = |seat: &GameSeat| seat.team.unwrap_or(0);
        game.seats.iter().map(side).collect()
    } else {
        kind.sides(chairs, 2)
    };
    seats::table(commands, kit, kind, &sides, &seats::MARK)
}

/// The modes the table adds, each a small picture `height` units high.
/// `told` gives each its name and what it does under the pointer; a row that
/// says so itself does without.
pub(in crate::lobby) fn modes(
    commands: &mut Commands,
    kit: Kit,
    game: &GameSummary,
    height: f32,
    told: bool,
) -> Vec<Entity> {
    let lang = kit.lang();
    let mut marks = Vec::new();
    for row in &MODES {
        if !game.setup.modes.has(row.mode) {
            continue;
        }
        let mark = mode(commands, kit, row.mode, height);
        if told {
            let said = format!("{}\n{}", row.name.text(lang), row.about.text(lang));
            commands.entity(mark).insert((
                bevy::picking::hover::PickingInteraction::default(),
                Pickable::default(),
            ));
            controls::attach_tooltip(commands, mark, kit, &said);
        }
        marks.push(mark);
    }
    marks
}

fn mode(commands: &mut Commands, kit: Kit, mode: TableMode, height: f32) -> Entity {
    let mark = commands
        .spawn((
            Node {
                width: kit.m.px(height * 1.5),
                height: kit.m.px(height),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: kit.m.px(height * 0.07),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(kit.m.px(5.)),
                ..default()
            },
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    match mode {
        TableMode::Planechase => {
            seats::picture(
                commands,
                mark,
                seats::PLANE,
                Color::WHITE,
                Some(seats::GLADE),
            );
        }
        TableMode::FiveLands => {
            commands
                .entity(mark)
                .insert(BackgroundColor(Color::srgb(0.075, 0.150, 0.110)));
            // White, blue, black, red and green: the five lands.
            for colour in [
                Color::srgb(0.96, 0.93, 0.78),
                Color::srgb(0.33, 0.64, 0.86),
                Color::srgb(0.46, 0.40, 0.46),
                Color::srgb(0.88, 0.38, 0.27),
                Color::srgb(0.32, 0.67, 0.42),
            ] {
                let land = commands
                    .spawn((
                        Node {
                            width: kit.m.px(height * 0.17),
                            height: kit.m.px(height * 0.44),
                            border_radius: BorderRadius::all(kit.m.px(1.5)),
                            ..default()
                        },
                        BackgroundColor(colour),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(mark).add_child(land);
            }
        }
    }
    mark
}
