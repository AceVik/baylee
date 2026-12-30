// Midnight mineral leather, with champagne tooling and stationary WUBRG
// inlays. The hand is a recessed action dock; seat bars share its finish.
// Ornament lives at the edges, outside the text and card silhouettes. Only
// the broad mineral field breathes; inlays never chase or change colour.
//
// The action rail stands over the dialog veil while the cards stand below
// it, so they remain two nodes, joined by one window-x mineral field. Eight
// additional fixed handles paint seat-sized surfaces without a new pipeline.
// Broad end caps, inset tooling and a foot make the hand a physical well
// rather than a blank panel. Ornament is generated; no borrowed assets.
//
// Time is `globals.time`, which bevy fills from `Time<Virtual>` (paused with
// it), as the ambience reads it: a clock in the material made every surface
// a modified asset, prepared and uploaded again, on every frame.
// Seven- and eleven-second motions only stir the low-contrast mineral field.
// Reduced motion zeros both the clock and energy, leaving a designed still
// surface rather than a frozen bright pose. Cards keep their own signals.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import bevy_render::globals::Globals;
import baylee_client_table::shaders::noise::fbm1;

struct FrontalParams {
    /// The one dye, in **linear** light; `w` is how far the folds move it.
    dye: vec4<f32>,
    /// The lip's dye, also linear; `w` is how many pixels of it there are,
    /// and zero is a surface with no lip.
    lip: vec4<f32>,
    /// Where the ground stops being flat (`x`, pixels from this node's top),
    /// how dense it is above that (`y`), how dense at the window's bottom
    /// edge (`z`), and how far the whole surface breathes (`w`).
    ramp: vec4<f32>,
    /// How far the folds move the density.
    grain: f32,
    /// How far the two movements travel. 0 leaves the cloth still.
    energy: f32,
    /// Width over height of the node, so the folds are pixels and not a
    /// fraction of the window.
    aspect: f32,
    /// The node's height in logical pixels — every number below is in them.
    height: f32,
    /// How far the **top two** corners are rounded, in pixels.
    corner: f32,
    /// How far the **bottom two** are, in pixels. Zero on the hand's cloth,
    /// which runs off the window; a lobby panel stands on the page and has a
    /// foot to round.
    foot_corner: f32,
    /// Virtual seconds, surface kind (skirt / rail / seat), reserved.
    surface: vec4<f32>,
    inlays: array<vec4<f32>, 5>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: FrontalParams;

const TAU: f32 = 6.2831853;

/// How wide a fold is.
///
/// Deliberately sharing no small multiple with `hud::hand_layout`'s card step,
/// which caps at 100: a fold that lined up with the cards would read as
/// scaffolding behind them rather than as cloth they are held in front of.
/// 100 / 56 is 1.79, which is about as far from a whole number as it gets.
const FOLD_PX: f32 = 56.0;

/// How the density falls from the shoulder to the window's bottom edge.
///
/// Above one, so the change is spent in the last third — where the card
/// bottoms are, and where there is least table left to see through the cloth.
const RAMP: f32 = 2.2;

/// The breath, in seconds, and how far it swings the fold depth.
///
/// The factor runs 0.5 to 1.5, so the folds surface and sink rather than
/// merely brightening: at the trough there is half the texture there is at
/// rest and at the peak half again as much.
const BREATH_SECONDS: f32 = 7.0;
const BREATH: f32 = 0.5;

/// The swell, in seconds, how far it leans the fold field, and over how many
/// pixels its phase turns.
///
/// The phase is on `abs(x)`, which keeps the cloth mirror-symmetric about the
/// window's middle — the owner asked for symmetry, and symmetry that is
/// arithmetic cannot drift — and makes it stir outwards from the centre
/// instead of sliding sideways as one sheet.
const SWELL_SECONDS: f32 = 11.0;
const SWELL_PX: f32 = 6.0;
const SWELL_SPREAD: f32 = 1400.0;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let h = params.height;
    // Pixels from the **window's** middle, and pixels down from this node's
    // own top. The first is `(uv.x - 0.5) * aspect * height`, which is
    // `(uv.x - 0.5) * width` — the same number in both nodes at the same
    // place on screen, whatever their heights, which is what lets one fold
    // field run out of the rail into the skirt without a seam.
    let x = (in.uv.x - 0.5) * params.aspect * h;
    let y = in.uv.y * h;
    let t = globals.time;

    // The breath and the swell: one factor and one offset, shared by
    // everything that moves below.
    let wave = sin(TAU * t / BREATH_SECONDS) * params.energy;
    let breath = 1.0 + BREATH * wave;
    let lean = SWELL_PX
        * sin(TAU * t / SWELL_SECONDS + abs(x) / SWELL_SPREAD)
        * params.energy;
    let fold = fbm1((x + lean) / FOLD_PX) - 0.5;

