//! Bake a Blender ASCII PLY export into the world's flat, linear-colour triangle buffer.
//! This offline converter accepts only the schema documented in the adjacent README.
use std::io::{Error, ErrorKind, Result};
use std::str::{FromStr, SplitWhitespace};
use std::{env, fs, process::ExitCode};

fn invalid(message: &str) -> Error {
    Error::new(ErrorKind::InvalidData, message)
}

fn next<T: FromStr>(words: &mut SplitWhitespace<'_>) -> Result<T> {
    words
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| invalid("invalid or absent PLY value"))
}

fn linear(c: u8) -> f32 {
    let v = f32::from(c) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 3],
    colour: [f32; 3],
}

impl Vertex {
    fn read(row: &str) -> Result<Self> {
        let mut words = row.split_whitespace();
        let [x, y, z]: [f32; 3] = [next(&mut words)?, next(&mut words)?, next(&mut words)?];
        let colour = [next(&mut words)?, next(&mut words)?, next(&mut words)?].map(linear);
        if next::<u8>(&mut words)? != 255
            || words.next().is_some()
            || ![x, y, z].iter().all(|n| n.is_finite())
        {
            return Err(invalid(
                "expected one opaque vertex with finite coordinates",
            ));
        }
        Ok(Self {
            position: [x, z, -y],
            colour,
        })
    }
}

fn normal([a, b, c]: [Vertex; 3]) -> Result<[f32; 3]> {
    let difference = |v: Vertex| [0, 1, 2].map(|i| v.position[i] - a.position[i]);
    let [x, y, z] = difference(b);
    let [u, v, w] = difference(c);
    let n = [y * w - z * v, z * u - x * w, x * v - y * u];
    let length = n.iter().map(|f| f * f).sum::<f32>().sqrt();
    if length <= f32::EPSILON || !length.is_finite() {
        return Err(invalid("degenerate triangle"));
    }
    Ok(n.map(|f| f / length))
}

fn bake(ply: &str) -> Result<Vec<u8>> {
    let mut lines = ply.lines().filter(|l| !l.starts_with("comment "));
    let read_count = |s: Option<&str>, prefix: &str| {
        s.and_then(|l| l.strip_prefix(prefix))
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|n| (1..=1_000_000).contains(n))
            .ok_or_else(|| invalid("invalid PLY element count"))
    };
    if lines.next() != Some("ply") || lines.next() != Some("format ascii 1.0") {
        return Err(invalid("expected ASCII PLY 1.0"));
    }
    let vertices = read_count(lines.next(), "element vertex ")?;
    for item in [
        "float x",
        "float y",
        "float z",
        "uchar red",
        "uchar green",
        "uchar blue",
        "uchar alpha",
    ] {
        if lines.next().and_then(|l| l.strip_prefix("property ")) != Some(item) {
            return Err(invalid("unexpected PLY vertex schema"));
        }
    }
    let faces = read_count(lines.next(), "element face ")?;
    if lines.next() != Some("property list uchar uint vertex_indices")
        || lines.next() != Some("end_header")
    {
        return Err(invalid("unexpected PLY face schema"));
    }
    let mut points = Vec::new();
    for row in lines.by_ref().take(vertices) {
        points.push(Vertex::read(row)?);
    }
    let mut result = Vec::new();
    for _ in 0..faces {
        let mut words = lines
            .next()
            .ok_or_else(|| invalid("missing face"))?
            .split_whitespace();
        if words.next() != Some("3") {
            return Err(invalid("triangulate the export first"));
        }
        let mut vertex = || {
            points
                .get(next::<usize>(&mut words)?)
                .copied()
                .ok_or_else(|| invalid("face index out of bounds"))
        };
        let face = [vertex()?, vertex()?, vertex()?];
        if words.next().is_some() {
            return Err(invalid("invalid triangle"));
        }
        let n = normal(face)?;
        for v in face {
            for number in v.position.into_iter().chain(n).chain(v.colour) {
                result.extend_from_slice(&number.to_le_bytes());
            }
        }
    }
    if lines.any(|l| !l.trim().is_empty()) {
        return Err(invalid("unexpected trailing data"));
    }
    Ok(result)
}

