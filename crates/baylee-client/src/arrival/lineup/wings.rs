#[allow(clippy::wildcard_imports)]
use super::*;
use motion::Passage;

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
    let root = if plan.fit < 1. {
        let origin = plan.canvas * ((plan.fit - 1.) * 0.5);
        commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(origin.x),
                    top: px(origin.y),
                    width: px(plan.canvas.x),
                    height: px(plan.canvas.y),
                    ..default()
                },
                UiTransform::from_scale(Vec2::splat(plan.fit)),
                Pickable::IGNORE,
                ChildOf(root),
            ))
            .id()
    } else {
        root
    };
    // Team wing headers & vertical team binding rails for TwoTeams layouts.
    for hdr in &plan.team_headers {
        let wing_hdr = spawn_team_wing_header(commands, fonts, *hdr, seats, lang);
        let wing_rail = spawn_team_wing_rail(commands, *hdr);
        for part in [wing_hdr, wing_rail] {
            commands.entity(part).insert(Passage::wing(
                hdr.left + 0.5 * hdr.width,
                hdr.width,
                plan.canvas,
                hdr.top,
            ));
        }
        commands.entity(root).add_children(&[wing_hdr, wing_rail]);
    }

    // Spawn each redesigned Player Plate + Ornate Separator + Hanging Deck Sub-Plate.
    for place in &plan.placements {
        let Some(seat) = seats.get(place.seat_idx) else {
            continue;
        };
        let band = (plan.mode == LayoutMode::MixedTeams)
            .then(|| spawn_team_band(commands, fonts, seat, seats, lang, plan.scale.sep_h));
        let assembly = spawn_seat_assembly(
            commands,
            fonts,
            place.seat_idx,
            seat,
            *place,
            plan.scale,
            band,
            deck_art,
            images,
            lang,
        );
        commands.entity(assembly).insert(Passage::wing(
            place.left + 0.5 * place.width,
            place.width,
            plan.canvas,
            place.top,
        ));
        commands.entity(root).add_child(assembly);
    }

    if let Some(vs_top) = plan.vs_top_px {
        let ranked = seats.first().is_some_and(|s| s.is_ranked);
        let label = matchup(seats, plan.mode);
        let crest = spawn_center_crest(commands, fonts, &label, ranked, vs_top, plan.fit);
        commands.entity(crest).insert(Passage::CREST);
        commands.entity(root).add_child(crest);
    }
}

/// Solo players count independently even when other players share a team.
pub(super) fn matchup(seats: &[Seat], mode: LayoutMode) -> String {
    match mode {
        LayoutMode::Versus => "V S".into(),
        LayoutMode::OrbitalFfa => "F F A".into(),
        LayoutMode::MixedTeams
            if seats.len() > 4
                && seats.iter().enumerate().all(|(i, s)| {
                    s.team.is_none() || !seats[..i].iter().any(|other| other.team == s.team)
                }) =>
        {
            format!("{} × 1", seats.len())
        }
        LayoutMode::TwoTeams | LayoutMode::MixedTeams => seats
            .iter()
            .enumerate()
            .filter_map(|(i, seat)| {
                let Some(team) = seat.team else {
                    return Some("1".to_owned());
                };
                (!seats[..i].iter().any(|s| s.team == Some(team))).then(|| {
                    seats
                        .iter()
                        .filter(|s| s.team == Some(team))
                        .count()
                        .to_string()
                })
            })
            .collect::<Vec<_>>()
            .join(" v "),
    }
}

pub(super) fn team_label(team: Option<u8>, seats: &[Seat], lang: Lang) -> String {
    let Some(id) = team else {
        return Phrase::RoomSolo.text(lang).into();
    };
    seats
        .iter()
        .find(|s| s.team == team)
        .and_then(|s| s.team_name.clone())
        .unwrap_or_else(|| Phrase::ArrivalTeam.fill(lang, &[&id.to_string()]))
}

/// A band in the gap between portrait and deck survives any number of
/// alliances, including when a large team spans both wings.
fn spawn_team_band(
    commands: &mut Commands,
    fonts: &UiFonts,
    seat: &Seat,
    seats: &[Seat],
    lang: Lang,
    height: f32,
) -> Entity {
    let tint = crate::lobby::team_tint(seat.team.unwrap_or_default());
    let name = team_label(seat.team, seats, lang);
    let icon = if seat.team.is_some() {
        glyph::SHIELD
    } else {
        glyph::PERSON
    };
    let em = (height * 0.7).min(12.);
    commands
        .spawn((
            Node {
                width: percent(100),
                height: px(height),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::horizontal(px(10)),
                column_gap: px(6),
                ..default()
            },
            BackgroundColor(tint.with_alpha(0.095)),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            let rule = || {
                (
                    Node {
                        flex_grow: 1.,
                        height: px(1),
                        ..default()
                    },
                    BackgroundColor(tint.with_alpha(0.42)),
                    Pickable::IGNORE,
                )
            };
            row.spawn(rule());
            row.spawn((
                Text::new(icon.to_string()),
                icon_tf(fonts, em - 1.),
                TextColor(tint),
                Pickable::IGNORE,
            ));
            row.spawn((
                Node {
                    max_width: percent(76),
                    min_width: px(0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
                children![(
                    Text::new(&name),
                    ElideText::new(&name),
                    tf_bold(fonts, em),
                    TextColor(tint),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE
                )],
            ));
            row.spawn(rule());
        })
        .id()
}

fn spawn_team_wing_header(
    commands: &mut Commands,
    fonts: &UiFonts,
    hdr: TeamWingHeader,
    seats: &[Seat],
    lang: Lang,
) -> Entity {
    let tint = crate::lobby::team_tint(hdr.team_number);
    let label = team_label(Some(hdr.team_number), seats, lang);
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
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(1.0)),
                    max_width: percent(86),
                    min_width: px(0),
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
                    Node {
                        min_width: px(0),
                        overflow: Overflow::clip_x(),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![(
                        Text::new(&label),
                        ElideText::new(&label),
                        tf_bold(fonts, 10.5),
                        TextColor(tint),
                        TextLayout::no_wrap(),
                        Pickable::IGNORE
                    )],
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
    let tint = crate::lobby::team_tint(hdr.team_number);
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
    fit: f32,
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
                    super::super::Crest(fit),
                    Text::new(label),
                    TextFont {
                        font: fonts.serif.clone().into(),
                        font_size: super::super::CREST_SIZE.into(),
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
