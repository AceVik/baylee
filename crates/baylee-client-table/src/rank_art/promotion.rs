//! A non-modal reward in its own layout root. The caller emits once for a local settled match.
use super::{RankArt, catalog, linear};
use crate::{DuelPhase, hud, shellkit::tokens};
use baylee_client_core::i18n::Phrase;
use bevy::{
    asset::embedded_asset, prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef,
};

/// Announces that a player's rank art changed, so the promotion panel is shown.
#[derive(Message, Clone)]
pub struct Promotion {
    /// The rank before the result.
    pub before: RankArt,
    /// The rank after the result.
    pub after: RankArt,
    /// Localized format and earned rank from the result receipt.
    pub label: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Division,
    League,
    Elite,
}

impl Promotion {
    pub(super) fn step(&self) -> Option<Step> {
        let (before, after) = (self.before, self.after);
        if before.surface != after.surface || after.tier == catalog::UNRANKED {
            return None;
        }
        let league = before.tier == catalog::UNRANKED || after.tier > before.tier;
        let podium = after.tier == before.tier
            && after.podium > 0
            && (before.podium == 0 || after.podium < before.podium);
        if podium || (league && after.tier >= 8) {
            Some(Step::Elite)
        } else if league {
            Some(Step::League)
        } else if before.tier == after.tier && after.step() > before.step() {
            Some(Step::Division)
        } else {
            None
        }
    }
}

impl Step {
    fn duration(self) -> f32 {
        match self {
            Self::Division => 3.2,
            Self::League => 4.5,
            Self::Elite => 5.5,
        }
    }

