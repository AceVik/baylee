import { captions, center, clamp, coord, destination, equal, footprint, models, move, point, position, within, zoneRadius, } from "./world.js";
import { landscape, landmarks } from "./landscape.js";
import { Labels } from "./labels.js";
import { origin } from "./costume.js";
import { portrait as thumbnail } from "./emblem.js";
const gold = "#ffd888";
const mint = "#8ee4c8";
const coral = "#ff9479";
const ink = "#10201e";
function circle(c, x, y, r, fill, stroke = "") {
    c.beginPath();
    c.arc(x, y, r, 0, Math.PI * 2);
    c.fillStyle = fill;
    c.fill();
    if (stroke) {
        c.strokeStyle = stroke;
        c.stroke();
    }
}
function line(c, a, b, color, width) {
    c.beginPath();
    c.moveTo(a.x, a.z);
    c.lineTo(b.x, b.z);
    c.strokeStyle = color;
    c.lineWidth = width;
    c.stroke();
}
function polygon(c, points, color) {
    c.beginPath();
    for (const [x, y] of points)
        c.lineTo(x, y);
    c.closePath();
    c.fillStyle = color;
    c.fill();
}
function stamp(c, model) {
    c.save();
    c.lineWidth = 0.9;
    c.lineJoin = "round";
    if (model === "Tree" || model === "Pine") {
        c.fillStyle = "#956644";
        c.fillRect(-1.5, 1, 3, 10);
        if (model === "Pine") {
            for (let i = 0; i < 3; i++) {
                const w = 9 - i * 1.6;
                polygon(c, [
                    [-w, 7 - 4 * i],
                    [0, -4 - 4 * i],
                    [w, 7 - 4 * i],
                ], ["#294f42", "#4d8268", "#86ad83"][i]);
            }
        }
        else {
            for (const [x, y, r] of [
                [-4, 0, 6],
                [4, 1, 6],
                [1, -5, 6],
                [-4, -4, 4],
            ])
                circle(c, x, y, r, y < 0 ? "#8f9d55" : "#547149", "#324a38");
        }
    }
    else if (model === "Boulder") {
        polygon(c, [
            [-11, 5],
            [-8, -5],
            [2, -9],
            [10, -1],
            [9, 7],
            [-4, 9],
        ], "#86897f");
        polygon(c, [
            [-8, -5],
            [2, -9],
            [10, -1],
            [-1, 0],
        ], "#c7bca3");
        polygon(c, [
            [10, -1],
            [9, 7],
            [-4, 9],
            [-1, 0],
        ], "#565e61");
    }
    else if (model === "Brazier") {
        circle(c, 0, 0, 10, "#462e20", "#e9ac5d");
        polygon(c, [
            [1, -9],
            [6, 0],
            [4, 6],
            [-3, 7],
            [-6, 0],
            [-3, -4],
            [-1, 0],
        ], "#ee7731");
        circle(c, 0, 3, 3, "#ffe589");
    }
    else if (model === "Pillar") {
        circle(c, 0, 0, 10, "#766354", "#e5bd77");
        circle(c, 0, 0, 7, "#bca889", "#51473f");
        circle(c, 0, 0, 4, "#9f8871", "#d7c6a9");
    }
    else if (model === "Wall" || model === "Fence") {
        for (let j = 0; j < 3; j++)
            for (let i = -1; i < 2; i++) {
                c.fillStyle = model === "Wall" ? ["#90887c", "#baaa91", "#887866"][j] : "#b17c42";
                c.fillRect(i * 7 - 3 + (j % 2) * 2, -6 + j * 4, 6.6, 3.8);
            }
        if (model === "Fence") {
            c.fillStyle = "#67432c";
            c.fillRect(-7, -9, 3, 18);
            c.fillRect(6, -9, 3, 18);
        }
    }
    else if (model === "Arch" || model === "Door") {
        c.beginPath();
        c.moveTo(-8, 9);
        c.lineTo(-8, -2);
        c.arc(0, -2, 8, Math.PI, 0);
        c.lineTo(8, 9);
        c.fillStyle = model === "Door" ? "#704831" : "#223331";
        c.fill();
        c.strokeStyle = "#c8af82";
        c.lineWidth = 3;
        c.stroke();
        if (model === "Door")
            circle(c, 4, 2, 1.5, gold);
    }
    else if (model === "Crate") {
        c.fillStyle = "#70442d";
        c.fillRect(-8, -8, 16, 16);
        c.strokeStyle = "#cf9a58";
        c.lineWidth = 2;
        c.strokeRect(-8, -8, 16, 16);
        line(c, point(-8, -8), point(8, 8), "#bd854e", 2);
        line(c, point(8, -8), point(-8, 8), "#bd854e", 2);
    }
    else {
        c.fillStyle = "#55362a";
        c.fillRect(-9, -2, 18, 11);
        c.fillStyle = "#f1bc64";
        c.fillRect(-6, 2, 4, 4);
        c.fillRect(2, 2, 4, 4);
        if (model === "Stall") {
            for (let j = 0; j < 5; j++) {
                c.fillStyle = j % 2 ? "#d8bd81" : "#9f4940";
                c.fillRect(j * 4 - 10, -7, 4, 8);
            }
        }
        else {
            polygon(c, [
                [-12, 1],
                [-6, -9],
                [5, -9],
                [12, 1],
            ], model === "House" ? "#77939c" : "#b1624c");
            polygon(c, [
                [0, 1],
                [5, -9],
                [12, 1],
            ], model === "House" ? "#3d5868" : "#893a33");
            c.fillStyle = "#e1ae65";
            c.fillRect(-12, 0, 24, 1);
        }
    }
    c.restore();
}
export function icon(model) {
    const tile = document.createElement("canvas");
    tile.width = tile.height = 72;
    const c = tile.getContext("2d");
    c.translate(36, 36);
    c.scale(2.6, 2.6);
    stamp(c, model);
    return tile;
}
// Draw a plan view for broad roofs and linear pieces. Thin walls and
// fences keep their full length even when the map is zoomed out.
function building(c, model, x, z) {
    c.fillStyle = "#251e1a88";
    c.fillRect(2 - x / 2, 3 - z / 2, x, z);
    if (model === "House" || model === "Roof" || model === "Stall") {
        const stall = model === "Stall";
        const shades = stall
            ? ["#c78450", "#d4b481"]
            : model === "House"
                ? ["#45586a", "#5f7781"]
                : ["#8b5545", "#ae7157"];
        c.fillStyle = shades[0];
        c.fillRect(-x / 2, -z / 2, x, z);
        c.fillStyle = shades[1];
        c.fillRect(-x / 2, 0, x, z / 2);
        for (let i = 0; i < 8; i++) {
            c.fillStyle = stall && i % 2 ? "#7e302c" : "#17232d33";
            if (stall)
                c.fillRect((i / 8 - 0.5) * x, -z / 2, x / 8, z);
            else
                c.fillRect(-x / 2, (i / 8 - 0.5) * z, x, z / 40);
        }
        if (!stall) {
            for (const s of [-1, 1]) {
                polygon(c, [
                    [(s * x) / 2, -z / 2],
                    [(s * x) / 2, z / 2],
                    [s * x * 0.28, 0],
                ], s === 1 ? "#283b43" : "#71848a");
            }
            c.fillStyle = "#cba364";
            c.fillRect(-x * 0.3, -z / 38, x * 0.6, z / 19);
            if (model === "House") {
                c.fillStyle = "#483934";
                c.fillRect(-0.3 * x, -0.4 * z, x / 8, z / 6);
                c.fillStyle = "#b7a685";
                c.fillRect(-0.3 * x, -0.4 * z, x / 9, z / 8);
            }
        }
    }
    else {
        const fence = model === "Fence", arch = model === "Arch";
        c.fillStyle = fence ? "#cb955c" : model === "Door" ? "#90623b" : "#b6a48b";
        if (!arch)
            c.fillRect(-x / 2, -z / 2, x, z);
        const count = fence ? 3 : 6;
        for (let i = 0; i <= count; i++) {
            if (arch && i > 0 && i < count)
                continue;
            c.fillStyle = fence ? "#66452b" : "#685b4f";
            const w = fence ? x * 0.066 : model === "Wall" ? x * 0.021 : x * 0.175;
            c.fillRect((i / count - 0.5) * (x - w), -z / 2, w, z);
        }
    }
}
function propView(c, prop, selected, unit) {
    const { x, z, turn } = footprint(prop);
    c.save();
    c.translate(prop.at.x, prop.at.z);
    c.rotate(turn);
    if (["House", "Roof", "Stall", "Wall", "Fence", "Arch", "Door"].includes(prop.model))
        building(c, prop.model, x, z);
    else {
        c.save();
        if (["Tree", "Pine", "Brazier"].includes(prop.model))
            c.rotate(-turn);
        c.scale(x / 21, z / 21);
        stamp(c, prop.model);
        c.restore();
    }
    const gap = (selected ? 4 : 0) / unit;
    c.lineWidth = (selected ? 1.8 : 0.7) / unit;
    c.strokeStyle = selected ? gold : "#b5dcbd9c";
    c.strokeRect(-x / 2 - gap, -z / 2 - gap, x + gap * 2, z + gap * 2);
    if (selected)
        polygon(c, [
            [-4 / unit, z / 2 + gap],
            [4 / unit, z / 2 + gap],
            [0, z / 2 + gap + 6 / unit],
        ], gold);
    c.restore();
}
// The basemap illustrates the fixed landscape. All editable geometry is
// drawn separately from the active pack in decimetres.
function backdrop(zone, limit) {
    const tile = document.createElement("canvas");
    tile.width = tile.height = 1440;
    const c = tile.getContext("2d");
    const side = limit * 2;
    c.scale(tile.width / side, tile.height / side);
    c.translate(limit, limit);
    let seed = 194371;
    const random = () => (seed = (Math.imul(1664525, seed) + 1013904223) >>> 0) / 4294967296;
    c.fillStyle = zone === "town" ? "#344a39" : zone === "forest" ? "#213e37" : "#3c393a";
    c.fillRect(-limit, -limit, side, side);
    if (zone === "dungeon") {
        for (let z = -240; z < 240; z += 12)
            for (let x = -250; x < 240; x += 22) {
                c.fillStyle = random() > 0.5 ? "#59504b" : "#514943";
                c.fillRect(x + (z % 24 ? 10 : 0), z, 21, 11);
            }
        for (const z of [-163, -50, 50, 157]) {
            circle(c, 0, z, 31, "#352b2c", "#917659");
            circle(c, 0, z, 26, "#594843", "#a88a5a");
            circle(c, 0, z, 22, "#312c29", "#917659");
        }
    }
    else if (zone === "town" || zone === "forest") {
        for (let i = 0; i < 1650 * limit / 240; i++) {
            const x = random() * side - limit, z = random() * side - limit;
            if (Math.abs(x) < (zone === "town" ? 125 : 67))
                continue;
            const r = random() * 11 + 3;
            circle(c, x, z + 2, r, "#101a1a66");
            circle(c, x, z, r * 0.88, random() > 0.5 ? "#506442" : "#3f5b48", "#243f38");
            circle(c, x - 1, z - 2, r * 0.58, random() > 0.5 ? "#6a7449" : "#4d6c4a");
        }
        if (zone === "town") {
            c.fillStyle = "#726951";
            c.fillRect(-57, -240, 114, 351);
            c.fillRect(-27, 100, 54, 140);
            for (const z of [-225, -78, 9, 97])
                c.fillRect(-240, z - 10, 480, 20);
            for (const r of [56, 48, 29, 25])
                circle(c, 0, 0, r, "#80735b", "#504f43");
            c.fillStyle = "#21505a";
            c.fillRect(-240, -130, 480, 40);
            for (let i = 0; i < 155; i++) {
                c.fillStyle = "#89d1c533";
                c.fillRect(random() * 480 - 240, random() * 38 - 129, random() * 11 + 2, 0.9);
            }
            for (let i = 0; i < 8; i++) {
                c.fillStyle = i % 2 ? "#847059" : "#ac906d";
                c.fillRect(-25, -130 + i * 5, 50, 4.6);
            }
            for (const x of [-25, 25])
                line(c, point(x, -130), point(x, -90), "#d5af77", 2);
            for (const sign of [-1, 1]) {
                for (const z of [-180, -40, 60]) {
                    c.save();
                    c.translate(sign * 90, z);
                    building(c, "House", 60, 50);
                    c.restore();
                }
                c.save();
                c.translate(sign * 40, -72);
                building(c, "Stall", 30, 20);
                c.restore();
            }
            circle(c, 0, 0, 17, "#9f8460", "#d8bd8c");
            circle(c, 0, 0, 14, "#408f93", "#34474a");
            circle(c, 0, 0, 8, "#77c0bd", "#cadaad");
            circle(c, 0, 0, 5, "#af8954", "#ead7a8");
        }
        else {
            for (let z = -limit; z < limit; z++) {
                c.fillStyle = "#6a674b";
                c.fillRect(-21 + Math.sin(z / 46) * 13, z, 42, 1.2);
            }
        }
    }
    else
        landscape(c, zone, random, limit);
    for (let i = 0; i < 18500; i++) {
        c.fillStyle = random() > 0.4 ? "#081b1d21" : "#f5e1a619";
        c.fillRect(random() * side - limit, random() * side - limit, random() * 3 + 0.3, 1.1);
    }
    const shade = c.createRadialGradient(0, 0, limit * .275, 0, 0, limit * 1.3125);
    shade.addColorStop(0, "#00000000");
    shade.addColorStop(1, "#08191ac4");
    c.fillStyle = shade;
    c.fillRect(-limit, -limit, side, side);
    return tile;
}
export class Atlas {
    canvas;
    controls;
    waypoints = new Map();
    backgrounds = new Map();
    portraits = new Map();
    zoom = 1;
    offset = point(0, 0);
    drag;
    preview;
    trace;
    cursor = point(0, 0);
    scheduled = false;
    constructor(canvas, controls) {
        this.canvas = canvas;
        this.controls = controls;
        new ResizeObserver(() => this.draw()).observe(canvas);
        canvas.onpointerdown = (e) => this.start(e);
        canvas.onpointermove = (e) => this.motion(e);
        canvas.onpointerup = canvas.onpointercancel = canvas.onlostpointercapture =
            (e) => this.end(e.pointerId);
        canvas.oncontextmenu = (e) => e.preventDefault();
        canvas.onwheel = (e) => {
            e.preventDefault();
            if (!this.drag)
                this.scale(e.deltaY > 0 ? 0.85 : 1 / 0.85, this.local(e));
        };
    }
    get limit() {
        const { world, zone } = this.controls.scene();
        return zoneRadius(world, zone);
    }
    get compact() {
        return this.limit > 240 && this.zoom < 1.6;
    }
    get unit() {
        return (Math.max(0.1, Math.min(this.canvas.clientWidth - 48, this.canvas.clientHeight - 48) / (this.limit * 2)) *
            this.zoom);
    }
    local(e) {
        const rect = this.canvas.getBoundingClientRect();
        return point(e.clientX - rect.left - rect.width / 2, e.clientY - rect.top - rect.height / 2);
    }
    world(p) {
        return point((p.x - this.offset.x) / this.unit, (p.z - this.offset.z) / this.unit);
    }
    snap(p) {
        const step = this.controls.snap();
        const round = (n) => coord(Math.round(n / step) * step, this.limit);
        return point(round(p.x), round(p.z));
    }
    fit() {
        this.offset = point(0, 0);
        this.cursor = point(0, 0);
        this.zoom = 1;
        this.draw();
    }
    scale(factor, at = point(0, 0)) {
        const before = this.world(at);
        this.zoom = clamp(this.zoom * factor, 0.5, 8 * this.limit / 240);
        this.offset = point(at.x - before.x * this.unit, at.z - before.z * this.unit);
        this.draw();
    }
    end(pointer) {
        const drag = this.drag;
        if (drag?.pointer !== pointer)
            return;
        this.drag = undefined;
        if (drag.before)
            this.controls.changed(drag.before);
    }
    start(e) {
        if (this.drag || !e.isPrimary)
            return;
        this.canvas.focus();
        const p = this.local(e);
        const at = this.world(p);
        const tool = this.controls.tool();
        const base = { ...p, pointer: e.pointerId, px: this.offset.x, pz: this.offset.z };
        const scene = this.controls.scene();
        if (e.button || tool === "pan")
            this.drag = base;
        else if (tool === "plan") {
            if (!within(at, this.limit))
                return;
            const anchor = this.snap(at);
            this.drag = { ...base, anchor };
            this.trace?.(anchor, anchor);
        }
        else if (tool !== "select") {
            if (within(at, this.limit))
                this.controls.add(this.snap(at));
        }
        else {
            const handle = this.hit(at);
            this.controls.select(handle);
            if (handle && handle.kind !== "portal") {
                const before = structuredClone(scene);
                this.drag = {
                    ...base,
                    handle,
                    before,
                    origin: position(before.world[before.zone], handle, this.limit),
                };
            }
        }
        if (this.drag)
            this.canvas.setPointerCapture(e.pointerId);
    }
    motion(e) {
        if (this.drag && e.pointerId !== this.drag.pointer)
            return;
        const p = this.local(e);
        const d = this.drag;
        const scene = this.controls.scene();
        this.cursor = this.snap(this.world(p));
        if (d?.anchor)
            this.trace?.(d.anchor, this.cursor);
        else if (d && d.handle && d.origin && d.before) {
            const at = this.snap(point(d.origin.x + (p.x - d.x) / this.unit, d.origin.z + (p.z - d.z) / this.unit));
            move(scene.world[scene.zone], d.handle, at, this.limit);
            this.draw();
        }
        else if (d) {
            this.offset = point(d.px + p.x - d.x, d.pz + p.z - d.z);
            this.draw();
        }
        else {
            this.controls.status(this.cursor, this.zoom);
            const tool = this.controls.tool();
            const handle = tool === "select" ? this.hit(this.world(p)) : null;
            const cursor = tool === "pan" ? "pan" : tool !== "select" ? "place"
                : handle?.kind === "portal" ? "inspect" : handle ? "move" : "";
            if (this.canvas.className !== cursor)
                this.canvas.className = cursor;
        }
    }
    handles(r) {
        const handles = [];
        const selected = this.controls.scene().selected;
        const layers = this.controls.layers();
        if (selected?.kind === "obstacle" && layers.solids) {
            if ("Rect" in r.obstacles[selected.index])
                handles.push({ ...selected, part: "min" }, { ...selected, part: "max" });
            else
                handles.push({ ...selected, part: "radius" });
        }
        if (selected?.kind === "npc" && layers.paths) {
            r.patrols
                ?.find((p) => p.id === r.npcs[selected.index].id)
                ?.route.forEach((_, part) => handles.push({ ...selected, part }));
        }
        if (selected?.kind === "exit" && this.controls.scene().world.version !== 1)
            handles.push({ ...selected, part: "edge" });
        return handles;
    }
    hit(p) {
        const scene = this.controls.scene();
        const region = scene.world[scene.zone];
        const unit = this.unit;
        const distance = (a) => Math.hypot(a.x - p.x, a.z - p.z) * unit;
        // At overview scale a spawn, gate and crossing may be less than ten
        // pixels apart. Prefer the closest centre, retaining priority on ties.
        let best = null, nearest = Infinity;
        const consider = (at, px, handle) => {
            const d = distance(at);
            if (d < px && d < nearest) {
                nearest = d;
                best = handle;
            }
        };
        for (const h of this.handles(region))
            consider(position(region, h, this.limit), 10, h);
        const target = scene.selected;
        if (target &&
            target.kind !== "quest" &&
            (target.kind !== "obstacle" || this.controls.layers().solids)) {
            const center = position(region, target, this.limit);
            if (center)
                consider(center, 10, target);
        }
        const actorRadius = this.compact ? 10 : 15;
        for (let index = region.npcs.length - 1; index >= 0; index--)
            consider(region.npcs[index].at, actorRadius, { kind: "npc", index });
        consider(region.spawn, 10, { kind: "spawn", index: 0 });
        const waypoint = this.waypoints.get(scene.zone);
        if (waypoint)
            consider(waypoint, 12, { kind: "portal", index: 0 });
        region.exits.forEach((gate, index) => consider(gate.at, 12, { kind: "exit", index }));
        if (best)
            return best;
        const model = region.scenery?.findLastIndex((m) => {
            const { x, z, turn } = footprint(m);
            const dx = p.x - m.at.x, dz = p.z - m.at.z, co = Math.cos(turn), si = Math.sin(turn);
            return (Math.abs(dx * co + dz * si) <= Math.max(6 / unit, x / 2) &&
                Math.abs(dz * co - dx * si) <= Math.max(6 / unit, z / 2));
        }) ?? -1;
        if (model >= 0)
            return { kind: "scenery", index: model };
        if (this.controls.layers().solids) {
            const index = region.obstacles.findLastIndex((o) => {
                if ("Disc" in o)
                    return distance(o.Disc.center) < o.Disc.radius * unit;
                const { min, max } = o.Rect;
                return p.x >= min.x && p.x <= max.x && p.z >= min.z && p.z <= max.z;
            });
            if (index >= 0)
                return { kind: "obstacle", index };
        }
        return null;
    }
    draw() {
        // Apply edits and hit tests immediately, but merge pointer bursts,
        // portrait loads and resize notifications into one paint per frame.
        if (this.scheduled)
            return;
        this.scheduled = true;
        requestAnimationFrame(() => {
            this.scheduled = false;
            this.paint();
        });
    }
    paint() {
        const canvas = this.canvas;
        const c = canvas.getContext("2d");
        const scene = this.controls.scene(), zone = scene.zone;
        const region = scene.world[zone], selected = scene.selected;
        const layers = this.controls.layers();
        const unit = this.unit, limit = this.limit;
        this.controls.status(this.cursor, this.zoom);
        const dpi = Math.min(devicePixelRatio, 2);
        const width = canvas.clientWidth, height = canvas.clientHeight;
        if (!width || !height)
            return;
        if (canvas.width !== Math.round(width * dpi))
            canvas.width = Math.round(width * dpi);
        if (canvas.height !== Math.round(height * dpi))
            canvas.height = Math.round(height * dpi);
        c.clearRect(0, 0, canvas.width, canvas.height);
        c.save();
        c.scale(dpi, dpi);
        c.translate(width / 2 + this.offset.x, height / 2 + this.offset.z);
        c.scale(unit, unit);
        // Keep the last pair of neighbouring maps ready for gate inspection.
        // Older packs use the same zone IDs with shorter trails and smaller bounds.
        const key = zone + ":" + limit;
        let image = this.backgrounds.get(key);
        if (!image) {
            if (this.backgrounds.size === 2) {
                const [first, canvas] = this.backgrounds.entries().next().value;
                this.backgrounds.delete(first);
                canvas.width = canvas.height = 1;
            }
            this.backgrounds.set(key, image = backdrop(zone, limit));
        }
        else if (this.backgrounds.keys().next().value === key && this.backgrounds.size > 1) {
            this.backgrounds.delete(key);
            this.backgrounds.set(key, image);
        }
        c.drawImage(image, -limit, -limit, limit * 2, limit * 2);
        if (zone === "forest" && region.exits.some((gate) => destination(gate) === "fen"))
            line(c, point(10, 65), point(limit, 65), "#6a674b", 20);
        landmarks(c, zone, region.obstacles, limit);
        c.strokeStyle = "#b19a67";
        c.lineWidth = 1 / unit;
        c.strokeRect(-limit, -limit, limit * 2, limit * 2);
        c.textAlign = "center";
        c.textBaseline = "middle";
        if (layers.grid) {
            const step = unit < .65 ? 40 : unit < 1.6 ? 20 : 10;
            for (let t = -limit; t <= limit; t += step) {
                const major = t % (step * 4) === 0;
                const color = major ? "#faefc02e" : "#faefc013";
                line(c, point(-limit, t), point(limit, t), color, 1 / unit);
                line(c, point(t, -limit), point(t, limit), color, 1 / unit);
                if (major) {
                    c.fillStyle = "#93aca1";
                    c.font = 10 / unit + "px monospace";
                    c.fillText(String(t), t, -limit - 11 / unit);
                    c.fillText(String(t), -limit - 15 / unit, t);
                }
            }
        }
        if (layers.solids)
            region.obstacles.forEach((o, index) => {
                const active = equal(selected, { kind: "obstacle", index });
                c.beginPath();
                const p = center(o);
                if ("Disc" in o)
                    c.arc(p.x, p.z, o.Disc.radius, 0, 2 * Math.PI);
                else {
                    const { min, max } = o.Rect;
                    c.rect(min.x, min.z, max.x - min.x, max.z - min.z);
                }
                c.lineWidth = (active ? 2 : 1) / unit;
                c.strokeStyle = active ? gold : "#dda375bc";
                c.fillStyle = active ? "#ffc66154" : "#321e1c46";
                c.fill();
                c.stroke();
                c.save();
                c.clip();
                const [left, top, right, bottom] = "Rect" in o
                    ? [o.Rect.min.x, o.Rect.min.z, o.Rect.max.x, o.Rect.max.z]
                    : [p.x - o.Disc.radius, p.z - o.Disc.radius, p.x + o.Disc.radius, p.z + o.Disc.radius];
                const dz = bottom - top;
                c.beginPath();
                for (let i = left - dz; i < right; i += 8) {
                    c.moveTo(i, top);
                    c.lineTo(i + dz, bottom);
                }
                c.strokeStyle = "#ffb78426";
                c.lineWidth = 0.9;
                c.stroke();
                c.restore();
            });
        region.scenery?.forEach((m, index) => propView(c, m, equal(selected, { kind: "scenery", index }), unit));
        if (this.preview && this.controls.tool() === "plan") {
            const { props, obstacles, start, end, error } = this.preview;
            const tint = error ? coral : mint;
            c.save();
            c.globalAlpha = 0.85;
            for (const prop of props) {
                if (!within(prop.at, limit))
                    continue;
                propView(c, prop, false, unit);
                const { x, z, turn } = footprint(prop);
                c.save();
                c.translate(prop.at.x, prop.at.z);
                c.rotate(turn);
                c.strokeStyle = tint;
                c.lineWidth = 1.8 / unit;
                c.strokeRect(-x / 2, -z / 2, x, z);
                c.restore();
            }
            c.globalAlpha = 1;
            for (const o of obstacles) {
                c.beginPath();
                if ("Disc" in o)
                    c.arc(o.Disc.center.x, o.Disc.center.z, o.Disc.radius, 0, Math.PI * 2);
                else {
                    const { min, max } = o.Rect;
                    c.rect(min.x, min.z, max.x - min.x, max.z - min.z);
                }
                c.fillStyle = "#ff974b66";
                c.fill();
                c.strokeStyle = gold;
                c.lineWidth = 1.5 / unit;
                c.stroke();
            }
            c.setLineDash([6 / unit, 4 / unit]);
            line(c, start, end, tint, 2 / unit);
            c.setLineDash([]);
            circle(c, end.x, end.z, 4 / unit, tint, ink);
            circle(c, start.x, start.z, 6 / unit, gold, ink);
            c.restore();
        }
        c.save();
        c.scale(1 / unit, 1 / unit);
        const labels = new Labels();
        const marker = (p, active, color, s) => {
            const r = this.compact ? (s === "✦" ? 5 : 6) : 9;
            labels.reserve(p.x * unit, p.z * unit, r);
            c.lineWidth = active ? 2 : 1.3;
            circle(c, p.x * unit, p.z * unit, r, ink, active ? gold : color);
            c.fillStyle = active ? gold : color;
            c.font = this.compact ? "bold 10px system-ui" : "bold 13px system-ui";
            c.fillText(s, p.x * unit, p.z * unit + 0.5);
        };
        region.exits.forEach((e, index) => {
            const active = equal(selected, { kind: "exit", index });
            if (layers.paths && scene.world.version > 1) {
                const edge = point(e.edge.x * unit, e.edge.z * unit);
                line(c, point(e.at.x * unit, e.at.z * unit), edge, active ? gold : mint, 1.5);
                circle(c, edge.x, edge.z, 3, mint);
                labels.reserve(edge.x, edge.z, 3);
            }
            const dx = e.edge.x - e.at.x, dz = e.edge.z - e.at.z;
            const arrow = Math.abs(dx) > Math.abs(dz) ? (dx > 0 ? "→" : "←") : dz ? (dz > 0 ? "↓" : "↑") : "↔";
            marker(e.at, active, mint, arrow);
            const towards = Math.sign(dz);
            const dy = towards ? -21 * towards : e.at.z > 0 ? 21 : -21;
            labels.add(e.at.x * unit, e.at.z * unit, captions[destination(e)], mint, dy, active ? 2 : 1);
        });
        marker(region.spawn, selected?.kind === "spawn", "#e7d3a6", "✦");
        c.restore();
        if (layers.paths)
            for (const p of region.patrols ?? []) {
                const index = region.npcs.findIndex((n) => n.id === p.id);
                if (index < 0)
                    continue;
                const active = equal(selected, { kind: "npc", index });
                const route = [region.npcs[index].at, ...p.route, region.npcs[index].at];
                c.setLineDash([5 / unit, 4 / unit]);
                for (let i = 1; i < route.length; i++)
                    line(c, route[i - 1], route[i], active ? gold : "#ade0c491", (active ? 2 : 1.5) / unit);
                c.setLineDash([]);
                for (const x of p.route)
                    circle(c, x.x, x.z, 3 / unit, mint);
            }
        c.scale(1 / unit, 1 / unit);
        const actors = region.npcs.map((n, index) => ({
            n,
            index,
            active: equal(selected, { kind: "npc", index }),
        }));
        const quest = selected?.kind === "quest" ? scene.world.quests[selected.index] : null;
        actors.sort((a, b) => Number(a.active) - Number(b.active));
        for (const { n, active } of actors) {
            const x = n.at.x * unit, y = n.at.z * unit;
            const highlighted = active || (quest && [quest.from, quest.to, quest.enemy].includes(n.id));
            const radius = this.compact ? (highlighted ? 12 : 8) : (highlighted ? 16 : 12);
            labels.reserve(x, y, highlighted ? radius + 4 : radius);
            const aggressive = n.role === "Enemy" && n.disposition === "Aggressive";
            const color = aggressive ? coral : n.role === "Enemy" ? gold : n.role === "Merchant" ? "#f1bb70" : "#89cbb4";
            if (active && aggressive) {
                // The realm checks line of sight against solids inside this radius.
                c.save();
                c.lineWidth = 1.5;
                c.setLineDash([6, 4]);
                circle(c, x, y, 40 * unit, "#ff674c14", "#ff9479c9");
                c.restore();
            }
            if (highlighted) {
                c.lineWidth = 2;
                circle(c, x, y, radius + 4, "#201e10df", gold);
            }
            c.lineWidth = 1.5;
            circle(c, x, y, radius, ink, color);
            const src = origin(n);
            let portrait = this.portraits.get(src);
            if (!portrait) {
                portrait = thumbnail(src);
                if (portrait instanceof HTMLImageElement)
                    portrait.onload = () => this.draw();
                this.portraits.set(src, portrait);
            }
            if (portrait instanceof HTMLCanvasElement || portrait.naturalWidth) {
                c.save();
                c.beginPath();
                c.arc(x, y, radius - 1, 0, Math.PI * 2);
                c.clip();
                c.drawImage(portrait, x - radius, y - radius, 2 * radius, 2 * radius);
                c.restore();
            }
            if (highlighted || this.zoom > 1.45 || region.npcs.length < 10)
                labels.add(x, y, n.name.de, highlighted ? gold : "#e3eee6", radius + 16, highlighted ? 2 : 0);
        }
        const portal = this.drag?.handle ? undefined : this.waypoints.get(zone);
        if (portal) {
            const active = selected?.kind === "portal";
            const x = portal.x * unit, y = portal.z * unit, r = this.compact ? 7 : 10;
            const ring = active ? gold : "#9deaff";
            c.save();
            c.shadowColor = "#1fafff";
            c.shadowBlur = 7;
            c.lineWidth = active ? 2 : 1.4;
            circle(c, x, y, r, "#0b2643", ring);
            circle(c, x, y, r - 3, "#2a74a7", "#8acdfe");
            c.restore();
            labels.reserve(x, y, r);
            if (active || selected?.kind === "spawn" || this.zoom > 1.45)
                labels.add(x, y, "Regionsportal", ring, r + 14, active ? 2 : 1);
        }
        for (const handle of this.handles(region)) {
            const p = position(region, handle, limit);
            labels.reserve(p.x * unit, p.z * unit, 6);
            c.lineWidth = 1;
            circle(c, p.x * unit, p.z * unit, 6, gold, ink);
        }
        labels.paint(c);
        c.restore();
        if (this.controls.tool() in models && canvas.className !== "place")
            canvas.className = "place";
    }
}
