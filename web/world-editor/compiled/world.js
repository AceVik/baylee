export const zones = {
    town: "Sonnenhain",
    forest: "Flüsterwald",
    dungeon: "Echogewölbe",
    meadow: "Goldauen",
    fen: "Schilfbruch",
    ridge: "Glutkamm",
    capital: "Sternhafen · Oberstadt",
    harbor: "Sternhafen · Hafenviertel",
    frost: "Frosthain",
    gorge: "Sonnenklamm",
    bloom: "Mondblütenhain",
    summit: "Sturmkrone",
};
// Keep the full names for search, inspectors and accessible button names.
export const captions = { ...zones, capital: "Oberstadt", harbor: "Hafenviertel" };
export const keys = Object.keys(zones);
export const roles = {
    Guide: "Wegweiser",
    Warden: "Wache",
    Merchant: "Händler",
    Villager: "Bewohner",
    Enemy: "Gegner",
};
export const people = {
    Human: "Mensch",
    Catfolk: "Katzenvolk",
    Elf: "Elf",
    Dwarf: "Zwerg",
    Foxfolk: "Kitsune",
    Riverfolk: "Meervolk",
    Stoneborn: "Elementar",
    Vampire: "Vampir",
};
export const grade = {
    Normal: "#FFFFFF", Magisch: "#66B8FF", Selten: "#FFD058", Legendär: "#FF8F40", Mythisch: "#CD8CFF",
};
// Name, slot, rarity, sale value, starting life, gold per victory.
export const catalogue = {
    Band: ["Tauring", "Hand", "Normal", 2, 1, 0],
    Charm: ["Laternenamulett", "Hals", "Normal", 3, 1, 0],
    Boots: ["Pfadstiefel", "Füße", "Normal", 3, 1, 0],
    Mantle: ["Bernsteinmantel", "Schultern", "Normal", 2, 1, 0],
    Pauldrons: ["Nachtfederplatten", "Schultern", "Selten", 10, 2, 0],
    Crown: ["Morgenkrone", "Kopf", "Selten", 12, 2, 0],
    Hood: ["Sternenkapuze", "Kopf", "Normal", 2, 1, 0],
    FrostSignet: ["Frostsiegelring", "Hand", "Magisch", 5, 0, 2],
    BriarBand: ["Dornenrosenring", "Hand", "Selten", 9, 1, 1],
    SunSeal: ["Sonnensiegel", "Hand", "Legendär", 18, 0, 4],
    Eclipse: ["Ring der Finsternis", "Hand", "Mythisch", 34, 1, 3],
    BoneTorc: ["Geweihanhänger", "Hals", "Magisch", 6, 0, 2],
    Tideglass: ["Gezeitenglas", "Hals", "Selten", 11, 1, 1],
    EmberHeart: ["Glutherz", "Hals", "Legendär", 20, 1, 2],
    OracleEye: ["Orakelauge", "Hals", "Mythisch", 36, 1, 3],
    Swiftsteps: ["Windlaubstiefel", "Füße", "Magisch", 6, 0, 2],
    Irontreads: ["Eisenstiefel", "Füße", "Selten", 10, 1, 1],
    Firewalkers: ["Feuerläufer", "Füße", "Legendär", 18, 1, 2],
    Voidsteps: ["Leerenschreiter", "Füße", "Mythisch", 35, 1, 3],
    BoarCap: ["Keilerkappe", "Kopf", "Magisch", 6, 1, 1],
    StarCirclet: ["Silberner Sternreif", "Kopf", "Selten", 10, 1, 2],
    SunMask: ["Sonnenmaske", "Kopf", "Legendär", 21, 2, 1],
    ThornDiadem: ["Dornendiadem", "Kopf", "Mythisch", 40, 2, 2],
    MossCape: ["Moosumhang", "Schultern", "Magisch", 6, 1, 1],
    StormGuard: ["Sturmschultern", "Schultern", "Selten", 10, 1, 2],
    GriffinGuard: ["Greifenplatten", "Schultern", "Legendär", 20, 2, 1],
    PhoenixCloak: ["Phönixmantel", "Schultern", "Legendär", 19, 1, 3],
    Nightveil: ["Nachtschleier", "Schultern", "Mythisch", 40, 2, 2],
    Beeswax: ["Bienenwachs", "Schatz", "Normal", 1, 0, 0],
    MoonPetal: ["Mondblüte", "Schatz", "Normal", 2, 0, 0],
    Shard: ["Kristallsplitter", "Schatz", "Magisch", 3, 0, 0],
    Amber: ["Bernstein", "Schatz", "Magisch", 4, 0, 0],
    FirePlume: ["Feuervogelfeder", "Schatz", "Selten", 7, 0, 0],
    Emberstone: ["Glutstein", "Schatz", "Legendär", 14, 0, 0],
    Pearl: ["Dämmerperle", "Schatz", "Mythisch", 28, 0, 0],
    TreetopVillage: ["Treetop Village", "Karte", "Magisch", 0, 0, 0],
    HeroicIntervention: ["Heroic Intervention", "Karte", "Legendär", 0, 0, 0],
    Hexdrinker: ["Hexdrinker", "Karte", "Selten", 0, 0, 0],
    FaerieConclave: ["Faerie Conclave", "Karte", "Magisch", 0, 0, 0],
};
export const templates = Object.keys(catalogue);
export const items = Object.fromEntries(templates.map((id) => [id, catalogue[id][0]]));
export const gear = templates.filter((id) => !["Schatz", "Karte"].includes(catalogue[id][1]));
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
export const enemyOpenings = {
    Vanguard: "Mit einem 1/1-Spielstein beginnen",
    Supplies: "Mit einem Speise-Spielstein beginnen",
    Treasure: "Mit einem getappten Schatz-Spielstein beginnen",
    Insight: "Hellsicht 2 nach Annahme der Starthand",
    Wisdom: "Eine zusätzliche Karte in der Starthand",
    Fortune: "Ein zusätzlicher kostenloser Mulligan",
};
/** Years, including the implicit age of residents created before this field existed. */
export const ages = { min: 18, max: 80, default: 30 };
export const point = (x, z) => ({ x, z });
export const clamp = (n, min, max) => Math.min(max, Math.max(min, n));
export const coord = (n, limit) => clamp(Math.round(n), -limit, limit);
export const within = (p, limit) => Math.max(Math.abs(p.x), Math.abs(p.z)) <= limit;
// Match the worker's ZoneSpec::radius(). The radius is derived, never
// serialized, so old packages retain the position and scale of every piece.
const radii = {
    town: 240, forest: 480, dungeon: 240, meadow: 480, fen: 480, ridge: 480,
    capital: 240, harbor: 240, frost: 480, gorge: 480, bloom: 480, summit: 480,
};
export const zoneRadius = (world, zone) => world.version >= 4 ? radii[zone] : 240;
export const equal = (a, b) => a?.kind === b.kind && a.index === b.index;
export const available = (w) => keys.filter((k) => w[k]);
export const allNpcs = (w) => available(w).flatMap((k) => w[k].npcs);
export const destination = (gate) => gate.to.toLowerCase();
// Validation metadata stays out of the editable world, undo history and exports.
export function previewWaypoints(value, world) {
    const found = new Map();
    const invalid = () => Error("Ungültige Portalvorschau.");
    if (typeof value === "string")
        return found; // Digest-only validator.
    if (!value || typeof value !== "object" || !("waypoints" in value) ||
        !Array.isArray(value.waypoints) || value.waypoints.length !== available(world).length)
        throw invalid();
    for (const pair of value.waypoints) {
        if (!Array.isArray(pair) || pair.length !== 2 || typeof pair[0] !== "string")
            throw invalid();
        const zone = pair[0].toLowerCase();
        const at = pair[1];
        if (!Object.hasOwn(zones, zone) || !world[zone] || found.has(zone) || !at ||
            !Number.isInteger(at.x) || !Number.isInteger(at.z) || !within(at, zoneRadius(world, zone)))
            throw invalid();
        found.set(zone, point(at.x, at.z));
    }
    return found;
}
/** Match by name. Exits can be listed in different orders on the two banks. */
export function oppositeGate(world, from, index) {
    const zone = destination(world[from].exits[index]);
    const reverse = world[zone]?.exits.findIndex((gate) => destination(gate) === from);
    if (reverse === undefined || reverse < 0)
        return;
    return { zone, index: reverse };
}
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
export function blocker(prop, limit) {
    if (prop.model === "Roof" || prop.model === "Arch")
        return;
    const { x, z, turn } = footprint(prop);
    if (["Tree", "Pine", "Pillar", "Brazier"].includes(prop.model)) {
        const radius = prop.model === "Pine" || prop.model === "Tree" ? prop.scale * 0.035 : x * 0.5;
        return { Disc: { center: { ...prop.at }, radius: Math.max(1, Math.round(radius)) } };
    }
    const c = Math.abs(Math.cos(turn)), s = Math.abs(Math.sin(turn));
    const dx = Math.max(1, Math.round((c * x + s * z) / 2)), dz = Math.max(1, Math.round((s * x + c * z) / 2));
    const corner = (sign) => point(coord(prop.at.x + sign * dx, limit), coord(prop.at.z + sign * dz, limit));
    return { Rect: { min: corner(-1), max: corner(1) } };
}
export function decode(text) {
    // Match the client's legacy appearance without changing neutral enemy behaviour.
    const world = JSON.parse(text, (key, value) => {
        if (key === "gender" && value === "Neutral")
            return "Masculine";
        if (key === "age" && (value === 0 || value === ages.default))
            return undefined;
        return value;
    });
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
    const omit = (key, value) => {
        if (world.version === 1 && key === "exits")
            return undefined;
        if (key === "age" && (value === 0 || value === ages.default))
            return undefined;
        if (key === "sculpt" && Array.isArray(value) && value.length === 12 &&
            value.every((offset) => offset === 0))
            return undefined;
        return value;
    };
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
export function position(region, { kind, index, part }, limit) {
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
        case "portal":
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
                return point(center.x + (center.x + radius > limit ? -radius : radius), center.z);
            }
            return center(o);
        }
    }
}
export function move(region, handle, to, limit) {
    if (!within(to, limit))
        throw Error("Ziel liegt außerhalb der Region.");
    const { kind, index, part } = handle;
    const here = position(region, handle, limit);
    if (!here)
        return;
    if (kind === "obstacle") {
        const obstacle = region.obstacles[index];
        if ("Rect" in obstacle) {
            const { min, max } = obstacle.Rect;
            for (const axis of ["x", "z"]) {
                if (part === "min")
                    min[axis] = clamp(to[axis], -limit, max[axis] - 1);
                else if (part === "max")
                    max[axis] = clamp(to[axis], min[axis] + 1, limit);
                else {
                    const delta = clamp(to[axis] - here[axis], -limit - min[axis], limit - max[axis]);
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
        appearance: { people: "Human", skin: 1, hair: 1, eyes: 2, cloak: 3, style: 1, gender: "Masculine" },
    };
}
export function place(scene, tool, at) {
    const region = scene.world[scene.zone];
    const limit = zoneRadius(scene.world, scene.zone);
    if (!within(at, limit))
        throw Error("Position liegt außerhalb der Region.");
    if (tool in models) {
        const index = (region.scenery ??= []).push({ at, model: tool, scale: 100, yaw: 0 }) - 1;
        scene.selected = { kind: "scenery", index };
    }
    else if (tool in roles) {
        const index = region.npcs.push(newNpc(scene.world, tool, at)) - 1;
        scene.selected = { kind: "npc", index };
    }
    else if (tool === "rect" || tool === "disc") {
        const min = point(clamp(at.x - 15, -limit, limit - 30), clamp(at.z - 10, -limit, limit - 20));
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
