import { blocker, bytes, clamp, encode, models, point, within, zoneRadius, zones } from "./world.js";
import type { Model, Obstacle, Point, Region, Scene, Scenery, World } from "./world.js";
import { button, el } from "./fields.js";

// The local x axis follows the line. The front of a building faces +z.
// Expand recipes before validation. Only ordinary pieces reach the game.
type Part = [Model, number, number, number?];
const presets = {
  Cottage: "Torhaus mit Dach",
  Gate: "Bewachter Durchgang",
  Market: "Marktbucht",
  Avenue: "Baumallee",
};
const groups: Record<keyof typeof presets, { step: number; parts: Part[] }> = {
  Cottage: {
    step: 44,
    parts: [
      ["Wall", 0, -15],
      ["Wall", -15, 0, 90],
      ["Wall", 15, 0, 90],
      ["Door", 0, 15],
      ["Roof", 0, 0],
    ],
  },
  Gate: {
    step: 90,
    parts: [
      ["Wall", -30, 0],
      ["Arch", 0, 0],
      ["Wall", 30, 0],
      ["Pillar", -14, 0],
      ["Pillar", 14, 0],
      ["Brazier", -20, 10],
      ["Brazier", 20, 10],
    ],
  },
  Market: {
    step: 70,
    parts: [
      ["Stall", 0, 0],
      ["Crate", -25, 3],
      ["Crate", -23, 14, 9],
      ["Tree", 26, -6],
    ],
  },
  Avenue: {
    step: 40,
    parts: [
      ["Tree", 0, -25],
      ["Tree", 0, 25],
    ],
  },
};
const names = { ...presets, ...models };
type Kit = keyof typeof names;
export type Plan = {
  kit: Kit;
  x: number;
  z: number;
  count: number;
  spacing: number;
  yaw: number;
  solid: boolean;
};
export type Layout = {
  props: Scenery[];
  obstacles: Obstacle[];
  start: Point;
  end: Point;
  error: string;
  advice: string;
};
const kitSteps: Record<Model, number> = {
  House: 68,
  Wall: 30,
  Fence: 30,
  Door: 30,
  Roof: 36,
  Arch: 30,
  Pillar: 24,
  Tree: 40,
  Pine: 38,
  Stall: 46,
  Boulder: 28,
  Crate: 10,
  Brazier: 30,
};
function recipe(kit: Kit) {
  if (Object.hasOwn(groups, kit)) return groups[kit as keyof typeof groups];
  return { step: kitSteps[kit as Model], parts: [[kit as Model, 0, 0]] as Part[] };
}
export function planFor(kit: Kit = "Wall"): Plan {
  return {
    kit,
    x: -70,
    z: 165,
    count: kit === "Avenue" ? 4 : Object.hasOwn(groups, kit) ? 1 : 5,
    spacing: recipe(kit).step,
    yaw: 0,
    solid: false,
  };
}
export function trace(plan: Plan, anchor: Point, end: Point) {
  plan.x = anchor.x;
  plan.z = anchor.z;
  const dx = end.x - anchor.x,
    dz = end.z - anchor.z;
  const length = Math.hypot(dx, dz);
  if (length < 4) return;
  plan.count = clamp(Math.round(length / plan.spacing) + 1, 1, 24);
  plan.yaw = (360 + Math.round((-Math.atan2(dz, dx) * 180) / Math.PI)) % 360;
}

function assemble(props: Scenery[], p: Plan, limit: number) {
  const blocks = props.flatMap((prop) => blocker(prop, limit) ?? []);
  // A continuous straight wall needs a single blocker. Retain gaps on
  // spaced rows and preserve all openings inside composite structures.
  if ((p.kit === "Wall" || p.kit === "Fence") && p.spacing <= 30 && p.yaw % 90 === 0) {
    const first = blocks[0],
      last = blocks.at(-1)!;
    if ("Rect" in first && "Rect" in last) {
      const a = first.Rect,
        b = last.Rect;
      return [
        {
          Rect: {
            min: point(Math.min(a.min.x, b.min.x), Math.min(a.min.z, b.min.z)),
            max: point(Math.max(a.max.x, b.max.x), Math.max(a.max.z, b.max.z)),
          },
        },
      ];
    }
  }
  return blocks;
}

