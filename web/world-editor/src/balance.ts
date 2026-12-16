import { cbor, isPacket, packet } from "./cbor.js";
import { el } from "./fields.js";
import { people } from "./world.js";

type People = keyof typeof people;
type Effects = { attributes?: number[]; [effect: string]: number | number[] | undefined };
type Level = {
  level: number;
  xp: number;
  free_points: number;
  talent_points: number;
  focus: number;
  profiles: {
    people: People;
    attributes: number[];
    life: number;
    life_with_max_gear: number;
    regen_tenths: number;
  }[];
};
type Balance = {
  attributes: string[];
  levels: Level[];
  trees: {
    tree: string;
    nodes: {
      talent: string;
      max_rank: number;
      level: number;
      prerequisite: string | null;
      focus_cost: number;
      effects: Effects;
    }[];
  }[];
  tradition_level: number;
  traditions: [People, Effects][];
  tiers: { tier: number; level: number; xp: number; risk: number }[];
  quest_xp: number;
};

const attributes: Record<string, string> = {
  Vitality: "Vitalität", Constitution: "Konstitution", Intelligence: "Intelligenz",
  Willpower: "Willenskraft", Perception: "Wahrnehmung", Luck: "Glück",
  Charisma: "Charisma", Dexterity: "Geschicklichkeit",
};
const trees: Record<string, string> = {
  Mysticism: "Mystik", Survival: "Überleben", Summoning: "Beschwörung",
  Fate: "Schicksal", Trade: "Handel", Exploration: "Erkundung",
};
const talents: Record<string, string> = {
  Echo: "Echo",
  Foresight: "Voraussicht", SecondChance: "Zweite Chance", Preparation: "Vorbereitung",
  ExpandedMind: "Erweiterter Geist", Signature: "Signatur", Hardy: "Abgehärtet",
  Recovery: "Erholung", InnerStrength: "Innere Stärke", Unyielding: "Unbeugsam",
  Provisions: "Proviant", Companion: "Gefährte", Treasure: "Schatz", Bond: "Bindung",
  Lucky: "Glückspilz", GoldFinder: "Goldgespür", CardHunter: "Kartenjagd", Scholar: "Gelehrter",
  Haggling: "Feilschen", Barter: "Tauschhandel", Diplomacy: "Diplomatie", Contacts: "Kontakte",
  Tracking: "Spurensuche", LightStep: "Leichter Schritt", Stealth: "Tarnung", Portal: "Portal",
};
const opening: Record<string, string> = {
  Foresight: "1 Karte Hellsicht nach Annahme der Starthand",
  SecondChance: "1 zusätzlicher kostenloser Mulligan",
  Preparation: "Handkartenlimit +1",
  ExpandedMind: "1 zusätzliche Karte in der Starthand",
  Signature: "Gewählte Karte garantiert in der Starthand",
  Provisions: "Mit einem Speise-Spielstein beginnen",
  Companion: "Mit einem weißen 1/1-Soldat-Spielstein beginnen",
  Treasure: "Mit einem getappten Schatz-Spielstein beginnen",
  Bond: "Gewählte bleibende Karte zu Beginn im Spiel",
};
const effects: Record<string, string> = {
  extra_duplicates: "zusätzliche Kartenkopie ab 60 Karten",
  max_life: "Maximales Leben", regen_tenths: "Regeneration",
  heal_percent: "Umwandlung überschüssiger Heilung", defeat_guard: "Lebensverlust bei Niederlage",
  fight_gold_percent: "Gold bei Sieg", discount_percent: "Kaufrabatt",
  sale_percent: "Verkaufspreis", xp_percent: "EP", luck_percent: "Beutequalität",
  card_percent: "Zusätzliche Kartenchance", aggro_percent: "Sichtweite von Gegnern",
  speed_percent: "Lauftempo", portal_percent: "Portalreichweite",
};
const format = (n: number) => n.toLocaleString("de-DE");

function describe(values: Effects, keys: string[]) {
  const bonuses = keys.flatMap((key, index) => {
    const value = values.attributes?.[index] ?? 0;
    return value ? [signed(value) + " " + (attributes[key] ?? key)] : [];
  });
  for (const [effect, value] of Object.entries(values)) {
    if (typeof value !== "number" || value === 0) continue;
    const amount = effect === "regen_tenths" ? value / 10 : value;
    const decrease = effect === "defeat_guard" || effect === "aggro_percent";
    const unit = effect.endsWith("_percent") ? " %" : "";
    bonuses.push(signed(decrease ? -amount : amount) + unit + " " + (effects[effect] ?? effect));
  }
  return bonuses.join(" · ") || "—";
}

function signed(amount: number) {
  return (amount > 0 ? "+" : "") + format(amount);
}

