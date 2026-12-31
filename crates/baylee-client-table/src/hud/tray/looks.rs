//! What gives the dialog its colour: an edge in the colours of each card, the
//! mark, the line and the picture of the pile that is shown, and the glow of
//! what is chosen.
//!
//! Colour here says which card and which pile, never what may be done: that
//! stays the candle's.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::browser::Edge;
use baylee_core::color::Color as ManaColor;
use bevy::ui::{ColorStop, InterpolationColorSpace, LinearGradient};
use std::collections::BTreeMap;

/// How wide a card's edge is.
pub(super) const EDGE: f32 = 4.0;
/// A row's own corners.
pub(super) const PLATE_R: f32 = 6.0;

/// The colour a card's edge is drawn in: its own, gold for several, silver
/// for an artifact without one, and the brown green of earth for a land.
pub(in crate::hud) const fn edge_color(edge: Edge) -> Color {
    match edge {
        Edge::One(ManaColor::White) => Color::srgb(0.929, 0.894, 0.765),
        Edge::One(ManaColor::Blue) => Color::srgb(0.329, 0.561, 0.843),
        Edge::One(ManaColor::Black) => Color::srgb(0.541, 0.482, 0.588),
        Edge::One(ManaColor::Red) => Color::srgb(0.843, 0.365, 0.282),
        Edge::One(ManaColor::Green) => Color::srgb(0.380, 0.647, 0.349),
        Edge::Many => Color::srgb(0.886, 0.722, 0.290),
        Edge::Artifact => Color::srgb(0.690, 0.737, 0.776),
        Edge::Land => Color::srgb(0.553, 0.514, 0.294),
        Edge::Plain => Color::srgb(0.510, 0.471, 0.408),
    }
}

/// The colour of a pile: its mark, the line under the head and its row in the
/// rail. Never of words, and never a ground.
pub(super) const fn accent(zone: Option<BrowseZone>) -> Color {
    match zone {
        Some(BrowseZone::Library(_) | BrowseZone::KnownTop(_)) => Color::srgb(0.722, 0.573, 0.306),
        Some(BrowseZone::Graveyard(_)) => Color::srgb(0.498, 0.592, 0.710),
        Some(BrowseZone::Exile(_)) => Color::srgb(0.647, 0.545, 0.816),
        Some(BrowseZone::Command(_)) => Color::srgb(0.890, 0.796, 0.525),
        Some(BrowseZone::Hand | BrowseZone::ShownHand(_)) => Color::srgb(0.690, 0.541, 0.416),
        Some(BrowseZone::Looking) => Color::srgb(0.902, 0.867, 0.769),
        _ => palette::DIALOG_SOFT,
    }
}

/// The picture at the head of a pile, and how far down it what it shows lies.
const fn painted(zone: Option<BrowseZone>) -> Option<(&'static str, f32)> {
    Some(match zone {
        Some(BrowseZone::Library(_) | BrowseZone::KnownTop(_)) => ("zones/head-library.webp", 0.50),
        Some(BrowseZone::Graveyard(_)) => ("zones/head-graveyard.webp", 0.50),
        Some(BrowseZone::Exile(_)) => ("zones/head-exile.webp", 0.50),
        Some(BrowseZone::Command(_)) => ("zones/head-command.webp", 0.42),
        Some(BrowseZone::Hand | BrowseZone::ShownHand(_)) => ("zones/head-hand.webp", 0.50),
        Some(BrowseZone::Looking) => ("zones/head-revealed.webp", 0.40),
        _ => return None,
    })
}