function contains(block: Obstacle, at: Point) {
  if ("Disc" in block) {
    const { center, radius } = block.Disc;
    return Math.hypot(center.x - at.x, center.z - at.z) <= radius + 3;
  }
  const { min, max } = block.Rect;
  return at.x >= min.x - 3 && at.x <= max.x + 3 && at.z >= min.z - 3 && at.z <= max.z + 3;
}

export function preview(r: Region, p: Plan, limit: number): Layout {
  const angle = (-p.yaw * Math.PI) / 180,
    c = Math.cos(angle),
    s = Math.sin(angle);
  const rotate = (x: number, z: number) =>
    point(p.x + Math.round(x * c - z * s), p.z + Math.round(x * s + z * c));
  const spec = recipe(p.kit),
    props: Scenery[] = [];
  for (let i = 0; i < p.count; i++) {
    for (const [model, x, z, yaw = 0] of spec.parts) {
      props.push({ model, at: rotate(x + i * p.spacing, z), yaw: (yaw + p.yaw) % 360, scale: 100 });
    }
  }
  const all = [...(r.scenery ?? []), ...props];
  let error = "",
    advice = "";
  if (props.some(({ at }) => !within(at, limit)))
    error = "Anker außerhalb der Karte. Reihe kürzen oder verschieben.";
  else if (all.length > 192) error = "Maximal 192 Bauteile pro Region.";
  else if (all.filter((v) => v.model === "Brazier").length > 8)
    error = "Maximal acht Feuerschalen pro Region.";
  else if (all.filter((v) => ["House", "Tree", "Pine", "Stall"].includes(v.model)).length > 40)
    error = "Maximal 40 Häuser, Marktstände und Bäume zusammen.";
  const obstacles = p.solid && !error ? assemble(props, p, limit) : [];
  if (r.obstacles.length + obstacles.length > 32)
    error =
      "Es passen nur noch " +
      Math.max(0, 32 - r.obstacles.length) +
      " Sperrflächen in diese Region.";
  const points = [
    r.spawn,
    ...r.exits.flatMap((e) => [e.at, e.edge]),
    ...r.npcs.map((n) => n.at),
    ...(r.patrols ?? []).flatMap((t) => t.route),
  ];
  if (obstacles.some((o) => points.some((a) => contains(o, a))))
    advice = "Möglicher Konflikt mit einer Figur, einem Wegpunkt oder einem Fußweg.";
  else if (props.some((prop) => r.obstacles.some((o) => contains(o, prop.at))))
    advice = "Ein neuer Anker liegt auf einer vorhandenen Sperrfläche.";
  else if (p.count > 1 && p.spacing < spec.step)
    advice = "Kleiner Abstand. Bauteile können sich überlappen.";
  else if (p.solid && p.yaw % 90 !== 0)
    advice = "Schräge Wände erhalten achsenparallele Rechtecke. Freie Durchgänge prüfen.";
  return {
    props,
    obstacles,
    start: rotate(0, 0),
    end: rotate((p.count - 1) * p.spacing, 0),
    error,
    advice,
  };
}

export function stage(world: World, zone: Scene["zone"], plan: Plan) {
  const layout = preview(world[zone], plan, zoneRadius(world, zone));
  if (layout.error) throw Error(layout.error);
  const candidate = structuredClone(world),
    r = candidate[zone];
  (r.scenery ??= []).push(...layout.props);
  r.obstacles.push(...layout.obstacles);
  return candidate;
}

// External proposals can address only one recipe in the active region.
// They cannot create collision, write freeform keys or touch other data.
export function readPlan(text: string, limit: number): Plan {
  if (bytes(text) > 4096) throw Error("Vorschlag größer als 4 KiB.");
  const row = JSON.parse(text);
  const limits = {
    x: [-limit, limit],
    z: [-limit, limit],
    yaw: [0, 359],
    count: [1, 24],
    spacing: [1, 160],
  };
  if (
    !row ||
    typeof row.kit !== "string" ||
    !Object.hasOwn(names, row.kit) ||
    Object.keys(row).some((k) => k !== "kit" && !Object.hasOwn(limits, k)) ||
    Object.entries(limits).some(
      ([k, [lo, hi]]) => !Number.isInteger(row[k]) || row[k] < lo || row[k] > hi,
    )
  ) {
    throw Error("Erwarte eine gültige Vorlage mit x, z, count, spacing und yaw.");
  }
  return { ...row, solid: false };
}

