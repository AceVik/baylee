//! The dice of `baylee-dice`, each a scene of its own: the die and its
//! shadow, seen as the duel's camera sees the table, anywhere on a sheet.

use std::sync::OnceLock;

use baylee_dice::atlas::{Baker, SIGNS, Sheet};
use baylee_dice::look::{Finish, Kind};
use baylee_dice::skin::skin;
use baylee_dice::throw::{Ask, Body, Path};
use baylee_dice::{Look, Marks, Shape as Solidus, Solid};
use glam::{Quat, Vec2, Vec3, Vec4};

use crate::bench::Corner;
use crate::scenes::{Blend, Picture, Scene, Shape};

/// The figures' font: the client's own bold one.
const FIGURES: &[u8] = include_bytes!("../../baylee-client/assets/fonts/AlegreyaSans-Bold.ttf");
/// The upkeep dice's drawings.
const UPKEEP: &[u8] = include_bytes!("../../baylee-client-table/src/upkeep_dice/UpkeepDice.ttf");

const SHADER: &str = "baylee_dice/dice.wesl";

/// How many of its radii the camera stands away from a die on a 16:9
/// duel's table.
const AWAY: f32 = 50.0;
/// How far the duel's camera leans.
const LEAN: f32 = 0.62;

/// One die on a sheet.
#[derive(Clone, Copy, Debug)]
pub struct Lying {
    /// Its shape.
    pub shape: Solidus,
    /// What it is made of.
    pub look: Look,
    /// What is written on it.
    pub marks: Marks,
    /// What it shows.
    pub result: u8,
    /// Seconds into its throw, or none where it lies.
    pub seconds: Option<f32>,
    /// How far it is turned on the felt.
    pub yaw: f32,
    /// The foot of its middle on the sheet, in pixels.
    pub at: [f32; 2],
    /// Its radius in pixels.
    pub radius: f32,
}

fn sheet(marks: Marks) -> Sheet {
    if marks == Marks::Upkeep {
        Sheet::Upkeep
    } else {
        Sheet::Plain
    }
}

fn baked(sheet: Sheet) -> Picture {
    static PLAIN: OnceLock<Picture> = OnceLock::new();
    static OWN: OnceLock<Picture> = OnceLock::new();
    let (held, drawings) = match sheet {
        Sheet::Plain => (&PLAIN, SIGNS),
        Sheet::Upkeep => (&OWN, UPKEEP),
    };
    held.get_or_init(|| {
        let mut baker = Baker::new(sheet, FIGURES, drawings).expect("two fonts");
        while baker.step() {}
        let baked = baker.finish();
        Picture::Numbers {
            size: [baked.width as u32, baked.height as u32],
            format: wgpu::TextureFormat::Rg8Unorm,
            levels: 1,
            repeats: false,
            bytes: baked.texels,
        }
    })
    .clone()
}

/// The camera over one die, and where the die stands on the sheet.
struct Eye {
    at: Vec3,
    up: Vec3,
    back: Vec3,
    scale: Vec2,
    middle: Vec2,
}

impl Eye {
    fn over(lying: &Lying, size: [u32; 2]) -> Self {
        let size = Vec2::new(size[0] as f32, size[1] as f32);
        let back = Vec3::new(0.0, 1.0, LEAN).normalize();
        let on = Vec2::from_array(lying.at) / size;
        Self {
            at: back * AWAY,
            up: back.cross(Vec3::X),
            back,
            scale: Vec2::splat(2.0 * lying.radius * AWAY) / size,
            middle: Vec2::new(on.x * 2.0 - 1.0, 1.0 - on.y * 2.0),
        }
    }

    fn project(&self, world: Vec3) -> [f32; 4] {
        let from = world - self.at;
        let far = -from.dot(self.back);
        let flat = Vec2::new(from.x, from.dot(self.up)) * self.scale + self.middle * far;
        [flat.x, flat.y, far * 0.5, far]
    }
}

