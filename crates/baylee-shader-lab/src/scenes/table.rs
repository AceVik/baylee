//! The table: its felt under every dressing it wears.

use baylee_client_core::feltcut::CutField;
use baylee_client_core::feltveins::VeinTable;
use baylee_client_core::feltwarp::WarpField;
use baylee_client_core::tilenoise::{LEVELS, SIDE, texel, with_levels};

use super::{Blend, Picture, Scene, Shape};

/// A duel's slab, and a table of eight.
const DUEL: [f32; 2] = [38.0, 24.0];
const EIGHT: [f32; 2] = [120.0, 66.0];

/// `TablePattern::from_seed`'s form: an offset, a turn and a scale, each in
/// 256ths.
const PATTERN: [f32; 4] = [131.5, 17.25, 64.0, 128.0];

/// The picture of noise the client paints at start.
pub(super) fn noise() -> Picture {
    let texels = (0..SIDE)
        .flat_map(|y| (0..SIDE).flat_map(move |x| texel(x, y)))
        .collect();
    Picture::Numbers {
        size: [SIDE as u32; 2],
        format: wgpu::TextureFormat::Rgba8Unorm,
        levels: LEVELS,
        repeats: true,
        bytes: with_levels(texels),
    }
}

fn felt(name: &'static str, span: [f32; 2], theme: [f32; 4]) -> Scene {
    let veins = VeinTable::for_table(span, PATTERN);
    let warp = WarpField::for_table(span, PATTERN);
    let cut = CutField::over(PATTERN, &warp, &veins);
    let halves = |numbers: &[f32]| -> Vec<u8> {
        numbers
            .iter()
            .flat_map(|value| half::f16::from_f32(*value).to_le_bytes())
            .collect()
    };
    let offsets = veins.offsets.map(|pair| pair.map(|value| value as f32));
    let mut tints = Vec::new();
    for tint in [[0.85, 0.55, 0.30, 1.0], [0.30, 0.55, 0.85, 1.0]] {
        tints.extend(tint);
    }
    Scene::new(name, "baylee_client_table/shaders/felt.wesl", [3840, 2160])
        .constant("TABLE_THEME", theme[0] as u32)
        .on(Shape::Slab(span))
        .blend(Blend::Opaque)
        .with("params.wash", &[0.95, 0.62, 0.30, 0.62])
        .with("params.source", &[0.0, -6.0, 0.0, 1.0])
        .with("params.ambient", &[0.92, 0.95, 1.02, 0.7])
        .with("params.flames", &[0.4, 0.8, 0.1, 0.6])
        .with("params.flames_tail", &[0.3, 0.0, 1.0, 0.0])
        .with("params.span", &span)
        .with("params.corner", &[span[1] * 0.065])
        .with("params.rail", &[0.55])
        .with("params.motion", &[1.0])
        .with("params.gain", &[1.8])
        .with("params.thickness", &[0.9])
        .with("params.seats", &[2.0])
        .with("params.pattern", &PATTERN)
        .with("params.veins", offsets.as_flattened())
        .with("params.hands", &[0.0, -1.0, 0.0, 1.0])
        .with("params.dial", &[1.0, 0.0, -100.0, -100.0])
        .with("params.pulse", &[-100.0, 0.0, 1.0, 0.0])
        .with("params.jewels", &[0.0, -1.0, 0.0, 1.0])
        .with("params.tints", &tints)
        .with("params.warp", &warp.rect())
        .with("params.theme", &theme)
        .picture(
            "vein_points",
            Picture::Numbers {
                size: [veins.width, veins.height],
                format: wgpu::TextureFormat::Rgba32Uint,
                levels: 1,
                repeats: false,
                bytes: veins
                    .texels
                    .as_flattened()
                    .iter()
                    .flat_map(|word| word.to_le_bytes())
                    .collect(),
            },
        )
        .picture(
            "warp_field",
            Picture::Numbers {
                size: [warp.width, warp.height],
                format: wgpu::TextureFormat::Rgba16Float,
                levels: 1,
                repeats: false,
                bytes: halves(warp.texels.as_flattened()),
            },
        )
        .picture(
            "cut_field",
            Picture::Numbers {
                size: [cut.width, cut.height],
                format: wgpu::TextureFormat::R16Float,
                levels: cut.levels.len() as u32,
                repeats: false,
                bytes: cut.levels.iter().flat_map(|level| halves(level)).collect(),
            },
        )
        .picture("noise_tile", noise())
        .picture("plane_still", Picture::Painting([1280, 720]))
        .picture("prior_still", Picture::Painting([1280, 720]))
        .picture("film_y", Picture::Painting([1280, 720]))
        .picture("film_u", Picture::Painting([640, 360]))
        .picture("film_v", Picture::Painting([640, 360]))
}

