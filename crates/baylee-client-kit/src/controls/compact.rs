//! Compact pill buttons, compact segmented controls, and their explanatory tooltips.

#[allow(clippy::wildcard_imports)] // the controls module's shared vocabulary
use super::*;

/// Visual track height of compact toolbar controls (`button_compact`, `segmented_compact`).
const COMPACT_TRACK_H: f32 = 28.0;

/// A compact button for contextual strips (such as the seated-at-table bar):
/// smaller visual height and tighter padding than a primary screen button,
/// while preserving hover, press, and shader sheen animations.
pub fn button_compact(
    commands: &mut Commands,
    kit: Kit,
    icon: Option<char>,
    text: &str,
    weight: Weight,
    live: Live,
    action: impl Bundle,
) -> Entity {
    button_compact_with(commands, kit, icon, text, weight, live, &[], action)
}

/// [`button_compact`] with a control's corner instead of a pill's, the
/// corner the dialogs' buttons have: for the rows of a list, where a pill
/// reads as a tag (owner, 02.12.2026, the contacts: "etwas weniger border
/// radius").
pub fn button_compact_squared(
    commands: &mut Commands,
    kit: Kit,
    icon: Option<char>,
    text: &str,
    weight: Weight,
    live: Live,
    action: impl Bundle,
) -> Entity {
    compact(
        commands,
        kit,
        (icon, text, weight, live),
        &[],
        (RADIUS_CONTROL, false),
        action,
    )
}

/// [`button_compact_squared`] as wide as the place it is given: for small
/// entries that share a row, or stand one under the other, and are to look
/// equal whatever their words.
pub fn button_compact_wide(
    commands: &mut Commands,
    kit: Kit,
    icon: Option<char>,
    text: &str,
    weight: Weight,
    live: Live,
    action: impl Bundle,
) -> Entity {
    compact(
        commands,
        kit,
        (icon, text, weight, live),
        &[],
        (RADIUS_CONTROL, true),
        action,
    )
}

/// A compact button with caller-provided decorations after its label, such
/// as the builder's unsaved mark and keyboard shortcut.
#[allow(clippy::too_many_arguments)] // same control plus optional trailing decorations
pub fn button_compact_with(
    commands: &mut Commands,
    kit: Kit,
    icon: Option<char>,
    text: &str,
    weight: Weight,
    live: Live,
    trailing: &[Entity],
    action: impl Bundle,
) -> Entity {
    compact(
        commands,
        kit,
        (icon, text, weight, live),
        trailing,
        (RADIUS_PILL, false),
        action,
    )
}