/// A die's shadow and the die, to be drawn in this order on a sheet of
/// `size`.
#[must_use]
pub fn lying(lying: &Lying, size: [u32; 2]) -> [Scene; 2] {
    let sheet = sheet(lying.marks);
    let body = Body::new(Solid::new(lying.shape), lying.look.paint().rounding());
    let ask = Ask {
        target: Quat::from_rotation_y(lying.yaw) * lying.marks.shown(body.solid(), lying.result),
        side: 1.0,
        variant: u32::from(lying.result),
        late: 0.0,
    };
    let path = Path::new(&body, &ask);
    let pose = path.at(&body, lying.seconds.unwrap_or(9.0));
    let eye = Eye::over(lying, size);
    let finish = Finish::die(&lying.look.paint(), &body, sheet);

    let mut fallen = finish.shadow();
    let (middle, width) = fallen.fall(&body, &pose, Quat::IDENTITY, 1.0, 1.0);
    let foot = pose.position.with_y(0.0) + Vec3::new(middle.x, 0.0, middle.y);
    let ground = |u: f32, v: f32| Corner {
        clip: eye.project(foot + Vec3::new(u - 0.5, 0.0, v - 0.5) * width),
        uv: [u, v],
        rim_cell: [-1.0; 2],
        ..Corner::default()
    };
    let quad = [
        (0.0, 0.0),
        (0.0, 1.0),
        (1.0, 0.0),
        (1.0, 0.0),
        (0.0, 1.0),
        (1.0, 1.0),
    ]
    .map(|(u, v)| ground(u, v));

    let skin = skin(body.solid(), lying.marks, body.rounding(), |mark| {
        sheet.cell(mark)
    });
    let own = pose.rotation.inverse() * (eye.at - pose.position);
    let turn = [Vec3::X, Vec3::Y].map(|axis| (pose.rotation * axis).to_array());
    let mut corners = Vec::new();
    for triangle in skin.triangles.as_chunks::<3>().0 {
        let three = triangle.map(|index| skin.vertices[index as usize]);
        let [a, b, c] = three.map(|vertex| vertex.position);
        // Nothing sorts by depth here: a convex body is its near side.
        if (b - a).cross(c - a).dot(own - a) <= 0.0 {
            continue;
        }
        corners.extend(three.map(|vertex| Corner {
            clip: eye.project(pose.rotation * vertex.position + pose.position),
            normal: vertex.normal.to_array(),
            uv: vertex.uv.to_array(),
            place: vertex.position.to_array(),
            rim_cell: [vertex.edge, vertex.cell],
            eye: own.to_array(),
            turn,
            ..Corner::default()
        }));
    }
    let name = match lying.look.paint().kind {
        Kind::Resin => "dice-resin",
        Kind::Crystal => "dice-crystal",
        Kind::Metal => "dice-metal",
    };
    [
        scene("dice-shadow", size, &fallen)
            .on(Shape::Die(quad.to_vec()))
            .blend(Blend::Premultiplied),
        scene(name, size, &finish)
            .on(Shape::Die(corners))
            .blend(Blend::Opaque),
    ]
    .map(|scene| scene.picture("marks", baked(sheet)))
}

fn scene(name: &'static str, size: [u32; 2], finish: &Finish) -> Scene {
    let flat = |rows: &[Vec4]| -> Vec<f32> { rows.iter().flat_map(Vec4::to_array).collect() };
    Scene::new(name, SHADER, size)
        .with("finish.body", &finish.body.to_array())
        .with("finish.ink", &finish.ink.to_array())
        .with("finish.pool", &finish.pool.to_array())
        .with("finish.form", &finish.form.to_array())
        .with("finish.ground", &finish.ground.to_array())
        .with("finish.thrown", &finish.thrown.to_array())
        .with("finish.reach", &flat(&finish.reach))
        .with("finish.slabs", &flat(&finish.slabs))
        .with("finish.backs", &flat(&finish.backs))
}

/// What `time` measures: five dice at once, as large as they lie on the
/// table of a 4K duel.
#[must_use]
pub fn timed() -> Vec<Scene> {
    let one = |look| {
        let die = Lying {
            shape: Solidus::D20,
            look,
            marks: Marks::Numbers,
            result: 20,
            seconds: None,
            yaw: 0.1,
            at: [240.0, 260.0],
            radius: 150.0,
        };
        lying(&die, [480, 480]).map(|scene| scene.busy(5.0))
    };
    let [shadow, crystal] = one(Look::Rainbow);
    let [_, resin] = one(Look::Ivory);
    let [_, metal] = one(Look::Gold);
    vec![shadow, crystal, resin, metal]
}

/// The gallery: a row for every material, a column for every shape, and the
/// planar die; the minted coins stand below. `radius` is a die's in pixels.
#[must_use]
pub fn gallery(radius: f32) -> (Vec<Lying>, [u32; 2]) {
    let shapes = [
        (Solidus::Coin, Marks::Flip, 1),
        (Solidus::Coin, Marks::Flip, 2),
        (Solidus::D3, Marks::Numbers, 2),
        (Solidus::D4, Marks::Numbers, 4),
        (Solidus::D6, Marks::Numbers, 5),
        (Solidus::D8, Marks::Numbers, 7),
        (Solidus::D10, Marks::Tens, 7),
        (Solidus::D12, Marks::Numbers, 12),
        (Solidus::D20, Marks::Numbers, 20),
        (Solidus::D6, Marks::Planar, 1),
    ];
    let (wide, high) = (radius * 3.1, radius * 2.75);
    let place =
        |row: usize, column: usize, look, (shape, marks, result): (Solidus, Marks, u8)| Lying {
            shape,
            look,
            marks,
            result,
            seconds: None,
            yaw: ((row * 7 + column * 5) % 9) as f32 * 0.05 - 0.2,
            at: [wide * (column as f32 + 0.42), high * (row as f32 + 0.62)],
            radius: radius * shape.size(),
        };
    let rows = Look::DICE.len();
    let dice = Look::DICE.into_iter().enumerate().flat_map(|(row, look)| {
        let line = shapes.into_iter().enumerate();
        line.map(move |(column, shown)| place(row, column, look, shown))
    });
    let coins = Look::COINS
        .into_iter()
        .enumerate()
        .flat_map(|(at, look)| [0, 1].map(|side| place(rows, at * 2 + side, look, shapes[side])));
    let size = [
        wide * shapes.len() as f32,
        high * (rows + 1) as f32 + radius * 0.3,
    ];
    (
        dice.chain(coins).collect(),
        size.map(|side| side.round() as u32),
    )
}
