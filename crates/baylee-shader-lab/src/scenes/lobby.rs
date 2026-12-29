//! The lobby: its paintings, what lies on them, what the season hangs over
//! them, and what its pages are decorated with.

use std::path::PathBuf;

use baylee_client_core::passage;

use super::{Blend, Picture, Scene};

/// The paintings' size.
const MASTER: [f32; 2] = [2720.0, 1536.0];

fn asset(path: &str, colour: bool) -> Picture {
    Picture::File {
        path: PathBuf::from("crates/baylee-client/assets").join(path),
        colour,
        mips: false,
        repeats: false,
    }
}

/// One of the paintings, which the client gives their smaller copies.
fn painting(path: &str, colour: bool) -> Picture {
    Picture::File {
        path: PathBuf::from("crates/baylee-client/assets").join(path),
        colour,
        mips: true,
        repeats: false,
    }
}

/// Where a master lies in a 16:9 window.
fn master() -> [f32; 4] {
    let (wide, high) = (MASTER[0] / MASTER[1], 16.0f32 / 9.0);
    if wide > high {
        let share = wide / high;
        [(1.0 - share) * 0.5, 0.0, share, 1.0]
    } else {
        [0.0, 0.0, 1.0, high / wide]
    }
}

/// The home at rest: the lamp and the cards breathe, words stand on brass.
fn home(scene: Scene) -> Scene {
    scene
        .with("params.master", &master())
        .with(
            "params.shapes",
            &[0.606, 0.79, 0.2, 0.24, 0.45, 0.86, 0.1, 0.1],
        )
        .with(
            "params.powers",
            &[0.10, 0.08, 0.0, 0.0, 0.0, 0.0, 0.0, 0.35],
        )
        .with("params.since", &[33.0, 1.0, 0.0, 2.0])
        .with(
            "params.plates",
            &[
                700.0, 1300.0, 160.0, 60.0, 1300.0, 1250.0, 160.0, 60.0, 2100.0, 1300.0, 160.0,
                60.0,
            ],
        )
        .with(
            "params.turns",
            &[1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0],
        )
        .with("params.band", &[1074.0, 462.0, 1.0, 0.0])
        .with("params.ribbon", &[0.5, 0.6, 0.8, 1.0])
}

