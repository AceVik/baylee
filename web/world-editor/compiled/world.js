// The server validates exact pack bytes. Keep optional sections absent until authored.
export const zones = { town: "Sonnenhain", forest: "Flüsterwald", dungeon: "Echogewölbe" };
export const keys = Object.keys(zones);
export const roles = {
    Guide: "Wegweiser",
    Warden: "Wache",
    Merchant: "Händler",
    Villager: "Bewohner",
    Enemy: "Gegner",
};
export const people = { Human: "Mensch", Catfolk: "Katzenvolk", Elf: "Elf", Dwarf: "Zwerg" };
export const items = {
    Band: "Ring",
    Charm: "Amulett",
    Boots: "Stiefel",
    Mantle: "Mantel",
    Pauldrons: "Schulterplatten",
    Crown: "Krone",
    Hood: "Kapuze",
};
export const models = {
    House: "Haus",
    Wall: "Mauer",
    Roof: "Dach",
    Door: "Tür",
    Arch: "Torbogen",
    Pillar: "Säule",
    Fence: "Zaun",
    Tree: "Laubbaum",
    Pine: "Tanne",
    Boulder: "Fels",
    Crate: "Kiste",
    Brazier: "Feuerschale",
    Stall: "Marktstand",
};
export const point = (x, z) => ({ x, z });
export const clamp = (n, min = -240, max = 240) => Math.min(max, Math.max(min, n));
export const coord = (n) => clamp(Math.round(n));
export const equal = (a, b) => a?.kind === b.kind && a.index === b.index;
export const available = (w) => keys.filter((k) => w[k]);
export const allNpcs = (w) => available(w).flatMap((k) => w[k].npcs);
// Visual extents of the client's modular kit in decimetres. Tree canopies
// extend beyond their collidable trunk, arches and roofs remain passable.
const extents = {
    House: [60, 50],
    Wall: [30, 4.4],
    Roof: [36, 36],
    Arch: [30, 6.2],
    Door: [30, 6.2],
    Pillar: [10.4, 10.4],
    Fence: [30, 1.6],
    Tree: [37, 37],
    Pine: [37, 37],
    Boulder: [27.2, 22.8],
    Crate: [10, 10],
    Brazier: [10, 10],
    Stall: [40, 20],
};
export function footprint(prop) {
    const [x, z] = extents[prop.model];
    return {
        x: (x * prop.scale) / 100,
        z: (z * prop.scale) / 100,
        turn: (-prop.yaw * Math.PI) / 180,
    };
}
export function blocker(prop) {
    if (prop.model === "Roof" || prop.model === "Arch")
        return;
    const { x, z, turn } = footprint(prop);
    if (["Tree", "Pine", "Pillar", "Brazier"].includes(prop.model)) {
        const radius = prop.model === "Pine" || prop.model === "Tree" ? prop.scale * 0.035 : x * 0.5;
        return { Disc: { center: { ...prop.at }, radius: Math.max(1, Math.round(radius)) } };
    }
    const c = Math.abs(Math.cos(turn)), s = Math.abs(Math.sin(turn));
    const dx = Math.max(1, Math.round((c * x + s * z) / 2)), dz = Math.max(1, Math.round((s * x + c * z) / 2));
    const corner = (sign) => point(coord(prop.at.x + sign * dx), coord(prop.at.z + sign * dz));
    return { Rect: { min: corner(-1), max: corner(1) } };
}
export function decode(text) {
    const world = JSON.parse(text);
    // Match the engine's compatibility view for legacy two-zone packages.
    if (world.version === 1) {
        for (const zone of ["town", "forest"]) {
            const region = world[zone];
            region.exits = [
                { at: region.exit, edge: region.exit, to: zone === "town" ? "Forest" : "Town" },
            ];
        }
    }
    return world;
}
export function encode(world) {
    const omit = (key, value) => world.version === 1 && key === "exits" ? undefined : value;
    const pretty = JSON.stringify(world, omit, 2) + "\n";
    return bytes(pretty) > 524288 ? JSON.stringify(world, omit) : pretty;
}
export const bytes = (s) => new TextEncoder().encode(s).length;
export function nextId(rows, limit = 65535) {
    const ids = new Set(rows.map((r) => r.id));
    const next = Math.max(0, ...ids) + 1;
    if (next <= limit)
        return next;
    let id = 1;
    while (ids.has(id))
        id++;
    if (id > limit)
        throw Error("Keine freie ID mehr verfügbar.");
    return id;
}
export function center(obstacle) {
    if ("Disc" in obstacle)
        return obstacle.Disc.center;
    const { min, max } = obstacle.Rect;
    return point(Math.round((min.x + max.x) / 2), Math.round((min.z + max.z) / 2));
}
export function position(region, { kind, index, part }) {
    switch (kind) {
        case "npc": {
            const n = region.npcs[index];
            return typeof part === "number"
                ? region.patrols?.find((p) => p.id === n.id)?.route[part]
                : n.at;
        }
        case "spawn":
            return region.spawn;
        case "quest":
            return undefined;
        case "scenery":
            return region.scenery?.[index].at;
        case "exit":
            return region.exits[index][part === "edge" ? "edge" : "at"];
        case "obstacle": {
            const o = region.obstacles[index];
            if ("Rect" in o && (part === "min" || part === "max"))
                return o.Rect[part];
            if ("Disc" in o && part === "radius") {
                const { center, radius } = o.Disc;
                return point(center.x + (center.x + radius > 240 ? -radius : radius), center.z);
            }
            return center(o);
        }
    }
}
export function move(region, handle, to) {
    const { kind, index, part } = handle;
    const here = position(region, handle);
    if (!here)
        return;
    if (kind === "obstacle") {
        const obstacle = region.obstacles[index];
        if ("Rect" in obstacle) {
            const { min, max } = obstacle.Rect;
            for (const axis of ["x", "z"]) {
                if (part === "min")
                    min[axis] = clamp(to[axis], -240, max[axis] - 1);
                else if (part === "max")
                    max[axis] = clamp(to[axis], min[axis] + 1, 240);
                else {
                    const delta = clamp(to[axis] - here[axis], -240 - min[axis], 240 - max[axis]);
                    min[axis] += delta;
                    max[axis] += delta;
                }
            }
            return;
        }
        if (part === "radius") {
            const { center } = obstacle.Disc;
            obstacle.Disc.radius = clamp(Math.round(Math.hypot(center.x - to.x, center.z - to.z)), 1, 240);
            return;
        }
    }
    Object.assign(here, to);
    if (kind === "exit" && index === 0 && part !== "edge")
        region.exit = { ...here };
}
export function newNpc(w, role, at) {
    const id = nextId(allNpcs(w));
    return {
        id,
        role,
        at,
        name: { de: roles[role] + " " + id, en: role + " " + id },
        dialogue: { de: "Willkommen.", en: "Welcome." },
        offers: role === "Merchant" ? [{ item: "Band", price: 5 }] : [],
        appearance: { people: "Human", skin: 1, hair: 1, eyes: 2, cloak: 3, style: 1 },
    };
}
export function place(scene, tool, at) {
    const region = scene.world[scene.zone];
    if (tool in models) {
        const index = (region.scenery ??= []).push({ at, model: tool, scale: 100, yaw: 0 }) - 1;
        scene.selected = { kind: "scenery", index };
    }
    else if (tool in roles) {
        const index = region.npcs.push(newNpc(scene.world, tool, at)) - 1;
        scene.selected = { kind: "npc", index };
    }
    else if (tool === "rect" || tool === "disc") {
        const min = point(clamp(at.x - 15, -240, 210), clamp(at.z - 10, -240, 220));
        const obstacle = tool === "rect"
            ? { Rect: { min, max: point(min.x + 30, min.z + 20) } }
            : { Disc: { center: at, radius: 12 } };
        scene.selected = { kind: "obstacle", index: region.obstacles.push(obstacle) - 1 };
    }
    else if (tool === "waypoint" && scene.selected?.kind === "npc") {
        const id = region.npcs[scene.selected.index].id;
        const existing = region.patrols?.find((p) => p.id === id);
        if (!existing)
            (region.patrols ??= []).push({ id, route: [at] });
        else if (existing.route.length < 16)
            existing.route.push(at);
    }
}
export function remove(scene) {
    const region = scene.world[scene.zone];
    if (!scene.selected)
        return;
    const { kind, index } = scene.selected;
    if (kind === "quest")
        scene.world.quests.splice(index, 1);
    if (kind === "scenery")
        region.scenery?.splice(index, 1);
    if (kind === "obstacle")
        region.obstacles.splice(index, 1);
    if (kind === "npc") {
        const { id } = region.npcs[index];
        if (scene.world.quests.some((q) => q.from === id || q.to === id || q.enemy === id)) {
            throw new Error("Diese Figur ist Teil einer Quest. Ändere zuerst die Questverweise.");
        }
        region.npcs.splice(index, 1);
        region.patrols = region.patrols?.filter((p) => p.id !== id);
        region.profiles = region.profiles?.filter((p) => p.id !== id);
        region.tiers = region.tiers?.filter((p) => p.id !== id);
        region.loot = region.loot?.filter((p) => p.id !== id);
    }
    scene.selected = null;
}
// A drag, a changed field and a whole AI proposal each take one history slot.
export class History {
    past = [];
    future = [];
    record(snapshot, current) {
        if (JSON.stringify(snapshot.world) === JSON.stringify(current.world))
            return false;
        this.past.push(snapshot);
        if (this.past.length > 50)
            this.past.shift();
        this.future = [];
        return true;
    }
    travel(current, redo) {
        const [source, target] = redo ? [this.future, this.past] : [this.past, this.future];
        const scene = source.pop();
        if (!scene)
            return current;
        target.push(current);
        return scene;
    }
}
