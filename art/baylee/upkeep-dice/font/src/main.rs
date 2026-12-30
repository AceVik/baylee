//! Bake the local artwork into an outline font. No font compiler ships in Baylee.
mod sfnt;
mod verify;

use kurbo::{BezPath, CubicBez, PathEl, Point, Shape};
use linesweeper::{BinaryOp, FillRule, binary_op_with_eps};
use resvg::{
    tiny_skia::{Path, PathSegment},
    usvg::{self, Node},
};
use std::{error::Error, fs, path::PathBuf};
use write_fonts::tables::glyf::SimpleGlyph;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// One font and where it goes.
struct Face {
    family: &'static str,
    ttf: &'static str,
    /// Its drawings, by rising code.
    sheets: &'static [Sheet],
}

/// One drawing, four 512 px tiles to a row.
struct Sheet {
    svg: &'static str,
    /// The private-use code of the first glyph.
    first: u16,
    names: &'static [&'static str],
}

impl Face {
    /// Every glyph's code and name, in the font's order.
    fn codes(&self) -> impl Iterator<Item = (u16, &'static str)> {
        self.sheets
            .iter()
            .flat_map(|sheet| (sheet.first..).zip(sheet.names.iter().copied()))
    }
}

const FACES: [Face; 3] = [
    Face {
        family: "Upkeep Dice",
        ttf: "../../../../crates/baylee-client-table/src/upkeep_dice/UpkeepDice.ttf",
        sheets: &[Sheet {
            svg: "../marks.svg",
            first: 0xe900,
            names: &[
                "scry",
                "beast",
                "swordsman",
                "hand",
                "heart",
                "cage",
                "bolt",
                "grave",
            ],
        }],
    },
    Face {
        family: "Baylee Dice",
        ttf: "../../../../crates/baylee-dice/src/BayleeDice.ttf",
        sheets: &[Sheet {
            svg: "../../dice/marks.svg",
            first: 0xe980,
            names: &["won", "lost", "planeswalk", "chaos"],
        }],
    },
    Face {
        family: "Signs",
        ttf: "../../../../crates/baylee-client/assets/fonts/BayleeSigns.ttf",
        sheets: &[
            Sheet {
                svg: "../../pad-glyphs/pads.svg",
                first: 0xed00,
                names: &[
                    "dot-lower",
                    "dot-right",
                    "dot-left",
                    "dot-upper",
                    "letter-a",
                    "letter-b",
                    "letter-x",
                    "letter-y",
                    "shape-cross",
                    "shape-circle",
                    "shape-square",
                    "shape-triangle",
                    "cross",
                    "cross-up",
                    "cross-down",
                    "cross-left",
                    "cross-right",
                    "stick-left",
                    "stick-right",
                    "press-left",
                    "press-right",
                    "bumper-left-letters",
                    "bumper-right-letters",
                    "trigger-left-letters",
                    "trigger-right-letters",
                    "bumper-left-shapes",
                    "bumper-right-shapes",
                    "trigger-left-shapes",
                    "trigger-right-shapes",
                    "bumper-left-right",
                    "bumper-right-right",
                    "trigger-left-right",
                    "trigger-right-right",
                    "menu",
                    "view",
                    "plus",
                    "minus",
                    "small-left",
                    "small-right",
                ],
            },
            Sheet {
                svg: "../../ai-mark/spark.svg",
                first: 0xf8e0,
                names: &["spark"],
            },
        ],
    },
];
const EM: u16 = 4096;
const ASCENT: i16 = 3328;
const DESCENT: i16 = ASCENT - EM as i16;
const TILE: usize = 512;

fn main() -> Result<()> {
    FACES.iter().try_for_each(bake)
}

fn bake(face: &Face) -> Result<()> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut glyphs = Vec::new();
    let mut drawings = Vec::new();
    for sheet in face.sheets {
        let svg = usvg::Tree::from_data(
            &fs::read(dir.join(sheet.svg))?,
            &usvg::Options::default(),
            &usvg::Resolvers::default(),
        )?;
        for (i, id) in sheet.names.iter().enumerate() {
            let node = svg
                .node_by_id(id)
                .ok_or_else(|| format!("Missing group {id}"))?;
            let mut path = BezPath::new();
            add_ink(node, i, &mut path)?;
            glyphs.push(
                SimpleGlyph::from_bezpath(&quadratics(&path))
                    .map_err(|e| format!("{id} has a malformed outline: {e:?}"))?,
            );
        }
        drawings.push(svg);
    }
    let bytes = sfnt::compile(face, &glyphs)?;
    for (sheet, svg) in face.sheets.iter().zip(&drawings) {
        verify::compare(sheet, &bytes, svg)?;
    }
    let dest = dir.join(face.ttf);
    if fs::read(&dest).ok().as_ref() != Some(&bytes) {
        fs::write(dest, bytes)?;
    }
    Ok(())
}

