//! What a table shows of its rules wherever it is listed or waited at: a small
//! table of its type with its chairs, and a picture for every mode it adds.
#[allow(clippy::wildcard_imports)]
use super::*;
use client_core::lobby::play::{MODES, Marks};

/// The table's type: its chairs round a small table, in their teams' colours,
/// `height` units high.
pub(in crate::lobby) fn kind(
    commands: &mut Commands,
    kit: Kit,
    marks: &Marks,
    height: f32,
) -> Entity {
    let size = seats::MARK.high(height);
    seats::table(
        commands,
        kit,
        marks.kind,
        &marks.sides,
        &marks.crowned,
        &size,
    )
}

/// The modes the table adds, each a small picture `height` units high.
/// `told` gives each its name and what it does under the pointer; a row that
/// says so itself does without.
pub(in crate::lobby) fn modes(
    commands: &mut Commands,
    kit: Kit,
    marks: &Marks,
    height: f32,
    told: bool,
) -> Vec<Entity> {
    let lang = kit.lang();
    let mut drawn = Vec::new();
    for row in MODES.iter().filter(|row| marks.modes.contains(&row.mode)) {
        let mark = mode(commands, kit, row.mode, height);
        if told {
            let said = format!("{}\n{}", row.name.text(lang), row.about.text(lang));
            commands.entity(mark).insert((
                bevy::picking::hover::PickingInteraction::default(),
                Pickable::default(),
            ));
            controls::attach_tooltip(commands, mark, kit, &said);
        }
        drawn.push(mark);
    }
    drawn
}

/// What the five lands lie on.
pub(super) const LANDS: Color = Color::srgb(0.075, 0.150, 0.110);
/// What the copies of one deck lie on.
pub(super) const COPIES: Color = Color::srgb(0.085, 0.095, 0.165);

/// Three copies of one card beside each other, `height` units high: everyone
/// plays the same.
pub(super) fn copies(commands: &mut Commands, kit: Kit, height: f32) -> Entity {
    let wide = height * 0.68;
    let step = height * 0.22;
    let copies = commands
        .spawn((
            Node {
                width: kit.m.px(wide + 2. * step),
                height: kit.m.px(height),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (at, light) in [(0., 0.62), (1., 0.80), (2., 1.)] {
        let shade = |c: f32| c * light;
        let card = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: kit.m.px(step * at),
                    width: kit.m.px(wide),
                    height: kit.m.px(height),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(kit.m.px((height * 0.045).max(1.))),
                    border_radius: BorderRadius::all(kit.m.px(height * 0.10)),
                    ..default()
                },
                BackgroundColor(Color::srgb(shade(0.44), shade(0.27), shade(0.17))),
                BorderColor::all(Color::srgb(shade(0.86), shade(0.69), shade(0.38))),
                Pickable::IGNORE,
            ))
            .id();
        let heart = commands
            .spawn((
                Node {
                    width: percent(46),
                    height: percent(46),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    ..default()
                },
                BackgroundColor(Color::srgb(shade(0.86), shade(0.69), shade(0.38))),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(card).add_child(heart);
        commands.entity(copies).add_child(card);
    }
    copies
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
            commands.entity(mark).insert(BackgroundColor(LANDS));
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
        TableMode::SameDeck => {
            let copies = copies(commands, kit, height * 0.66);
            commands
                .entity(mark)
                .insert(BackgroundColor(COPIES))
                .add_child(copies);
        }
    }
    mark
}
