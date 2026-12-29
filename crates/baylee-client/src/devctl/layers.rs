//! `/layers {"x":500,"y":300}`: how often the interface paints each pixel.
//!
//! A phone's graphics chip pays for every layer it paints, seen or not, and
//! Bevy draws a node's background, its border, its picture and its shadow as
//! one rectangle each, the border too as large as its node. `paints` is the
//! area of all of them as a multiple of the window's, `by` the same by kind,
//! `largest` the biggest rectangles and `here` those over one point (logical
//! pixels), from the bottom up. Letters are not counted.

use bevy::ecs::archetype::Archetype;
use bevy::ecs::component::Components;
use bevy::ecs::system::SystemParam;
use bevy::math::Affine2;
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, ComputedStackIndex, UiGlobalTransform};
use std::any::TypeId;
use std::collections::BTreeMap;

type Painted = (
    Entity,
    &'static Archetype,
    &'static ComputedNode,
    &'static ComputedStackIndex,
    &'static UiGlobalTransform,
    &'static InheritedVisibility,
    Option<&'static CalculatedClip>,
    Option<&'static BackgroundColor>,
    Option<&'static BackgroundGradient>,
    Option<&'static BorderColor>,
    Option<&'static ImageNode>,
    Option<&'static BoxShadow>,
);

#[derive(SystemParam)]
pub(super) struct Layers<'w, 's> {
    nodes: Query<'w, 's, Painted>,
    components: &'w Components,
    types: Res<'w, AppTypeRegistry>,
}

/// One rectangle the interface paints.
struct Layer {
    stack: u32,
    entity: Entity,
    kind: &'static str,
    what: String,
    alpha: f32,
    at: Rect,
}

impl Layer {
    fn json(&self) -> String {
        format!(
            "{{\"entity\":\"{}\",\"kind\":\"{}\",\"what\":\"{}\",\"alpha\":{:.2},\
             \"x\":{:.0},\"y\":{:.0},\"w\":{:.0},\"h\":{:.0}}}",
            self.entity,
            self.kind,
            self.what,
            self.alpha,
            self.at.min.x,
            self.at.min.y,
            self.at.width(),
            self.at.height()
        )
    }
}

/// The name of an interface material by its component, `Glass` for
/// `MaterialNode<c::Glass>`, or `None` for any other component. The type
/// registry knows it: a build without Bevy's `debug` keeps no component names.
pub(super) fn material(types: &AppTypeRegistry, component: Option<TypeId>) -> Option<String> {
    let types = types.read();
    let path = types.get(component?)?.type_info().type_path();
    let inner = path.split_once("::MaterialNode<")?.1;
    let name = inner.trim_end_matches('>').rsplit("::").next();
    name.map(str::to_string)
}

/// The upright rectangle round `rect` once `place` has moved it.
fn around(rect: Rect, place: Affine2) -> Rect {
    let a = place.transform_point2(rect.min);
    let b = place.transform_point2(rect.max);
    let c = place.transform_point2(Vec2::new(rect.min.x, rect.max.y));
    let d = place.transform_point2(Vec2::new(rect.max.x, rect.min.y));
    Rect::from_corners(a, b).union(Rect::from_corners(c, d))
}

fn layers(all: &Layers, window: Rect) -> Vec<Layer> {
    let mut found = Vec::new();
    for (entity, kinds, node, stack, place, seen, clip, colour, gradient, border, image, shadow) in
        &all.nodes
    {
        if !seen.get() || node.is_empty() {
            continue;
        }
        let (scale, _, middle) = place.to_scale_angle_translation();
        let whole = Rect::from_center_size(middle, node.size() * scale.abs());
        let Some(clips) = clip.map_or(Some(&[][..]), CalculatedClip::rects) else {
            continue;
        };
        let seen_of = |at: Rect| {
            clips.iter().fold(at.intersect(window), |at, clip| {
                at.intersect(around(clip.rect, clip.world_to_clip_local.inverse()))
            })
        };
        let mut paint = |kind, what: String, alpha: f32, at: Rect| {
            let at = seen_of(at);
            if alpha > 0.0 && !at.is_empty() {
                found.push(Layer {
                    stack: stack.0,
                    entity,
                    kind,
                    what,
                    alpha,
                    at,
                });
            }
        };
        if let Some(shadow) = shadow {
            for one in &shadow.0 {
                // Its blur reaches past the node; the offset moves it.
                let reach = match one.blur_radius {
                    Val::Px(px) => px / node.inverse_scale_factor().max(f32::EPSILON),
                    _ => 0.0,
                };
                paint(
                    "shadow",
                    String::new(),
                    one.color.alpha(),
                    whole.inflate(reach),
                );
            }
        }
        if let Some(colour) = colour {
            paint("background", String::new(), colour.0.alpha(), whole);
        }
        if gradient.is_some_and(|gradient| !gradient.0.is_empty()) {
            paint("gradient", String::new(), 1.0, whole);
        }
        if let Some(border) = border
            && node.border() != bevy::sprite::BorderRect::ZERO
        {
            let alpha = [border.top, border.right, border.bottom, border.left]
                .map(|side| side.alpha())
                .into_iter()
                .fold(0.0, f32::max);
            paint("border", String::new(), alpha, whole);
        }
        if let Some(image) = image {
            paint("image", String::new(), image.color.alpha(), whole);
        }
        for id in kinds.components() {
            let kind = all
                .components
                .get_info(*id)
                .and_then(bevy::ecs::component::ComponentInfo::type_id);
            if let Some(name) = material(&all.types, kind) {
                paint("material", name, 1.0, whole);
            }
        }
    }
    found.sort_by_key(|layer| layer.stack);
    found
}

/// What `window` is painted with. It is handed in and not asked for here: the
/// harness's system holds the windows already, to change them.
pub(super) fn answer(all: &Layers, window: &Window, x: Option<f32>, y: Option<f32>) -> String {
    let size = window.physical_size().as_vec2();
    let whole = size.x * size.y;
    let found = layers(all, Rect::from_corners(Vec2::ZERO, size));
    let area = |layer: &Layer| layer.at.width() * layer.at.height() / whole;
    let mut by: BTreeMap<&str, (usize, f32)> = BTreeMap::new();
    for layer in &found {
        let sum = by.entry(layer.kind).or_default();
        sum.0 += 1;
        sum.1 += area(layer);
    }
    let by: Vec<String> = by
        .iter()
        .map(|(kind, (count, area))| format!("\"{kind}\":{{\"count\":{count},\"area\":{area:.3}}}"))
        .collect();
    let list = |layers: Vec<&Layer>| {
        let layers: Vec<String> = layers.into_iter().map(Layer::json).collect();
        layers.join(",")
    };
    let mut largest: Vec<&Layer> = found.iter().collect();
    largest.sort_by(|a, b| area(b).total_cmp(&area(a)));
    largest.truncate(24);
    let point = Vec2::new(
        x.unwrap_or(window.width() / 2.0),
        y.unwrap_or(window.height() / 2.0),
    ) * window.scale_factor();
    let here = found.iter().filter(|layer| layer.at.contains(point));
    format!(
        "{{\"ok\":true,\"paints\":{:.3},\"by\":{{{}}},\"largest\":[{}],\"here\":[{}]}}",
        found.iter().map(area).sum::<f32>(),
        by.join(","),
        list(largest),
        list(here.collect())
    )
}