/// The pictures of the piles that were opened in this game, kept so that a
/// pile opened again has its own at once.
#[derive(Resource, Default)]
pub struct ZonePictures(BTreeMap<&'static str, Handle<Image>>);

impl ZonePictures {
    /// The picture of `zone` and where to look in it.
    pub(in crate::hud) fn of(
        &mut self,
        zone: Option<BrowseZone>,
        assets: &AssetServer,
    ) -> Option<(Handle<Image>, f32)> {
        let (path, focus) = painted(zone)?;
        let picture = self.0.entry(path).or_insert_with(|| assets.load(path));
        Some((picture.clone(), focus))
    }
}

/// How wide a picture is over how high.
const PAINTED: f32 = 2048.0 / 342.0;
/// The widest one is drawn: past that its strokes are coarse.
const WIDEST: f32 = 1360.0;

/// The picture of the pile behind the head and the row under it, `wide` by
/// `high`: whole at the right, gone at the left where the words stand, and
/// fading out downwards into the dialog.
pub(in crate::hud) fn spawn_backdrop(
    commands: &mut Commands,
    (picture, focus): (Handle<Image>, f32),
    wide: f32,
    high: f32,
) -> Entity {
    let across = wide.min(WIDEST);
    // Never less high than the band it stands in.
    let drawn = (across / PAINTED).max(high);
    let top = (high / 2.0 - focus * drawn).clamp(high - drawn, 0.0);
    let dark = |alpha: f32| palette::DIALOG.with_alpha(alpha);
    let stop = |alpha: f32, at: f32| ColorStop::new(dark(alpha), percent(at));
    let over = |gradient: LinearGradient| {
        (
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                ..default()
            },
            BackgroundGradient::from(gradient),
            Pickable::IGNORE,
        )
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                height: px(high),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::top(px(TRAY_HEAD_R)),
                ..default()
            },
            Pickable::IGNORE,
            children![
                (
                    ImageNode::new(picture),
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(0),
                        top: px(top),
                        width: px(drawn * PAINTED),
                        height: px(drawn),
                        ..default()
                    },
                    Pickable::IGNORE,
                ),
                over(blended(
                    LinearGradient::TO_RIGHT,
                    vec![
                        stop(1.0, 0.0),
                        stop(0.92, 34.0),
                        stop(0.45, 62.0),
                        stop(0.0, 84.0),
                    ]
                )),
                over(blended(
                    LinearGradient::TO_BOTTOM,
                    vec![stop(0.0, 0.0), stop(0.10, 45.0), stop(1.0, 100.0)]
                )),
            ],
        ))
        .id()
}

/// A gradient that keeps its colours clean between two stops.
pub(super) fn blended(angle: f32, stops: Vec<ColorStop>) -> LinearGradient {
    LinearGradient {
        color_space: InterpolationColorSpace::Srgba,
        ..LinearGradient::new(angle, stops)
    }
}

/// How a plate stands towards the answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Stands {
    /// Nothing is said of it.
    Plain,
    /// The answer holds it.
    Chosen,
    /// The question does not take it.
    Rest,
}

/// `own` as a light over a row's ground that is `strong` where it is whole.
///
/// Some chips round a light's strength to one of 256 steps before they lay it
/// on, and a bright colour that runs out over half a row then ends in visible
/// bars. So the colour is brought near the ground and laid on thickly: the
/// same light, in steps nobody sees.
fn light_of(own: Color, strong: f32) -> impl Fn(f32) -> Color {
    const THICK: f32 = 0.85;
    let ground = palette::DIALOG_LIT.to_linear();
    let near = ground.mix(&own.to_linear(), strong / THICK);
    move |part| Color::from(near.with_alpha(THICK * part))
}

/// How strong a row's light is where it is whole. The pale colours carry
/// further.
const fn strength(edge: Edge, stands: Stands) -> f32 {
    let whole = match edge {
        Edge::One(ManaColor::White) | Edge::Artifact => 0.09,
        _ => 0.15,
    };
    match stands {
        Stands::Plain => whole,
        Stands::Rest => whole * 0.3,
        Stands::Chosen => 0.30,
    }
}

/// How much of it is left where the words begin, and at most under them: the
/// quiet inks are read on this ([`Inks`]).
const UNDER_WORDS: f32 = 0.35;
/// And at the far end of a chosen row, which stays lit to its end.
const FAR: f32 = 0.43;

/// The light over a row's ground: its card's own colour from the left, and
/// the candle where it is chosen. It is whole beside the picture and falls
/// off before the words, which begin `words` from the left.
pub(super) fn plate_light(edge: Edge, stands: Stands, words: f32) -> BackgroundGradient {
    let strong = strength(edge, stands);
    let stops = if stands == Stands::Chosen {
        let candle = light_of(palette::CANDLE, strong);
        vec![
            ColorStop::new(candle(1.0), percent(0.0)),
            ColorStop::new(candle(UNDER_WORDS), px(words)),
            ColorStop::new(candle(UNDER_WORDS), percent(70.0)),
            ColorStop::new(candle(FAR), percent(100.0)),
        ]
    } else {
        let own = light_of(edge_color(edge), strong);
        vec![
            ColorStop::new(own(1.0), percent(0.0)),
            ColorStop::new(own(UNDER_WORDS), px(words)),
            ColorStop::new(own(0.0), percent(70.0)),
        ]
    };
    BackgroundGradient::from(blended(LinearGradient::TO_RIGHT, stops))
}

/// What a row is written in: its name, its type and what stands behind it,
/// and the first words of the card. All of it reads at 4.5 to 1 on the
/// strongest light a row has under its words, lit by the pointer too.
#[derive(Clone, Copy, Debug)]
pub(super) struct Inks {
    pub(super) loud: Color,
    pub(super) kind: Color,
    pub(super) says: Color,
}