fn paintings() -> Vec<Scene> {
    let film = |size: [u32; 2], bytes: u8| Picture::Numbers {
        size,
        format: wgpu::TextureFormat::R8Unorm,
        levels: 1,
        repeats: false,
        bytes: (0..size[0] * size[1])
            .map(|at| bytes.wrapping_add((at % 61) as u8))
            .collect(),
    };
    vec![
        home(Scene::new(
            "home",
            "baylee_client/lobby/home/scene.wesl",
            [3840, 2160],
        ))
        // One pixel of a 4K window is less than one of the painting; the
        // window's height is written in by `View`.
        .with("params.look", &[1.0, 1.0, 1.0, MASTER[1] / 2160.0])
        .picture("master_picture", painting("scenes/lobby/master.webp", true))
        .picture("lit_picture", painting("scenes/lobby/lit.webp", true))
        .picture("left_wing", painting("scenes/lobby/wing-left.webp", true))
        .picture("right_wing", painting("scenes/lobby/wing-right.webp", true))
        .picture("shapes", painting("scenes/lobby/things.webp", false)),
        // The same where the window is smaller than the painting, and much smaller.
        home(Scene::new(
            "home-small",
            "baylee_client/lobby/home/scene.wesl",
            [1920, 1080],
        ))
        .with("params.look", &[1.0, 1.0, 1.0, MASTER[1] / 1080.0])
        .picture("master_picture", painting("scenes/lobby/master.webp", true))
        .picture("lit_picture", painting("scenes/lobby/lit.webp", true))
        .picture("left_wing", painting("scenes/lobby/wing-left.webp", true))
        .picture("right_wing", painting("scenes/lobby/wing-right.webp", true))
        .picture("shapes", painting("scenes/lobby/things.webp", false)),
        home(Scene::new(
            "home-phone",
            "baylee_client/lobby/home/scene.wesl",
            [960, 540],
        ))
        .with("params.look", &[1.0, 1.0, 1.0, MASTER[1] / 540.0])
        .picture("master_picture", painting("scenes/lobby/master.webp", true))
        .picture("lit_picture", painting("scenes/lobby/lit.webp", true))
        .picture("left_wing", painting("scenes/lobby/wing-left.webp", true))
        .picture("right_wing", painting("scenes/lobby/wing-right.webp", true))
        .picture("shapes", painting("scenes/lobby/things.webp", false)),
        Scene::new(
            "vista",
            "baylee_client_table/shaders/vista.wesl",
            [3840, 2160],
        )
        .with("params.view", &[0.0, 0.0, 16.0 / 9.0, 0.0])
        .with("params.panel", &[0.9, 0.5, 0.3, 0.3])
        .with("params.gate_b", &[0.0, 0.0, 0.0, 1.0])
        .with("params.air", &[0.0, 0.0, 1.0, 0.0])
        .with("params.moving", &[1.0, 0.0, 0.0, 0.0])
        .picture("sanctuary", asset("scenes/tavern-lobby.png", true))
        .picture("loop_y", film([3840, 2160], 90))
        .picture("loop_u", film([1920, 1080], 110))
        .picture("loop_v", film([1920, 1080], 120))
        .picture("first_y", film([3840, 2160], 90))
        .picture("first_u", film([1920, 1080], 110))
        .picture("first_v", film([1920, 1080], 120)),
        // The film alone, which is what a phone shows.
        Scene::new(
            "vista-film",
            "baylee_client_table/shaders/vista.wesl",
            [3840, 2160],
        )
        .with("params.view", &[0.0, 0.0, 16.0 / 9.0, 0.0])
        .with("params.panel", &[0.9, 0.5, 0.3, 0.3])
        .with("params.gate_b", &[0.0, 0.0, 0.0, 1.0])
        .with("params.air", &[0.0, 0.0, 1.0, 0.0])
        .with("params.moving", &[1.0, 1.0, 0.0, 0.0])
        .picture("sanctuary", asset("scenes/tavern-lobby.png", true))
        .picture("loop_y", film([3840, 2160], 90))
        .picture("loop_u", film([1920, 1080], 110))
        .picture("loop_v", film([1920, 1080], 120))
        .picture("first_y", film([3840, 2160], 90))
        .picture("first_u", film([1920, 1080], 110))
        .picture("first_v", film([1920, 1080], 120)),
        Scene::new(
            "book-page",
            "baylee_client/lobby/profilebook/leaf.wesl",
            [3840, 2160],
        )
        .with("params.master", &master())
        .with("params.look", &[0.0, 1.0, MASTER[1] / 2160.0, 0.0])
        .picture("plate", painting("scenes/lobby/book.webp", true)),
        Scene::new(
            "book-leaf",
            "baylee_client/lobby/profilebook/leaf.wesl",
            [3840, 2160],
        )
        .with("params.master", &master())
        .with("params.look", &[1.0, 0.0, MASTER[1] / 2160.0, 1.0])
        .with("params.leaves", &[0.3, 0.0, 0.0, 0.0])
        .picture("plate", painting("scenes/lobby/book.webp", true)),
    ]
}

