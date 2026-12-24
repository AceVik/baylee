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

/// One font: its drawing, four 512 px tiles to a row, and where it goes.
struct Face {
    family: &'static str,
    svg: &'static str,
    ttf: &'static str,
    /// The private-use code of the first glyph.
    first: u16,
    names: &'static [&'static str],
}
const FACES: [Face; 2] = [
    Face {
        family: "Upkeep Dice",
        svg: "../marks.svg",
        ttf: "../../../../crates/baylee-client-table/src/upkeep_dice/UpkeepDice.ttf",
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
    },
    Face {
        family: "Signs",
        svg: "../../ai-mark/spark.svg",
        ttf: "../../../../crates/baylee-client/assets/fonts/BayleeSigns.ttf",
        first: 0xf8e0,
        names: &["spark"],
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
    let data = fs::read(dir.join(face.svg))?;
    let svg = usvg::Tree::from_data(
        &data,
        &usvg::Options::default(),
        &usvg::Resolvers::default(),
    )?;
    let mut glyphs = Vec::new();
    for (i, id) in face.names.iter().enumerate() {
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
    let bytes = sfnt::compile(face, &glyphs)?;
    verify::compare(face, &bytes, &svg)?;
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
            for child in group.children() {
                add_ink(child, tile, ink)?;
            }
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

fn union(a: &BezPath, b: &BezPath, fill: FillRule) -> Result<BezPath> {
    let contours = binary_op_with_eps(a, b, fill, BinaryOp::Union, 0.01)?;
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