impl Inks {
    pub(super) const fn of(stands: Stands) -> Self {
        match stands {
            Stands::Plain => Self {
                loud: palette::DIALOG_INK,
                kind: Color::srgb(0.752, 0.716, 0.640),
                says: Color::srgb(0.715, 0.677, 0.600),
            },
            Stands::Chosen => Self {
                loud: palette::DIALOG_INK,
                kind: Color::srgb(0.804, 0.768, 0.694),
                says: Color::srgb(0.785, 0.749, 0.672),
            },
            Stands::Rest => Self {
                loud: palette::LEDGE_SOFT,
                kind: palette::LEDGE_SOFT,
                says: palette::LEDGE_SOFT,
            },
        }
    }
}

/// A row's ground under its light, and the same under the pointer.
pub(super) fn plate_ground(stands: Stands) -> (Color, Color) {
    match stands {
        Stands::Chosen => (palette::DIALOG_LIT, palette::DIALOG_LINE),
        Stands::Plain => (palette::DIALOG_LIT.with_alpha(0.72), palette::DIALOG_LINE),
        Stands::Rest => (
            palette::DIALOG_LIT.with_alpha(0.30),
            palette::DIALOG_LIT.with_alpha(0.60),
        ),
    }
}

/// What lets a line run out at its right end, on the plate it stands on.
pub(super) fn runs_out(stands: Stands) -> BackgroundGradient {
    let ground = if stands == Stands::Chosen {
        // As much of the candle as the plate has there.
        let ground = palette::DIALOG_LIT.to_linear();
        let strong = strength(Edge::Plain, stands) * FAR;
        Color::from(ground.mix(&palette::CANDLE.to_linear(), strong))
    } else {
        palette::DIALOG_LIT
    };
    BackgroundGradient::from(blended(
        LinearGradient::TO_RIGHT,
        vec![
            ColorStop::new(ground.with_alpha(0.0), percent(0.0)),
            ColorStop::new(ground, percent(100.0)),
        ],
    ))
}

/// A rule in `tint` that runs out to the right.
pub(super) fn rule(tint: Color) -> BackgroundGradient {
    BackgroundGradient::from(blended(
        LinearGradient::TO_RIGHT,
        vec![
            ColorStop::new(tint.with_alpha(0.55), percent(0.0)),
            ColorStop::new(tint.with_alpha(0.0), percent(100.0)),
        ],
    ))
}

/// The line under the head, in the pile's colour.
pub(in crate::hud) fn accent_line(tint: Color) -> BackgroundGradient {
    BackgroundGradient::from(blended(
        LinearGradient::TO_RIGHT,
        vec![
            ColorStop::new(tint.with_alpha(0.95), percent(0.0)),
            ColorStop::new(tint.with_alpha(0.55), percent(50.0)),
            ColorStop::new(tint.with_alpha(0.10), percent(100.0)),
        ],
    ))
}

/// A card's colours across the right half of the head, without cropping its print.
pub(in crate::hud) fn header_light(tint: Color) -> BackgroundGradient {
    BackgroundGradient::from(blended(
        LinearGradient::TO_RIGHT,
        vec![
            ColorStop::new(tint.with_alpha(0.0), percent(50.0)),
            ColorStop::new(tint.with_alpha(0.06), percent(100.0)),
        ],
    ))
}

/// The light on the plate of a pile's mark.
pub(super) fn emblem_light(tint: Color) -> BackgroundGradient {
    BackgroundGradient::from(blended(
        LinearGradient::TO_BOTTOM,
        vec![
            ColorStop::new(tint.with_alpha(0.30), percent(0.0)),
            ColorStop::new(tint.with_alpha(0.06), percent(100.0)),
        ],
    ))
}

/// What a bar is filled with: `tint`, a little lighter towards its end.
pub(super) fn filled(tint: Color) -> BackgroundGradient {
    BackgroundGradient::from(blended(
        LinearGradient::TO_RIGHT,
        vec![
            ColorStop::new(tint.with_alpha(0.72), percent(0.0)),
            ColorStop::new(tint, percent(100.0)),
        ],
    ))
}

/// A column of the curve, lit at its head.
pub(super) fn column_light(tint: Color) -> BackgroundGradient {
    BackgroundGradient::from(blended(
        LinearGradient::TO_BOTTOM,
        vec![
            ColorStop::new(tint, percent(0.0)),
            ColorStop::new(tint.with_alpha(0.38), percent(100.0)),
        ],
    ))
}

/// The disc for cards of several colours.
pub(super) fn gold_disc() -> BackgroundGradient {
    let gold = edge_color(Edge::Many);
    BackgroundGradient::from(blended(
        LinearGradient::TO_BOTTOM_RIGHT,
        vec![
            ColorStop::new(gold.lighter(0.12), percent(0.0)),
            ColorStop::new(gold.darker(0.10), percent(100.0)),
        ],
    ))
}

