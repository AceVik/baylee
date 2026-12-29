//! What stands round the rows and is none of them: the caption over the
//! first, the fade at an edge that has more behind it, and the veil one page
//! gives way to another under.

#[allow(clippy::wildcard_imports)] // the sheet's own vocabulary
use super::*;
use bevy::ui::{BackgroundGradient, ColorStop, LinearGradient};

/// The height of the fade.
const FADE: f32 = 20.0;

/// The fade at the rows' upper edge, or at their lower one. Shown by
/// [`super::drag::move_the_rows`] where more rows stand behind that edge.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct TriggerFade {
    /// The upper edge.
    pub top: bool,
}

/// Over the rows and the pages: it is thick for a moment when one gives way
/// to the other.
#[derive(Component)]
pub struct TriggerVeil;

/// The caption over the rows. Over the first it says that this one resolves
/// first, and over any other how many stand further up.
#[derive(Component)]
pub struct TriggerEdge(Lang);

impl TriggerEdge {
    /// Says it anew where `above` rows have gone out of sight.
    pub(super) fn tell(&self, above: usize, text: &mut Mut<Text>) {
        if above == 0 {
            let says = Phrase::TriggerOrderResolvesFirst.text(self.0);
            if text.0 != says {
                says.clone_into(&mut text.0);
            }
            return;
        }
        let says = Phrase::TriggerMoreAbove.fill(self.0, &[&above.to_string()]);
        if text.0 != says {
            text.0 = says;
        }
    }
}

/// What resolves first. The rail says the rest.
pub(super) fn spawn_edge(commands: &mut Commands, drawn: &Drawn<'_>, look: Look) -> Entity {
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                padding: UiRect {
                    left: look.px(SIDE + look.rail() + GAP),
                    right: look.px(SIDE),
                    top: look.px(if look.short { 2.0 } else { 6.0 }),
                    bottom: look.px(if look.short { 0.0 } else { 2.0 }),
                },
                flex_shrink: 0.0,
                ..default()
            },
            // It speaks of the rows. Where a page stands in their place its
            // room is kept, so that nothing moves.
            if drawn.sheet.desk.page == Page::Rows {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = say(
        commands,
        drawn.pen(look),
        Phrase::TriggerOrderResolvesFirst.text(drawn.lang),
        (11.5, SOFT),
        false,
        false,
    );
    commands.entity(words).insert(TriggerEdge(drawn.lang));
    commands.entity(row).add_child(words);
    row
}

/// The fades over the list's two edges.
pub(super) fn spawn_fades(commands: &mut Commands, body: Entity, look: Look) {
    let ground = palette::DOCK_GROUND.with_alpha(1.0);
    for top in [true, false] {
        let toward = if top { std::f32::consts::PI } else { 0.0 };
        let fade = commands
            .spawn((
                TriggerFade { top },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: if top { px(0) } else { Val::Auto },
                    bottom: if top { Val::Auto } else { px(0) },
                    height: look.px(FADE),
                    ..default()
                },
                BackgroundGradient::from(LinearGradient::new(
                    toward,
                    vec![
                        ColorStop::auto(ground),
                        ColorStop::auto(ground.with_alpha(0.0)),
                    ],
                )),
                Visibility::Hidden,
                ZIndex(2),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(body).add_child(fade);
    }
}

pub(super) fn spawn_veil(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            TriggerVeil,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            ZIndex(4),
            Pickable::IGNORE,
        ))
        .id()
}
