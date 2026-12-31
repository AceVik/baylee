//! `/images`: what the image assets hold on the GPU, largest first.
//!
//! The render world's own targets are not assets: a view's colour, depth and
//! multisample textures follow from the window, and `docs/client/perf-client.md`
//! adds them up. This is the rest, for telling a texture budget from a render
//! target.

use bevy::prelude::*;

/// How many images an answer names.
const LISTED: usize = 24;

/// Answers `/images {"allocator":true}`: what the graphics library itself has
/// taken, by the names of what it was taken for. The images are part of it,
/// and so are the targets and buffers no asset stands for. Null where the
/// backend keeps no such book.
pub(super) fn allocator(device: Option<&bevy::render::renderer::RenderDevice>) -> String {
    let report = device.and_then(|device| device.wgpu_device().generate_allocator_report());
    let Some(report) = report else {
        return r#"{"ok":true,"allocated":null}"#.to_string();
    };
    let mut named = std::collections::BTreeMap::<&str, (u64, u32)>::new();
    for one in &report.allocations {
        let sum = named.entry(&one.name).or_default();
        sum.0 += one.size;
        sum.1 += 1;
    }
    let mut named: Vec<_> = named.into_iter().collect();
    named.sort_by_key(|(_, (bytes, _))| std::cmp::Reverse(*bytes));
    let largest: Vec<_> = named
        .iter()
        .take(3 * LISTED)
        .map(|(name, (bytes, count))| {
            serde_json::json!({ "name": name, "bytes": bytes, "count": count })
        })
        .collect();
    // Of each block its size and what of it is used: a block is only given
    // back once it is empty.
    let filled: Vec<[u64; 2]> = (report.blocks.iter())
        .map(|block| {
            let within = &report.allocations[block.allocations.clone()];
            [block.size, within.iter().map(|one| one.size).sum()]
        })
        .collect();
    serde_json::json!({
        "ok": true,
        "allocated": report.total_allocated_bytes,
        "reserved": report.total_reserved_bytes,
        "blocks": report.blocks.len(),
        "filled": filled,
        "largest": largest,
    })
    .to_string()
}

/// Answers one `/images`: a count, a sum in bytes, how much of it the main
/// world holds a second time, and the largest. One without a path the client
/// has built itself.
pub(super) fn answer(images: &Assets<Image>, assets: &AssetServer) -> String {
    let mut sizes: Vec<(u64, serde_json::Value)> = images
        .iter()
        .map(|(id, image)| {
            let what = &image.texture_descriptor;
            let size = what.size;
            let block = u64::from(what.format.block_copy_size(None).unwrap_or(4));
            let drawn = u64::from(size.width)
                * u64::from(size.height)
                * u64::from(size.depth_or_array_layers)
                * block;
            let bytes = drawn.max(copy(image));
            let named = serde_json::json!({
                "bytes": bytes,
                "size": format!("{}x{}", size.width, size.height),
                "mips": what.mip_level_count,
                "format": format!("{:?}", what.format),
                "path": assets.get_path(id).map(|path| path.to_string()),
            });
            (bytes, named)
        })
        .collect();
    sizes.sort_by_key(|(bytes, _)| std::cmp::Reverse(*bytes));
    serde_json::json!({
        "ok": true,
        "images": sizes.len(),
        "bytes": sizes.iter().map(|(bytes, _)| bytes).sum::<u64>(),
        "copies": images.iter().map(|(_, image)| copy(image)).sum::<u64>(),
        "largest": (sizes.into_iter().take(LISTED))
            .map(|(_, named)| named)
            .collect::<Vec<_>>(),
    })
    .to_string()
}

/// The bytes of a picture the main world still holds itself.
fn copy(image: &Image) -> u64 {
    image.data.as_ref().map_or(0, Vec::len) as u64
}

/// Answers one `/images {"pictures":true}`: the address of every card
/// picture the client holds, and how many it still waits for.
///
/// A superset of the cards on screen, and that is its use: a scene filmed for
/// publication may show no Universes Beyond printing, not in a search result
/// or a preview either, and `cargo tools site pictures` reads this answer
/// against Scryfall's data. A pixel would not say which printing it is.
pub(super) fn pictures(
    images: &Assets<Image>,
    assets: &AssetServer,
    textures: Option<&crate::textures::CardTextures>,
    rows: Option<&crate::lobby::thumbnails::Cache>,
) -> String {
    let held: std::collections::BTreeSet<String> = images
        .ids()
        .filter_map(|id| assets.get_path(id))
        .map(|path| path.to_string())
        .filter(|path| path.contains("scryfall"))
        .collect();
    serde_json::json!({
        "ok": true,
        "waiting": textures.map_or(0, crate::textures::CardTextures::waiting)
            + rows.map_or(0, |rows| rows.waiting(assets)),
        "pictures": held,
    })
    .to_string()
}

/// Answers one `/images {"start_over":true}`: the client lets go of every
/// card picture that is not on screen: the table's, the lobby rows' and the
/// large previews'. The next `pictures` then names what this screen loads, and
/// nothing an earlier one had.
pub(super) fn start_over(
    textures: Option<&mut crate::textures::CardTextures>,
    rows: Option<&mut crate::lobby::thumbnails::Cache>,
    previews: Option<&mut crate::cardmat::UiCardMaterials>,
) -> String {
    if let Some(textures) = textures {
        textures.start_over();
    }
    if let Some(rows) = rows {
        rows.start_over();
    }
    if let Some(previews) = previews {
        previews.clear_previews();
    }
    "{\"ok\":true}".to_owned()
}