fn season() -> Vec<Scene> {
    let mut lights = Vec::new();
    let mut colours = Vec::new();
    let mut cells = vec![[255u8; 16]; 72];
    for n in 0..64u8 {
        let turn = f32::from(n) * 0.618_034;
        let y = 0.1 + 0.85 * f32::from(n) / 64.0;
        let x = 0.25 + (turn.fract() - 0.5) * 0.5 * y;
        let (kind, size) = match n % 8 {
            0 | 1 => (0.0, 0.012),
            2 | 3 => (1.0, 0.03),
            _ => (2.0, 0.005),
        };
        lights.extend([x, y, size, kind + turn.fract() * 0.9]);
        colours.extend([1.0, 0.7, 0.3, 1.0]);
        // As `tree.rs` files them: every part its light reaches.
        let reach = size * if kind == 0.0 { 17.0 } else { 7.0 };
        for (at, cell) in cells.iter_mut().enumerate() {
            let (column, row) = ((at % 6) as f32, (at / 6) as f32);
            let middle = [(column + 0.5) / 12.0, (row + 0.5) / 12.0];
            let near =
                (middle[0] - x).abs() < reach + 0.042 && (middle[1] - y).abs() < reach + 0.042;
            if near && let Some(free) = cell.iter_mut().find(|slot| **slot == 255) {
                *free = n;
            }
        }
    }
    let cells: Vec<u32> = cells
        .as_flattened()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|four| u32::from_le_bytes(*four))
        .collect();
    let glimmers = "scenes/lobby/holiday/christmas-glimmer.webp";
    let mut shells = Vec::new();
    for n in 0..24u8 {
        let begins = 36.0 + f32::from(n % 6) * 0.5;
        let live = n < 5;
        let over = if live { begins + 3.0 } else { 1.0 };
        shells.extend([begins - 1.2, if live { begins } else { 0.0 }, over, 0.37]);
        shells.extend([0.5, 1.0, 0.2 + 0.25 * f32::from(n), 0.3]);
        shells.extend([0.22, f32::from(n % 5), 1.0, 0.8]);
        shells.extend([1.0, 0.5, 0.2, 1.0, 0.3, 0.6, 1.0, 1.0]);
    }
    vec![
        Scene::new(
            "snow-outside",
            "baylee_client/lobby/season/snow.wesl",
            [3840, 2160],
        )
        .blend(Blend::Premultiplied)
        .with("params.look", &[1.0, 1.0, 1.0, 1.0])
        .with("params.size", &[16.0 / 9.0, 1.0 / 2160.0, 0.0, 0.2])
        .with("params.fades", &[2.0, 3.0, 0.0, 0.0])
        .with("params.quiet", &[0.7, 0.3, 0.8, 0.45, 1.0, 0.35, 1.1, 0.5])
        .with(
            "params.panels",
            &[
                1.2, 0.2, 0.45, 0.3, 1.2, 0.55, 0.45, 0.1, 0.1, 0.05, 0.3, 0.05,
            ],
        )
        .with(
            "params.rims",
            &[0.012, 0.0, 0.0, 0.0, 0.012, 0.0, 0.0, 0.0, 0.01],
        )
        .picture("picture", asset("scenes/lobby/holiday/snow.webp", true)),
        Scene::new(
            "snow-inside",
            "baylee_client/lobby/season/snow.wesl",
            [3840, 2160],
        )
        .blend(Blend::Premultiplied)
        .with("params.look", &[1.0, 1.0, 1.0, 0.0])
        .with("params.size", &[16.0 / 9.0, 1.0 / 2160.0, 0.05, 1.0])
        .with("params.warm", &[0.9, 0.6, 1.2, 0.95])
        .with("params.fades", &[0.2, 0.2, 0.2, 0.4])
        .with("params.quiet", &[0.7, 0.3, 0.8, 0.45, 1.0, 0.35, 1.1, 0.5])
        .picture("picture", asset("scenes/lobby/holiday/frost.webp", true)),
        Scene::new("tree", "baylee_client/lobby/season/tree.wesl", [900, 1700])
            .blend(Blend::Premultiplied)
            .with("params.node", &[0.0, 0.0, 900.0, 1700.0])
            .with("params.tree", &[25.0, 0.0, 850.0, 1700.0])
            .with("params.around", &[0.0, 0.0, 900.0, 1700.0])
            .with("params.look", &[1.0, 1.0, 0.0006, 0.0003])
            .with("params.glimmer", &[1.0, 1.0, 60.0, 4.0])
            .with("params.lights", &lights)
            .with("params.colours", &colours)
            .bits("params.cells", &cells)
            .picture(
                "tree_picture",
                painting("scenes/lobby/holiday/christmas.webp", true),
            )
            .picture("around_picture", Picture::Painting([450, 850]))
            .picture("front_picture", Picture::Painting([450, 850]))
            .picture("shining_picture", painting(glimmers, false)),
        Scene::new(
            "fireworks",
            "baylee_client/lobby/season/sky.wesl",
            [3840, 1200],
        )
        .blend(Blend::Premultiplied)
        .with("params.sky", &[0.0, 0.0, 1.0, 1.0])
        .with("params.look", &[3.2, 1.0, 0.0016, 1.0])
        .with("params.show", &[0.0, 10.0, 90.0, 0.4])
        .with("params.shells", &shells)
        .picture("people_picture", Picture::Painting([64, 64]))
        .picture("tree_picture", Picture::Painting([64, 64])),
        Scene::new(
            "advent-door",
            "baylee_client/lobby/advent/door.wesl",
            [420, 520],
        )
        .busy(24.0)
        .with("u.anim", &[37.0, 0.0, 0.0, 1.0])
        .with("u.flags", &[1.0, 0.0, 0.0, 7.0]),
        Scene::new(
            "advent-door-opened",
            "baylee_client/lobby/advent/door.wesl",
            [420, 520],
        )
        .busy(24.0)
        .with("u.anim", &[37.0, 0.0, 0.0, 1.0])
        .with("u.flags", &[3.0, 1.0, 0.0, 6.0]),
        Scene::new(
            "advent-snow",
            "baylee_client/lobby/advent/light.wesl",
            [3840, 2160],
        )
        .with("params", &[37.0, 1.0, 0.0, 2.0]),
        Scene::new(
            "advent-plaque",
            "baylee_client/lobby/advent/light.wesl",
            [1100, 260],
        )
        .with("params", &[37.0, 1.0, 1.0, 1.0]),
    ]
}

