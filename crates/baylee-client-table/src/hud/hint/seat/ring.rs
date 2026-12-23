//! The last blocks of a seat's sheet: the dungeons its player completed and
//! what the Ring says to them (CR 309.7, 701.54c). No card on the table shows
//! either.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::seatplate::{Ring, SeatPlate};

/// One of the Ring's four abilities on the sheet, in order, and whether it is
/// in force: what the sheet's tests and `/state` read.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RingAbility {
    /// Which, from zero.
    pub index: u8,
    /// Whether it is in force.
    pub in_force: bool,
}

/// Writes both under what `root` already says. `bearer` is the name of the
/// creature that bears the Ring, where one does.
pub(super) fn show(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    plate: &SeatPlate,
    bearer: Option<String>,
    lang: Lang,
    scale: f32,
) {
    if plate.dungeons_completed > 0 {
        let said = Phrase::DungeonsCompleted.fill(lang, &[&plate.dungeons_completed.to_string()]);
        commands.spawn((
            Text::new(said),
            tf(fonts, 11.5 * scale),
            TextColor(palette::DIALOG_INK),
            Pickable::IGNORE,
            ChildOf(root),
        ));
    }
    let Some(ring) = plate.ring else {
        return;
    };
    let block = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(4. * scale),
                margin: UiRect::top(px(4. * scale)),
                padding: UiRect::top(px(8. * scale)),
                border: UiRect::top(px(1)),
                ..default()
            },
            BorderColor::all(palette::LOG_GLASS_EDGE),
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    head(commands, block, fonts, ring, bearer, lang, scale);
    for (index, ability) in (0_u8..).zip(baylee_core::ring::ABILITIES) {
        let in_force = index < ring.level();
        let line = commands
            .spawn((
                RingAbility { index, in_force },
                Node {
                    width: percent(100),
                    column_gap: px(8. * scale),
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(block),
            ))
            .id();
        let dot = 8. * scale;
        commands.spawn((
            Node {
                width: px(dot),
                height: px(dot),
                flex_shrink: 0.0,
                // Beside the middle of the sentence's first line.
                margin: UiRect::top(px(5. * scale)),
                border: UiRect::all(px(scale)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BorderColor::all(palette::BRASS),
            BackgroundColor(if in_force {
                palette::BRASS
            } else {
                Color::NONE
            }),
            Pickable::IGNORE,
            ChildOf(line),
        ));
        // The sentence wraps in a box that takes the rest of the line: a text
        // that may shrink in a row shrinks to nothing.
        let words = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(line),
            ))
            .id();
        commands.spawn((
            Text::new(ability),
            tf_serif(fonts, 11.5 * scale, 400),
            TextColor(if in_force {
                palette::DIALOG_INK
            } else {
                palette::LEDGE_SOFT
            }),
            Pickable::IGNORE,
            ChildOf(words),
        ));
    }
}

