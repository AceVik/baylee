//! `/archetypes`: how many kinds of entity bevy keeps, and which bundles make
//! their books long.
//!
//! For each kind bevy remembers where an insert leads, in a list as long as the
//! number of the latest bundle ever inserted into it, 64 bytes an entry. A
//! bundle's number is the order of its first use, so one that is used late and
//! on everything makes every list long (`baylee_client_table::early`).

use std::any::TypeId;
use std::collections::BTreeMap;

use bevy::ecs::archetype::Archetype;
use bevy::ecs::bundle::BundleInfo;
use bevy::ecs::component::ComponentInfo;
use bevy::prelude::*;

use super::Job;

/// What one entry of such a list takes.
const ENTRY: usize = 64;

pub(super) fn enqueue(commands: &mut Commands, job: Job) {
    commands.queue(move |world: &mut World| {
        let _ = job.reply.send(answer(world));
    });
}

/// What is likely to be inserted everywhere and is not in the registry of
/// reflected types. Bevy keeps no names without its `debug` feature.
fn known() -> Vec<(TypeId, &'static str)> {
    macro_rules! types {
        ($($t:ty),* $(,)?) => { vec![$((TypeId::of::<$t>(), stringify!($t))),*] };
    }
    types![
        ChildOf,
        Children,
        Name,
        Node,
        Transform,
        Visibility,
        InheritedVisibility,
        ViewVisibility,
        ZIndex,
        GlobalZIndex,
        BackgroundColor,
        BorderColor,
        Outline,
        BoxShadow,
        UiTransform,
        ImageNode,
        ScrollPosition,
        Text,
        TextColor,
        TextFont,
        TextLayout,
        Pickable,
        bevy::picking::hover::Hovered,
        bevy::ui::InteractionDisabled,
        bevy::ui::Pressed,
        bevy::ui::Checked,
        bevy::ui::IgnoreScroll,
        bevy::ui::FocusPolicy,
        bevy::ui::ComputedNode,
        bevy::ui::UiTargetCamera,
        bevy::input_focus::tab_navigation::TabIndex,
        bevy::input_focus::tab_navigation::TabGroup,
        bevy::a11y::AccessibilityNode,
        bevy::ecs::observer::ObservedBy,
        bevy::camera::visibility::RenderLayers,
        bevy::camera::visibility::NoFrustumCulling,
        bevy::ui::widget::ImageNodeSize,
        bevy::render::sync_world::RenderEntity,
        bevy::render::sync_world::SyncToRenderWorld,
    ]
}

/// The components a bundle names: by name if one is known, by number and size
/// if not.
fn named(world: &World, bundle: &BundleInfo) -> String {
    let known = known();
    let types = world.get_resource::<AppTypeRegistry>();
    let mut out = String::new();
    for id in bundle.iter_explicit_components().take(4) {
        let info = world.components().get_info(id);
        let kind = info.and_then(ComponentInfo::type_id);
        let reflected = |kind| {
            let types = types?.read();
            let info = types.get(kind)?.type_info();
            Some(info.type_path_table().short_path().to_string())
        };
        let name = (known.iter())
            .find(|(known, _)| kind == Some(*known))
            .map(|(_, name)| (*name).to_string())
            .or_else(|| kind.and_then(reflected));
        let sized = || {
            let bytes = info.map_or(0, |info| info.layout().size());
            format!("component {} of {bytes} B", id.index())
        };
        out.push_str(if out.is_empty() { "" } else { ", " });
        out.push_str(&name.unwrap_or_else(sized));
    }
    out
}

fn answer(world: &World) -> String {
    let bundles: Vec<&BundleInfo> = world.bundles().iter().collect();
    // The last bundle of a kind's list is the one that makes it as long.
    let last = |kind: &Archetype| {
        (bundles.iter().rposition(|bundle| {
            (kind.edges())
                .get_archetype_after_bundle_insert(bundle.id())
                .is_some()
        }))
        .map(|at| (bundles[at].id().index(), at))
    };
    let mut lengths = BTreeMap::<usize, usize>::new();
    let mut entries = 0;
    for (index, at) in world.archetypes().iter().filter_map(last) {
        *lengths.entry(at).or_default() += 1;
        entries += index + 1;
    }
    let mut ranked: Vec<_> = lengths.into_iter().collect();
    ranked.sort_by_key(|&(at, kinds)| std::cmp::Reverse(kinds * bundles[at].id().index()));
    let longest: Vec<_> = (ranked.iter().take(60))
        .map(|&(at, kinds)| {
            serde_json::json!({
                "bundle": bundles[at].id().index(),
                "of": named(world, bundles[at]),
                "kinds": kinds,
            })
        })
        .collect();
    serde_json::json!({
        "ok": true,
        "archetypes": world.archetypes().len(),
        "components": world.components().len(),
        "bundles": bundles.len(),
        "bytes": entries * ENTRY,
        "longest": longest,
    })
    .to_string()
}

#[test]
fn the_latest_bundle_makes_the_list_long() {
    #[derive(Component)]
    struct Early;
    let mut world = World::new();
    let kind = world.spawn(Name::new("one")).id();
    world.entity_mut(kind).insert(Early);
    world.entity_mut(kind).remove::<Early>().insert(ZIndex(1));
    let said: serde_json::Value = serde_json::from_str(&answer(&world)).unwrap();
    let late = &said["longest"][0];
    assert_eq!(late["of"], "ZIndex");
    assert_eq!(late["kinds"], 1);
    let entries = said["bytes"].as_u64().unwrap() / ENTRY as u64;
    assert!(entries > late["bundle"].as_u64().unwrap());
}
