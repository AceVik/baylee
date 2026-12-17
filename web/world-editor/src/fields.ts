import {
  allNpcs,
  blocker,
  bytes,
  catalogue,
  destination,
  enemyOpenings,
  footprint,
  gear,
  items,
  models,
  move,
  roles,
  zoneRadius,
  zones,
} from "./world.js";
import type { Item, Loot, Npc, Point, Profile, Quest, Scene, Tool, Words } from "./world.js";
import {
  ancestry, assignBeard, assignGender, assignOrigin, beards, canGrowBeard,
  facePresets, hairstyle, origin, type Ancestry,
} from "./costume.js";
import { portrait } from "./emblem.js";

export function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", text?: string) {
  const node = document.createElement(tag);
  node.className = cls;
  if (text != null) node.textContent = text;
  return node;
}
export function button(text: string, run: () => void, cls = "") {
  const node = el("button", cls, text);
  node.onclick = run;
  return node;
}

// Only reveal a panel on navigation. Edits can rebuild the same controls
// many times during a drag, without changing where the user is working.
const reveals = new WeakMap<HTMLElement, Animation>();
export function revealPanel(panel: HTMLElement) {
  reveals.get(panel)?.cancel();
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  if (reduced.matches || document.hidden || !panel.animate) return;
  const animation = panel.animate(
    [{ opacity: 0.62, transform: "translateY(3px)" }, { opacity: 1, transform: "none" }],
    { duration: 135, easing: "cubic-bezier(0.22, 0.8, 0.3, 1)", id: "editor-panel" },
  );
  reveals.set(panel, animation);
  const stop = () => animation.cancel();
  reduced.addEventListener("change", stop);
  animation.onfinish = animation.oncancel = () => {
    reduced.removeEventListener("change", stop);
    if (reveals.get(panel) === animation) reveals.delete(panel);
  };
}

function row(...children: HTMLElement[]) {
  const box = el("div", "row");
  box.append(...children);
  return box;
}
type Change = (update: () => void, field?: HTMLElement) => void;

