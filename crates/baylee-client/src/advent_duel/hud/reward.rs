//! A prize is shown at its native aspect, independent of the collection view.
use crate::{
    hud::{motion, palette, tf, tf_bold},
    lobby::advent::Book,
    shellkit::{controls::Kit, px_fixed, tokens},
};
use baylee_account::advent::{Kind, Reward};
use baylee_client_core::{Lang, Phrase};
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Reveal(f32);

pub(super) fn reveal(
    time: Option<Res<Time>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut subjects: Query<(&mut Reveal, &mut UiTransform)>,
) {
    for (mut progress, mut transform) in &mut subjects {
        if progress.0 >= 1. {
            continue;
        }
        let still = prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
        progress.0 = motion::step(
            progress.0,
            0.42,
            time.as_ref().map_or(1., |t| t.delta_secs()),
            still,
        );
        transform.scale = Vec2::splat(motion::opening(progress.0));
        transform.translation.y = px_fixed(14. * (1. - progress.0).powi(2));
    }
}

fn fit(bounds: Vec2, aspect: f32) -> Vec2 {
    let available = (bounds.y - if bounds.y < 524. { 255. } else { 320. }).clamp(64., 310.);
    let height = available.min((bounds.x - 96.).max(1.) / aspect);
    Vec2::new(height * aspect, height)
}

pub(super) fn show(
    commands: &mut Commands,
    sheet: Entity,
    kit: Kit,
    item: &Reward,
    book: Option<&Book>,
    bounds: Vec2,
) {
    let lang = kit.lang();
    let kind = match item.kind {
        Kind::Sleeve => Phrase::DeckAppearanceSleeve,
        Kind::Playmat => Phrase::DeckAppearanceMat,
    };
    let title = if lang == Lang::De {
        &item.title.de
    } else {
        &item.title.en
    };
    let size = fit(
        bounds,
        f32::from(item.asset.width.max(1)) / f32::from(item.asset.height.max(1)),
    );
    commands.spawn((
        Text::new(format!(
            "{}  ·  {}",
            Phrase::AdventRewardUnlocked
                .text(lang)
                .trim_end_matches('!'),
            kind.text(lang)
        )),
        tf(kit.fonts, kit.m.text.round()),
        TextColor(tokens::GOLD),
        TextLayout::justify(Justify::Center),
        Pickable::IGNORE,
        ChildOf(sheet),
    ));
    if let Some(image) = book.and_then(|b| b.image(item.id)) {
        let frame = commands
            .spawn((
                Node {
                    padding: UiRect::all(px_fixed(4.)),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(px_fixed(8.)),
                    flex_shrink: 0.,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.018, 0.036, 0.051)),
                BorderColor::all(tokens::GOLD.with_alpha(0.75)),
                palette::elevation_sheet(),
                Reveal(0.),
                Pickable::IGNORE,
                ChildOf(sheet),
            ))
            .id();
        commands.spawn((
            Node {
                width: px_fixed(size.x),
                height: px_fixed(size.y),
                ..default()
            },
            crate::event_cosmetics::CosmeticPreview::new(image.clone(), item.kind, item.asset.tier),
            Pickable::IGNORE,
            ChildOf(frame),
        ));
    } else {
        let message = if book.and_then(|b| b.image_error(item.id)).is_some() {
            Phrase::AdventImageFailed
        } else {
            Phrase::AdventImageLoading
        };
        commands.spawn((
            Text::new(message.text(lang)),
            tf(kit.fonts, kit.m.text.round()),
            TextColor(tokens::MUTED),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
            ChildOf(sheet),
        ));
    }
    commands.spawn((
        Text::new(title.clone()),
        tf_bold(kit.fonts, (kit.m.text * 1.25).round()),
        TextColor(tokens::INK),
        TextLayout::justify(Justify::Center),
        Pickable::IGNORE,
        ChildOf(sheet),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_prizes_fit_without_stretching_or_covering_the_actions() {
        for bounds in [
            Vec2::new(680., 864.),
            Vec2::new(680., 504.),
            Vec2::new(320., 460.),
        ] {
            for ratio in [0.714, 2.5] {
                let size = fit(bounds, ratio);
                assert!(size.x <= bounds.x - 95. && size.y <= bounds.y - 254.);
                assert!((size.x / size.y - ratio).abs() < 0.001);
            }
        }
    }
}