fn pages() -> Vec<Scene> {
    let metal = [0.76f32, 0.56, 0.14, 1.0];
    let gem = [0.2f32, 0.5, 0.9, 1.0];
    let frame = |name, tier| {
        Scene::new(
            name,
            "baylee_client_table/shaders/deck_frame.wesl",
            [560, 420],
        )
        .busy(16.0)
        .bits("params.tier", &[tier])
        .with("params.motion", &[1.0])
        .with("params.scale", &[2.0])
        .with("params.halo", &[if tier >= 7 { 8.0 } else { 0.0 }])
        .with("params.room", &[10.0])
    };
    let aura = |name, mode, size| {
        Scene::new(name, "baylee_client_table/shaders/ranked_aura.wesl", size)
            .with("params.accent", &[0.8, 0.4, 0.1, 1.0])
            .with("params.secondary", &[0.9, 0.8, 0.4, 1.0])
            .with("params.mode", &[mode])
            .with("params.intensity", &[1.0])
            .with("params.motion", &[1.0])
            .with("params.boost", &[0.6])
            .with("params.scale", &[2.0])
    };
    let badge = |name, size, kind: [u32; 4]| {
        Scene::new(name, "baylee_client_table/rank_art/surface.wesl", size)
            .bits("params.kind", &kind)
            .with("params.timing", &[8.0, 1.0, 0.0, 0.0])
            .with("params.metal", &metal)
            .with("params.gem", &gem)
            .picture("painting", Picture::Painting([512, 512]))
    };
    let fallen = passage::fall(16.0 / 9.0, 37.0, 0.0, 0.0);
    let falling = passage::fall(16.0 / 9.0, 37.0, 0.5, 0.0);
    vec![
        Scene::new(
            "loading-login",
            "baylee_client/shaders/loading.wesl",
            [3840, 2160],
        )
        .with("p.scene", &[16.0 / 9.0, 37.0, 0.0, 0.0])
        .with("p.state", &[1.0, 0.0, 0.5, 0.44])
        .with("p.login", &[0.12, 0.3, 0.0, 0.16]),
        Scene::new(
            "loading-table",
            "baylee_client/shaders/loading.wesl",
            [3840, 2160],
        )
        .with("p.scene", &[16.0 / 9.0, 37.0, 0.0, 0.0])
        .with("p.state", &[1.0, 1.0, 1.0, 5.0])
        .with("p.login", &[1.0, 1.0, 0.0, 0.0])
        .with("p.motes", fallen.motes.as_flattened())
        .bits("p.lanes", fallen.lanes.as_flattened()),
        Scene::new(
            "loading-table-leaving",
            "baylee_client/shaders/loading.wesl",
            [3840, 2160],
        )
        .with("p.scene", &[16.0 / 9.0, 37.0, 0.5, 0.0])
        .with("p.state", &[3.0, 1.0, 0.0, 11.0])
        .with("p.login", &[1.0, 1.0, 0.0, 0.0])
        .with("p.motes", falling.motes.as_flattened())
        .bits("p.lanes", falling.lanes.as_flattened()),
        Scene::new(
            "ambience",
            "baylee_client_table/shaders/ambience.wesl",
            [3840, 2160],
        )
        .with("params.low", &[0.01, 0.014, 0.024, 1.0])
        .with("params.high", &[0.06, 0.09, 0.14, 1.0])
        .with("params.energy", &[1.0])
        .with("params.seed", &[2.7])
        .with("params.aspect", &[16.0 / 9.0]),
        Scene::new(
            "ambience-header",
            "baylee_client_table/shaders/ambience.wesl",
            [3840, 128],
        )
        .with("params.low", &[0.01, 0.014, 0.024, 0.9])
        .with("params.high", &[0.06, 0.09, 0.14, 0.9])
        .with("params.energy", &[1.0])
        .with("params.aspect", &[30.0])
        .with("params.pad", &[1.0]),
        Scene::new(
            "ambience-glass",
            "baylee_client_table/shaders/ambience.wesl",
            [900, 1500],
        )
        .with("params.low", &[0.01, 0.014, 0.024, 0.7])
        .with("params.high", &[0.06, 0.09, 0.14, 0.7])
        .with("params.energy", &[1.0])
        .with("params.aspect", &[0.6])
        .with("params.pad", &[2.0]),
        frame("deck-frame-low", 2),
        frame("deck-frame-gold", 7),
        frame("deck-frame-top", 11),
        aura("aura-search", 0.0, [1100, 180]),
        aura("aura-found", 1.0, [1500, 900]),
        aura("aura-plaque", 3.0, [1100, 180]),
        Scene::new(
            "rank-glow",
            "baylee_client_table/shaders/rank_glow.wesl",
            [900, 900],
        )
        .with("params.metal", &metal)
        .with("params.gem", &gem)
        .with("params.timing", &[8.0, 1.0, 1.4, 0.7])
        .picture("painting", Picture::Painting([512, 512])),
        badge("rank-badge", [640, 640], [7, 1, 0, 0]),
        badge("rank-engraving", [96, 96], [7, 1, 0, 2]).busy(12.0),
        Scene::new(
            "insignia",
            "baylee_client_table/shaders/insignia.wesl",
            [160, 160],
        )
        .busy(4.0)
        .with("params.metal", &metal)
        .with("params.gem", &gem)
        .with("params.shape", &[7.0, 1.0, 1.0, 1.0]),
        Scene::new(
            "item-art",
            "baylee_client_table/itemart/ui.wesl",
            [220, 220],
        )
        .busy(12.0)
        .with("params.metal", &metal)
        .with("params.gem", &gem)
        .with("params.shape", &[3.0, 2.0, 1.0, 0.0])
        .with("params.atlas", &[0.0, 0.0, 0.25, 0.25])
        .with("params.clip", &[0.0, 0.0, 0.25, 0.25])
        .picture("portrait", Picture::Painting([1024, 1024])),
        Scene::new(
            "challenge-art",
            "baylee_client_table/shaders/challenge_art.wesl",
            [900, 420],
        )
        .busy(2.0)
        .with("scene", &[37.0, 1.0, 2.0, 1.0]),
        Scene::new("reward", "baylee_client/reward/insignia.wesl", [500, 500])
            .with("stamp", &[1.0, 1.0, 1.0, 1.0]),
        Scene::new(
            "elimination",
            "baylee_client_table/shaders/elimination.wesl",
            [3840, 2160],
        )
        .with("source", &[0.5, 0.4, 0.4, 1.7]),
        Scene::new(
            "finale",
            "baylee_client_table/shaders/finale.wesl",
            [3840, 2160],
        )
        .with("cue", &[0.5, 1.0, 1.7, 1.0]),
        Scene::new(
            "donate",
            "baylee_client_table/shaders/donate_aura.wesl",
            [260, 90],
        )
        .with("params.rose", &[0.9, 0.3, 0.4, 1.0])
        .with("params.gold", &[0.9, 0.7, 0.3, 1.0])
        .with("params.motion", &[1.0]),
        Scene::new(
            "sheen",
            "baylee_client_table/shaders/kit_sheen.wesl",
            [420, 96],
        )
        .busy(20.0)
        .with("params.light", &[0.9, 0.8, 0.6, 1.0])
        .with("params.hover", &[1.0])
        .with("params.glow", &[0.5])
        .with("params.sweep", &[0.5]),
    ]
}

pub(super) fn scenes() -> Vec<Scene> {
    let mut all = paintings();
    all.extend(season());
    all.extend(pages());
    all
}
