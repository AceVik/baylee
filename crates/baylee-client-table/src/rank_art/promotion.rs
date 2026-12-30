//! A non-modal announcement in its own layout root. The caller emits once
//! per changed track of a local settled match.
use super::{Params, RankArt, catalog, paint};
use crate::{
    DuelPhase, hud,
    shellkit::{surfaces, tokens},
};
use baylee_client_core::i18n::Phrase;
use bevy::{
    asset::embedded_asset, prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef,
};

/// A player's or deck's confirmed change of rank, in either direction.
#[derive(Message, Clone)]
pub struct Promotion {
    /// The rank before the result.
    pub before: RankArt,
    /// The rank after the result.
    pub after: RankArt,
    /// Localized format and track from the result receipt.
    pub label: String,
    /// Localized previous and new ranks, including division and podium.
    pub names: [String; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Division,
    League,
    Elite,
    DivisionDown,
    LeagueDown,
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
        } else if after.tier < before.tier {
            Some(Step::LeagueDown)
        } else if after.step() > before.step() {
            Some(Step::Division)
        } else if after.division > 0 && after.step() < before.step() {
            Some(Step::DivisionDown)
        } else {
            None
        }
    }
}

impl Step {
    fn title(self) -> Phrase {
        match self {
            Self::Division => Phrase::RankPromotionDivision,
            Self::League => Phrase::RankPromotionLeague,
            Self::Elite => Phrase::RankPromotionElite,
            Self::DivisionDown => Phrase::RankDemotionDivision,
            Self::LeagueDown => Phrase::RankDemotionLeague,
        }
    }

    fn descends(self) -> bool {
        matches!(self, Self::DivisionDown | Self::LeagueDown)
    }

    fn direction(self) -> f32 {
        if self.descends() { -1.0 } else { 1.0 }
    }

    fn duration(self) -> f32 {
        match self {
            Self::Division | Self::DivisionDown => 4.3,
            Self::LeagueDown | Self::League => 5.0,
            Self::Elite => 5.5,
        }
    }

    /// Scale of the event, independent of direction and enum ordering.
    fn grade(self) -> f32 {
        match self {
            Self::Division | Self::DivisionDown => 0.0,
            Self::League | Self::LeagueDown => 1.0,
            Self::Elite => 2.0,
        }
    }

    /// The earlier badge remains intact through the entrance and the first
    /// reading of the headline. A heavier league takes longer to transform.
    fn span(self, tier: u8) -> f32 {
        1.05 + self.grade() * 0.14 + f32::from(tier.min(10)) * 0.015
    }
}

const BEFORE_HOLD: f32 = 1.04;

/// One pass over both original paintings. The moving boundary is shared
/// even when a frame is skipped. No intermediate images or per-frame uploads.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Halo {
    // Grade, motion enabled, wrapped time at midpoint, signed duration.
    #[uniform(0)]
    motion: Vec4,
    #[uniform(1)]
    previous: Params,
    #[texture(2)]
    #[sampler(3)]
    old: Option<Handle<Image>>,
    #[uniform(4)]
    current: Params,
    #[texture(5)]
    #[sampler(6)]
    new: Option<Handle<Image>>,
}

impl UiMaterial for Halo {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/rank_art/corona.wesl".into()
    }
}

#[derive(Component)]
#[require(crate::quality::OnTheMove)]
struct Celebrating {
    since: f64,
    step: Step,
    halo: Handle<Halo>,
}

#[derive(Component)]
struct Card;

#[derive(Resource, Default)]
struct Pending(std::collections::VecDeque<(Promotion, Step)>);

pub(super) fn install(app: &mut App) {
    embedded_asset!(app, "corona.wesl");
    app.add_plugins(UiMaterialPlugin::<Halo>::default());
    install_systems(app);
}

fn install_systems(app: &mut App) {
    app.init_resource::<Pending>()
        .add_systems(OnExit(DuelPhase::Closed), clear)
        .add_systems(OnExit(DuelPhase::Finished), clear)
        .add_systems(
            Update,
            (receive, animate)
                .chain()
                .run_if(in_state(DuelPhase::Closed).or_else(in_state(DuelPhase::Finished))),
        );
}

fn clear(mut queue: ResMut<Pending>) {
    queue.0.clear();
}

