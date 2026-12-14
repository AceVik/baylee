fn hash_u32(x: u32) -> f32 {
    var v = x * 747796405u + 2891336453u;
    v = ((v >> ((v >> 28u) + 4u)) ^ v) * 277803737u;
    v = (v >> 22u) ^ v;
    return f32(v) * (1.0 / 4294967295.0);
}

fn cell_hash(ix: i32, iy: i32, salt: u32, offset: i32) -> f32 {
    let ux = u32(ix + offset);
    let uy = u32(iy + offset);
    return hash_u32(ux * 374761393u + uy * 668265263u + salt * 1442695041u);
}

fn rounded_box_sdf(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let r = min(radius, min(half_size.x, half_size.y));
    let q = abs(p) - half_size + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}
