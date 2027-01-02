//! The table, hand and stack as seen by a local UI driver.

use super::hits::Quad;
use super::{Believed, Duel, Vec2, Visibility, quoted};
use crate::shellmat::{ShellKind, Ward};
use crate::shellui::{PreviewShell, ShellUiMaterial};
use bevy::{ecs::system::SystemParam, math::Rect, prelude::*};
use serde_json::Value;

/// The protection borders as they are drawn, round the cards on the table and
/// round the hover preview.
#[derive(SystemParam)]
pub(super) struct Borders<'w, 's> {
    scene: Option<Res<'w, crate::table::SceneIndex>>,
    preview: Query<'w, 's, &'static MaterialNode<ShellUiMaterial>, With<PreviewShell>>,
    looks: Option<Res<'w, Assets<ShellUiMaterial>>>,
}

impl Borders<'_, '_> {
    fn said(ward: Ward, standing: bool) -> Value {
        let (layers, colours) = ward.named();
        serde_json::json!({"layers": layers, "colours": colours, "standing": standing})
    }

    fn round(&self, object: baylee_core::ids::ObjectId) -> Value {
        self.scene
            .as_deref()
            .and_then(|scene| scene.border_round(object))
            .map_or(Value::Null, |(ward, standing)| Self::said(ward, standing))
    }

    /// The preview's border, null while nothing is held up or it wears none.
    pub(super) fn on_the_preview(&self) -> Value {
        self.looks
            .as_deref()
            .and_then(|looks| {
                self.preview.iter().find_map(|node| {
                    let params = looks.get(&node.0)?.params;
                    (params.kind == ShellKind::Border as u32).then_some(Ward(params.ward))
                })
            })
            .map_or(Value::Null, |ward| Self::said(ward, true))
    }
}

/// Where every drawn card is on screen, and which card it is.
///
/// This is the endpoint's answer to the thing that has cost this harness the
/// most time by a distance: **finding a card to click**. The advice was to
/// read the object out of the view, the lane out of the board and the pixels
/// out of a screenshot — three lookups, the last of them by eye on a
/// downscaled image, and every one of them repeated after the lane repacked.
/// `at_x`/`at_y` are logical pixels and go straight into `/pointer`.
///
/// **Every part of the question**, because a caller that can find a permanent
/// but not a card in hand still cannot play a game, and one that can find
/// both but not a spell on the stack cannot answer a counterspell: `zone` is
/// `table` for the 3D scene, `hand` for the row and `stack` for the panel,
/// and all three answer in the same logical pixels, so a caller need not know
/// which kind of thing it is clicking.
///
/// Two things it is careful about. A table card's rect is measured from the
/// **live** `Transform`, so a card mid-glide reports where it is rather than
/// where it is going. And the box is the card's own four corners put through
/// that transform, so a tapped card reports the wider, shorter box it
/// actually covers rather than an upright one around its middle. For cards
/// covered by another card, report a point on the visible part. Don't tell a
/// driver to click a completely hidden card.
pub(super) fn cards_json(believed: &Believed, duel: &Duel, window: Vec2) -> String {
    let Some(rig) = believed.rig.as_deref().and_then(|shown| shown.rig()) else {
        return "null".to_string();
    };
    if window.x <= 0.0 || window.y <= 0.0 {
        return "null".to_string();
    }
    let lens = crate::table::Lens::new(rig, window);
    let eye = rig.eye().translation;
    let mut quads = Vec::new();
    let mut visuals = Vec::new();
    for (visual, at, seen) in &believed.cards {
        if *seen != Visibility::Hidden
            && let Some(quad) = Quad::new(&lens, eye, *at)
        {
            quads.push(quad);
            visuals.push(visual);
        }
    }
    let ui = believed.ui();
    let panels: Vec<_> = believed
        .stack
        .iter()
        .chain(believed.hand.iter())
        .filter(|(_, node, _)| !node.is_empty())
        .map(|(_, node, place)| {
            let scale = node.inverse_scale_factor * ui;
            Rect::from_center_size(place.translation * scale, node.size() * scale)
        })
        .collect();
    let on_the_table = quads.iter().zip(visuals).filter_map(|(quad, visual)| {
        let mid = quad.aim(&lens, &quads, &panels)?;
        Some(card_row(
            duel,
            "table",
            visual.object,
            visual.count,
            mid,
            quad.size,
            &believed.borders.round(visual.object),
        ))
    });
    // The hand is `bevy_ui` and needs no projection at all: the layout has
    // already put the node somewhere, in *physical* pixels, and
    // `inverse_scale_factor` is the way back to the logical ones `/pointer`
    // speaks. Reading the computed node rather than recomputing the row's
    // arithmetic is also what carries the scroll offset and whatever `touch`
    // has the card doing under the finger.
    let in_the_hand = believed.hand.iter().map(|(visual, computed, place)| {
        let scale = computed.inverse_scale_factor * believed.ui();
        card_row(
            duel,
            "hand",
            visual.object,
            1,
            place.translation * scale,
            computed.size() * scale,
            &Value::Null,
        )
    });
    // The stack reads exactly like the hand — a `bevy_ui` node whose computed
    // box is already in physical pixels — and reports the *row*, not the
    // picture on it, because the row is what answers a click now.
    let on_the_stack = believed.stack.iter().map(|(visual, computed, place)| {
        let scale = computed.inverse_scale_factor * believed.ui();
        card_row(
            duel,
            "stack",
            visual.object,
            1,
            place.translation * scale,
            computed.size() * scale,
            &Value::Null,
        )
    });
    // By zone and then by object, so two runs of the same board answer in the
    // same order and a diff between them is about the table rather than about
    // the ECS.
    let mut rows: Vec<(&str, u32, String)> = on_the_table
        .chain(in_the_hand)
        .chain(on_the_stack)
        .collect();
    rows.sort_unstable_by_key(|(zone, object, _)| (*zone, *object));
    let rows: Vec<String> = rows.into_iter().map(|(_, _, row)| row).collect();
    format!("[{}]", rows.join(","))
}