    fn size(self) -> f32 {
        match self {
            Self::Division => 64.0,
            Self::League => 96.0,
            Self::Elite => 116.0,
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Halo {
    #[uniform(0)]
    tint: Vec4,
    #[uniform(1)]
    motion: Vec4,
}

impl UiMaterial for Halo {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/rank_art/corona.wesl".into()
    }
}

#[derive(Component)]
struct Celebrating {
    since: f64,
    step: Step,
    halo: Handle<Halo>,
}

#[derive(Component)]
struct Card;

/// The two faces share one disc. Only one can be visible, even at low frame
/// rates or if the player switches to reduced motion during the reveal.
#[derive(Component)]
struct Emblem {
    since: f64,
    step: Step,
    tier: u8,
    previous: bool,
}

impl Emblem {
    fn pose(&self, age: f32, still: bool) -> Option<UiTransform> {
        let (start, duration, weight) = match self.step {
            Step::Division => (0.25, 0.44, 0.045),
            Step::League => (0.34, 0.70, 0.105),
            Step::Elite => (0.44, 0.86, 0.16),
        };
        let grade = f32::from(self.tier.min(10)) / 10.0;
        let t = if still {
            1.0
        } else {
            ((age - start) / (duration + grade * 0.2)).clamp(0.0, 1.0)
        };
        if self.previous != (t < 0.5) {
            return None;
        }
        if t <= 0.0 || t >= 1.0 {
            return Some(UiTransform::default());
        }
        // A struck medal rolls edge-on, then lands with a slight overshoot.
        // Higher leagues carry more weight. The final pose is exactly upright.
        let phase = (2.0 * t - 1.0).abs();
        let opening = 1.0 - (1.0 - phase).powi(3);
        let bounce = (phase * std::f32::consts::PI).sin();
        let impact = weight * (0.75 + grade * 0.6);
        let size = if self.previous {
            1.0 - impact * bounce
        } else {
            1.0 + impact * bounce
        };
        Some(UiTransform {
            scale: Vec2::new(opening.max(0.01) * size, size),
            rotation: Rot2::radians((t - 0.5) * impact * 2.0 * bounce),
            translation: Val2::new(Val::ZERO, percent(-35.0 * impact * bounce)),
        })
    }
}

fn reveal(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    quality: Option<Res<crate::quality::InUse>>,
    mut emblems: Query<(&Emblem, &mut UiTransform, &mut Visibility)>,
) {
    let still = crate::quality::ambient_still(
        prefs.as_ref().is_some_and(|p| p.all().reduce_motion),
        quality.as_deref(),
    );
    for (emblem, mut transform, mut shown) in &mut emblems {
        let age = (time.elapsed_secs_f64() - emblem.since) as f32;
        if let Some(pose) = emblem.pose(age, still) {
            shown.set_if_neq(Visibility::Inherited);
            transform.set_if_neq(pose);
        } else {
            shown.set_if_neq(Visibility::Hidden);
        }
    }
}

#[derive(Resource, Default)]
struct Pending(std::collections::VecDeque<(Promotion, Step)>);

pub(super) fn install(app: &mut App) {
    embedded_asset!(app, "corona.wesl");
    app.add_plugins(UiMaterialPlugin::<Halo>::default())
        .init_resource::<Pending>()
        .add_systems(OnExit(DuelPhase::Closed), |mut queue: ResMut<Pending>| {
            queue.0.clear();
        })
        .add_systems(
            Update,
            (receive, reveal, animate)
                .chain()
                .run_if(in_state(DuelPhase::Closed)),
        );
}

#[allow(clippy::too_many_arguments)]
fn receive(
    mut commands: Commands,
    mut incoming: MessageReader<Promotion>,
    mut pending: ResMut<Pending>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Option<Res<hud::UiFonts>>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    quality: Option<Res<crate::quality::InUse>>,
    mut halos: ResMut<Assets<Halo>>,
    active: Query<Entity, With<Celebrating>>,
) {
    let Some(fonts) = fonts else {
        return;
    };
    // A match can promote both the player and their deck. Present the two in sequence.
    for promotion in incoming.read() {
        if let Some(step) = promotion.step()
            && pending.0.len() < 6
        {
            pending.0.push_back((promotion.clone(), step));
        }
    }
    if !active.is_empty() || pending.0.is_empty() {
        return;
    }
    let Some((promotion, step)) = pending.0.pop_front() else {
        return;
    };

    // The interface's language, which the lobby's follows.
    let lang = settings.map_or(baylee_client_core::i18n::Lang::En, |s| {
        baylee_client_core::i18n::Lang::of(&s.lang)
    });
    let title = match step {
        Step::Division => Phrase::RankPromotionDivision,
        Step::League => Phrase::RankPromotionLeague,
        Step::Elite => Phrase::RankPromotionElite,
    }
    .text(lang);
    let still = crate::quality::ambient_still(
        prefs.as_ref().is_some_and(|p| p.all().reduce_motion),
        quality.as_deref(),
    );
    let art = promotion.after;
    let style = catalog::STYLES[usize::from(art.tier)];
    let accent = Color::srgb_u8(style.metal[0], style.metal[1], style.metal[2]);
    let halo = halos.add(Halo {
        tint: linear(style.gem),
        motion: Vec4::new(f32::from(step as u8), if still { 0.0 } else { 1.0 }, 0., 0.),
    });
    spawn_card(
        &mut commands,
        &fonts,
        &promotion,
        step,
        title,
        time.elapsed_secs_f64(),
        accent,
        halo,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_card(
    commands: &mut Commands,
    fonts: &hud::UiFonts,
    promotion: &Promotion,
    step: Step,
    title: &str,
    since: f64,
    accent: Color,
    halo: Handle<Halo>,
) {
    let art = promotion.after;
    let size = step.size();
    let outer = commands
        .spawn((
            Celebrating {
                since,
                step,
                halo: halo.clone(),
            },
            DespawnOnExit(DuelPhase::Closed),
            GlobalZIndex(tokens::z::TOAST - 1),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                top: percent(12),
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let panel = commands
        .spawn((
            Card,
            ChildOf(outer),
            Node {
                width: Val::Px(332.0),
                max_width: percent(92),
                padding: UiRect::all(Val::Px(12.0)),
                column_gap: Val::Px(10.0),
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(tokens::OPAQUE.with_alpha(0.98)),
            BorderColor::all(accent.with_alpha(0.72)),
            Pickable::IGNORE,
        ))
        .id();
    let disc = commands
        .spawn((
            ChildOf(panel),
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.,
                ..default()
            },
            MaterialNode(halo),
            Pickable::IGNORE,
        ))
        .id();
    for (previous, face) in [(true, promotion.before), (false, art)] {
        commands.spawn((
            ChildOf(disc),
            Emblem {
                since,
                step,
                tier: art.tier,
                previous,
            },
            face,
            Node {
                position_type: PositionType::Absolute,
                left: percent(10),
                top: percent(10),
                width: percent(80),
                height: percent(80),
                ..default()
            },
            Pickable::IGNORE,
        ));
    }
    spawn_caption(commands, panel, fonts, title, &promotion.label, accent);
}

fn spawn_caption(
    commands: &mut Commands,
    panel: Entity,
    fonts: &hud::UiFonts,
    title: &str,
    label: &str,
    accent: Color,
) {
    let words = commands
        .spawn((
            ChildOf(panel),
            Node {
                min_width: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        ChildOf(words),
        Text::new(title),
        hud::tf(fonts, 15.0),
        TextColor(accent),
        Pickable::IGNORE,
    ));
    commands.spawn((
        ChildOf(words),
        Text::new(label),
        hud::tf_serif(fonts, 22.0, 600),
        TextColor(tokens::INK),
        Pickable::IGNORE,
    ));
}

fn animate(
    mut commands: Commands,
    time: Res<Time>,
    panels: Query<(Entity, &Celebrating, &Children)>,
    mut cards: Query<&mut UiTransform, With<Card>>,
    mut halos: ResMut<Assets<Halo>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    quality: Option<Res<crate::quality::InUse>>,
) {
    let still = crate::quality::ambient_still(
        prefs.as_ref().is_some_and(|p| p.all().reduce_motion),
        quality.as_deref(),
    );
    for (entity, panel, children) in &panels {
        let motion = if still { 0.0 } else { 1.0 };
        if halos
            .get(&panel.halo)
            .is_some_and(|h| (h.motion.y - motion).abs() > f32::EPSILON)
            && let Some(mut halo) = halos.get_mut(&panel.halo)
        {
            halo.motion.y = motion;
        }
        let age = (time.elapsed_secs_f64() - panel.since) as f32;
        if age >= panel.step.duration() {
            commands.entity(entity).despawn();
            continue;
        }
        let pose = if still {
            UiTransform::default()
        } else {
            let entrance = (age / 0.48).clamp(0., 1.);
            let exit = ((panel.step.duration() - age) / 0.32).clamp(0., 1.);
            let scale = match panel.step {
                Step::Division => 0.055,
                Step::League => 0.105,
                Step::Elite => 0.145,
            };
            let arriving = (1.0 - entrance).powi(3);
            let departing = (1.0 - exit).powi(2);
            UiTransform {
                scale: Vec2::splat(1.0 - scale * arriving - 0.045 * departing),
                // Move through the card's own clip. Text and neighbouring controls keep
                // their layout throughout, including the last frame of the announcement.
                translation: Val2::new(Val::ZERO, percent(105.0 * (arriving - departing))),
                ..default()
            }
        };
        if let Some(&child) = children.first()
            && let Ok(mut transform) = cards.get_mut(child)
        {
            transform.set_if_neq(pose);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Emblem, Step, UiTransform};

    #[test]
    fn each_tier_shows_exactly_one_face_and_ends_upright() {
        for tier in 0..=10 {
            for step in [Step::Division, Step::League, Step::Elite] {
                let new = Emblem {
                    since: 0.,
                    step,
                    tier,
                    previous: false,
                };
                let old = Emblem {
                    previous: true,
                    ..new
                };
                assert!(old.pose(0., false).is_some());
                assert!(old.pose(0., true).is_none());
                assert_eq!(new.pose(0., true), Some(UiTransform::default()));
                for n in 0u8..100 {
                    let t = f32::from(n) * 0.02;
                    assert_ne!(old.pose(t, false).is_some(), new.pose(t, false).is_some());
                }
                assert_eq!(new.pose(2., false), Some(UiTransform::default()));
            }
        }
    }
}