/// "The Ring · level 2 of 4", and under it who bears it.
fn head(
    commands: &mut Commands,
    block: Entity,
    fonts: &UiFonts,
    ring: Ring,
    bearer: Option<String>,
    lang: Lang,
    scale: f32,
) {
    let line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(6. * scale),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(block),
        ))
        .id();
    let mark = crate::hud::ringmark::plain(commands, 12. * scale);
    commands.entity(line).add_child(mark);
    commands.spawn((
        Text::new(Phrase::RingTitle.fill(lang, &[&ring.level().to_string()])),
        tf_bold(fonts, 12. * scale),
        TextColor(palette::DIALOG_INK),
        Pickable::IGNORE,
        ChildOf(line),
    ));
    let (said, ink) = match bearer {
        Some(name) => (
            Phrase::RingBearerNamed.fill(lang, &[&name]),
            palette::DIALOG_INK,
        ),
        None => (
            Phrase::RingNoBearer.text(lang).to_string(),
            palette::LEDGE_SOFT,
        ),
    };
    commands.spawn((
        Text::new(said),
        tf(fonts, 11.5 * scale),
        TextColor(ink),
        Pickable::IGNORE,
        ChildOf(block),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::test_support::{ViewBuilder, token};
    use baylee_core::ids::ObjectId;

    /// The sheet's last block over a view, as (ability, in force) and every
    /// line it writes.
    fn written(temptations: u8, bearer: bool, completed: u8) -> (Vec<(u8, bool)>, Vec<String>) {
        let mut view = ViewBuilder::new(2)
            .with_battlefield(1, vec![token(7, 1, "Grizzly Bears", 2, 2)])
            .build();
        view.seats[1].ring_temptations = temptations;
        view.seats[1].ring_bearer = bearer.then(|| ObjectId::new(7, 0));
        view.seats[1].dungeons_completed = completed;
        let plate = SeatPlate::of(&view, PlayerId::new(1)).unwrap();
        let name = plate_bearer(&plate, &view, None);
        let mut app = App::new();
        let fonts = UiFonts::default();
        let mut commands = app.world_mut().commands();
        let root = commands.spawn(Node::default()).id();
        show(&mut commands, root, &fonts, &plate, name, Lang::En, 1.0);
        app.world_mut().flush();
        let mut abilities: Vec<_> = app
            .world_mut()
            .query::<&RingAbility>()
            .iter(app.world())
            .map(|line| (line.index, line.in_force))
            .collect();
        abilities.sort_unstable();
        let lines = app
            .world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|text| text.0.clone())
            .collect();
        (abilities, lines)
    }

    #[test]
    fn the_sheet_says_all_four_abilities_and_marks_those_in_force() {
        assert_eq!(written(0, false, 0), (Vec::new(), Vec::new()));
        let (abilities, lines) = written(2, true, 0);
        assert_eq!(abilities, [(0, true), (1, true), (2, false), (3, false)]);
        let said = |line: &str| lines.iter().any(|said| said == line);
        assert!(said("The Ring · level 2 of 4") && said("Ring-bearer: Grizzly Bears"));
        for ability in baylee_core::ring::ABILITIES {
            assert!(said(ability), "{ability}");
        }
        // The Ring stays with a player whose creature is gone, and the fifth
        // temptation brings no fifth ability.
        let (abilities, lines) = written(5, false, 0);
        assert!(abilities.iter().all(|(_, in_force)| *in_force));
        assert_eq!(abilities.len(), 4);
        assert!(lines.iter().any(|said| said == "no Ring-bearer"));
    }

    /// The sheet is a narrow column on every screen: each ability takes its
    /// width and wraps in it, or the block would be a strip of empty height.
    #[test]
    fn every_ability_takes_the_width_of_the_sheet() {
        for (width, scale) in [(400.0, 1.0), (330.0, 1.3), (792.0, 1.5)] {
            let mut view = ViewBuilder::new(2).build();
            view.seats[1].ring_temptations = 4;
            let plate = SeatPlate::of(&view, PlayerId::new(1)).unwrap();
            let (mut app, fonts) = crate::face::testing::layout_app();
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    position_type: PositionType::Absolute,
                    width: px(width),
                    padding: UiRect::all(px(18.0 * scale)),
                    align_items: AlignItems::Center,
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .id();
            show(&mut commands, root, &fonts, &plate, None, Lang::En, scale);
            app.world_mut().flush();
            app.update();
            app.update();
            let inner = width - 36.0 * scale;
            let mut texts = app.world_mut().query::<(&Text, &ComputedNode)>();
            let mut said = 0;
            for (text, node) in texts.iter(app.world()) {
                if baylee_core::ring::ABILITIES.contains(&text.0.as_str()) {
                    said += 1;
                    let wide = node.size().x * node.inverse_scale_factor();
                    assert!(wide >= inner * 0.9, "{wide} of {inner}: {}", text.0);
                }
            }
            assert_eq!(said, 4);
            let tall = app.world().get::<ComputedNode>(root).unwrap();
            let tall = tall.size().y * tall.inverse_scale_factor();
            assert!(
                tall < 330.0 * scale,
                "the block is {tall} px tall at {width}"
            );
        }
    }

    #[test]
    fn completed_dungeons_are_said_without_a_ring() {
        let (abilities, lines) = written(0, false, 3);
        assert!(abilities.is_empty());
        assert_eq!(lines, ["Dungeons completed: 3"]);
    }
}
