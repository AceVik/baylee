// Fixed landmarks in decimetres, north at the top, like the world renderer.
// Editable footprints and props stay separate so a displaced obstacle is visible.
import type { Zone } from "./world.js";

type Landscape = Exclude<Zone, "town" | "forest" | "dungeon">;
type Ctx = CanvasRenderingContext2D;
type Point = [number, number];
type Bounds = [number, number, number, number];
type Random = () => number;

const ground = {
  meadow: "#626534", fen: "#294d43", ridge: "#543b37",
  capital: "#38484b", harbor: "#38484b",
};

function box(c: Ctx, fill: string, [left, top, right, bottom]: Bounds) {
  c.fillStyle = fill;
  c.fillRect(left, top, right - left, bottom - top);
}

function disk(c: Ctx, x: number, z: number, radius: number, color: string) {
  c.beginPath();
  c.arc(x, z, radius, 0, Math.PI * 2);
  c.fillStyle = color;
  c.fill();
}

function path(c: Ctx, width: number, color: string, ...steps: Point[]) {
  c.lineWidth = width;
  c.lineJoin = "round";
  c.strokeStyle = color;
  c.beginPath();
  for (const [x, z] of steps) c.lineTo(x, z);
  c.stroke();
}

function road(c: Ctx, ...steps: Point[]) {
  path(c, 37, "#24262769", ...steps);
  path(c, 33, "#a78c63", ...steps);
  path(c, 30, "#766447", ...steps);
}

function pool(c: Ctx, random: Random, bounds: Bounds, lava = false) {
  const [x, z, right, bottom] = bounds;
  box(c, lava ? "#b9582e" : "#508578", bounds);
  box(c, lava ? "#57252a" : "#17404b", [x + 2, z + 2, right - 2, bottom - 2]);
  for (let i = 0; i < (right - x) * (bottom - z) / 50; i++) {
    c.fillStyle = lava ? "#ff974460" : "#84ced746";
    c.fillRect(x + 2 + random() * (right - x - 14), z + 2 + random() * (bottom - z - 6),
      2 + random() * 9, 0.6 + random());
  }
}

function meadow(c: Ctx, random: Random) {
  road(c, [-240, 10], [240, 10]);
  road(c, [0, -240], [0, 10]);
  for (const [x, z, right, bottom] of [[-206, -158, -88, -99], [42, 56, 101, 132], [-143, 126, -65, 188]]) {
    box(c, "#977030", [x, z, right, bottom]);
    for (let i = x + 2; i < right - 3; i += 5) {
      box(c, random() > .5 ? "#ceb258" : "#b69647", [i, z + 2, i + 3, bottom - 2]);
    }
  }
  for (const [x, z] of [[54, -47], [112, -55], [168, -45], [80, -104], [142, -108], [134, 88], [-160, 90]]) {
    disk(c, x, z, 15, "#3d5234");
    disk(c, x - 2, z - 3, 10, "#79944a");
    for (let i = 0; i < 6; i++)
      disk(c, x - 8 + random() * 16, z - 8 + random() * 16, 1.7, "#e69049");
  }
  disk(c, -54, 62, 12, "#d3af54");
  // Four sails identify the mill even underneath the collision overlay.
  c.save();
  c.translate(-102, -48);
  disk(c, 0, 0, 23, "#804733");
  disk(c, 0, 0, 19, "#a66540");
  c.rotate(0.55);
  for (let i = 0; i < 4; i++) {
    c.rotate(Math.PI / 2);
    box(c, "#ead69a", [10, -5, 33, 1]);
    path(c, 2, "#563e29", [0, 1], [34, 1]);
  }
  disk(c, 0, 0, 5, "#d6ac57");
  c.restore();
}

function fen(c: Ctx, random: Random) {
  for (const bounds of [[-200, -160, -35, -82], [34, -202, 103, -58],
    [65, 46, 195, 121], [-173, 112, -51, 178]] as const) {
    pool(c, random, [...bounds]);
    const [x, z, right, bottom] = bounds;
    for (let i = 0; i < 42; i++) {
      const edge = random() > .5 ? z : bottom;
      disk(c, x + random() * (right - x), edge + random() * 8 - 4, 3,
        random() > .5 ? "#597b56" : "#8a9056");
    }
  }
  for (const [x, z] of [[-91, -34], [-44, 69], [144, -78], [37, 147], [-201, 137]]) {
    for (let i = 0; i < 15; i++)
      disk(c, x + random() * 25 - 12, z + random() * 22 - 11, 6, i % 2 ? "#476b51" : "#63824b");
  }
  road(c, [-240, 65], [-100, 65], [0, 0], [240, 0]);
  road(c, [0, 0], [0, 240]);
}

function ridge(c: Ctx, random: Random) {
  road(c, [-240, 0], [0, 0], [0, 240]);
  for (const bounds of [[-190, -117, -74, -61], [44, 40, 164, 92], [-152, 75, -68, 179]] as const) {
    pool(c, random, [...bounds], true);
    const [x, z, right, bottom] = bounds;
    const seam: Point[] = [];
    for (let d = 0; d <= 10; d++) seam.push([x + (right - x) * d / 10, z + (bottom - z) * (.2 + random() * .6)]);
    path(c, 6, "#ba5625", ...seam);
    path(c, 2, "#efb95b", ...seam);
  }
  for (const [x, z, r] of [[140, -154, 16], [181, -84, 14], [-32, -121, 14],
    [-144, 44, 12], [-193, 93, 15], [59, 155, 14], [113, 183, 12]]) {
    disk(c, x, z, r, "#2c242a");
    disk(c, x - 2, z - 3, r * .8, "#67514d");
    disk(c, x - 3, z - 4, r * .6, "#9d7860");
  }
  disk(c, 69, -61, 24, "#231b1e");
  for (const x of [51, 83]) box(c, "#a36f45", [x, -77, x + 4, -44]);
  for (const z of [-75, -56]) box(c, "#e1af65", [48, z, 90, z + 4]);
}

function starhaven(c: Ctx, random: Random, harbor: boolean) {
  const stop = harbor ? 40 : 240;
  for (const x of [-120, 0, 120]) road(c, [x, -240], [x, stop]);
  for (const z of [-120, 0, 120]) if (z < stop) road(c, [-240, z], [240, z]);
  for (const [left, right] of [[-218, -148], [-95, -35], [35, 95], [148, 218]]) {
    const x = (left + right) / 2;
    for (const [top, bottom] of [[-218, -146], [-94, -49], [49, 94], [146, 218]]) {
      if (top > stop) continue;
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
    for (const x of [-92, 64]) for (const z of [-35, 19])
      for (let i = 0; i < 7; i++) box(c, i % 2 ? "#ca7641" : "#cdab71", [x + 4*i, z, x + 4*i + 4, z + 16]);
    return;
  }
  pool(c, random, [-240, 40, 240, 240]);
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
    for (const z of [89, 124]) box(c, "#dfcda0", [x - 21, z, x + 21, z + 10]);
  }
  disk(c, 190, 0, 24, "#c77d4e");
  disk(c, 190, 0, 17, "#e4d8b8");
  disk(c, 190, 0, 10, "#3f6170");
  disk(c, 190, 0, 6, "#ffe67c");
}

export function landscape(c: Ctx, zone: Landscape, random: Random) {
  box(c, ground[zone], [-240, -240, 240, 240]);
  switch (zone) {
    case "meadow": return meadow(c, random);
    case "fen": return fen(c, random);
    case "ridge": return ridge(c, random);
    case "capital": return starhaven(c, random, false);
    case "harbor": return starhaven(c, random, true);
  }
}
