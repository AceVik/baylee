// The signs of the awards and what they are drawn with: enamelled on the medals
// (`insignia.wesl`) and pressed into the seal on the guest book.

fn stroke(d: f32, width: f32, aa: f32) -> f32 {
    return 1.0 - smoothstep(width - aa, width + aa, abs(d));
}
fn fill(d: f32, aa: f32) -> f32 { return 1.0 - smoothstep(-aa, aa, d); }
fn segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let q = p - a; let v = b - a;
    return length(q - v * clamp(dot(q, v) / dot(v, v), 0.0, 1.0));
}
fn diamond(p: vec2<f32>, size: vec2<f32>) -> f32 {
    return (abs(p.x) / size.x + abs(p.y) / size.y - 1.0) * min(size.x, size.y);
}

// Every emblem has a recognisable outer contour, even in its locked etching.
fn emblem(p: vec2<f32>, kind: f32, aa: f32) -> f32 {
    let r = length(p); let a = atan2(p.y, p.x);
    if kind > 12.5 { // Bug hunter: a beetle, its wing cases apart and six legs. Pressed in wax only.
        let q = vec2<f32>(abs(p.x), p.y);
        let back = fill((length((p - vec2<f32>(0.0, 0.05)) / vec2<f32>(0.15, 0.19)) - 1.0) * 0.15, aa);
        let seam = stroke(p.x, 0.012, aa) * fill(-0.08 - p.y, aa);
        let head = fill(length(p - vec2<f32>(0.0, -0.18)) - 0.068, aa);
        let front = stroke(segment(q, vec2<f32>(0.10, -0.06), vec2<f32>(0.24, -0.17)), 0.016, aa);
        let middle = stroke(segment(q, vec2<f32>(0.13, 0.05), vec2<f32>(0.27, 0.05)), 0.016, aa);
        let hind = stroke(segment(q, vec2<f32>(0.10, 0.15), vec2<f32>(0.23, 0.26)), 0.016, aa);
        return max(back * (1.0 - seam), max(head, max(front, max(middle, hind))));
    }
    if kind < 0.5 { // Solar seal: solid sun with twelve separate rays.
        let sun = fill(r - 0.135, aa);
        let rays = stroke(sin(a * 6.0), 0.23, aa * 6.0) * fill(r - 0.255, aa) * fill(0.176 - r, aa);
        return max(sun, rays);
    }
    if kind < 1.5 { // Lunar observatory: crescent and a four-point star.
        let moon = min(fill(length(p + vec2<f32>(0.04, 0.0)) - 0.21, aa), 1.0 - fill(length(p - vec2<f32>(0.055, -0.045)) - 0.18, aa));
        let star = fill(diamond(p - vec2<f32>(0.15, -0.12), vec2<f32>(0.07, 0.105)), aa);
        return max(moon, star);
    }
    if kind < 2.5 { // Compass rose: four long points and an inset diamond.
        let arms = max(fill(diamond(p, vec2<f32>(0.065, 0.26)), aa), fill(diamond(p, vec2<f32>(0.22, 0.065)), aa));
        return max(arms, stroke(diamond(p, vec2<f32>(0.17)), 0.012, aa));
    }
    if kind < 3.5 { // True strike: an arrow passing through its target ring.
        let ring = stroke(length(p - vec2<f32>(0.02, -0.01)) - 0.16, 0.016, aa);
        let shaft = stroke(segment(p, vec2<f32>(-0.19, 0.22), vec2<f32>(0.14, -0.17)), 0.018, aa);
        let head = max(stroke(segment(p, vec2<f32>(0.14, -0.17), vec2<f32>(0.02, -0.16)), 0.018, aa), stroke(segment(p, vec2<f32>(0.14, -0.17), vec2<f32>(0.15, -0.05)), 0.018, aa));
        return max(ring, max(shaft, head));
    }
    if kind > 11.5 { // Advent: an arched door ajar on its sill, a star in the opening.
        let arch = min(max(abs(p.x) - 0.15, abs(p.y - 0.07) - 0.15), length(p - vec2<f32>(0.0, -0.08)) - 0.15);
        let frame = stroke(arch, 0.017, aa) * fill(p.y - 0.22, aa);
        let sill = stroke(segment(p, vec2<f32>(-0.19, 0.22), vec2<f32>(0.19, 0.22)), 0.014, aa);
        let lx = p.x + 0.15;
        let panel = max(max(-lx, lx - 0.13), max(-0.10 + lx * 0.42 - p.y, p.y - 0.22 + lx * 0.27));
        let knob = fill(length(p - vec2<f32>(-0.05, 0.07)) - 0.016, aa);
        let leaf = fill(panel, aa) * (1.0 - knob);
        let c = p - vec2<f32>(0.065, -0.03);
        let star = max(fill(diamond(c, vec2<f32>(0.035, 0.10)), aa), fill(diamond(c, vec2<f32>(0.075, 0.035)), aa));
        return max(max(frame, sill), max(leaf, star));
    }
    if kind > 10.5 { // Recruiter: two linked rings under a beacon.
        let left = length(p - vec2<f32>(-0.17, 0.04));
        let right = length(p - vec2<f32>(0.17, 0.04));
        let nodes = max(stroke(left - 0.075, 0.017, aa), stroke(right - 0.075, 0.017, aa));
        let cores = max(fill(left - 0.032, aa), fill(right - 0.032, aa));
        let bridge = max(stroke(segment(p, vec2<f32>(-0.10, 0.02), vec2<f32>(0.0, -0.14)), 0.017, aa), stroke(segment(p, vec2<f32>(0.10, 0.02), vec2<f32>(0.0, -0.14)), 0.017, aa));
        let base = stroke(segment(p, vec2<f32>(-0.085, 0.045), vec2<f32>(0.085, 0.045)), 0.014, aa);
        let beacon = max(fill(diamond(p - vec2<f32>(0.0, -0.16), vec2<f32>(0.065, 0.095)), aa), fill(diamond(p - vec2<f32>(0.0, -0.16), vec2<f32>(0.095, 0.035)), aa));
        return max(max(nodes, cores), max(max(bridge, base), beacon));
    }
    if kind > 9.5 { // Echoes immaculate: a winged shield enclosing a star.
        let shield = max(abs(p.x) - 0.14, max(-p.y - 0.19, p.y + abs(p.x) * 0.85 - 0.23));
        let star = max(fill(diamond(p, vec2<f32>(0.04, 0.13)), aa), fill(diamond(p, vec2<f32>(0.09, 0.04)), aa));
        let wing = max(stroke(segment(vec2<f32>(abs(p.x), p.y), vec2<f32>(0.16, 0.10), vec2<f32>(0.26, -0.15)), 0.018, aa), stroke(segment(vec2<f32>(abs(p.x), p.y), vec2<f32>(0.18, 0.02), vec2<f32>(0.28, -0.02)), 0.016, aa));
        return max(stroke(shield, 0.018, aa), max(star, wing));
    }
    if kind > 8.5 { // Echoes ascents: eight-faceted summit beneath a crown.
        let peak = stroke(diamond(p - vec2<f32>(0.0, 0.07), vec2<f32>(0.16, 0.19)), 0.020, aa);
        let facets = max(stroke(p.x, 0.012, aa), stroke(p.y - 0.07, 0.012, aa)) * fill(diamond(p - vec2<f32>(0.0, 0.07), vec2<f32>(0.16, 0.19)), aa);
        let crown = fill(max(abs(p.x) - 0.22, max(p.y + 0.13, -p.y - 0.20 - 0.045 * cos(p.x * 42.0))), aa);
        return max(crown, max(peak, facets));
    }
    if kind > 7.5 { // Echoes duellist: two crossed blades with separate guards.
        let q = vec2<f32>(abs(p.x), p.y);
        let blade = stroke(segment(q, vec2<f32>(0.0, 0.0), vec2<f32>(0.20, -0.23)), 0.026, aa);
        let grip = stroke(segment(q, vec2<f32>(0.0, 0.0), vec2<f32>(0.19, 0.20)), 0.016, aa);
        let guard = stroke(segment(q, vec2<f32>(0.045, 0.19), vec2<f32>(0.20, 0.045)), 0.022, aa);
        return max(blade, max(grip, guard));
    }
    if kind > 6.5 { // Unbroken: a cut shield enclosing a continuous diamond knot.
        let shield = max(abs(p.x) - 0.21, max(-p.y - 0.22, p.y + abs(p.x) * 0.72 - 0.25));
        let rim = stroke(shield, 0.019, aa);
        let knot = stroke(diamond(p, vec2<f32>(0.10, 0.16)), 0.019, aa);
        return max(rim, knot);
    }
    if kind > 5.5 { // Crown keeper: a stepped spire crowned by three points.
        let tower = fill(max(abs(p.x) - 0.12, abs(p.y - 0.055) - 0.18), aa);
        let door = fill(max(abs(p.x) - 0.045, abs(p.y - 0.15) - 0.08), aa);
        let crown = fill(max(abs(p.x) - 0.23, max(p.y + 0.11, -p.y - 0.19 - 0.07 * cos(p.x * 28.0))), aa);
        return max(tower * (1.0 - door), crown);
    }
    if kind > 4.5 { // Pathfinder: rising switchback, summit and a guiding star.
        let q = vec2<f32>(p.x, p.y + 0.02);
        let peak = max(stroke(segment(q, vec2<f32>(-0.23, 0.19), vec2<f32>(0.0, -0.18)), 0.018, aa), stroke(segment(q, vec2<f32>(0.0, -0.18), vec2<f32>(0.23, 0.19)), 0.018, aa));
        let path = max(stroke(segment(q, vec2<f32>(0.06, 0.21), vec2<f32>(-0.06, 0.08)), 0.017, aa), stroke(segment(q, vec2<f32>(-0.06, 0.08), vec2<f32>(0.035, -0.02)), 0.017, aa));
        let star = fill(diamond(p - vec2<f32>(0.18, -0.20), vec2<f32>(0.04, 0.065)), aa);
        return max(peak, max(path, star));
    }
    // Living oak: layered canopy, trunk and roots; persistent progress, no streak reset.
    var tree = fill(length(p - vec2<f32>(0.0, -0.13)) - 0.13, aa);
    tree = max(tree, fill(length(p - vec2<f32>(0.12, -0.04)) - 0.105, aa));
    tree = max(tree, fill(length(p - vec2<f32>(-0.12, -0.04)) - 0.105, aa));
    tree = max(tree, stroke(segment(p, vec2<f32>(0.0, -0.04), vec2<f32>(0.0, 0.2)), 0.025, aa));
    tree = max(tree, stroke(segment(p, vec2<f32>(-0.13, 0.23), vec2<f32>(0.0, 0.15)), 0.014, aa));
    return max(tree, stroke(segment(p, vec2<f32>(0.13, 0.23), vec2<f32>(0.0, 0.15)), 0.014, aa));
}
