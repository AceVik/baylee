//! Quiet primary surfaces share one shader; action icons use bundled Font Awesome.
use super::decks::DecksPress;
use super::play::PlayPress;
use super::replays::ReplaysPress;
use super::{BuildPress, FrontPress, HubPress, LibraryPress, Press, SettingsPress, SharedPress};
use crate::ambience::{AmbienceMaterial, AmbienceParams, ClickPulse, Feel, FeelBorder, FeelShadow};
use crate::hud::{UiFonts, glyph, icon_tf, palette};
use crate::shellkit::controls::{Weight, button_surface_gradient};
use crate::shellkit::sheen::Sheen;
use crate::shellkit::tokens;
use bevy::prelude::*;
use bevy::ui::px;

#[derive(Component)]
pub(super) struct Primary;
#[derive(Component)]
pub(super) struct Styled;

pub(crate) fn primary(commands: &mut Commands, id: Entity) {
    let fill = tokens::PRIMARY;
    let rim = Color::srgba(0.48, 0.72, 0.86, 0.90);
    commands.entity(id).insert((
        Primary,
        BackgroundColor(fill),
        button_surface_gradient(Weight::Primary, false),
        BorderColor::all(rim),
        Feel {
            lift: 0.0,
            ..Feel::rising_to(fill, Color::srgb(0.20, 0.34, 0.46))
        },
        FeelBorder {
            rest: rim,
            hot: Color::srgba(0.70, 0.92, 1.0, 1.0),
            press: tokens::PRIMARY_EDGE,
        },
        FeelShadow,
        ClickPulse::primary(),
        Sheen,
    ));
}

pub(crate) fn icon(commands: &mut Commands, fonts: &UiFonts, id: Entity, press: Press, size: f32) {
    // Only Font Awesome glyphs here; no new Mana/Wizards symbols are introduced.
    let glyph = match press {
        Press::Library(LibraryPress::BrowseHistory) => glyph::HISTORY,
        Press::Build(BuildPress::SaveDeck) => '\u{f0c7}',
        Press::Build(BuildPress::ClearDeck) => glyph::TRASH,
        Press::Build(BuildPress::OpenImport) | Press::Decks(DecksPress::Import) => glyph::DOWNLOAD,
        Press::Build(BuildPress::ChooseCommander(_)) => glyph::CROWN,
        Press::Front(FrontPress::LeaveGateway) => '\u{f053}',
        Press::Front(FrontPress::AddGateway)
        | Press::Play(PlayPress::CreateTable)
        | Press::Decks(DecksPress::NewDeck | DecksPress::Add(_)) => glyph::PLUS,
        Press::Front(FrontPress::RefreshGateways) | Press::Hub(HubPress::Refresh) => glyph::REFRESH,
        Press::Play(
            PlayPress::Join(_) | PlayPress::PlayAgain(_) | PlayPress::PlayHouse | PlayPress::Return,
        )
        | Press::Replays(ReplaysPress::Watch(_)) => glyph::PLAY,
        Press::Play(PlayPress::Watch(_)) | Press::Decks(DecksPress::Preview(_)) => glyph::EYE,
        Press::Settings(SettingsPress::OpenSettings) => '\u{f1de}',
        Press::Shared(SharedPress::ToggleMusic) => '\u{f001}',
        _ => return,
    };
    let icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            icon_tf(fonts, size),
            TextColor(palette::DOCK_INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(id).insert_children(0, &[icon]);
}

pub(super) fn materialize(
    mut commands: Commands,
    nodes: Query<Entity, (With<Primary>, Without<Styled>)>,
    mut cached: Local<Option<Handle<AmbienceMaterial>>>,
    materials: Option<ResMut<Assets<AmbienceMaterial>>>,
    prefs: Res<crate::prefs::Prefs>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    if nodes.is_empty() && !prefs.is_changed() {
        return;
    }
    let handle = cached.get_or_insert_with(|| {
        materials.add(AmbienceMaterial {
            params: AmbienceParams {
                low: Color::srgb(0.14, 0.24, 0.33).to_linear().to_vec4(),
                high: Color::srgb(0.4, 0.54, 0.62).to_linear().to_vec4(),
                energy: 1.0,
                seed: 0.0,
                aspect: 3.0,
                pad: 1.0,
            },
        })
    });
    if let Some(mut material) = materials.get_mut(&*handle) {
        material.params.energy = if prefs.all().reduce_motion { 0.0 } else { 1.0 };
    }
    for id in &nodes {
        let surface = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(1),
                    right: px(1),
                    top: px(1),
                    bottom: px(1),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                MaterialNode(handle.clone()),
                Pickable::IGNORE,
            ))
            .id();
        commands
            .entity(id)
            .insert(Styled)
            .insert_children(0, &[surface]);
    }
}