/// The point at which `object` is clicked, out of [`cards_json`]'s rows. A
/// card of the table has none while the cards there are `moving`.
pub(super) fn point_of(rows: &str, moving: bool, object: u32) -> Result<Vec2, &'static str> {
    let rows: Vec<Value> = serde_json::from_str(rows).unwrap_or_default();
    let row = rows
        .iter()
        .find(|row| row["object"] == object)
        .ok_or("that card is not in sight")?;
    if moving && row["zone"] == "table" {
        return Err("the cards are still moving, ask again");
    }
    let at = |key: &str| row[key].as_f64().map(|v| v as f32);
    at("at_x")
        .zip(at("at_y"))
        .map(Vec2::from)
        .ok_or("that card is not in sight")
}

/// One card of the answer, wherever it is drawn.
fn card_row(
    duel: &Duel,
    zone: &'static str,
    object: baylee_core::ids::ObjectId,
    count: usize,
    mid: Vec2,
    size: Vec2,
    border: &Value,
) -> (&'static str, u32, String) {
    (
        zone,
        object.slot(),
        format!(
            "{{\"object\":{object},\"zone\":\"{zone}\",\"count\":{count},\"name\":{name},\
             \"at_x\":{x:.1},\"at_y\":{y:.1},\"w\":{w:.1},\"h\":{h:.1},\
             \"border\":{border}}}",
            object = object.slot(),
            name = name_of(duel, object),
            x = mid.x,
            y = mid.y,
            w = size.x,
            h = size.y,
        ),
    )
}

/// What the board model calls this object, if it is drawing it.
///
/// The board's name and not the view's: it is the name on the card the player
/// is looking at, and for a group of identical permanents it is the one name
/// that stands for all of them. The lanes, the piles and the hand are all
/// searched, because every one of them draws a card a caller may want to
/// click and the handle has to be the same in each.
///
/// `null` is a real answer rather than a failure: a library is face down to
/// everybody, its owner included (CR 401.2), so it has no name to give. The
/// object is still there and still clickable.
fn name_of(duel: &Duel, object: baylee_core::ids::ObjectId) -> String {
    let Some(board) = duel.board.as_ref() else {
        return "null".to_string();
    };
    board
        .group(object)
        .map(|group| group.name.clone())
        .or_else(|| {
            board
                .pods
                .iter()
                .flat_map(|pod| pod.piles.iter())
                .find(|pile| pile.top == Some(object))
                .and_then(|pile| pile.name.clone())
        })
        .or_else(|| {
            board
                .hand
                .iter()
                .find(|held| held.id == object)
                .map(|held| held.name.clone())
        })
        .or_else(|| {
            board
                .stack
                .iter()
                .find(|item| item.id == object)
                .map(|item| item.name.clone())
        })
        .map_or_else(|| "null".to_string(), |name| quoted(&name))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A click that names its card gets that card's own point, and none
    /// while the table's cards are on their way.
    #[test]
    fn a_named_card_is_clicked_where_it_lies_and_not_while_it_glides() {
        let rows = r#"[{"object":7,"zone":"hand","at_x":10.5,"at_y":20.0},
                       {"object":8,"zone":"table","at_x":30.0,"at_y":40.0}]"#;
        assert_eq!(point_of(rows, false, 8), Ok(Vec2::new(30.0, 40.0)));
        assert!(point_of(rows, true, 8).is_err());
        assert_eq!(point_of(rows, true, 7), Ok(Vec2::new(10.5, 20.0)));
        assert!(point_of(rows, false, 9).is_err());
        assert!(point_of("null", false, 8).is_err());
    }
}