function table(label: string, columns: string[], rows: (string | number)[][]) {
  const frame = el("div", "balance-table");
  const table = el("table");
  table.setAttribute("aria-label", label);
  const head = table.createTHead().insertRow();
  for (const column of columns) {
    const title = el("th", "", column);
    title.scope = "col";
    head.append(title);
  }
  const body = table.createTBody();
  for (const [name, ...values] of rows) {
    const row = body.insertRow();
    const title = el("th", "", String(name));
    title.scope = "row";
    row.append(title);
    for (const value of values) row.insertCell().textContent = typeof value === "number" ? format(value) : value;
  }
  frame.append(table);
  return frame;
}

function render(body: HTMLElement, data: Balance) {
  const level = el("input");
  level.type = "range";
  level.setAttribute("aria-label", "Stufe");
  level.min = String(data.levels[0].level);
  level.max = String(data.levels.at(-1)!.level);
  level.value = level.min;
  const label = el("label", "balance-level", "Stufe");
  const value = el("output");
  const summary = el("p", "balance-summary");
  label.append(level, value);

  const comparison = el("div");
  const update = () => {
    const row = data.levels[level.valueAsNumber - Number(level.min)];
    value.textContent = String(row.level);
    summary.textContent = [
      format(row.xp) + " EP gesamt",
      row.free_points + " Attributpunkte",
      row.talent_points + " Talentpunkte",
      row.focus + " Fokus",
    ].join(" · ");
    const profiles = row.profiles;
    comparison.replaceChildren(table("Völkervergleich", ["", ...profiles.map((p) => people[p.people])], [
      ...data.attributes.map((key, index) => [
        attributes[key] ?? key, ...profiles.map((p) => p.attributes[index]),
      ]),
      ["Maximales Leben", ...profiles.map((p) => p.life)],
      ["Leben mit Ausrüstungsbonus am Limit", ...profiles.map((p) => p.life_with_max_gear)],
      ["Regeneration pro Sieg", ...profiles.map((p) => p.regen_tenths / 10)],
    ]));
  };
  level.oninput = update;
  update();

  const tradition = el("details");
  tradition.append(el("summary", "", "Traditionen · Wechsel ab Stufe " + data.tradition_level));
  tradition.append(table("Traditionen", ["Volk", "Effekt"], data.traditions.map(([key, effects]) => [
    people[key], describe(effects, data.attributes),
  ])));
  const branches = el("div", "balance-trees");
  for (const { tree, nodes } of data.trees) {
    const branch = el("details");
    const name = trees[tree] ?? tree;
    branch.append(el("summary", "", name));
    branch.append(table(name, ["Talent", "Ab Stufe", "Ränge", "Fokus je Rang", "Voraussetzung", "Effekt je Rang"],
      nodes.map(({ talent, max_rank, level, prerequisite, focus_cost, effects }) => [
        talents[talent] ?? talent, level, max_rank, focus_cost,
        prerequisite ? talents[prerequisite] ?? prerequisite : "—",
        focus_cost > 0 && opening[talent] ? opening[talent] : describe(effects, data.attributes),
      ])));
    branches.append(branch);
  }

  const encounter = el("details");
  encounter.append(el("summary", "", "Gegner und Aufträge"));
  encounter.append(table("Basiswerte nach Schwierigkeit", ["Schwierigkeit", "Gegnerstufe", "Basis-EP bei Sieg", "Lebensverlust bei Niederlage"],
    data.tiers.map(({ tier, level, xp, risk }) => [["Standard", "Elite", "Boss"][tier] ?? tier, level, xp, risk])));
  encounter.append(el("p", "", format(data.quest_xp) + " Basis-EP pro abgeschlossenem Auftrag."));
  body.replaceChildren(
    label,
    summary,
    el("p", "hint", "Grundwerte ohne verteilte Punkte, Talente oder Traditionen."),
    comparison,
    el("h3", "", "Talentbäume"),
    branches,
    tradition,
    encounter,
  );
}

export function balance() {
  const dialog = document.querySelector<HTMLDialogElement>("#balance")!;
  const body = document.getElementById("balanceBody")!;
  document.getElementById("balanceClose")!.onclick = () => dialog.close();
  let loading = false;
  let loaded = false;
  document.getElementById("openBalance")!.onclick = async () => {
    dialog.showModal();
    if (loading || loaded) return;
    loading = true;
    const status = el("p", "", "Balancewerte werden geladen …");
    status.setAttribute("role", "status");
    body.replaceChildren(status);
    try {
      const response = await fetch("/api/balance", { headers: { Accept: cbor } });
      if (!response.ok || !isPacket(response)) throw Error("Balancewerte nicht verfügbar");
      render(body, await packet(response) as Balance);
      loaded = true;
    } catch {
      status.textContent = "Balancewerte konnten nicht geladen werden. Öffne den Dialog erneut, um es noch einmal zu versuchen.";
    } finally {
      loading = false;
    }
  };
}