/// The light in the column beside the list: from its head, and soon gone.
pub(super) fn aside_light() -> BackgroundGradient {
    BackgroundGradient::from(blended(
        LinearGradient::TO_BOTTOM,
        vec![
            ColorStop::new(palette::DIALOG_LIT, percent(0.0)),
            ColorStop::new(palette::DIALOG_LIT.with_alpha(0.0), percent(55.0)),
        ],
    ))
}

/// The light of a pile's mark on what lies round it.
pub(in crate::hud) fn halo(tint: Color, reach: f32) -> BoxShadow {
    BoxShadow::new(tint.with_alpha(0.28), px(0), px(0), px(0), px(reach))
}

/// The glow round what is chosen.
pub(super) fn glow(reach: f32) -> BoxShadow {
    BoxShadow::new(
        palette::CANDLE.with_alpha(0.38),
        px(0),
        px(0),
        px(1),
        px(reach),
    )
}

/// A card's edge down the left side of its row.
pub(super) fn spawn_edge(commands: &mut Commands, edge: Edge, stands: Stands) -> Entity {
    let own = edge_color(edge);
    let ink = if stands == Stands::Rest {
        own.with_alpha(0.35)
    } else {
        own
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                bottom: px(0),
                width: px(EDGE),
                border_radius: BorderRadius::left(px(PLATE_R - 1.0)),
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::ids::PlayerId;

    fn luminance(color: Color) -> f32 {
        color.to_linear().luminance()
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let (a, b) = (luminance(a) + 0.05, luminance(b) + 0.05);
        a.max(b) / a.min(b)
    }

    #[test]
    fn every_edge_and_accent_is_seen_on_the_dialog() {
        let me = PlayerId::new(0);
        let edges = ManaColor::ALL
            .into_iter()
            .map(Edge::One)
            .chain([Edge::Many, Edge::Artifact, Edge::Land, Edge::Plain])
            .map(edge_color);
        let piles = [
            BrowseZone::Library(me),
            BrowseZone::Graveyard(me),
            BrowseZone::Exile(me),
            BrowseZone::Command(me),
            BrowseZone::Hand,
            BrowseZone::Looking,
        ]
        .map(|zone| accent(Some(zone)));
        for color in edges.chain(piles) {
            let against = contrast(color, palette::DIALOG);
            assert!(against >= 3.0, "{color:?}: {against}");
        }
    }

    /// `over` laid on `under`, as the picture does it.
    fn laid(over: Color, under: Color) -> Color {
        let (over, under) = (over.to_linear(), under.to_linear());
        Color::from(under.mix(&over.with_alpha(1.0), over.alpha))
    }

    #[test]
    fn a_row_is_read_on_every_light_it_has() {
        let edges: Vec<Edge> = ManaColor::ALL
            .into_iter()
            .map(Edge::One)
            .chain([Edge::Many, Edge::Artifact, Edge::Land, Edge::Plain])
            .collect();
        for stands in [Stands::Plain, Stands::Chosen, Stands::Rest] {
            let inks = Inks::of(stands);
            let (rest, hot) = plate_ground(stands);
            for (edge, fill) in edges.iter().flat_map(|edge| [(*edge, rest), (*edge, hot)]) {
                let (own, most) = if stands == Stands::Chosen {
                    (palette::CANDLE, FAR)
                } else {
                    (edge_color(edge), UNDER_WORDS)
                };
                let light = light_of(own, strength(edge, stands));
                let ground = laid(light(most), laid(fill, palette::DIALOG));
                let playable = super::super::marks::PLAYABLE;
                let dot = laid(playable.with_alpha(0.8), ground);
                assert!(contrast(dot, ground) >= 3.0, "{stands:?} {edge:?}");
                for ink in [inks.loud, inks.kind, inks.says, playable] {
                    let reads = contrast(ink, ground);
                    assert!(reads >= 4.5, "{stands:?} {edge:?} {ink:?}: {reads}");
                }
            }
        }
    }

    #[test]
    fn a_picture_always_covers_its_band() {
        for (wide, high) in [(380.0, 100.0), (1020.0, 100.0), (1900.0, 100.0)] {
            for focus in [0.40, 0.42, 0.50] {
                let drawn = (f32::min(wide, WIDEST) / PAINTED).max(high);
                let top = (high / 2.0 - focus * drawn).clamp(high - drawn, 0.0);
                assert!(top <= 0.0 && top + drawn >= high - 0.01, "{wide} {focus}");
            }
        }
    }
}
