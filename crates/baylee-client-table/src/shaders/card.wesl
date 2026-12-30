// The card surface: printed art, its physical finish, and the light passing
// over it.
//
// Nothing the rules have made the card is drawn here any more (#298): the
// print fills the card, and the strip (`marks.wesl`), the count badge
// (`badge.wesl`) and the offer's light on the felt (`floor.wesl`) are objects
// of their own. One shader for every card because a board of three hundred
// permanents can afford one pipeline and not several.
//
// # WebGL2
//
// The browser build targets WebGL2 (`webgl2` in bevy's feature list), which
// means: uniforms only, no storage buffers, no texture arrays, and every loop
// bound at compile time. Nothing below reaches for any of them. `globals.time`
// comes from the view bind group, so the sheen animates without the CPU
// touching a material asset per frame.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};
import baylee_client_table::shaders::card_common::{print_finish, corner_sdf, sweep_amount, door_layer, DOOR_NONE, text_face, FACE_ON, veiled, veil_amounts, deck_inlay};

struct CardParams {
    /// 0 plain, 1 foil, 2 etched, 3 holographic, 4 glitter, 5 galaxy.
    finish: u32,
    /// 1.0 when `art` holds real artwork, 0.0 when the card draws as `tint`.
    has_art: f32,
    /// How strongly the finish is applied. Lets one material be dimmed
    /// without a second pipeline.
    strength: f32,
    /// The clock every animated term below runs on: 1 normally, 0 for
    /// `Preferences::reduce_motion`.
    motion: f32,
    /// When this card's one-shot sheen began, on `globals.time`'s clock.
    sweep_at: f32,
    /// One over how long that sheen takes, or 0 for a card that is not
    /// sweeping — which is almost every card almost all of the time.
    sweep_rate: f32,
    /// Which of the five zone-change doors this sweep draws, or `DOOR_NONE`
    /// for the plain arrival. `cardmat::door` numbers them.
    sweep_door: u32,
    /// The text face a card with no art draws in its window, or 0 for its
    /// flat `tint` — a back, a slab. `textface::face_word`.
    face: u32,
    /// The flat colour a card with no art is drawn in.
    tint: vec4<f32>,
    /// Its passing states (`cardmat::veil`): where they are going in the
    /// low byte, where they come from in the next.
    veil: u32,
    /// When they set out, on `globals.time`'s clock.
    veil_at: f32,
    /// One over how long they take, or 0 once they have arrived.
    veil_rate: f32,
    finish_phase: f32,
    ranked_corner: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var art: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var art_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> params: CardParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var engravings: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var engraving_sampler: sampler;


/// The lamp over the table.
///
/// Not a finish — a *finish* is what a particular printing was made with, and
/// three cards in four are plain — and no longer a coating either: the
/// brushed floor every card used to be lacquered with lifted the print's
/// blacks, the artist's line and the copyright line included, and went with
/// #274. What is left is light passing over. Nothing on this table is lit —
/// the stage is deliberately `unlit` so scene lighting can never make a
/// colour identity unreadable — and a specular term against a *virtual* lamp
/// gives the surface back without putting a light anywhere near the art: it
/// is arithmetic on the view vector, the same move `felt.wesl`'s `under_lamp`
/// makes for the cloth.
///
/// [`LAMP`] is a direction in world space, so the highlight is a broad pool
/// lying across the table rather than a spot on each card, and it travels as
/// the player orbits. Every card in the pool shares it, which is what makes
/// it read as one room and not as three hundred separate materials.
///
/// The numbers are deliberately small. A gloss loud enough to notice is a
/// gloss competing with the picture it is lying on, and the test for this one
/// is that a player who is not looking for it sees a table with a light over
/// it rather than a table of shiny cards. `METAL_GLOSS` is the arrival
/// sweep's weight, which is the same kind of light and passes just as fast.
const LAMP: vec3<f32> = vec3<f32>(-0.32, 0.86, -0.40);
const METAL_SPECULAR: f32 = 0.045;
const METAL_GLOSS: f32 = 0.20;
const METAL_TONE: vec3<f32> = vec3<f32>(1.0, 0.975, 0.925);

/// The lamp's falloff, the 48th power of how squarely it is met: the power of
/// a constant in six products, for every pixel of every card.
fn glossy(met: f32) -> f32 {
    let second = met * met;
    let fourth = second * second;
    let eighth = fourth * fourth;
    let sixteenth = eighth * eighth;
    return sixteenth * sixteenth * sixteenth;
}

/// What a card's corner is inked with once the scan's white is cut away: the
/// same near-black as the slab's edge wall, so the corner reads as the card
/// turning away rather than as a mark printed on it.
const EDGE_INK: vec3<f32> = vec3<f32>(0.035, 0.038, 0.045);

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let uv = mesh.uv;

