import { cbor, isPacket, packet } from "./cbor.js";
import { button, el } from "./fields.js";
import { people } from "./world.js";

type People = keyof typeof people;
type Effects = { attributes?: number[]; [effect: string]: number | number[] | undefined };
type Level = {
  level: number;
  xp: number;
  free_points: number;
  talent_points: number;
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
      prerequisite: string | null;
      second_parent: string | null;
      discounts: string | null;
      focus_cost: number;
      effects: Effects;
    }[];
    socket: string;
    runes: { rune: string; affinity: string | null; effects: Effects }[];
  }[];
  mastery_limit: number;
  focus_limit: number;
  rune_limit: number;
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
  Foresight: "Weitsicht", SecondChance: "Zweite Chance", Preparation: "Vorbereitung",
  ExpandedMind: "Erweiterter Geist", Signature: "Signaturzauber", Hardy: "Robuste Natur",
  Recovery: "Regeneration", InnerStrength: "Innere Stärke", Unyielding: "Unbeugsam",
  Provisions: "Vorratskammer", Companion: "Treuer Begleiter", Treasure: "Schatzmeister", Bond: "Seelenbindung",
  Lucky: "Glückspilz", GoldFinder: "Goldsucher", CardHunter: "Kartenjäger", Scholar: "Gelehrsamkeit",
  Haggling: "Feilschen", Barter: "Geschäftssinn", Diplomacy: "Diplomatie", Contacts: "Beziehungen",
  Tracking: "Spurenlesen", LightStep: "Leichter Schritt", Stealth: "Tarnung", Portal: "Portalmeister",
  Insight: "Einsicht", Clarity: "Klarheit", Oracle: "Orakel", Memory: "Wissen der Ahnen",
  Starlight: "Sternenlicht", Sanctuary: "Zuflucht", Archmage: "Erzmagier",
  Mending: "Wundheilung", Endurance: "Ausdauer", Lifebloom: "Lebensblüte", Bulwark: "Bollwerk",
  Resolve: "Entschlossenheit", Kinship: "Verbundenheit", Immortal: "Unsterblichkeit",
  Pack: "Rudelinstinkt", Offering: "Opfergabe", Wildcall: "Ruf der Wildnis", Hoard: "Schatzhort",
  Pact: "Blutpakt", Fortune: "Glückssegen", Beastlord: "Herr der Bestien",
  Prosperity: "Wohlstand", Curiosity: "Neugier", Windfall: "Geldsegen", Archivist: "Archivar",
  Omen: "Vorzeichen", Patronage: "Mäzenatentum", Destiny: "Bestimmung",
  Appraisal: "Warenkunde", Influence: "Einfluss", Silks: "Seidenhandel", Embassy: "Gesandtschaft",
  Caravan: "Karawane", Wayfarer: "Wanderer", Guildmaster: "Gildenmeister",
  Sprint: "Sprint", Ambush: "Hinterhalt", Horizon: "Ferner Horizont", Moonwalk: "Mondschritt",
  Pathfinder: "Pfadfinder", Stargazer: "Sterndeuter", Trailblazer: "Wegbereiter",
};
const runes: Record<string, string> = {
  Prism: "Prisma", Heart: "Herz", Fang: "Fangzahn", Star: "Stern",
  Crown: "Krone", Feather: "Feder", Ember: "Glut",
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
  speed_percent: "Lauftempo", portal_percent: "Reichweite des Rückkehrportals",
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

function table(label: string, columns: string[], rows: (string | number | HTMLElement)[][]) {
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
    const title = el("th");
    title.append(typeof name === "number" ? format(name) : name);
    title.scope = "row";
    row.append(title);
    for (const value of values) row.insertCell().append(typeof value === "number" ? format(value) : value);
  }
  frame.append(table);
  return frame;
}

function talentTrees(data: Balance) {
  const branches = el("div", "balance-trees");
  const targets = new Map<string, { tree: string; label: string; title: HTMLElement }>();
  for (const { tree, nodes, socket } of data.trees) {
    for (const { talent, second_parent, discounts } of nodes) {
      const label = talent === socket ? "Runensockel" : talents[talent] ?? talent;
      const title = el("span", "", label);
      if (discounts || second_parent)
        title.append(el("small", "", discounts ? "Meisterschaft" : "Brückentalent"));
      targets.set(talent, { tree, label, title });
    }
  }

  function link(from: string, key: string) {
    const target = targets.get(key);
    if (!target) return talents[key] ?? key;
    const { tree, label, title } = target;
    const prefix = tree === from ? "" : (trees[tree] ?? tree) + " · ";
    return button(prefix + label, () => {
      title.closest("details")!.open = true;
      const row = title.closest("tr")!;
      row.tabIndex = -1;
      row.focus({ preventScroll: true });
      row.scrollIntoView({ block: "center" });
    }, "balance-link");
  }

  for (const { tree, nodes, socket, runes: bonuses } of data.trees) {
    const branch = el("details");
    const name = trees[tree] ?? tree;
    branch.append(el("summary", "", name));
    branch.append(table(name, ["Talent", "Ränge", "Fokus je Rang", "Voraussetzungen", "Effekt je Rang"],
      nodes.map(({ talent, max_rank, prerequisite, second_parent, discounts, focus_cost, effects }) => {
        const requires = el("span");
        requires.append(prerequisite ? link(tree, prerequisite) : "—");
        if (second_parent) requires.append(" + ", link(tree, second_parent));
        const effect = el("span", "", talent === socket ? "Eine Rune in diesem Sockel je Deck" :
          opening[talent] ?? describe(effects, data.attributes));
        if (discounts) effect.append(" · −1 Fokus für ", link(tree, discounts));
        return [targets.get(talent)!.title, max_rank, focus_cost, requires, effect];
      })));
    branch.append(el("h3", "", "Runen im Sockel dieser Schule"));
    branch.append(table("Runen · " + name, ["Rune", "Affinität", "Effekt in dieser Schule"],
      bonuses.map(({ rune, affinity, effects }) => [
        runes[rune] ?? rune,
        affinity ? trees[affinity] ?? affinity : "Neutral",
        affinity === tree ? el("strong", "", "Resonanz · " + describe(effects, data.attributes)) :
          describe(effects, data.attributes),
      ])));
    branches.append(branch);
  }
  return branches;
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
    el("h3", "", "Talentschulen"),
    el("p", "balance-summary deck-limits",
      data.focus_limit + " Fokus · bis zu " + data.rune_limit + " Runen pro Deck"),
    el("p", "hint", "Talente haben keine Mindeststufe. Jeder Rang kostet einen Talentpunkt. " +
      "Für jedes verknüpfte Vorgängertalent genügt Rang 1. Pro Held sind bis zu " +
      data.mastery_limit + " Meisterschaften möglich."),
    el("p", "hint", "Fokus und Runenlimit bleiben auf jeder Stufe gleich. Jede Rune passt einmal pro Deck " +
      "in einen erlernten Sockel. Bei passender Affinität ist der Resonanzbonus bereits eingerechnet."),
    talentTrees(data),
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
