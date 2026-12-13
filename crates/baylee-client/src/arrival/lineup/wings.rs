#[allow(clippy::wildcard_imports)]
use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_layout(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    seats: &[Seat],
    plan: &LayoutPlan,
    deck_art: &HashMap<String, Handle<Image>>,
    images: Option<&Assets<Image>>,
    lang: Lang,
) {
    // Team wing headers & vertical team binding rails for TwoTeams layouts.
    for hdr in &plan.team_headers {
        let wing_hdr = spawn_team_wing_header(commands, fonts, *hdr, lang);
        let wing_rail = spawn_team_wing_rail(commands, *hdr);
        commands.entity(root).add_children(&[wing_hdr, wing_rail]);
    }

    // Spawn each redesigned Player Plate + Ornate Separator + Hanging Deck Sub-Plate.
    for place in &plan.placements {
        let Some(seat) = seats.get(place.seat_idx) else {
            continue;
        };
        let assembly = spawn_seat_assembly(
            commands,
            fonts,
            place.seat_idx,
            seat,
            *place,
            plan.scale,
            deck_art,
            images,
            lang,
        );
        commands.entity(root).add_child(assembly);
    }

    // Floating center crest anchored cleanly below `loading.wesl`'s milestone lights:
    // `V S` for 1v1 & Two-Team matchups, `F F A` for Free-For-All orbital tables!
    if let Some(vs_top) = plan.vs_top_px {
        let ranked = seats.first().is_some_and(|s| s.is_ranked);
        let label = match plan.mode {
            LayoutMode::OrbitalFfa => "F F A",
            _ => "V S",
        };
        let crest = spawn_center_crest(commands, fonts, label, ranked, vs_top);
        commands.entity(root).add_child(crest);
    }
}

fn spawn_team_wing_header(
    commands: &mut Commands,
    fonts: &UiFonts,
    hdr: TeamWingHeader,
    lang: Lang,
) -> Entity {
    let tint = if hdr.ally { TEAM_ALLY } else { TEAM_FOE };
    let label = Phrase::ArrivalTeam
        .fill(lang, &[&hdr.team_number.to_string()])
        .to_uppercase();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(hdr.left),
                top: Val::Px(hdr.top),
                width: Val::Px(hdr.width),
                height: Val::Px(20.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(1.0),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.38)),
                Pickable::IGNORE,
            ));
            row.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(2.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(999.0)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(5.0),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.12)),
                BorderColor::all(tint.with_alpha(0.55)),
                Pickable::IGNORE,
            ))
            .with_children(|pill| {
                pill.spawn((
                    Text::new(glyph::SHIELD.to_string()),
                    icon_tf(fonts, 9.5),
                    TextColor(tint),
                    Pickable::IGNORE,
                ));
                pill.spawn((
                    Text::new(label),
                    tf_bold(fonts, 10.5),
                    TextColor(tint),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(1.0),
                    ..default()
                },
                BackgroundColor(tint.with_alpha(0.38)),
                Pickable::IGNORE,
            ));
        })
        .id()
}

fn spawn_team_wing_rail(commands: &mut Commands, hdr: TeamWingHeader) -> Entity {
    let tint = if hdr.ally { TEAM_ALLY } else { TEAM_FOE };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(hdr.rail_left),
                top: Val::Px(hdr.rail_top + 6.0),
                width: Val::Px(2.5),
                height: Val::Px((hdr.rail_height - 12.0).max(8.0)),
                border_radius: BorderRadius::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(tint.with_alpha(0.52)),
            Pickable::IGNORE,
        ))
        .id()
}

fn spawn_center_crest(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    ranked: bool,
    vs_top_px: f32,
) -> Entity {
    let accent = if ranked {
        GOLD_ACCENT
    } else {
        Color::srgb(0.78, 0.75, 0.68)
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(vs_top_px),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|mid| {
            mid.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(15.0), Val::Px(4.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(999.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.04, 0.07, 0.84)),
                BorderColor::all(accent.with_alpha(0.58)),
                Pickable::IGNORE,
            ))
            .with_children(|pill| {
                pill.spawn((
                    Text::new(label),
                    TextFont {
                        font: fonts.serif.clone().into(),
                        font_size: 13.5.into(),
                        ..default()
                    },
                    TextColor(accent),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
            });
        })
        .id()
}
