const ground = {
    meadow: "#626534", fen: "#294d43", ridge: "#543b37",
    capital: "#38484b", harbor: "#38484b",
    frost: "#678294", gorge: "#90563e", bloom: "#443c59", summit: "#34434d",
};
function box(c, fill, [left, top, right, bottom]) {
    c.fillStyle = fill;
    c.fillRect(left, top, right - left, bottom - top);
}
function disk(c, x, z, radius, color) {
    c.beginPath();
    c.arc(x, z, radius, 0, Math.PI * 2);
    c.fillStyle = color;
    c.fill();
}
function path(c, width, color, ...steps) {
    c.lineWidth = width;
    c.lineJoin = "round";
    c.strokeStyle = color;
    c.beginPath();
    for (const [x, z] of steps)
        c.lineTo(x, z);
    c.stroke();
}
function road(c, ...steps) {
    path(c, 37, "#24262769", ...steps);
    path(c, 33, "#a78c63", ...steps);
    path(c, 30, "#766447", ...steps);
}
const water = {
    harbor: ["#508578", "#17404b"], fen: ["#508578", "#17404b"],
    ridge: ["#b9582e", "#57252a"], frost: ["#bddcde", "#366185"],
    gorge: ["#d0a361", "#146868"], bloom: ["#a58abe", "#215368"],
};
function pool(c, random, bounds, zone) {
    const [x, z, right, bottom] = bounds;
    const [shore, deep] = water[zone];
    box(c, shore, bounds);
    if (Math.min(right - x, bottom - z) < 14)
        return;
    box(c, deep, [x + 2, z + 2, right - 2, bottom - 2]);
    const strokes = Math.min(140, (right - x) * (bottom - z) / 85);
    c.fillStyle = zone === "ridge" ? "#ff974460" : "#a8ece868";
    for (let i = 0; i < strokes; i++) {
        c.fillRect(x + 2 + random() * (right - x - 14), z + 2 + random() * (bottom - z - 6), 2 + random() * 9, 0.6 + random());
    }
    if (zone === "ridge" || zone === "frost") {
        const seam = [];
        for (let d = 0; d <= 10; d++)
            seam.push([x + (right - x) * d / 10, z + (bottom - z) * (.2 + random() * .6)]);
        path(c, 6, zone === "ridge" ? "#ba5625" : "#5684ac", ...seam);
        path(c, 2, zone === "ridge" ? "#efb95b" : "#c2eeff", ...seam);
    }
    else if (zone !== "harbor") {
        for (let i = 0; i < 32; i++) {
            const edge = random() > .5 ? z : bottom;
            const px = x + random() * (right - x);
            disk(c, px, edge + random() * 8 - 4, 3, random() > .5 ? "#597b56" : "#8a9056");
            if (zone === "bloom" && i % 3 === 0)
                disk(c, px, edge, 2, "#f5b5e8");
        }
    }
}
function beacon(c, zone, r) {
    if (zone === "meadow") {
        disk(c, 0, 0, r, "#804733");
        disk(c, 0, 0, r - 4, "#a66540");
        c.rotate(0.55);
        for (let i = 0; i < 4; i++) {
            c.rotate(Math.PI / 2);
            box(c, "#ead69a", [10, -5, r + 10, 1]);
            path(c, 2, "#563e29", [0, 1], [r + 11, 1]);
        }
        disk(c, 0, 0, 5, "#d6ac57");
    }
    else if (zone === "ridge") {
        disk(c, 0, 0, r, "#231b1e");
        for (const x of [-18, 14])
            box(c, "#a36f45", [x, -16, x + 4, 17]);
        for (const z of [-14, 5])
            box(c, "#e1af65", [-21, z, 21, z + 4]);
    }
    else {
        const snow = zone === "frost";
        disk(c, 0, 0, r, "#6a4836");
        disk(c, 0, 0, r - 4, "#e2aa59");
        disk(c, 0, 0, r - 9, snow ? "#3d6885" : "#a05b2d");
        for (let i = 0; i < 8; i++) {
            c.rotate(Math.PI / 4);
            box(c, "#ffdc97", [-2, 13, 2, r + 3]);
        }
        if (snow)
            path(c, 7, "#ecf9fe", [-11, -9], [26, 19]);
        disk(c, 0, 0, 8, "#fff0bc");
    }
}
function outcrop(c, zone, r, prime) {
    disk(c, 0, 0, r, "#2c242a");
    if (zone === "summit" && r >= 20 && r <= 36) {
        disk(c, 0, 0, r - 3, "#6d8491");
        disk(c, 0, 0, r - 8, "#19323f");
        for (let i = 0; i < 8; i++) {
            c.rotate(Math.PI / 4);
            box(c, "#a2b3b7", [-4, r - 6, 4, r]);
        }
        if (prime)
            path(c, 4, "#8cffff", [11, -18], [-8, 1], [7, -2], [-10, 19]);
    }
    else {
        const [base, top] = zone === "frost" ? ["#5cb8d2", "#dbfbff"]
            : zone === "gorge" ? ["#ad5435", "#e1945d"] : ["#675c59", "#ac9487"];
        disk(c, -2, -3, r * .8, base);
        disk(c, -3, -4, r * .6, top);
    }
}
const foliage = {
    meadow: ["#3d5234", "#79944a", "#e69049"],
    fen: ["#304332", "#63824b", "#90a967"],
    gorge: ["#424431", "#56793c", "#b1bf5a"],
    frost: ["#214450", "#2f6267", "#def2f6"],
    bloom: ["#492856", "#9d5a9a", "#f7baff"],
};
function tree(c, zone, r, prime) {
    const [shade, green, light] = foliage[zone];
    const crown = r + 7;
    disk(c, 0, 0, crown, shade);
    if (prime)
        disk(c, 0, 0, crown + 6, "#f694fc50");
    for (let i = 0; i < 7; i++) {
        c.rotate(Math.PI * 2 / 7);
        disk(c, crown * .61, 0, crown * .42, green);
        disk(c, crown * .7, 0, crown * .17, light);
    }
    disk(c, 0, 0, crown * .38, prime ? "#fffacb" : light);
}
function starhaven(c, random, harbor) {
    const stop = harbor ? 40 : 240;
    for (const x of [-120, 0, 120])
        road(c, [x, -240], [x, stop]);
    for (const z of [-120, 0, 120])
        if (z < stop)
            road(c, [-240, z], [240, z]);
    for (const [left, right] of [[-218, -148], [-95, -35], [35, 95], [148, 218]]) {
        const x = (left + right) / 2;
        for (const [top, bottom] of [[-218, -146], [-94, -49], [49, 94], [146, 218]]) {
            if (top > stop)
                continue;
            const z = (top + bottom) / 2;
            box(c, "#b28b54", [left, top, right, bottom]);
            box(c, "#528584", [left + 2, top + 2, right - 2, bottom - 2]);
            box(c, "#204c58", [left + 2, z, right - 2, bottom - 2]);
            path(c, 1.5, "#d9b670", [left, top], [x, z], [right, bottom]);
            path(c, 1.5, "#d9b670", [left, bottom], [x, z], [right, top]);
            disk(c, x, z, 12, "#2b6c71");
            disk(c, x, z, 3, "#e6b058");
        }
    }
    if (!harbor) {
        for (const r of [56, 52, 48, 25, 21, 10]) {
            disk(c, 0, 0, r, r === 52 || r === 25 || r === 10 ? "#d0ad66" : "#365d66");
        }
        for (const x of [-92, 64])
            for (const z of [-35, 19])
                for (let i = 0; i < 7; i++)
                    box(c, i % 2 ? "#ca7641" : "#cdab71", [x + 4 * i, z, x + 4 * i + 4, z + 16]);
        return;
    }
    pool(c, random, [-240, 40, 240, 240], "harbor");
    for (const x of [-120, 0, 120]) {
        box(c, "#523d2e", [x - 20, 40, x + 20, 160]);
        for (let z = 40; z < 160; z += 5)
            box(c, "#967459", [x - 19, z, x + 19, z + 4]);
    }
    for (const x of [-65, 65]) {
        c.beginPath();
        c.ellipse(x, 110, 22, 56, 0, 0, Math.PI * 2);
        c.fillStyle = "#845233";
        c.fill();
        path(c, 3, "#dcac68", [x, 59], [x, 164]);
        for (const z of [89, 124])
            box(c, "#dfcda0", [x - 21, z, x + 21, z + 10]);
    }
    disk(c, 190, 0, 24, "#c77d4e");
    disk(c, 190, 0, 17, "#e4d8b8");
    disk(c, 190, 0, 10, "#3f6170");
    disk(c, 190, 0, 6, "#ffe67c");
}
// Mirror the client's wilds and highlands footprint rules. Decorative detail
// is bounded even when a user draws a single pool covering the entire map.
export function landmarks(c, zone, obstacles, limit) {
    if (zone === "town" || zone === "forest" || zone === "dungeon" || zone === "capital" || zone === "harbor")
        return;
    let seed = 59, beacons = 0, discs = 0, banks = 0;
    const random = () => (seed = (Math.imul(1664525, seed) + 1013904223) >>> 0) / 4294967296;
    const classic = zone === "meadow" || zone === "fen" || zone === "ridge";
    c.save();
    c.beginPath();
    c.rect(-limit, -limit, limit * 2, limit * 2);
    c.clip();
    for (const obstacle of obstacles) {
        if ("Rect" in obstacle) {
            const { min, max } = obstacle.Rect;
            const bounds = [min.x, min.z, max.x, max.z];
            const span = Math.min(max.x - min.x, max.z - min.z);
            if (span < 1)
                continue;
            if (zone === "meadow") {
                box(c, "#977030", bounds);
                for (let x = min.x + 2; span > 4 && x < max.x - 3; x += 5)
                    box(c, random() > .5 ? "#ceb258" : "#b69647", [x, min.z + 2, x + 3, max.z - 2]);
            }
            else if (zone === "summit") {
                box(c, "#233340", bounds);
                if (span > 8)
                    box(c, "#879494", [min.x + 3, min.z + 3, max.x - 3, max.z - 3]);
            }
            else if (zone !== "bloom" || (banks < 6 && span >= 30)) {
                pool(c, random, bounds, zone);
            }
            banks++;
            continue;
        }
        const { center: { x, z }, radius: r } = obstacle.Disc;
        if (r <= 0 || r > 240)
            continue;
        if (classic && Math.max(Math.abs(x), Math.abs(z)) > 240 && (r < 7 || (r >= 16 && r <= 18)))
            continue; // Already illustrated by a modular building or prop.
        c.save();
        c.translate(x, z);
        discs++;
        if ((zone === "meadow" || zone === "ridge") && r >= 20 && r <= 30 && beacons < (limit > 240 ? 2 : 1)) {
            beacon(c, zone, r);
            beacons++;
        }
        else if ((zone === "frost" || zone === "gorge") && r >= 30 && r <= 34 && !beacons) {
            beacon(c, zone, r);
            beacons++;
        }
        else if (zone === "bloom" || zone === "summit") {
            const prime = !beacons && r >= 26 && r <= 36;
            if (prime)
                beacons++;
            if (!prime && (discs > 24 || r > 36))
                outcrop(c, "ridge", r, false);
            else if (zone === "bloom")
                tree(c, zone, r, prime);
            else
                outcrop(c, zone, r, prime);
        }
        else if (zone === "ridge" || ((zone === "frost" || zone === "gorge") && r >= 20)) {
            outcrop(c, zone, r, false);
        }
        else if (zone === "meadow" && r >= 10) {
            disk(c, 0, 0, r, "#d3af54");
        }
        else
            tree(c, zone, r, false);
        c.restore();
    }
    c.restore();
}
export function landscape(c, zone, random, limit) {
    box(c, ground[zone], [-limit, -limit, limit, limit]);
    // Faint contour bands soften the wide spaces between roads.
    if (limit > 240)
        for (let i = 0; i < 145; i++) {
            const x = (random() * 2 - 1) * limit, z = (random() * 2 - 1) * limit;
            c.beginPath();
            c.ellipse(x, z, 22 + random() * 87, 12 + random() * 20, -.55, 0, Math.PI * 2);
            c.fillStyle = i % 2 ? "#16233415" : "#ece1cd0e";
            c.fill();
            c.strokeStyle = "#ece1cd0e";
            c.lineWidth = 2;
            c.stroke();
        }
    switch (zone) {
        case "meadow":
            road(c, [-limit, 10], [limit, 10]);
            return road(c, [0, -limit], [0, 10]);
        case "fen":
            road(c, [-limit, 65], [-100, 65], [0, 0], [limit, 0]);
            return road(c, [0, 0], [0, limit]);
        case "ridge":
            if (limit > 240)
                road(c, [0, -limit], [0, 0], [limit, 0]);
            return road(c, [-limit, 0], [0, 0], [0, limit]);
        case "frost": return road(c, [0, limit], [0, 0], [limit, 0]);
        case "gorge": return road(c, [-limit, 0], [0, 0], [0, limit]);
        case "bloom":
            road(c, [0, 0], [0, limit]);
            return road(c, [0, -limit], [0, 0], [-limit, 0]);
        case "summit": return road(c, [0, -limit], [0, 0], [-limit, 0]);
        case "capital": return starhaven(c, random, false);
        case "harbor": return starhaven(c, random, true);
    }
}