pub(super) fn scenes() -> Vec<Scene> {
    let mut unbaked = felt("felt-unbaked", DUEL, [0.0; 4]);
    for (name, values) in &mut unbaked.values {
        if *name == "params.warp" {
            *values = super::Values::F(vec![0.0; 4]);
        }
    }
    let mut all = vec![
        felt("felt", DUEL, [0.0; 4]),
        felt("felt-plane", DUEL, [4.0, 0.0, 0.0, 0.0]).with("params.world", &[1.0, 1.0, 0.0, 1.0]),
        felt("felt-passage", DUEL, [4.0, 0.0, 0.0, 0.0])
            .with("params.world", &[0.5, 0.0, 0.0, 0.0]),
        unbaked,
        felt("felt-low", DUEL, [0.0; 4]).with("params.flat", &[1.0]),
        felt("felt-eight", EIGHT, [0.0; 4]),
        felt("felt-advent", DUEL, [1.0, 1.0, 12.0, 0.0]),
        felt("felt-paper", DUEL, [2.0, 1.0, 0.0, 0.0]),
        felt("felt-silver", DUEL, [2.0, 1.0, 4.0, 0.0]),
        felt("felt-champion", DUEL, [2.0, 1.0, 10.0, 0.0]),
        felt("felt-town", DUEL, [3.0, 1.0, 0.0, 0.0]),
        felt("felt-forest", DUEL, [3.0, 1.0, 1.0, 0.0]),
        felt("felt-vault", DUEL, [3.0, 1.0, 2.0, 0.0]),
    ];
    all.extend(lying());
    all
}

/// The mark atlas's place: a row of soft shapes, near enough for a time.
fn atlas() -> Picture {
    Picture::Painting([34 * 96, 96])
}

/// A seat's mat on the duel's table.
fn mat(name: &'static str, turn: f32) -> Scene {
    let size = [34.0, 9.6];
    Scene::new(name, "baylee_client_table/shaders/mat.wesl", [3840, 2160])
        .on(Shape::Lying([0.0, -5.6], [size[0] * 0.5, size[1] * 0.5]))
        .busy(2.0)
        .with("params.accent", &[0.85, 0.45, 0.20, 0.78])
        .with("params.size", &size)
        .with("params.corner", &[0.18])
        .with("params.rim", &[0.11])
        .with("params.on_turn", &[turn])
        .with("params.motion", &[1.0])
        .with("params.ledge_outer", &[1.0])
        .picture("artwork", Picture::Painting([1536, 512]))
        .picture("engravings", Picture::Painting([2048, 640]))
}

/// A card lying on the duel's table, as large as there.
fn card(name: &'static str, finish: u32) -> Scene {
    Scene::new(name, "baylee_client_table/shaders/card.wesl", [228, 318])
        .blend(Blend::Opaque)
        .busy(40.0)
        .bits("params.finish", &[finish])
        .with("params.has_art", &[1.0])
        .with("params.strength", &[1.0])
        .with("params.motion", &[1.0])
        .with("params.tint", &[0.05, 0.06, 0.08, 1.0])
        .picture("art", Picture::Painting([488, 680]))
        .picture("engravings", Picture::Painting([2048, 640]))
}