    // The direction the card is being looked at from. A foil's whole
    // character is that it changes as the table moves, so the sheen is a
    // function of the view and not only of time.
    let to_view = normalize(view.world_position - mesh.world_position.xyz);
    let normal = normalize(mesh.world_normal);
    let facing = dot(normal, to_view);

    // Reduce-motion is one multiplier on the clock, not a second pipeline: a
    // board of three hundred permanents cannot afford a variant, and the two
    // drawings would drift apart the first time either was edited.
    //
    // Every animated term runs on `t`, so a zero clock stops all of them at
    // phase zero, and each is written so that phase zero is a place it could
    // have been — which is what makes a still card the moving one held still
    // rather than a different picture. The terms where phase zero is neither
    // are marked where they appear and reach for `globals.time` instead.
    let m = params.motion;
    let t = globals.time * m;

    // ---- the print, which is the whole card (#298)
    //
    // The artwork, edge to edge, with its own finish: a foil is what that
    // printing is. A card with no artwork is a flat colour and gets the same
    // finish — a face-down foil is still a foil. Nothing this client says
    // about the card is drawn here: the strip, the badge and the offer's
    // light on the felt are objects of their own.
    let sampled = textureSample(art, art_sampler, uv);
    // A card with no art stands its text face in the window where it has
    // one (#259).
    var color = sampled;
    if params.has_art < 1.0 {
        var flat = params.tint;
        if (params.face & FACE_ON) != 0u {
            flat = vec4<f32>(text_face(uv, params.face), 1.0);
        }
        color = mix(flat, sampled, params.has_art);
    }
    color = print_finish(color, uv, facing, t, params.finish, params.strength, params.finish_phase, m);
    if params.ranked_corner.w > 0.0 {
        let trim = deck_inlay(engravings, engraving_sampler, uv, params.ranked_corner, t);
        color = vec4<f32>(mix(color.rgb, trim.rgb, trim.a), color.a);
    }

    // ---- light passing over the whole card
    //
    // The lamp's pool, and the one-shot sheen for a card that has just
    // arrived — a spell resolving on to the battlefield is the whole of what
    // this shader ever sweeps. Both are light that leaves nothing behind:
    // the pool moves with the camera and the sweep is gone in a second.
    //
    // The sweep runs on `globals.time` and not on `t`: its start is an
    // absolute moment, so it has to be read against the clock it was written
    // from, and a still card is given no sweep at all rather than one on a
    // stopped clock.
    // Whatever only a few cards wear stands behind a branch on this card's
    // uniforms, here and below: a `select` works both sides out for all.
    let half_way = normalize(to_view + normalize(LAMP));
    color = vec4<f32>(
        color.rgb + METAL_TONE * (METAL_SPECULAR * glossy(max(dot(normal, half_way), 0.0))),
        color.a,
    );
    // A door is the same one-shot on the same clock, drawn as a different
    // figure in a colour of its own, so the plain band is drawn only when the
    // card came through no door — otherwise the two would be laid over each
    // other and read as neither.
    if params.sweep_rate > 0.0 {
        let phase = (globals.time - params.sweep_at) * params.sweep_rate;
        if params.sweep_door == DOOR_NONE {
            color = vec4<f32>(color.rgb + METAL_TONE * METAL_GLOSS * sweep_amount(uv, phase), color.a);
        } else {
            color = vec4<f32>(color.rgb + door_layer(uv, phase, params.sweep_door), color.a);
        }
    }

    // ---- a passing state: dimmed while a question leaves it out, phased
    // out, asleep (the owner, 13.10.2026: a state that comes and goes may
    // lie on the print while it lasts). Nothing for every other card.
    if params.veil != 0u {
        let amounts = veil_amounts(params.veil, params.veil_at, params.veil_rate, globals.time);
        color = veiled(color, uv, amounts, t);
    }

    // ---- the card's own corners
    //
    // The mesh is rounded at the printed radius, so what is left is the
    // sliver of pixels the mesh edge antialiases through. Those are inked to
    // the same colour as the card's edge wall rather than cut, because the
    // mesh is opaque and a hole in it would show the felt through the card.
    // The same ink lands as a hairline along the straight edges, which is
    // what a real card has, and covers the scan's own corners, which a
    // printing's image fills with whatever it was photographed against.
    let outside = smoothstep(-0.004, 0.004, corner_sdf(uv));
    color = vec4<f32>(mix(color.rgb, EDGE_INK, outside), color.a);

    return color;
}
