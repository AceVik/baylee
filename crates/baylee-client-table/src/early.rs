//! What is counted first, so that bevy's books stay short.
//!
//! Bevy 0.20 numbers bundles in the order of their first use. For each kind of
//! entity it remembers where an insert leads, in a list as long as the highest
//! number ever inserted into that kind, 64 bytes an entry. The interface has
//! about two thousand kinds, and what every node is given (its parent, its
//! children, the camera and the window's size it inherits) was first used
//! after some thousand bundles: 60 kB for each of those kinds, 90 MB in all on a
//! phone. With a number near zero such a list is a few hundred bytes.
//! `/archetypes` of the harness says who makes the lists long.

use bevy::app::{Inherited, Propagate};
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, ComputedUiRenderTargetInfo, ComputedUiTargetCamera};

/// Gives what is inserted into every kind of entity the first numbers. It has
/// to run before any plugin is added.
pub fn install(app: &mut App) {
    macro_rules! first {
        ($($bundle:ty),* $(,)?) => { $(app.world_mut().register_bundle::<$bundle>();)* };
    }
    first![
        ChildOf,
        Children,
        // What bevy hands down from the root to every node.
        ComputedUiTargetCamera,
        Inherited<ComputedUiTargetCamera>,
        Propagate<ComputedUiTargetCamera>,
        ComputedUiRenderTargetInfo,
        Inherited<ComputedUiRenderTargetInfo>,
        Propagate<ComputedUiRenderTargetInfo>,
        // What bevy or we put on an entity after it was spawned.
        CalculatedClip,
        bevy::camera::primitives::Aabb,
        bevy::pbr::PreviousGlobalTransform,
        bevy::a11y::AccessibilityNode,
        bevy::render::sync_world::RenderEntity,
        Name,
        Node,
        Visibility,
        ZIndex,
        Pickable,
        BackgroundColor,
        BorderColor,
        Outline,
        BoxShadow,
        UiTransform,
        ImageNode,
        TextColor,
    ];
}

#[test]
fn a_parent_is_among_the_first_bundles() {
    let mut app = App::new();
    install(&mut app);
    app.add_plugins(MinimalPlugins);
    let world = app.world_mut();
    assert!(world.register_bundle::<ChildOf>().id().index() < 16);
    let last = world.register_bundle::<TextColor>().id().index();
    assert!(last < 64, "{last}");
}