// Resolve SVG fill rules before combining paths. TrueType only has nonzero
// winding, and a stroke is a filled shape that can overlap other strokes.
fn add_ink(node: &Node, tile: usize, ink: &mut BezPath) -> Result<()> {
    match node {
        Node::Group(group) => {
            let Some(mask) = group.mask() else {
                for child in group.children() {
                    add_ink(child, tile, ink)?;
                }
                return Ok(());
            };
            // A mask is a white sheet with the cutouts on it in black.
            let (mut own, mut cut) = (BezPath::new(), BezPath::new());
            for child in group.children() {
                add_ink(child, tile, &mut own)?;
            }
            for child in mask.root().children().iter().filter(|node| !white(node)) {
                add_ink(child, tile, &mut cut)?;
            }
            let own = combine(&own, &cut, FillRule::NonZero, BinaryOp::Difference)?;
            *ink = union(ink, &own, FillRule::NonZero)?;
        }
        Node::Path(path) => {
            let paint = |data: &Path| outline(data, path.abs_transform(), tile);
            if let Some(fill) = path.fill() {
                let mut shape = paint(path.data());
                if fill.rule() == usvg::FillRule::EvenOdd {
                    shape = union(&shape, &BezPath::new(), FillRule::EvenOdd)?;
                }
                *ink = union(ink, &shape, FillRule::NonZero)?;
            }
            if let Some(stroke) = path.stroke() {
                let shape = path
                    .data()
                    .stroke(&stroke.to_tiny_skia(), 16.)
                    .ok_or("invalid stroke")?;
                *ink = union(ink, &paint(&shape), FillRule::NonZero)?;
            }
        }
        _ => return Err("Only vector paths and groups are supported".into()),
    }
    Ok(())
}

fn white(node: &Node) -> bool {
    let Node::Path(path) = node else {
        return false;
    };
    path.fill().is_some_and(|fill| {
        matches!(fill.paint(), usvg::Paint::Color(c) if [c.red, c.green, c.blue] == [255; 3])
    })
}

fn union(a: &BezPath, b: &BezPath, fill: FillRule) -> Result<BezPath> {
    combine(a, b, fill, BinaryOp::Union)
}

fn combine(a: &BezPath, b: &BezPath, fill: FillRule, how: BinaryOp) -> Result<BezPath> {
    let contours = binary_op_with_eps(a, b, fill, how, 0.01)?;
    let mut out = BezPath::new();
    for contour in contours.into_contours() {
        // Outer TrueType outlines wind clockwise in font coordinates.
        let mut path = contour.path;
        if (path.area() < 0.) != contour.outer {
            path = path.reverse_subpaths();
        }
        out.extend(path);
    }
    Ok(out)
}

fn outline(data: &Path, transform: usvg::Transform, tile: usize) -> BezPath {
    let point = |mut p: resvg::tiny_skia::Point| {
        transform.map_point(&mut p);
        let x = f64::from(p.x) - (tile % 4 * TILE) as f64;
        let y = f64::from(p.y) - (tile / 4 * TILE) as f64;
        let unit = f64::from(EM) / TILE as f64;
        Point::new(x * unit, f64::from(ASCENT) - y * unit)
    };
    let mut result = BezPath::new();
    for segment in data.segments() {
        match segment {
            PathSegment::MoveTo(p) => {
                if !result.is_empty()
                    && !matches!(result.elements().last(), Some(PathEl::ClosePath))
                {
                    result.close_path();
                }
                result.move_to(point(p));
            }
            PathSegment::LineTo(p) => result.line_to(point(p)),
            PathSegment::QuadTo(a, p) => result.quad_to(point(a), point(p)),
            PathSegment::CubicTo(a, b, p) => result.curve_to(point(a), point(b), point(p)),
            PathSegment::Close => result.close_path(),
        }
    }
    if !matches!(result.elements().last(), Some(PathEl::ClosePath)) {
        result.close_path();
    }
    result
}

fn quadratics(path: &BezPath) -> BezPath {
    let mut out = BezPath::new();
    let mut current = Point::ZERO;
    for element in path.iter() {
        if let PathEl::CurveTo(a, b, p) = element {
            for (_, _, q) in CubicBez::new(current, a, b, p).to_quads(0.25) {
                out.quad_to(q.p1, q.p2);
            }
        } else {
            out.push(element);
        }
        if let Some(p) = element.end_point() {
            current = p;
        }
    }
    out
}