fn main() -> Result<ExitCode> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [input, output] = args.as_slice() else {
        eprintln!("Usage: bake INPUT.ply OUTPUT.bin");
        return Ok(ExitCode::FAILURE);
    };
    let bytes = bake(&fs::read_to_string(input)?)?;
    fs::write(output, &bytes)?;
    println!(
        "{} triangles written to {}",
        bytes.len() / 108,
        output.display()
    );
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TRI: &str = "ply\nformat ascii 1.0\ncomment Blender\nelement vertex 3\nproperty float x\nproperty float y\nproperty float z\nproperty uchar red\nproperty uchar green\nproperty uchar blue\nproperty uchar alpha\nelement face 1\nproperty list uchar uint vertex_indices\nend_header\n0 0 0 255 0 128 255\n1 0 0 255 0 128 255\n0 1 0 255 0 128 255\n3 0 1 2\n";

    #[test]
    fn y_up_flat_normals_and_linear_colour() {
        let output = bake(TRI).unwrap();
        assert_eq!(output.len(), 108);
        let floats: Vec<_> = output
            .chunks_exact(4)
            .map(|w| f32::from_le_bytes(w.try_into().unwrap()))
            .collect();
        assert_eq!(floats[18..21], [0., 0., -1.]);
        assert_eq!(floats[3..8], [0., 1., 0., 1., 0.]);
        assert!((floats[8] - 0.21586).abs() < 0.00001);
    }

    #[test]
    fn malformed_exports_cannot_produce_a_partial_asset() {
        for bad in ["3 0 0 2", "3 0 1 3", "4 0 1 2 0", "3 0 1", ""] {
            assert!(bake(&TRI.replace("3 0 1 2", bad)).is_err());
        }
        assert!(bake(&TRI.replace("0 1 0 255", "0 1 NaN 255")).is_err());
        assert!(bake(&TRI.replace("128 255", "128 0")).is_err());
        assert!(bake(&TRI.replace("property uchar alpha\n", "")).is_err());
    }

    #[test]
    fn shipped_meshes_have_their_pivot_on_the_ground_and_unit_normals() {
        let directory = std::path::Path::new(file!())
            .parent()
            .unwrap()
            .join("../../../../crates/baylee-client/assets/world/models");
        for (name, width, height) in [
            ("fountain", 3.4, 2.8),
            ("portal", 6.5, 5.8),
            ("lamp", 0.8, 2.7),
            ("ruin", 2.1, 4.1),
            ("tavern", 6.4, 5.9),
            ("house", 6.4, 6.6),
            ("clock", 6.4, 8.8),
            ("townhouse", 5.5, 6.6),
        ] {
            let bytes = fs::read(directory.join(format!("{name}.bin"))).unwrap();
            assert!(!bytes.is_empty() && bytes.len().is_multiple_of(108));
            let mut bottom = f32::MAX;
            let mut top = f32::MIN;
            for v in bytes.chunks_exact(36) {
                let [x, y, z, nx, ny, nz, r, g, b]: [f32; 9] = std::array::from_fn(|i| {
                    f32::from_le_bytes(v[i * 4..(i + 1) * 4].try_into().unwrap())
                });
                assert!(
                    x.abs() <= width * 0.5 + 0.15 && z.abs() < width && y.is_finite(),
                    "{name}"
                );
                assert!(
                    (nx * nx + ny * ny + nz * nz - 1.0).abs() < 0.00001,
                    "{name}"
                );
                assert!([r, g, b].iter().all(|c| (0.0..=1.0).contains(c)), "{name}");
                top = top.max(y);
                bottom = bottom.min(y);
            }
            assert!(
                bottom.abs() < 0.15 && (height - 0.4..height).contains(&top),
                "{name}: {bottom} .. {top}"
            );
        }
    }
}