function context(scene: Scene, p: Plan, idea: string) {
  const region = scene.world[scene.zone];
  const limit = zoneRadius(scene.world, scene.zone);
  const example = { kit: p.kit, x: p.x, z: p.z, count: p.count, spacing: p.spacing, yaw: p.yaw };
  return [
    "Plane eine einzige Baureihe. Antworte nur als JSON wie " + JSON.stringify(example),
    `Ganzzahlige Dezimeter. Anker x und z jeweils −${limit} bis ${limit}. Startpunkt, Fußwege und Figuren freihalten.`,
    "count 1 bis 24, spacing 1 bis 160, yaw 0 bis 359 Grad. Null zeigt nach Osten, 90 nach Norden.",
    "Vorlagen mit empfohlenem Abstand " +
      JSON.stringify(Object.keys(names).map((k) => [k, names[k as Kit], recipe(k as Kit).step])),
    "Auftrag " + idea,
    JSON.stringify({
      region: zones[scene.zone],
      spawn: region.spawn,
      gates: region.exits,
      obstacles: region.obstacles,
      props: region.scenery,
      actors: region.npcs.map((n) => n.at),
    }),
  ].join("\n");
}

type Controls = {
  draw: (layout: Layout) => void;
  check: (source: string) => Promise<string>;
  accept: (candidate: World) => void;
  cancel: () => void;
  download: (prompt: string) => void;
};