fn compact(
    commands: &mut Commands,
    kit: Kit,
    (icon, text, weight, live): (Option<char>, &str, Weight, Live<'_>),
    trailing: &[Entity],
    (radius, wide): (f32, bool),
    action: impl Bundle,
) -> Entity {
    let dead = matches!(live, Live::No(_));
    let ink = if dead {
        kit.look().disabled
    } else {
        weight.ink(kit.look())
    };
    let ground = if dead {
        kit.look().control.with_alpha(0.6)
    } else {
        weight.ground(kit.look())
    };
    let face = commands
        .spawn((
            Role::Button,
            Node {
                min_height: kit.m.px(COMPACT_TRACK_H),
                flex_grow: if wide { 1.0 } else { 0.0 },
                padding: UiRect::axes(kit.m.px(10.0), px_fixed(0.0)),
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(radius)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if dead {
                kit.look().border
            } else {
                weight.rim(kit.look())
            }),
        ))
        .id();
    if let Some(glyph) = icon {
        let mark = commands
            .spawn((
                Text::new(glyph.to_string()),
                icon_tf(kit.fonts, kit.m.small * 0.9),
                TextColor(ink),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(mark);
    }
    // A sign alone stands in the middle of its button, with no room kept for
    // words beside it.
    let words = (!text.is_empty()).then(|| {
        let words = (
            Text::new(text),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(ink),
            // As wide as its place: longer words take a second line there.
            if wide {
                TextLayout::justify(Justify::Center)
            } else {
                TextLayout::no_wrap()
            },
            Pickable::IGNORE,
        );
        commands.spawn(words).id()
    });
    commands
        .entity(face)
        .add_children(words.as_slice())
        .add_children(trailing);
    if !dead {
        if weight != Weight::Ghost {
            commands
                .entity(face)
                .insert(crate::surfaces::elevation_control());
        }
        super::attach_live_feel(commands, kit.look(), face, ground, weight);
        return hit(commands, kit, face, action);
    }
    if weight != Weight::Ghost {
        commands
            .entity(face)
            .insert(crate::surfaces::elevation_control_disabled());
    }
    let wrapper = hit(commands, kit, face, (action, Disabled));
    if let Live::No(reason) = live {
        attach_tooltip(commands, wrapper, kit, reason);
    }
    wrapper
}

/// A compact segmented control matching [`button_compact`]'s 28 px visual track
/// while keeping the full [`ShellMetrics::hit`] touch/pointer target height.
pub fn segmented_compact<B: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    items: &[&str],
    selected: usize,
    action: impl Fn(usize) -> B,
) -> Entity {
    let track_h = kit.m.scaled(COMPACT_TRACK_H).max(24.0);
    let outer_h = kit.m.hit.max(track_h);
    let inner_h = (track_h - 6.0).max(18.0);
    let v_margin = (track_h - 2.0 - outer_h) * 0.5;
    let group = commands
        .spawn((
            Node {
                min_height: px_fixed(track_h),
                padding: UiRect::horizontal(px_fixed(2.0)),
                column_gap: px_fixed(2.0),
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(kit.look().control),
            BorderColor::all(kit.look().border),
            crate::surfaces::elevation_control(),
            Pickable::IGNORE,
        ))
        .id();
    for (i, text) in items.iter().enumerate() {
        let on = i == selected;
        let face = super::segment_face(
            commands,
            kit.look(),
            inner_h,
            kit.m.px(10.0),
            None,
            RADIUS_PILL,
            on,
        );
        commands
            .entity(face)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_grow = 1.0);
        let words = label(
            commands,
            kit,
            text,
            kit.m.small,
            if on { kit.look().ink } else { kit.look().muted },
        );
        commands.entity(face).add_child(words);
        let wrapper = hit(commands, kit, face, action(i));
        commands
            .entity(wrapper)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.flex_grow = 1.0;
                node.margin = UiRect::vertical(px_fixed(v_margin));
            });
        commands.entity(group).add_child(wrapper);
    }
    group
}

