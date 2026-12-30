//! Only the button participates in picking. The two labels are a readout of
//! the upper faces, with the same glyphs and inks as the moving meshes.
use super::{Drawings, Face, Preview};
use crate::{
    DuelPhase,
    hud::{self, UiFonts, tf_bold},
    settings::ClientSettings,
    ui_button::UiButton,
};
use baylee_client_core::Lang;
use baylee_dice::look;
use bevy::{
    picking::hover::PickingInteraction,
    prelude::*,
    text::{FontSize, FontSource},
};

const IVORY: Color = shown(look::IVORY);
const ONYX: Color = shown(look::ONYX);

const fn shown([r, g, b]: [u8; 3]) -> Color {
    Color::srgb_u8(r, g, b)
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct Throw;

#[derive(Component, PartialEq, Eq)]
pub(super) struct Ribbon {
    moving: bool,
    result: Option<[Face; 2]>,
    german: bool,
}

fn glyph(face: Face) -> char {
    char::from_u32(0xe900 + face as u32).expect("eight private use glyphs")
}

fn name(face: Face, german: bool) -> &'static str {
    let labels = match face {
        Face::Scry => ["Scry 3", "Hellsicht 3"],
        Face::Beast => ["Beast", "Bestie"],
        Face::Warrior => ["Warrior", "Krieger"],
        Face::Eye => ["Eye", "Auge"],
        Face::Life => ["Life +1", "Leben +1"],
        Face::Cage => ["Prison", "Gefängnis"],
        Face::Bolt => ["Lightning", "Blitz"],
        Face::Grave => ["Grave", "Grab"],
    };
    labels[usize::from(german)]
}

fn chip(
    face: Face,
    german: bool,
    fonts: &UiFonts,
    drawings: &Drawings,
    body: Color,
    ink: Color,
) -> impl Bundle {
    (
        Node {
            width: px(176),
            height: px(48),
            column_gap: px(10),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(24)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(body),
        BorderColor::all(IVORY.with_alpha(0.48)),
        hud::soft_shadow(),
        Pickable::IGNORE,
        children![
            (
                Text::new(glyph(face).to_string()),
                TextFont {
                    font: FontSource::Handle(drawings.0.clone()),
                    font_size: FontSize::Px(31.),
                    ..default()
                },
                TextColor(ink),
                Pickable::IGNORE
            ),
            (
                Text::new(name(face, german)),
                tf_bold(fonts, 14.),
                TextColor(ink),
                Pickable::IGNORE
            ),
        ],
    )
}

const GOLD: Color = Color::srgb_u8(234, 194, 128);

pub(super) fn sync(
    mut commands: Commands,
    state: Res<Preview>,
    drawings: Res<Drawings>,
    fonts: Res<UiFonts>,
    settings: Res<ClientSettings>,
    rows: Query<(Entity, &Ribbon)>,
    mut buttons: Query<(Option<&PickingInteraction>, &mut BackgroundColor), With<Throw>>,
) {
    let moving = state.roll.as_ref().is_some_and(|r| r.flight.rolling());
    let result = state.roll.as_ref().filter(|_| !moving).map(|r| r.faces);
    let german = Lang::of(&settings.lang) == Lang::De;
    let desired = Ribbon {
        moving,
        result,
        german,
    };
    for (entity, row) in &rows {
        if *row == desired {
            for (interaction, mut background) in &mut buttons {
                background.set_if_neq(BackgroundColor(match interaction {
                    Some(PickingInteraction::Pressed) => Color::srgb_u8(101, 69, 36),
                    Some(PickingInteraction::Hovered) => Color::srgb_u8(57, 53, 52),
                    _ => ONYX,
                }));
            }
            return;
        }
        commands.entity(entity).despawn();
    }
    let label = match (moving, german) {
        (false, false) => "Roll dice",
        (true, false) => "Rolling…",
        (false, true) => "Würfeln",
        (true, true) => "Würfelt…",
    };
    commands
        .spawn((
            desired,
            Node {
                position_type: PositionType::Absolute,
                top: percent(4),
                left: px(0),
                width: percent(100),
                column_gap: px(12),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            DespawnOnExit(DuelPhase::Playing),
            GlobalZIndex(1),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            if let Some([left, _]) = result {
                row.spawn(chip(left, german, &fonts, &drawings, IVORY, ONYX));
            }
            let mut action = row.spawn((
                Node {
                    width: px(148),
                    height: px(48),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(24)),
                    ..default()
                },
                BorderColor::all(GOLD.with_alpha(if moving { 0.38 } else { 0.88 })),
                BackgroundColor(ONYX),
                hud::soft_shadow(),
                children![(
                    Text::new(label),
                    tf_bold(&fonts, 15.),
                    TextColor(GOLD),
                    Pickable::IGNORE
                )],
            ));
            if moving {
                action.insert(Pickable::IGNORE);
            } else {
                action.insert((UiButton, Throw));
            }
            if let Some([_, right]) = result {
                row.spawn(chip(right, german, &fonts, &drawings, ONYX, IVORY));
            }
        });
}