    // The ground: flat down to the shoulder, then falling away to the foot.
    // On the rail the shoulder is its whole height, so the ramp never starts
    // and the two ends are the same number.
    let fall = clamp((y - params.ramp.x) / max(h - params.ramp.x, 1.0), 0.0, 1.0);
    var alpha = params.ramp.y;
    if fall > 0.0 {
        alpha += (params.ramp.z - params.ramp.y) * pow(fall, RAMP);
    }
    alpha = alpha + params.ramp.w * wave;
    alpha = alpha + 2.0 * fold * params.grain * breath;

    // The weave. A **multiply**, and zero-mean, so the folds surface and sink
    // without the ground's own colour ever moving: a ground whose mean walked
    // about under a card would read as the card's own glow pulsing, and that
    // glow is a rules statement.
    var dye = params.dye.rgb * (1.0 + 2.0 * fold * params.dye.w * breath);

    // Fixed grain: coarse leather pores and long mineral strata, not screen
    // noise that crawls under the cards. Text-bearing surfaces only darken.
    let pores = fract(sin(dot(floor(vec2<f32>(x, y) * 0.65),
        vec2<f32>(12.9898, 78.233))) * 43758.5453);
    let strata = 0.5 + 0.5 * sin(y * 0.17 + fold * 9.0);
    dye = dye * (0.78 + pores * 0.12 + strata * 0.10);

    // The **top two** corners, rounded, and not the bottom two: the owner
    // asked for them on 14.09.2026, and the cloth runs off the bottom of the
    // window, where a rounded corner would be a notch cut out of the frame.
    // Cut here rather than left to `BorderRadius`, because a `MaterialNode`
    // is drawn by this shader and what the UI pass does with a radius on one
    // is a question — the same reason the lip is painted here.
    //
    // The centre is clamped along the top edge, so `out` is the distance from
    // one circle between the corners and from a straight line between them:
    // for `across` in `[r, w - r]` the centre sits directly above at
    // `(across, r)` and `out` collapses to `r - y`. That is what lets one
    // number serve both the cut and the lip below.
    let w = params.aspect * h;
    let across = in.uv.x * w;
    let r = params.corner;
    let rounding = r > 0.0 && y < r;
    let centre = vec2<f32>(clamp(across, r, max(w - r, r)), r);
    let out = distance(vec2<f32>(across, y), centre);
    // Half a device pixel, in this shader's own units. Taken here and not
    // inside the branch below: a derivative asked for under non-uniform
    // control flow is undefined, and `rounding` is per-fragment.
    let aa = max(0.5 * fwidth(out), 0.0001);

    // The bottom two, for a surface that asks for them: the same
    // construction mirrored, the centre clamped along the bottom edge. With
    // `foot_corner` at zero `footing` is never true, `foot_depth` is `h - y`
    // exactly as before, and the hand's cloth is drawn as it always was.
    let r_foot = params.foot_corner;
    let footing = r_foot > 0.0 && y > h - r_foot;
    let foot_centre = vec2<f32>(clamp(across, r_foot, max(w - r_foot, r_foot)), h - r_foot);
    let foot_out = distance(vec2<f32>(across, y), foot_centre);
    let foot_aa = max(0.5 * fwidth(foot_out), 0.0001);
    let foot_depth = select(h - y, r_foot - foot_out, footing);

    // How far under the surface's own top edge this fragment lies — measured
    // from the **rounded** edge where there is one, which is the whole point.
    // `y` alone is the distance from the node's top *row*, and a lip drawn on
    // that is a straight band the corner then cuts off flat: the bright line
    // stopped dead about five pixels short of each end and left a blunt
    // corner behind it, which is the "seltsame Kante" the owner reported on
    // 14.09.2026. Measured before the change at 3008 x 1630: the lip ran from
    // x = 16 to the far edge and the arc left of it carried none of it.
    let depth = select(y, r - out, rounding);