fn lying() -> Vec<Scene> {
    let ui = |name, finish| {
        Scene::new(
            name,
            "baylee_client_table/shaders/card_ui.wesl",
            [900, 1257],
        )
        .bits("params.finish", &[finish])
        .with("params.has_art", &[1.0])
        .with("params.strength", &[1.0])
        .with("params.motion", &[1.0])
        .with("params.tint", &[0.05, 0.06, 0.08, 1.0])
        .picture("art", Picture::Painting([745, 1040]))
    };
    let shell = |name, ward| {
        Scene::new(
            name,
            "baylee_client_table/shaders/shell_ui.wesl",
            [274, 364],
        )
        .busy(6.0)
        .with("params.quad", &[-0.1, -0.1, 1.1, 1.4968])
        .bits("params.kind", &[1])
        .with("params.motion", &[1.0])
        .bits("params.ward", &[ward])
        .bits("params.layers", &[1])
        .with("params.margin", &[0.1])
    };
    vec![
        mat("mat", 0.0),
        mat("mat-turn", 1.0),
        mat("mat-art", 1.0)
            .bits("decoration", &[3, 0, 0, 0])
            .with("viewport", &[0.0, 0.05, 1.0, 0.9]),
        card("card", 0),
        card("card-foil", 1),
        card("card-galaxy", 5),
        card("card-asleep", 0).bits("params.veil", &[4]),
        card("card-text", 0).with("params.has_art", &[0.0]).bits(
            "params.face",
            &[1 | (1 << 4) | (1 << 8) | (4 << 12) | (50 << 16) | (44 << 24)],
        ),
        ui("card-ui", 0),
        ui("card-ui-foil", 1),
        ui("card-ui-hand", 0).sized([300, 419]).busy(7.0),
        Scene::new(
            "floor",
            "baylee_client_table/shaders/floor.wesl",
            [274, 364],
        )
        .blend(Blend::Premultiplied)
        .busy(8.0)
        .bits("params.glow", &[8])
        .with("params.motion", &[1.0]),
        Scene::new("marks", "baylee_client_table/shaders/marks.wesl", [170, 28])
            .busy(12.0)
            .bits("params.bits", &[0b1_0010_0000_0101])
            .with("params.motion", &[1.0])
            .with("params.quad", &[0.5, 0.129])
            .picture("marks", atlas()),
        Scene::new("badge", "baylee_client_table/shaders/badge.wesl", [100, 60])
            .busy(8.0)
            .with("params.quad", &[0.6, -0.1, 1.05, 0.2])
            .bits("params.count", &[12])
            .with("params.right", &[1.02])
            .with("params.top", &[-0.04])
            .picture("marks", atlas()),
        Scene::new("plate", "baylee_client_table/shaders/plate.wesl", [56, 34])
            .busy(20.0)
            .with("params.quad", &[0.236, 0.139])
            .bits("params.word", &[(1 << 30) | (132 << 20) | (132 << 10) | 1])
            .picture("marks", atlas()),
        shell("shell-indestructible", 1),
        shell("shell-defender", 2),
        shell("shell-hexproof", 4),
        shell("shell-shroud", 8),
        shell("shell-protection", 16 | (3 << 6)),
        Scene::new(
            "arrow",
            "baylee_client_table/shaders/arrow.wesl",
            [1300, 700],
        )
        .busy(2.0)
        .with("params.color", &[0.9, 0.3, 0.2, 1.0])
        .with("params.box_size", &[5.32, 2.86])
        .with("params.chord", &[5.0])
        .with("params.bulge", &[0.9])
        .with("params.width", &[0.032])
        .with("params.head_width", &[0.128])
        .with("params.head_frac", &[0.13])
        .with("params.dashes", &[9.0])
        .with("params.speed", &[0.6])
        .with("params.motion", &[1.0]),
        Scene::new(
            "frontal-skirt",
            "baylee_client_table/shaders/frontal.wesl",
            [3840, 420],
        )
        .with("params.dye", &[0.008, 0.011, 0.019, 0.30])
        .with("params.lip", &[0.25, 0.18, 0.08, 0.0])
        .with("params.ramp", &[40.0, 0.88, 0.92, 0.0])
        .with("params.grain", &[0.04])
        .with("params.energy", &[1.0])
        .with("params.aspect", &[3840.0 / 420.0])
        .with("params.height", &[210.0])
        .with("params.corner", &[10.0]),
        Scene::new(
            "frontal-rail",
            "baylee_client_table/shaders/frontal.wesl",
            [1600, 80],
        )
        .busy(2.0)
        .with("params.dye", &[0.008, 0.011, 0.019, 0.20])
        .with("params.lip", &[0.25, 0.18, 0.08, 1.0])
        .with("params.ramp", &[40.0, 0.86, 0.86, 0.02])
        .with("params.grain", &[0.012])
        .with("params.energy", &[1.0])
        .with("params.aspect", &[20.0])
        .with("params.height", &[40.0])
        .with("params.corner", &[10.0])
        .with("params.surface", &[0.0, 1.0, 0.0, 0.0]),
        Scene::new(
            "chat-glass",
            "baylee_client_table/shaders/chat_glass.wesl",
            [760, 1300],
        )
        .with("params.light", &[0.6, 0.7, 0.9, 1.0])
        .with("params.arrived", &[37.0])
        .with("params.motion", &[1.0]),
        Scene::new(
            "table-palette",
            "baylee_client_table/rank_art/table_palette.wesl",
            [640, 180],
        )
        .busy(2.0)
        .with("params.trim", &[3.0, 8.0, 0.0, 0.7])
        .with("params.metal", &[0.8, 0.6, 0.2, 1.0])
        .with("params.gem", &[0.2, 0.5, 0.9, 1.0])
        .with("params.signals", &[1.0, 0.0, 1.0, 1.0])
        .picture("engraving", Picture::Painting([2048, 640])),
    ]
}