/// A compact icon-only segmented control matching [`button_compact`]'s 28 px
/// visual track while keeping [`ShellMetrics::hit`] target compliance.
pub fn segmented_icons_compact<B: Bundle>(
    commands: &mut Commands,
    kit: Kit,
    items: &[(char, &str)],
    selected: usize,
    action: impl Fn(usize) -> B,
) -> Entity {
    let track_h = kit.m.scaled(COMPACT_TRACK_H).max(24.0);
    let outer_h = kit.m.hit.max(track_h);
    let inner_h = (track_h - 6.0).max(18.0);
    let v_margin = (track_h - 2.0 - outer_h) * 0.5;
    let touch = kit.m.touch();
    let min_w = (inner_h + 4.0).max(24.0);
    let group = commands
        .spawn((
            Node {
                min_height: px_fixed(track_h),
                padding: UiRect::horizontal(px_fixed(2.0)),
                column_gap: px_fixed(2.0),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(kit.look().control),
            BorderColor::all(kit.look().border),
            crate::surfaces::elevation_control(),
            Pickable::IGNORE,
        ))
        .id();
    for (i, (glyph, tip)) in items.iter().enumerate() {
        let on = i == selected;
        let face = super::segment_face(
            commands,
            kit.look(),
            inner_h,
            px_fixed(0.0),
            Some(px_fixed(min_w)),
            RADIUS_PILL,
            on,
        );
        let icon_node = commands
            .spawn((
                Text::new(glyph.to_string()),
                icon_tf(kit.fonts, kit.m.small * 0.9),
                TextColor(if on { kit.look().ink } else { kit.look().muted }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(face).add_child(icon_node);
        let wrapper = hit(
            commands,
            kit,
            face,
            (action(i), HoverHint((*tip).to_owned())),
        );
        commands
            .entity(wrapper)
            .entry::<Node>()
            .and_modify(move |mut node| {
                if !touch {
                    node.min_width = px_fixed(min_w);
                }
                node.margin = UiRect::vertical(px_fixed(v_margin));
            });
        commands.entity(group).add_child(wrapper);
    }
    group
}

/// Attaches a floating root-level tooltip to `owner` when `reason` is non-empty,
/// or removes any existing [`Tooltip`] when `reason` is blank.
pub fn attach_tooltip(commands: &mut Commands, owner: Entity, kit: Kit, reason: &str) {
    let trimmed = reason.trim();
    if trimmed.is_empty() {
        commands.entity(owner).try_remove::<Tooltip>();
        return;
    }
    let tip = tooltip(commands, kit, trimmed);
    commands.queue(move |world: &mut World| {
        if let Ok(mut ent) = world.get_entity_mut(owner) {
            ent.insert(Tooltip(tip));
        } else if let Ok(orphan) = world.get_entity_mut(tip) {
            orphan.despawn();
        }
    });
}

/// A floating root-level tooltip box, hidden until its owner is hovered or
/// keyboard-focused while disabled. Spawning at the root keeps tooltips above
/// every dialog and free of parent `Overflow::clip()` surfaces.
pub fn tooltip(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    const WIDEST: f32 = 300.0;
    let words = commands
        .spawn((
            Text::new(text),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().ink),
            TextLayout::new(Justify::Left, LineBreak::WordBoundary),
            Node {
                // On the words too: the box's height is taken before its own
                // widest is applied, and was a line short of a sentence that
                // wrapped. 22 is what its padding and border take.
                max_width: kit.m.px(WIDEST - 22.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    tooltip_sheet(commands, kit, WIDEST, &[words])
}

/// The tooltip box with more than one line in it: `parts` under each other,
/// at most `width` wide.
pub fn tooltip_sheet(commands: &mut Commands, kit: Kit, width: f32, parts: &[Entity]) -> Entity {
    let tip = commands
        .spawn((
            super::FloatingTooltip,
            Role::Opaque,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                top: px_fixed(8.0),
                left: px_fixed(8.0),
                max_width: kit.m.px(width),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(4.0),
                padding: UiRect::axes(kit.m.px(10.0), kit.m.px(6.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(kit.look().opaque),
            BorderColor::all(kit.look().primary_edge.with_alpha(0.65)),
            crate::surfaces::popover_shadow(),
            GlobalZIndex(tokens::z::TOOLTIP),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(tip).add_children(parts);
    tip
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component)]
    struct Action;

    fn test_kit(fonts: &UiFonts) -> Kit<'_> {
        Kit {
            fonts,
            m: ShellMetrics::of(
                super::super::super::Viewport::desktop(1280.0, 800.0),
                crate::TextSize::default(),
            ),
            language: baylee_client_core::Lang::En,
        }
    }

    #[test]
    fn compact_disabled_actions_keep_their_reason_and_trailing_shortcut() {
        let mut world = World::new();
        let fonts = UiFonts::default();
        let kit = test_kit(&fonts);
        let mut commands = world.commands();
        let key = commands.spawn(Text::new("Cmd+S")).id();
        let button = button_compact_with(
            &mut commands,
            kit,
            Some('\u{f0c7}'),
            "Save",
            Weight::Primary,
            Live::No("Add a name first"),
            &[key],
            Action,
        );
        world.flush();
        assert!(world.get::<Action>(button).is_some());
        assert!(world.get::<Disabled>(button).is_some());
        let tip = world
            .get::<Tooltip>(button)
            .expect("the disabled reason stays reachable")
            .0;
        let words = world.get::<Children>(tip).unwrap()[0];
        assert_eq!(world.get::<Text>(words).unwrap().0, "Add a name first");
        let face = world.get::<Children>(button).unwrap()[0];
        assert!(world.get::<Children>(face).unwrap().contains(&key));
    }

    /// A reason longer than the box is wide takes two lines, and the box is
    /// as high as both.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    #[test]
    fn a_tooltip_holds_every_line_of_a_sentence_that_wraps() {
        use crate::TextSize;

        let (mut app, fonts) = crate::testing::layout_app();
        for step in [TextSize::Xs, TextSize::M, TextSize::Xl] {
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(super::super::super::Viewport::desktop(1280.0, 800.0), step),
                language: baylee_client_core::Lang::En,
            };
            let mut commands = app.world_mut().commands();
            let tips = [
                "One line",
                "The operator of this server does not allow that from here, and says so at length",
            ]
            .map(|text| tooltip(&mut commands, kit, text));
            let root = commands
                .spawn(Node {
                    // As the window is to a node that has no parent: it is
                    // laid out as a grid's child, where a row's came out right.
                    display: Display::Grid,
                    align_items: AlignItems::Start,
                    justify_items: JustifyItems::Start,
                    width: px_fixed(1280.0),
                    height: px_fixed(800.0),
                    ..default()
                })
                .add_children(&tips)
                .id();
            app.world_mut().flush();
            for tip in tips {
                app.world_mut().get_mut::<Node>(tip).unwrap().display = Display::Flex;
            }
            app.update();
            app.update();
            let high = |e: Entity| app.world().get::<ComputedNode>(e).unwrap().size().y;
            let [one, two] = tips.map(|tip| {
                let words = high(app.world().get::<Children>(tip).unwrap()[0]);
                let room = high(tip) - words;
                assert!(
                    words > 0.0 && room > 0.0,
                    "{step:?}: {words} in {}",
                    high(tip)
                );
                (words, room)
            });
            assert!(two.0 > one.0 * 1.5, "{step:?}: the sentence has to wrap");
            assert!((two.1 - one.1).abs() < 1.5, "{step:?}: {two:?} and {one:?}");
            app.world_mut().entity_mut(root).despawn();
        }
    }

    #[test]
    fn compact_live_buttons_align_sheen_and_feel_border_by_weight() {
        let mut world = World::new();
        let fonts = UiFonts::default();
        let kit = test_kit(&fonts);
        let weights = [
            (Weight::Primary, true),
            (Weight::Gold, true),
            (Weight::Danger, true),
            (Weight::Secondary, false),
            (Weight::Ghost, false),
        ];
        let mut spawned = Vec::new();
        {
            let mut commands = world.commands();
            for (weight, expect_sheen) in weights {
                let btn = button_compact(&mut commands, kit, None, "Act", weight, Live::Yes, ());
                spawned.push((weight, expect_sheen, btn));
            }
        }
        world.flush();
        for (weight, expect_sheen, wrapper) in spawned {
            let face = world.get::<Children>(wrapper).unwrap()[0];
            assert!(
                world.get::<crate::feel::Feel>(face).is_some(),
                "{weight:?} compact button has Feel"
            );
            assert!(
                world.get::<crate::feel::FeelBorder>(face).is_some(),
                "{weight:?} compact button has FeelBorder"
            );
            assert_eq!(
                world.get::<crate::sheen::Sheen>(face).is_some(),
                expect_sheen,
                "{weight:?} compact Sheen mismatch"
            );
        }
    }
}