export function inspector(
  root: HTMLElement,
  scene: Scene,
  lang: keyof Words,
  change: Change,
  tool: (t: Tool) => void,
  trash: () => void,
  showSolids: () => void,
  fitActor: (id: number, tab: "body") => void,
  followGate: () => void,
) {
  const world = scene.world;
  const region = world[scene.zone];
  const limit = zoneRadius(world, scene.zone);
  const selection = scene.selected;
  root.replaceChildren();
  const heading = (name: string, subtitle: string, image?: Ancestry) => {
    const info = el("div", "identity"),
      text = el("div");
    if (image) info.append(portrait(image));
    text.append(el("small", "", subtitle), el("h2", "", name));
    info.append(text);
    root.append(info);
  };
  const hint = (s: string) => el("p", "hint", s);
  const title = (s: string) => el("h3", "", s);
  const action = (s: string, fn: () => void) => button(s, () => change(fn));
  const select = (
    name: string,
    value: string,
    values: Record<string, string>,
    set: (s: string) => void,
  ) => {
    const box = el("label", "", name),
      input = el("select");
    for (const [k, v] of Object.entries(values)) input.add(new Option(v, k));
    input.value = value;
    input.onchange = () => change(() => set(input.value));
    box.append(input);
    return box;
  };
  const number = (name: string, value: number, set: (n: number) => void, min = 0, max = 65535) => {
    const box = el("label", "", name),
      input = el("input");
    input.type = "number";
    input.value = String(value);
    input.min = String(min);
    input.max = String(max);
    input.oninput = () => {
      if (input.validity.valid && input.value !== "") {
        value = input.valueAsNumber;
        change(() => set(value), input);
      }
    };
    input.onblur = () => {
      input.value = String(value);
    };
    box.append(input);
    return box;
  };
  const lootOverride = (name: string, loot: Loot, key: "level" | "xp" | "risk" | "enemy_life", min: number, max: number) => {
    const box = el("label", "", name);
    const input = el("input");
    input.type = "number";
    input.min = String(min);
    input.max = String(max);
    input.placeholder = "Nach Schwierigkeit";
    input.value = loot[key]?.toString() ?? "";
    input.oninput = () => {
      if (!input.validity.valid) return;
      change(() => {
        if (input.value === "") delete loot[key];
        else loot[key] = input.valueAsNumber;
      }, input);
    };
    input.onblur = () => {
      input.value = loot[key]?.toString() ?? "";
    };
    box.append(input);
    return box;
  };
  const text = (name: string, value: string, set: (s: string) => void, max: number, lines = 1) => {
    const box = el("label", "", name);
    const input = lines === 1 ? el("input") : el("textarea");
    if (input instanceof HTMLTextAreaElement) input.rows = lines;
    input.value = value;
    input.oninput = () => {
      const clean = input.value.replace(/[\r\n\t]+/g, " ");
      if (input.value !== clean) input.value = clean;
      input.classList.toggle("bad", bytes(clean) > max);
      change(() => set(clean), input);
    };
    box.append(input);
    return box;
  };
  const words = (name: string, value: Words, max: number, lines = 3, after?: () => void) =>
    text(
      name + " · " + lang.toUpperCase(),
      value[lang],
      (s) => {
        value[lang] = s;
        after?.();
      },
      max,
      lines,
    );
  const checkbox = (name: string, value: boolean, set: (b: boolean) => void) => {
    const box = el("label", "check"),
      input = el("input");
    input.type = "checkbox";
    input.checked = value;
    input.onchange = () => change(() => set(input.checked));
    box.append(input, name);
    return box;
  };
  const coords = (p: Point, fn: (q: Point) => void = (q: Point) => Object.assign(p, q)) =>
    row(
      number("X · dm", p.x, (x) => fn({ x, z: p.z }), -limit, limit),
      number("Z · dm", p.z, (z) => fn({ x: p.x, z }), -limit, limit),
    );
  const portal = () => {
    const at = el("output");
    at.id = "portalPosition";
    return [
      at,
      hint("Die Welt berechnet ein Portal pro Region in der Nähe des Startpunkts. " +
        "Von hier aus können Helden in bereits besuchte Regionen reisen."),
    ];
  };
  if (!selection) {
    const side = limit / 5;
    heading(zones[scene.zone], "Region · " + side + " × " + side + " m");
    root.append(
      hint(
        "Wähle ein Objekt in der Karte oder in der Liste aus. Ziehen verschiebt es. Die rechte Maustaste bewegt die Karte.",
      ),
      title("Startpunkt"),
      coords(region.spawn),
      title("Regionsportal"),
      ...portal(),
      title("Fußwege"),
    );
    region.exits.forEach((g, index) =>
      root.append(
        hint("Nach " + zones[destination(g)]),
        coords(g.at, (p) => move(region, { kind: "exit", index }, p, limit)),
        ...(world.version === 1 ? [] : [hint("Grenzpunkt"), coords(g.edge)]),
      ),
    );
    return;
  }
  const { kind, index } = selection;
  function stock(n: Npc) {
    root.append(title("Sortiment"));
    n.offers.forEach((offer, i) => {
      const choices = Object.fromEntries(
        Object.entries(items).filter(
          ([id]) => id === offer.item || !n.offers.some((o) => o.item === id),
        ),
      );
      const del = action("−", () => n.offers.splice(i, 1));
      del.disabled = n.offers.length === 1;
      root.append(
        row(
          select("Ware", offer.item, choices, (v) => (offer.item = v as Item)),
          number("Gold", offer.price, (v) => (offer.price = v), 1),
          del,
        ),
      );
    });
    const first = (Object.keys(items) as Item[]).find((k) => !n.offers.some((o) => o.item === k));
    if (first) root.append(action("+ Ware", () => n.offers.push({ item: first, price: 5 })));
  }
  function drops(n: Npc) {
    const id = n.id;
    const tier = region.tiers?.find((t) => t.id === id);
    const loot = region.loot?.find((p) => p.id === id);
    root.append(
      title("Begegnung"),
      select("Schwierigkeit", String(tier?.tier ?? 0), { 0: "Normal", 1: "Elite", 2: "Boss" }, (s) => {
        if (tier) tier.tier = Number(s);
        else (region.tiers ??= []).push({ id, tier: Number(s) });
      }),
    );
    if (loot) {
      root.append(
        row(
          lootOverride("Gegner · Stufe", loot, "level", 1, 50),
          lootOverride("Gegner · Startleben", loot, "enemy_life", 1, 30),
        ),
        select(
          "Gegner · Startvorteil",
          loot.enemy_opening ?? "",
          { "": "Nach Schwierigkeit", ...enemyOpenings },
          (s) => {
            if (s) loot.enemy_opening = s as keyof typeof enemyOpenings;
            else delete loot.enemy_opening;
          },
        ),
        title("Beute und Rückkehr"),
        row(
          number("Gold", loot.gold, (n) => (loot.gold = n), 1),
          number("Rückkehr · s", loot.respawn_secs, (n) => (loot.respawn_secs = n), 1, 3600),
        ),
        row(
          lootOverride("Sieg · Basis-EP", loot, "xp", 0, 65535),
          lootOverride("Niederlage · Lebensverlust", loot, "risk", 1, 99),
        ),
        hint("Leere Felder verwenden die Basiswerte der Schwierigkeit."),
        select(
          "Ausrüstung",
          loot.gear ?? "",
          { "": "Keine", ...Object.fromEntries(gear.map((key) => [key, items[key]])) },
          (s) => (loot.gear = (s as Item) || null),
        ),
        checkbox("Starterkarte", loot.card, (b) => (loot.card = b)),
        action("Standard verwenden", () => {
          region.loot = region.loot!.filter((p) => p.id !== id);
        }),
      );
    } else {
      root.append(
        title("Beute und Rückkehr"),
        hint("Standard · 6 Gold, Rückkehr nach 30 Sekunden"),
        action("Beute festlegen", () => {
          (region.loot ??= []).push({ id, gold: 6, card: false, respawn_secs: 30 });
        }),
      );
    }
  }
  function actor(n: Npc) {
    const id = n.id,
      look = n.appearance;
    heading(n.name[lang], "#" + id + " · " + ancestry[origin(n)] + " · " + roles[n.role], origin(n));
    const costume = button("Charakter bearbeiten", () => fitActor(id, "body"), "magic wide");
    costume.id = "fitActor";
    costume.prepend(document.querySelector("#openWardrobe svg")!.cloneNode(true));
    root.append(
      costume,
      words("Name", n.name, 64, 1, () => {
        root.querySelector("h2")!.textContent = n.name[lang];
      }),
      select("Rolle", n.role, roles, (s) => {
        n.role = s as Npc["role"];
        n.offers = s === "Merchant" ? [{ item: "Band", price: 5 }] : [];
        if (s !== "Enemy") {
          delete n.disposition;
          region.tiers = region.tiers?.filter((t) => t.id !== id);
          region.loot = region.loot?.filter((t) => t.id !== id);
        }
      }),
      coords(n.at),
    );
    if (n.role === "Merchant") stock(n);
    if (n.role === "Enemy") {
      root.append(
        select(
          "Verhalten",
          n.disposition ?? "Neutral",
          { Neutral: "Neutral · Gelb", Aggressive: "Aggressiv · Rot" },
          (s) => {
            n.disposition = s as Npc["disposition"];
          },
        ),
        hint(n.disposition === "Aggressive"
          ? "Verfolgt Spieler auf Sicht bis zum Duell. Der Kreis zeigt die Sichtweite von 4 m am Startpunkt."
          : "Wartet auf eine Herausforderung. Ein Klick startet das Duell."),
      );
      drops(n);
    }
    root.append(
      title("Stimme und Geschichte"),
      words("Dialog", n.dialogue, 512, 4, () => {
        n.voice = null;
        const key = root.querySelector<HTMLInputElement>("[data-voice]");
        if (key) key.value = "";
      }),
    );
    const recording = text("Aufnahme-ID", n.voice ?? "", (s) => (n.voice = s || null), 48);
    recording.querySelector("input")!.dataset.voice = "1";
    root.append(recording, hint("Geänderter Dialog löst die Verknüpfung zur Aufnahme."));
    const profile = region.profiles?.find((p) => p.id === id);
    if (profile)
      root.append(
        words("Persönlichkeit", profile.personality, 160),
        words("Vorgeschichte", profile.history, 384, 4),
        action("Profil entfernen", () => {
          region.profiles = region.profiles!.filter((p) => p.id !== id);
        }),
      );
    else
      root.append(
        action("+ Persönlichkeit und Vorgeschichte", () => {
          const profile: Profile = {
            id,
            personality: { de: "", en: "" },
            history: { de: "", en: "" },
          };
          (region.profiles ??= []).push(profile);
        }),
      );
    const patrol = region.patrols?.find((p) => p.id === id);
    root.append(title("Patrouille · " + (patrol?.route.length ?? 0) + " / 16"));
    patrol?.route.forEach((at, i) => {
      const up = action("↑", () => {
        patrol.route.splice(i - 1, 0, patrol.route.splice(i, 1)[0]);
      });
      up.disabled = i === 0;
      const del = action("−", () => {
        patrol.route.splice(i, 1);
        if (!patrol.route.length) region.patrols = region.patrols!.filter((p) => p.id !== id);
      });
      const stop = coords(at);
      stop.prepend(el("b", "", String(i + 1)));
      stop.append(up, del);
      root.append(stop);
    });
    if ((patrol?.route.length ?? 0) < 16)
      root.append(button("+ Wegpunkt auf Karte", () => tool("waypoint")));
    const [style, cuts] = hairstyle(n);
    const preset = (name: string, value: number, labels: string[], set: (index: number) => void) =>
      select(name, String(value), Object.fromEntries(labels.entries()), (s) => set(Number(s)));
    root.append(
      hint("Der letzte Wegpunkt führt zurück zum Start der Figur."),
      title("Aussehen"),
      row(
        select(
          "Volk",
          origin(n),
          ancestry,
          (s) => assignOrigin(n, s as Ancestry),
        ),
        select(
          "Geschlecht",
          look.gender ?? "Masculine",
          { Masculine: "Männlich", Feminine: "Weiblich" },
          (s) => assignGender(n, s === "Feminine" ? "Feminine" : "Masculine"),
        ),
      ),
      row(
        number("Größe in %", 100 + (look.height ?? 0), (s) => (look.height = s - 100), 75, 125),
        number("Körperfülle", look.fullness ?? 0, (s) => (look.fullness = s), -50, 50),
      ),
      row(
        number("Körperbau", look.physique ?? 0, (s) => (look.physique = s), 0, 2),
        preset("Gesicht", look.face ?? 0, facePresets(n), (s) => (look.face = s)),
      ),
      row(
        number("Haut", look.skin, (s) => (look.skin = s), 0, 5),
        number("Augen", look.eyes, (s) => (look.eyes = s), 0, 5),
      ),
      row(
        number("Haarfarbe", look.hair, (s) => (look.hair = s), 0, 5),
        number("Umhang", look.cloak, (s) => (look.cloak = s), 0, 5),
      ),
      preset(style, look.style, cuts, (s) => (look.style = s)),
    );
    if (canGrowBeard(n))
      root.append(preset("Bart", look.beard ?? 0, beards, (s) => assignBeard(n, s)));
    const slot = (label: string) => {
      const group = gear.filter((id) => catalogue[id][1] === label);
      const current = n.equipped?.find((item) => group.includes(item));
      const choices = Object.fromEntries(group.map((item) => [item, items[item]]));
      return select(label, current ?? "", { "": "Ohne", ...choices }, (s) => {
        const remaining = n.equipped?.filter((item) => !group.includes(item)) ?? [];
        if (s) remaining.push(s as Item);
        if (remaining.length) n.equipped = remaining;
        else delete n.equipped;
      });
    };
    root.append(
      title("Getragene Ausrüstung"),
      row(slot("Kopf"), slot("Schultern")),
      row(slot("Hals"), slot("Hand"), slot("Füße")),
      hint("Teile aus der Garderobe haben Vorrang. Die Gegnerbeute wird getrennt festgelegt."),
    );
  }
  function quest(q: Quest) {
    const choices = (enemy: boolean) =>
      Object.fromEntries(
        allNpcs(world)
          .filter((n) => (n.role === "Enemy") === enemy)
          .map((n) => [n.id, n.name.de + " · #" + n.id]),
      );
    heading(q.title[lang], "Quest #" + q.id + " · Schritt " + (index + 1));
    root.append(
      words("Titel", q.title, 96, 1, () => {
        root.querySelector("h2")!.textContent = q.title[lang];
      }),
      words("Beschreibung", q.description, 512, 5),
      select("Auftrag von", String(q.from), choices(false), (s) => (q.from = Number(s))),
      select("Rückkehr zu", String(q.to), choices(false), (s) => (q.to = Number(s))),
      checkbox("Sieg erforderlich", q.win, (b) => {
        q.win = b;
        if (!b) q.enemy = null;
      }),
    );
    if (q.win)
      root.append(
        select(
          "Gegner",
          String(q.enemy ?? ""),
          { "": "Beliebiger Waldgegner", ...choices(true) },
          (s) => (q.enemy = s ? Number(s) : null),
        ),
      );
    root.append(
      title("Belohnung"),
      number("Gold", q.gold, (s) => (q.gold = s)),
      checkbox("Starterkarte", q.card, (b) => (q.card = b)),
    );
    const shift = (by: number) => {
      world.quests.splice(index, 1);
      world.quests.splice(index + by, 0, q);
      scene.selected = { kind: "quest", index: index + by };
    };
    const up = action("↑ Früher", () => shift(-1)),
      down = action("↓ Später", () => shift(1));
    up.disabled = index === 0;
    down.disabled = index === world.quests.length - 1;
    root.append(
      title("Reihenfolge"),
      row(up, down),
      hint(
        "Bestehende Spielstände verweisen auf Quest-IDs. Änderungen der Reihenfolge vor dem Einsatz prüfen.",
      ),
    );
  }
  if (kind === "npc") actor(region.npcs[index]);
  if (kind === "quest") quest(world.quests[index]);
  if (kind === "scenery") {
    const prop = region.scenery![index];
    heading(models[prop.model], "Bauteil " + (index + 1));
    const metres = (dm: number) => (dm / 10).toLocaleString("de-DE", { maximumFractionDigits: 2 });
    const area = hint("");
    const dimensions = () => {
      const { x, z } = footprint(prop);
      area.textContent = "Ungefähr " + metres(x) + " × " + metres(z) + " m vor der Drehung.";
    };
    dimensions();
    root.append(
      select("Modell", prop.model, models, (s) => (prop.model = s as typeof prop.model)),
      coords(prop.at),
      row(
        number("Winkel · °", prop.yaw, (s) => (prop.yaw = s), 0, 359),
        number(
          "Größe · %",
          prop.scale,
          (s) => {
            prop.scale = s;
            dimensions();
          },
          25,
          300,
        ),
      ),
      action("Um 90° drehen", () => (prop.yaw = (prop.yaw + 90) % 360)),
      title("Grundfläche"),
      area,
    );
    if (blocker(prop, limit)) {
      const add = action("+ Sperrfläche ableiten", () => {
        const index = region.obstacles.push(blocker(prop, limit)!) - 1;
        scene.selected = { kind: "obstacle", index };
        showSolids();
      });
      add.disabled = region.obstacles.length >= 32;
      root.append(
        add,
        hint(
          "Erstellt eine unabhängige Sperrfläche. Rechtecke folgen den Kartenachsen. Bei Bäumen zählt der Stamm.",
        ),
      );
    } else
      root.append(hint("Für begehbare Durchgänge die Sperrflächen einzeln in der Karte anlegen."));
  }
  if (kind === "obstacle") {
    const o = region.obstacles[index];
    heading("Disc" in o ? "Kreis" : "Rechteck", "Sperrfläche " + (index + 1));
    if ("Disc" in o)
      root.append(
        coords(o.Disc.center),
        number("Radius · dm", o.Disc.radius, (s) => (o.Disc.radius = s), 1, 240),
      );
    else
      root.append(title("Nordwesten"), coords(o.Rect.min), title("Südosten"), coords(o.Rect.max));
    root.append(
      hint(
        "Die Spielfigur benötigt zusätzlich 3 dm Abstand. Ziehe die goldenen Griffe zum Skalieren.",
      ),
    );
  }
  if (kind === "exit") {
    const gate = region.exits[index];
    heading("Nach " + zones[destination(gate)], "Fußweg");
    const reverse = button("Rückweg öffnen →", followGate, "wide");
    reverse.id = "oppositeGate";
    root.append(
      reverse,
      title("Wegpunkt"),
      coords(gate.at, (p) => move(region, selection, p, limit)),
      ...(world.version === 1 ? [] : [title("Grenzpunkt"), coords(gate.edge)]),
    );
  }
  if (kind === "spawn") {
    heading("Startpunkt", zones[scene.zone]);
    root.append(coords(region.spawn), title("Regionsportal"), ...portal());
  }
  if (kind === "portal") {
    heading("Regionsportal", zones[scene.zone]);
    root.append(...portal(), hint("Die Position wird nach jeder Prüfung aktualisiert. " +
      "Zum Anpassen den Startpunkt oder die umliegenden Sperrflächen bearbeiten."));
  }
  if (kind !== "spawn" && kind !== "exit" && kind !== "portal")
    root.append(button("Entfernen", trash, "danger wide"));
}