    // A recessed well with a double tooled seam. Pixel widths stay the same
    // on a phone and an ultrawide; no texture or extra draw pass is needed.
    let seat = params.surface.y > 1.5;
    let rail = params.surface.y > 0.5 && !seat;
    let side = min(across, w - across);
    let foot = select(foot_depth, h + 1.0, params.surface.w > 0.5);
    // Negative w on the action rail is the drawer's half-width in UVs;
    // z is its centre. Suppress all tooling across the shared opening.
    let joined = params.surface.w < 0.0
        && abs(in.uv.x - params.surface.z) < -params.surface.w;
    let top_depth = select(depth, h + 1.0, joined);
    let frame_depth = min(top_depth, min(side, foot));
    let inset = abs(frame_depth - select(7.0, 2.5, seat || rail));
    let tooling = 1.0 - smoothstep(0.35, 1.15, inset);
    let edge_light = (1.0 - smoothstep(0.0, 2.0, frame_depth)) * 0.45;
    let engraving = max(tooling * select(0.30, 0.14, rail), edge_light);
    dye = mix(dye, params.lip.rgb, engraving);

    // Hand-only furniture: broad end caps, engraved diamonds and five tiny
    // mineral inserts along the foot. Their positions and colours never move.
    // Each stands behind a question for the strip it lies in: most of the
    // panel is in none of them.
    if params.surface.y < 0.5 {
        if side < 30.0 {
            let endcap = 1.0 - smoothstep(16.0, 30.0, side);
            dye = dye * (1.0 - endcap * 0.30);
            let seam = 1.0 - smoothstep(0.35, 1.1, abs(side - 12.0));
            dye = mix(dye, params.lip.rgb, seam * 0.44);
        }
        let shoulder = abs(y - (params.ramp.x + 8.0));
        if shoulder < 1.0 {
            let channel = 1.0 - smoothstep(0.35, 1.0, shoulder);
            let wings = smoothstep(38.0, 90.0, abs(x))
                * smoothstep(20.0, 36.0, side);
            dye = mix(dye, params.lip.rgb, channel * wings * 0.24);
        }
        let diamond = abs(side - 12.0) + abs(y - (params.ramp.x + 14.0));
        if diamond < 5.0 {
            let etch = 1.0 - smoothstep(0.4, 1.0, abs(diamond - 4.0));
            dye = mix(dye, params.lip.rgb, etch * 0.70);
        }
        // On the tooled line, or `surface.z` above it (a lobby panel).
        let off_the_line = abs(foot - 7.0 - params.surface.z);
        if off_the_line < 4.3 {
            // They stand further apart than they are wide, so the nearest is
            // the only one there can be.
            let place = clamp(round(x / 14.0), -2.0, 2.0);
            let cut = abs(x - place * 14.0) + off_the_line;
            let socket = 1.0 - smoothstep(3.2, 4.3, cut);
            let gem = 1.0 - smoothstep(1.7, 2.8, cut);
            dye = mix(dye, params.lip.rgb * 0.65, socket);
            dye = mix(dye, params.inlays[u32(place + 2.0)].rgb * 0.65, gem);
        }
    }

    // The lip: the one line on either surface, and the place the table stops.
    // Opaque on purpose, and painted here rather than left to `BorderColor`
    // because a `MaterialNode` is what draws this node and whether a border
    // survives on one is a question rather than a given.
    // `depth >= 0.0` is what keeps this off the skirt, whose `lip.w` is zero
    // and whose `lip.rgb` is therefore black: without it every fragment
    // *outside* the arc would satisfy `depth < 0` and the corner's own
    // anti-aliased rim would be painted black instead of dyed.
    let on_the_lip = select(0.0, 1.0, depth >= 0.0 && depth < params.lip.w && !joined);
    alpha = mix(alpha, 1.0, on_the_lip);

    // And the cut comes **after** the lip, because the lip writes an opaque
    // alpha: cutting first and lighting second would hand the corner's own
    // anti-aliasing back to the band that follows it round.
    //
    // The band is **one device pixel**, taken from the derivative rather than
    // written as a number, and that is what makes the lip one line rather than
    // two weights. It was `smoothstep(r - 1.0, r + 0.5, out)` — one and a half
    // *logical* pixels, three device pixels on this screen — and the straight
    // top edge is entirely inside that band, so the row the lip is drawn on
    // was faded to about half before it ever reached the frame. Measured at
    // 3008 x 1630: the lip along the straight edge composited to (35, 30, 19)
    // against `DIALOG_LINE`'s (55, 48, 31), while the same lip round the
    // corner — whose fragments are fully covered — came out at the full
    // (55, 48, 31). A corner brighter than the line it ends is the artefact
    // over again, so the fade is narrowed to where a fragment really does
    // straddle the edge.
    if rounding {
        alpha = alpha * (1.0 - smoothstep(r - aa, r + aa, out));
    }
    if footing {
        alpha = alpha * (1.0 - smoothstep(r_foot - foot_aa, r_foot + foot_aa, foot_out));
    }

    return vec4<f32>(
        mix(dye, params.lip.rgb, on_the_lip),
        clamp(alpha, 0.0, 1.0),
    );
}