#[allow(clippy::too_many_arguments)]
fn receive(
    mut commands: Commands,
    mut incoming: MessageReader<Promotion>,
    mut pending: ResMut<Pending>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Option<Res<hud::UiFonts>>,
    time: Res<Time>,
    phase: Res<State<DuelPhase>>,
    server: Res<AssetServer>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    quality: Option<Res<crate::quality::InUse>>,
    mut halos: ResMut<Assets<Halo>>,
    active: Query<Entity, With<Celebrating>>,
) {
    let Some(fonts) = fonts else {
        return;
    };
    // Both changes can arrive together when the receipt follows the return
    // to the lobby. Present them in order even on a slow connection.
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
    let title = step.title().text(lang);
    let still = crate::quality::ambient_still(
        prefs.as_ref().is_some_and(|p| p.all().reduce_motion),
        quality.as_deref(),
    );
    let (metal, _) = promotion.after.colours();
    let accent = if step.descends() {
        tokens::DANGER
    } else {
        Color::srgb_u8(metal[0], metal[1], metal[2])
    };
    let span = step.span(promotion.after.tier);
    let old = paint(promotion.before, &server, 1.);
    let new = paint(promotion.after, &server, 1.);
    let halo = halos.add(Halo {
        previous: old.params,
        old: old.image,
        current: new.params,
        new: new.image,
        motion: Vec4::new(
            step.grade(),
            if still { 0.0 } else { 1.0 },
            time.elapsed_secs_wrapped() + BEFORE_HOLD + 0.5 * span,
            step.direction() * span,
        ),
    });
    spawn_card(
        &mut commands,
        &fonts,
        &promotion,
        step,
        title,
        *phase.get(),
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
    phase: DuelPhase,
    since: f64,
    accent: Color,
    halo: Handle<Halo>,
) {
    let outer = commands
        .spawn((
            Celebrating {
                since,
                step,
                halo: halo.clone(),
            },
            DespawnOnExit(phase),
            GlobalZIndex(tokens::z::TOAST - 1),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                top: px(0),
                padding: UiRect::top(px(14)),
                justify_content: JustifyContent::Center,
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
                width: px(524),
                max_width: percent(95),
                padding: UiRect::new(px(6), px(18), px(6), px(6)),
                column_gap: px(8),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(tokens::OPAQUE),
            BackgroundGradient::from(LinearGradient::new(
                LinearGradient::TO_RIGHT,
                vec![
                    ColorStop::auto(accent.with_alpha(0.18)),
                    ColorStop::auto(accent.with_alpha(0.025)),
                    ColorStop::auto(Color::BLACK.with_alpha(0.28)),
                ],
            )),
            BorderColor::all(accent.with_alpha(0.66)),
            surfaces::popover_shadow(),
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        ChildOf(panel),
        Node {
            width: percent(34),
            max_width: px(128.0 + 14.0 * step.grade()),
            aspect_ratio: Some(1.0),
            flex_shrink: 0.,
            ..default()
        },
        MaterialNode(halo),
        Pickable::IGNORE,
    ));
    spawn_caption(commands, panel, fonts, title, promotion, step, accent);
}

fn spawn_caption(
    commands: &mut Commands,
    panel: Entity,
    fonts: &hud::UiFonts,
    title: &str,
    promotion: &Promotion,
    step: Step,
    accent: Color,
) {
    let words = commands
        .spawn((
            ChildOf(panel),
            Node {
                min_width: px(0),
                flex_grow: 1.0,
                flex_basis: px(0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::vertical(px(8)),
                row_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        ChildOf(words),
        Text::new(&promotion.label),
        hud::tf_bold(fonts, 13.0),
        TextColor(tokens::INK),
        Pickable::IGNORE,
    ));
    let heading = commands
        .spawn((
            ChildOf(words),
            Node {
                width: percent(100),
                column_gap: px(8),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let arrow = if step.descends() {
        hud::glyph::CHEVRON_DOWN
    } else {
        hud::glyph::CHEVRON_UP
    };
    // Lift dark metals like wood and iron to a readable tint over the glass.
    let light = accent.mix(&tokens::INK, 0.45);
    commands.spawn((
        ChildOf(heading),
        Text::new(arrow.to_string()),
        hud::icon_tf(fonts, 17.0),
        TextColor(light),
        Pickable::IGNORE,
    ));
    commands.spawn((
        ChildOf(heading),
        Node {
            // Give the title the space left by the glyph, including in the
            // initial min-content pass for scripts without word boundaries.
            min_width: px(0),
            flex_grow: 1.0,
            flex_basis: px(0),
            ..default()
        },
        Text::new(title),
        TextLayout::linebreak(bevy::text::LineBreak::WordOrCharacter),
        hud::tf_serif(fonts, 23.0, 600),
        TextColor(light),
        Pickable::IGNORE,
    ));
    commands.spawn((
        ChildOf(words),
        Node {
            height: px(1),
            ..default()
        },
        BackgroundGradient::from(LinearGradient::new(
            LinearGradient::TO_RIGHT,
            vec![
                ColorStop::auto(accent),
                ColorStop::auto(accent.with_alpha(0.0)),
            ],
        )),
        Pickable::IGNORE,
    ));
    rank_change(commands, words, fonts, promotion, light);
}

/// Keep both actual paintings and ranks on the plaque, including in still
/// mode and after the large crest has finished transforming.
fn rank_change(
    commands: &mut Commands,
    parent: Entity,
    fonts: &hud::UiFonts,
    promotion: &Promotion,
    light: Color,
) {
    let row = commands
        .spawn((
            ChildOf(parent),
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: px(6),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (idx, art) in [promotion.before, promotion.after].into_iter().enumerate() {
        if idx == 1 {
            commands.spawn((
                ChildOf(row),
                Text::new(hud::glyph::ARROW_RIGHT.to_string()),
                hud::icon_tf(fonts, 14.0),
                TextColor(light),
                Pickable::IGNORE,
            ));
        }
        commands.spawn((
            ChildOf(row),
            art,
            Node {
                width: percent(10),
                max_width: px(30),
                aspect_ratio: Some(1.0),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ));
        commands.spawn((
            ChildOf(row),
            Node {
                min_width: px(0),
                flex_grow: 1.0,
                flex_basis: px(0),
                ..default()
            },
            Text::new(&promotion.names[idx]),
            TextLayout::linebreak(bevy::text::LineBreak::WordOrCharacter),
            if idx == 0 {
                hud::tf(fonts, 15.)
            } else {
                hud::tf_bold(fonts, 16.)
            },
            TextColor(if idx == 0 { tokens::INK } else { light }),
            Pickable::IGNORE,
        ));
    }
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
            let entrance = (age / 0.32).clamp(0., 1.);
            let exit = ((panel.step.duration() - age) / 0.28).clamp(0., 1.);
            let arriving = (1.0 - entrance).powi(3);
            let departing = (1.0 - exit).powi(2);
            UiTransform {
                // Only the medal scales. Text keeps one raster size throughout.
                translation: Val2::new(Val::ZERO, percent(-145.0 * (arriving + departing))),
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
    use super::{
        BEFORE_HOLD, Celebrating, DuelPhase, Halo, Promotion, RankArt, Step, hud, install_systems,
    };
    use bevy::prelude::*;

    #[test]
    fn the_result_yields_to_the_deck_notice_even_mid_turn() {
        let mut app = App::new();
        app.add_plugins((
            bevy::app::TaskPoolPlugin::default(),
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
        ))
        .init_asset::<Image>()
        .init_state::<DuelPhase>()
        .init_resource::<Time>()
        .init_resource::<hud::UiFonts>()
        .init_resource::<Assets<Halo>>()
        .add_message::<Promotion>();
        install_systems(&mut app);
        app.update();

        let change = |deck| Promotion {
            before: RankArt::badge("gold", Some(4), deck, None).unwrap(),
            after: if deck {
                RankArt::badge("silver", Some(1), true, None).unwrap()
            } else {
                RankArt::badge("gold", Some(3), false, None).unwrap()
            },
            label: String::new(),
            names: [String::from("Old"), String::from("New")],
        };
        let mut panels = app.world_mut().query::<&Celebrating>();
        for (phase, deck, expected) in [
            (DuelPhase::Finished, false, Step::Division),
            (DuelPhase::Closed, true, Step::LeagueDown),
        ] {
            app.world_mut()
                .resource_mut::<NextState<DuelPhase>>()
                .set(phase);
            app.world_mut().write_message(change(deck));
            app.update();
            let panel = panels.single(app.world()).expect("one announcement");
            assert_eq!(panel.step, expected);
            let halo = app
                .world()
                .resource::<Assets<Halo>>()
                .get(&panel.halo)
                .unwrap();
            assert_eq!(halo.motion.w.is_sign_negative(), deck);
            assert_ne!(halo.old, halo.new);
            assert!(halo.old.is_some() && halo.new.is_some());
            assert_eq!(halo.previous.kind.w, halo.current.kind.w);
            assert_eq!(halo.previous.kind.w, u32::from(deck));
            let mut badges = app.world_mut().query::<&RankArt>();
            let event = change(deck);
            assert_eq!(badges.iter(app.world()).count(), 2);
            for art in [event.before, event.after] {
                assert!(badges.iter(app.world()).any(|&a| a == art));
            }
        }
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(6));
        app.update();
        assert_eq!(panels.iter(app.world()).count(), 0);
    }

    #[test]
    fn both_ranks_have_time_to_read_around_every_transformation() {
        for tier in 0..=10 {
            for step in [
                Step::Division,
                Step::League,
                Step::Elite,
                Step::DivisionDown,
                Step::LeagueDown,
            ] {
                let span = step.span(tier);
                assert!(span >= 1.0);
                assert!(step.duration() - BEFORE_HOLD - span > 1.7);
            }
        }
    }
}