export function planner(root: HTMLElement, scene: Scene, p: Plan, actions: Controls) {
  const region = scene.world[scene.zone];
  const limit = zoneRadius(scene.world, scene.zone);
  root.replaceChildren();
  const title = el("h2", "", "Baureihe");
  const kit = el("select");
  kit.id = "kit";
  const fill = (label: string, values: Record<string, string>) => {
    const group = el("optgroup");
    group.label = label;
    for (const [key, name] of Object.entries(values)) group.append(new Option(name, key));
    kit.append(group);
  };
  fill("Baugruppen", presets);
  fill("Einzelteile", models);
  kit.value = p.kit;
  const wrap = (text: string, element: HTMLElement) => {
    const label = el("label", "", text);
    label.append(element);
    return label;
  };
  const row = (...nodes: HTMLElement[]) => {
    const box = el("div", "row");
    box.append(...nodes);
    return box;
  };
  const summary = el("output"),
    info = el("p", "hint"),
    notice = el("p", "hint");
  const reviewList = el("details"),
    diff = el("p", "hint");
  diff.id = "planDiff";
  reviewList.append(el("summary", "", "Änderungen anzeigen"), diff);
  summary.id = "planSummary";
  notice.id = "planNotice";
  const solid = el("input");
  solid.type = "checkbox";
  solid.checked = p.solid;
  const collision = el("label", "check");
  collision.append(solid, "Sperrflächen ergänzen");
  const fields = new Map<keyof Plan, HTMLInputElement>();
  const number = (
    field: "x" | "z" | "count" | "spacing" | "yaw",
    label: string,
    min: number,
    max: number,
  ) => {
    const node = el("input");
    node.id = "plan-" + field;
    node.type = "number";
    node.min = String(min);
    node.max = String(max);
    node.required = true;
    fields.set(field, node);
    node.oninput = () => {
      if (node.validity.valid) p[field] = node.valueAsNumber;
      refresh();
    };
    node.onblur = () => {
      node.value = String(p[field]);
      refresh();
    };
    return wrap(label, node);
  };
  let version = 0;
  const apply = button(
    "Prüfen und bauen",
    async () => {
      const serial = ++version;
      apply.disabled = true;
      try {
        const candidate = stage(scene.world, scene.zone, p);
        notice.textContent = "Wege und Paket werden geprüft …";
        await actions.check(encode(candidate));
        if (serial === version && apply.isConnected) actions.accept(candidate);
      } catch (error) {
        if (serial === version) {
          notice.className = "bad";
          notice.textContent = error instanceof Error ? error.message : String(error);
          apply.disabled = false;
        }
      }
    },
    "primary wide",
  );
  apply.id = "planApply";
  const spin = button("↻ 90°", () => {
    p.yaw = (p.yaw + 270) % 360;
    sync();
  });
  const reset = button("Regelabstand", () => {
    p.spacing = recipe(p.kit).step;
    sync();
  });
  kit.onchange = () => {
    const next = planFor(kit.value as Kit);
    p.kit = next.kit;
    p.spacing = next.spacing;
    p.count = next.count;
    sync();
  };
  solid.onchange = () => {
    p.solid = solid.checked;
    refresh();
  };
  function sync() {
    kit.value = p.kit;
    solid.checked = p.solid;
    for (const [key, node] of fields) node.value = String(p[key]);
    refresh();
  }
  function refresh() {
    version++;
    const draft = preview(region, p, limit);
    const invalid = [...fields.values()].some((node) => !node.validity.valid);
    const error = invalid ? "Markierte Zahlen prüfen." : draft.error;
    apply.disabled = !!error;
    title.textContent = names[p.kit];
    info.textContent =
      "Start bis Ende · " + (((p.count - 1) * p.spacing) / 10).toLocaleString("de-DE") + " m";
    summary.textContent =
      "+" +
      draft.props.length +
      (draft.props.length === 1 ? " Bauteil" : " Bauteile") +
      " · +" +
      draft.obstacles.length +
      (draft.obstacles.length === 1 ? " Sperrfläche" : " Sperrflächen");
    diff.textContent = [
      zones[scene.zone] + " · Positionen in dm",
      ...draft.props.map(
        (m) => "+ " + models[m.model] + " · " + m.at.x + " / " + m.at.z + " · " + m.yaw + "°",
      ),
      ...draft.obstacles.map((o) =>
        "Disc" in o
          ? "+ Kreis · " + o.Disc.center.x + " / " + o.Disc.center.z + " · r " + o.Disc.radius
          : "+ Rechteck · " +
            o.Rect.min.x +
            " / " +
            o.Rect.min.z +
            " bis " +
            o.Rect.max.x +
            " / " +
            o.Rect.max.z,
      ),
    ].join("\n");
    notice.className = error ? "bad" : draft.advice ? "planCaution" : "hint";
    notice.textContent =
      error ||
      draft.advice ||
      (p.solid
        ? "Flächen sind nach dem Bau einzeln verschiebbar."
        : "Begehbar. Die Vorschau verändert die Karte erst beim Bauen.");
    actions.draw(draft);
  }
  const external = el("details");
  const idea = el("input"),
    source = el("textarea"),
    result = el("output");
  idea.placeholder = "Zwei Marktstände am Südrand";
  source.rows = 3;
  const review = button("Vorschau laden", () => {
    try {
      Object.assign(p, readPlan(source.value, limit));
      sync();
      result.className = "";
      result.textContent = "Vorschau geladen. Änderungen oben prüfen.";
    } catch (error) {
      result.className = "bad";
      result.textContent = error instanceof Error ? error.message : String(error);
    }
  });
  external.append(
    el("summary", "", "KI-Bauvorschlag"),
    el(
      "p",
      "hint",
      "Exportiert Geometrie und Positionen für ein Modell deiner Wahl. Keine automatische Übertragung.",
    ),
    wrap("Bauidee", idea),
    button("Auftrag exportieren", () => actions.download(context(scene, p, idea.value))),
    wrap("Bauvorschlag als JSON", source),
    review,
    result,
  );
  root.append(
    el("small", "", "Vorschau · Baureihe"),
    title,
    el("p", "hint", "Klicken setzt den Start. Ziehen bestimmt Richtung und Länge."),
    wrap("Vorlage", kit),
    row(number("count", "Anzahl", 1, 24), number("spacing", "Abstand · dm", 1, 160)),
    row(number("x", "Start X · dm", -limit, limit), number("z", "Start Z · dm", -limit, limit)),
    row(number("yaw", "Winkel · °", 0, 359), spin, reset),
    info,
    collision,
    summary,
    notice,
    row(apply, button("Abbrechen", actions.cancel)),
    reviewList,
    external,
  );
  sync();
  return (anchor: Point, end: Point) => {
    trace(p, anchor, end);
    sync();
  };
}
