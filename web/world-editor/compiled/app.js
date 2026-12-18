import { Atlas, icon } from "./map.js";
import { binary, cbor, encodePacket, isPacket, negotiate, packet } from "./cbor.js";
import { armory } from "./armory.js";
import { balance } from "./balance.js";
import { wardrobe } from "./wardrobe.js";
import { origin } from "./costume.js";
import { portrait as thumbnail } from "./emblem.js";
import { planner, planFor } from "./construction.js";
import { inspector, button, el, revealPanel } from "./fields.js";
import { localPrompt, promptFor, propose } from "./draft.js";
import { allNpcs, bytes, captions, decode, destination, encode, equal, History, keys, models, move, nextId, oppositeGate, place, point, position, previewWaypoints, remove, roles, within, zoneRadius, zones, } from "./world.js";
const get = (id) => document.getElementById(id);
const input = (id) => get(id);
const click = (id, fn) => (get(id).onclick = fn);
const disabled = (id, value) => (get(id).disabled = value);
const active = (id, on) => get(id).classList.toggle("active", on);
const msg = (error) => (error instanceof Error ? error.message : String(error));
const pages = { build: "Bauen", actors: "Figuren", quests: "Quests", objects: "Objekte" };
const stack = new History();
let plan = planFor();
let scene;
let fitActor;
let map;
let revision = "", saved = "", name = "";
let model;
let remote = false;
let tool = "select";
let lang = "de";
let lastField;
let saving = false;
let validation = 0;
let timer = 0;
function status(text, error = false) {
    get("message").textContent = text;
    get("message").classList.toggle("bad", error);
}
async function submit(path, body, headers = {}) {
    const usePacket = binary && path !== "draft";
    const file = typeof body !== "string";
    const type = file ? "application/octet-stream" : usePacket ? cbor : "application/json";
    const accept = path === "export" ? "application/octet-stream" : usePacket ? cbor : "*/*";
    const response = await fetch("/api/" + path, {
        method: "POST",
        body: usePacket && !file ? encodePacket(JSON.parse(body)) : body,
        headers: { "X-Baylee-Editor": "1", "Content-Type": type, Accept: accept, ...headers },
    });
    if (!response.ok)
        throw Error(response.status === 413 ? "Datei größer als 512 KiB." : failure(await response.text()));
    return response;
}
async function post(path, body, headers = {}) {
    const response = await submit(path, body, headers);
    if (!isPacket(response))
        return response.text();
    const value = await packet(response);
    if (typeof value !== "string")
        throw Error("Ungültiger Dateistand.");
    return value;
}
// Keep identifiers and the original engine diagnostic for unknown reasons.
function failure(message) {
    const reasons = {
        "invalid geometry or more than 32 obstacles": "Höchstens 32 gültige Sperrflächen. Eckpunkte und Radien prüfen.",
        "too many inhabitants or patrols": "Höchstens 64 Figuren mit je einer Patrouille.",
        "unreachable home position": "Standort vom Start aus unerreichbar. Sperrflächen und Abstand prüfen.",
        "invalid NPC model, stock, text, voice or coordinates": "Aussehen, Waren, Aufnahme-ID und beide Sprachfassungen der Figur prüfen.",
        "duplicate patrol or invalid waypoint count": "Pro Figur ist ein Weg mit 1 bis 16 Punkten möglich.",
        "repeated or unreachable patrol stop": "Patrouille enthält doppelte oder unerreichbare Wegpunkte.",
        "invalid, duplicate or unassigned personality profile": "Persönlichkeit und Vorgeschichte je einmal in beiden Sprachen eintragen.",
        "invalid prop or scene budget exceeded (192 props, 40 complex kits, 8 fires)": "Maximal 192 Bauteile, darunter 40 Häuser, Stände oder Bäume und 8 Feuerschalen.",
        "spawn, gate or trail edge obstructed or disconnected": "Fußweg vom Start über den Wegpunkt bis zur Grenze freihalten.",
        "a trail edge overlaps an arrival point": "Zwischen Wegpunkt oder Start und Grenzpunkt mehr als 1,5 m Abstand halten.",
        "duplicate destination or overlapping gates": "Fußwege liegen zu dicht oder führen in dieselbe Region.",
        "missing return gate in neighbouring region": "In der Nachbarregion fehlt der Rückweg.",
        "expected a primary gate and at most one gate per neighbour": "Einen Hauptweg und höchstens einen Fußweg pro Nachbarregion eintragen.",
        "region unreachable from starting town": "Von Sonnenhain aus fehlt eine durchgehende Verbindung zu dieser Region.",
        "missing region required by package version": "Diese Region fehlt im Weltpaket.",
        "unexpected region for package version": "Diese Region gehört nicht zu dieser Paketversion.",
        "enemy level must be 1..50": "Die Gegnerstufe muss zwischen 1 und 50 liegen.",
        "expected 1 to 128 quests": "Zwischen 1 und 128 Quests anlegen.",
        "unavailable quest giver or recipient": "Auftraggeber und Empfänger müssen freundliche Figuren sein.",
        "a named target requires a victory against an enemy": "Das Ziel muss ein Gegner sein und einen Sieg erfordern.",
        "no forest opponent for the victory objective": "Es fehlt ein Gegner im Flüsterwald.",
        "defeat risk must be 1..99 life": "Für eine Niederlage sind 1 bis 99 Lebenspunkte zulässig.",
        "enemy starting life must be 1..30": "Das Startleben des Gegners muss zwischen 1 und 30 liegen.",
        "invalid title or description": "Titel und Beschreibung in beiden Sprachen prüfen.",
    };
    const match = message.match(/^([A-Z][a-z]+, content ID|quest) (\d+): (.+)$/);
    if (!match)
        return message.replace(/^invalid world content at line (\d+), column (\d+)$/, "Ungültiges Weltpaket, Zeile $1, Spalte $2.");
    const region = match[1].split(",")[0].toLowerCase();
    if (region !== "quest" && !Object.hasOwn(zones, region))
        return message;
    const label = region === "quest" ? "Quest" : zones[region];
    return (label + (match[2] === "0" ? "" : " #" + match[2]) + " · " + (reasons[match[3]] ?? match[3]));
}
function showWaypoint() {
    const at = map.waypoints.get(scene.zone);
    const output = document.getElementById("portalPosition");
    if (output)
        output.textContent = at ? "X " + at.x + " · Z " + at.z + " dm" : "Position nach erfolgreicher Prüfung";
}
async function check(silent = false) {
    const serial = ++validation;
    const source = encode(scene.world);
    try {
        const response = await submit("check", source, { Accept: cbor, "X-Baylee-Preview": "waypoints" });
        const value = isPacket(response) ? await packet(response) : await response.text();
        if (validation !== serial)
            return;
        map.waypoints = previewWaypoints(value, scene.world);
        showWaypoint();
        map.draw();
        if (!silent)
            status("✓  Paket gültig  ·  " + Math.ceil(bytes(source) / 1024) + " KiB");
    }
    catch (e) {
        if (validation === serial)
            status("Prüfung fehlgeschlagen · " + msg(e), true);
    }
}
function schedule() {
    validation++;
    map.waypoints.clear();
    showWaypoint();
    map.draw();
    window.clearTimeout(timer);
    status("Änderungen werden geprüft …");
    timer = window.setTimeout(() => void check(), 450);
}
function download(data, file, type = "application/json") {
    const link = el("a");
    link.href = URL.createObjectURL(new Blob([data], { type }));
    link.download = file;
    link.click();
    window.setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}
async function write(exporting = false) {
    if (saving || !scene)
        return;
    saving = true;
    buttons();
    validation++;
    window.clearTimeout(timer);
    const source = encode(scene.world);
    try {
        if (exporting) {
            if (/\.json$/i.test(name)) {
                await post("check", source);
                download(source, name);
            }
            else {
                const binary = await (await submit("export", source)).blob();
                download(binary, /\.bayworld$/i.test(name) ? name : name + ".bayworld", "application/octet-stream");
            }
            status("Geprüftes Weltpaket exportiert.");
        }
        else {
            revision = await post("pack", source, { "If-Match": revision });
            saved = source;
            status("Gespeichert · " + revision.slice(0, 12));
        }
        // Saving cancels scheduled validation. Recover its read-only preview
        // without replacing the save confirmation or checking a newer draft.
        if (!map.waypoints.size && source === encode(scene.world))
            void check(true);
    }
    catch (e) {
        status(msg(e), true);
    }
    finally {
        saving = false;
        buttons();
        if (source !== encode(scene.world))
            schedule();
    }
}
function buttons() {
    const dirty = saved !== encode(scene.world);
    get("filename").textContent =
        (dirty ? "●  " : "") + name + (revision === "new" ? " · Kopie" : "");
    disabled("undo", !stack.past.length);
    disabled("redo", !stack.future.length);
    for (const id of ["save", "export", "import"])
        disabled(id, saving);
}
function changed(before, field) {
    if (!field || field !== lastField)
        stack.record(before, scene);
    lastField = field;
    if (field) {
        buttons();
        catalog();
        map.draw();
    }
    else
        render();
    schedule();
}
function edit(fn, field) {
    const before = structuredClone(scene);
    try {
        fn();
        changed(before, field);
    }
    catch (e) {
        scene = before;
        render();
        status(msg(e), true);
    }
}
function travel(redo = false) {
    if (map.drag)
        return;
    const { world, zone } = scene;
    scene = stack.travel(scene, redo);
    if (zone !== scene.zone || zoneRadius(world, zone) !== zoneRadius(scene.world, scene.zone))
        map.fit();
    tool = "select";
    render();
    schedule();
}
function trash() {
    if (!scene.selected || ["exit", "spawn", "portal"].includes(scene.selected.kind))
        return;
    edit(() => {
        remove(scene);
        tool = "select";
    });
}
function choose(next) {
    tool = next;
    if (next === "waypoint")
        input("paths").checked = true;
    if (next === "rect" || next === "disc")
        input("solids").checked = true;
    render();
}
function select(target) {
    const changed = target ? !equal(scene.selected, target) : scene.selected !== null;
    tool = "select";
    scene.selected = target ? { kind: target.kind, index: target.index } : null;
    if (target?.kind === "quest")
        scene.page = "quests";
    if (target?.kind === "obstacle")
        input("solids").checked = true;
    get("details").scrollTop = 0;
    render();
    if (changed)
        revealPanel(get("details"));
}
function region(key, gateIndex) {
    if (map.drag)
        return;
    const changed = key !== scene.zone;
    scene.zone = key;
    scene.selected = null;
    scene.page = gateIndex === undefined ? "actors" : "objects";
    get("catalog").scrollTop = 0;
    map.fit();
    if (gateIndex === undefined)
        select(scene.world[key].npcs.length ? { kind: "npc", index: 0 } : null);
    else
        select({ kind: "exit", index: gateIndex });
    if (changed)
        revealPanel(get("catalog"));
}
function followGate() {
    if (scene.selected?.kind !== "exit")
        return;
    const reverse = oppositeGate(scene.world, scene.zone, scene.selected.index);
    if (!reverse)
        return status("Der Rückweg fehlt.", true);
    region(reverse.zone, reverse.index);
    get("oppositeGate")?.focus({ preventScroll: true });
}
function newQuest() {
    const qs = scene.world.quests;
    const id = nextId(qs, 64999);
    const from = qs.at(-1)?.to ?? allNpcs(scene.world).find((n) => n.role !== "Enemy").id;
    qs.push({
        id,
        from,
        to: from,
        win: false,
        card: false,
        gold: 3,
        title: { de: "Neue Quest", en: "New quest" },
        description: { de: "Überbringe die Nachricht.", en: "Deliver the message." },
    });
    scene.selected = { kind: "quest", index: qs.length - 1 };
    tool = "select";
}
function catalog() {
    const box = get("catalog"), region = scene.world[scene.zone];
    const scroll = box.scrollTop;
    box.replaceChildren();
    const heading = (s) => box.append(el("h3", "", s));
    const entry = (target, title, tag, portrait) => {
        const node = button("", () => select(target), "entry");
        if (portrait)
            node.append(thumbnail(portrait));
        node.append(el("span", "", title), el("small", "", tag));
        node.classList.toggle("active", equal(scene.selected, target));
        box.append(node);
    };
    if (scene.page === "build") {
        const planButton = button("⟷  Baureihe & Baugruppen", () => {
            if (tool in models)
                plan = planFor(tool);
            scene.selected = null;
            get("details").scrollTop = 0;
            choose(tool === "plan" ? "select" : "plan");
        }, tool === "plan" ? "wide active" : "wide magic");
        planButton.id = "plan";
        box.append(planButton);
        heading("Sperrflächen · " + region.obstacles.length + " / 32");
        const tools = el("div", "row");
        for (const mode of ["rect", "disc"])
            tools.append(button(mode === "rect" ? "▭ Rechteck" : "○ Kreis", () => choose(mode), mode === tool ? "active" : ""));
        box.append(tools);
        heading("Bauteile · " + (region.scenery?.length ?? 0) + " / 192");
        const palette = el("div", "palette");
        for (const [k, v] of Object.entries(models)) {
            const tile = button(v, () => choose(k), tool === k ? "active" : "");
            if (tool === "plan") {
                tile.dataset.kit = k;
                tile.classList.toggle("active", plan.kit === k);
                tile.onclick = () => {
                    const next = planFor(k);
                    plan = { ...plan, kit: next.kit, spacing: next.spacing };
                    render();
                };
            }
            tile.prepend(icon(k));
            palette.append(tile);
        }
        box.append(palette, el("p", "hint", "Bauteil wählen und auf die Karte klicken. Sperrflächen separat zeichnen oder vom Bauteil ableiten."));
    }
    else if (scene.page === "actors") {
        const add = el("div", "row"), role = el("select");
        role.setAttribute("aria-label", "Neue Rolle");
        for (const [k, v] of Object.entries(roles))
            role.add(new Option(v, k));
        role.value = tool in roles ? tool : "Villager";
        add.append(role, button("+ Setzen", () => choose(role.value)));
        box.append(add);
        heading("Figuren · " + region.npcs.length + " / 64");
        region.npcs.forEach((npc, index) => entry({ kind: "npc", index }, npc.name[lang], "#" + npc.id, origin(npc)));
    }
    else if (scene.page === "quests") {
        box.append(button("+ Quest anhängen", () => {
            edit(newQuest);
            box.scrollTop = box.scrollHeight;
        }, "wide"));
        heading("Questfolge · " + scene.world.quests.length + " / 128");
        scene.world.quests.forEach((q, index) => entry({ kind: "quest", index }, q.title[lang], String(index + 1).padStart(2, "0")));
    }
    else {
        heading("Start und Schnellreise");
        entry({ kind: "spawn", index: 0 }, "Startpunkt", "✦");
        entry({ kind: "portal", index: 0 }, "Regionsportal", "◎");
        heading("Fußwege");
        region.exits.forEach((g, index) => entry({ kind: "exit", index }, "Nach " + zones[destination(g)], "→"));
        heading("Bauteile");
        region.scenery?.forEach((m, index) => entry({ kind: "scenery", index }, models[m.model], "#" + (index + 1)));
        heading("Sperrflächen");
        region.obstacles.forEach((o, index) => entry({ kind: "obstacle", index }, "Disc" in o ? "Kreis" : "Rechteck", "#" + (index + 1)));
    }
    box.scrollTop = scroll;
}
function render() {
    lastField = undefined;
    const region = scene.world[scene.zone];
    document.body.classList.toggle("expanded-world", scene.world.version >= 3);
    document.body.classList.toggle("highlands", scene.world.version >= 4);
    get("regionBanner").dataset.zone = scene.zone;
    get("regionTitle").textContent = zones[scene.zone];
    get("regionInfo").textContent =
        region.npcs.length + " Figuren   ·   " + region.obstacles.length + " Sperrflächen";
    for (const k of keys) {
        active(k, k === scene.zone);
        get(k).hidden = !scene.world[k];
        if (k === scene.zone)
            get(k).setAttribute("aria-current", "location");
        else
            get(k).removeAttribute("aria-current");
    }
    for (const k in pages)
        active(k, k === scene.page);
    for (const k of ["de", "en"])
        active(k, lang === k);
    for (const k of ["select", "pan"])
        active(k, tool === k);
    const mode = {
        ...roles,
        ...models,
        disc: "Kreis",
        rect: "Rechteck",
        waypoint: "Wegpunkt",
        plan: "Baureihe",
        select: "",
        pan: "",
    }[tool];
    get("help").hidden = !mode;
    get("help").textContent = mode + " platzieren · Esc beendet";
    catalog();
    buttons();
    const details = get("details"), scroll = details.scrollTop;
    map.preview = undefined;
    map.trace = undefined;
    if (tool === "plan") {
        get("help").hidden = true;
        map.trace = planner(details, scene, plan, {
            draw: (layout) => {
                map.preview = layout;
                for (const node of get("catalog").querySelectorAll("[data-kit]")) {
                    node.classList.toggle("active", node.dataset.kit === plan.kit);
                }
                map.draw();
            },
            check: (source) => post("check", source),
            accept: (world) => edit(() => {
                const index = scene.world[scene.zone].scenery?.length ?? 0;
                scene.world = world;
                scene.selected = { kind: "scenery", index };
                if (plan.solid)
                    input("solids").checked = true;
                tool = "select";
            }),
            cancel: () => choose("select"),
            download: (prompt) => download(prompt, "bau-auftrag.txt", "text/plain"),
        });
    }
    else {
        inspector(details, scene, lang, edit, choose, trash, () => (input("solids").checked = true), fitActor, followGate);
    }
    details.scrollTop = scroll;
    showWaypoint();
    map.draw();
}
function setupFiles() {
    click("import", () => input("file").click());
    input("file").onchange = async () => {
        const file = input("file").files?.[0];
        input("file").value = "";
        if (!file)
            return;
        const original = encode(scene.world);
        try {
            if (file.size > 524288)
                throw Error("Datei größer als 512 KiB.");
            const legacy = /\.json$/i.test(file.name);
            const imported = legacy ? undefined : await submit("import", file);
            const text = !imported ? await file.text() : isPacket(imported)
                ? JSON.stringify(await packet(imported)) : await imported.text();
            if (legacy)
                await post("check", text);
            const world = decode(text);
            if (original !== encode(scene.world))
                throw Error("Entwurf inzwischen verändert. Import wiederholen.");
            edit(() => {
                scene = { zone: "town", world, page: "actors", selected: null };
                tool = "select";
            });
            map.fit();
        }
        catch (e) {
            status("Import abgelehnt · " + msg(e), true);
        }
    };
    click("save", () => void write());
    click("export", () => void write(true));
    click("check", () => {
        window.clearTimeout(timer);
        void check();
    });
    window.onbeforeunload = (e) => {
        if (saved !== encode(scene.world))
            e.preventDefault();
    };
}
function confirmDeepSeek(context) {
    const review = get("remoteReview");
    get("remoteModel").textContent = model?.replace(/^deepseek:/, "") ?? "";
    const { author, steps, reviseProfiles, ...world } = JSON.parse(context);
    get("remoteContext").value = JSON.stringify({ author, steps, reviseProfiles, ...world }, null, 2);
    return new Promise((resolve) => {
        // Escape closes the dialog without changing returnValue.
        review.returnValue = "";
        click("cancelRemote", () => review.close());
        click("sendRemote", () => review.close("send"));
        review.onclose = () => resolve(review.returnValue === "send");
        review.showModal();
    });
}
function assistant() {
    const dialog = get("assistant");
    const proposal = get("proposal"), result = get("result");
    let candidate, baseline = "", request = 0;
    const clear = () => {
        request++;
        candidate = undefined;
        result.textContent = "";
        get("apply").hidden = true;
        get("changes").replaceChildren();
    };
    const prompt = () => promptFor(scene.world, scene.zone, input("idea").value.trim());
    click("ai", () => {
        clear();
        get("model").textContent = remote
            ? "Extern · " + model + " · api.deepseek.com. Jede Anfrage erfordert deine Freigabe und kann Kosten verursachen. Nur fiktive Inhalte eintragen."
            : (model ? "Lokales Modell · " + model + ". " : "Für Entwürfe mit --model starten. ") +
                "Der Auftrag enthält Figuren, ihre Geschichten und die Questfolge. Nur fiktive Inhalte eintragen.";
        get("generate").textContent = remote ? "DeepSeek-Auftrag prüfen" : "Lokal entwerfen";
        disabled("generate", !model);
        get("draftSettings").hidden = !model;
        dialog.showModal();
    });
    click("close", () => dialog.close());
    dialog.onclose = () => { if (!dialog.open)
        clear(); };
    click("prompt", () => download(prompt(), "quest-auftrag.txt", "text/plain"));
    proposal.oninput = clear;
    for (const id of ["steps", "revise", "idea"])
        input(id).oninput = clear;
    click("readProposal", () => input("proposalFile").click());
    input("proposalFile").onchange = async () => {
        const file = input("proposalFile").files?.[0];
        input("proposalFile").value = "";
        clear();
        if (file && file.size <= 65536)
            proposal.value = await file.text();
        else
            result.textContent = "Erwarte eine JSON-Datei bis 64 KiB.";
    };
    const preview = async () => {
        clear();
        const serial = request;
        try {
            const { world, changes } = propose(scene.world, proposal.value);
            baseline = encode(scene.world);
            await post("check", encode(world));
            if (serial !== request)
                return;
            for (const diff of changes) {
                const section = el("article");
                section.append(el("h3", "", diff.label));
                if (diff.before)
                    section.append(el("p", "removed", diff.before));
                section.append(el("p", "added", diff.after));
                get("changes").append(section);
            }
            result.textContent =
                "Prüfung bestanden · " +
                    changes.length +
                    (changes.length === 1 ? " Änderung" : " Änderungen");
            candidate = world;
            get("apply").hidden = false;
        }
        catch (e) {
            if (serial === request)
                result.textContent = "Keine Übernahme · " + msg(e);
        }
    };
    click("preview", () => void preview());
    click("generate", async () => {
        clear();
        const serial = request;
        disabled("generate", true);
        try {
            const cast = allNpcs(scene.world);
            const speakers = cast.filter((n) => n.role !== "Enemy").map((n) => n.id);
            const enemies = cast.filter((n) => n.role === "Enemy").map((n) => n.id);
            const steps = Number(input("steps").value);
            const profiles = input("revise").checked;
            const context = localPrompt(scene.world, scene.zone, input("idea").value.trim(), steps, profiles);
            if (remote && (!(await confirmDeepSeek(context)) || serial !== request))
                return;
            result.textContent = remote ? "DeepSeek schreibt …" : "Das lokale Modell schreibt …";
            const text = await post("draft", JSON.stringify({
                prompt: context,
                speakers,
                enemies,
                steps,
                profiles,
                approved_model: remote ? model : undefined,
            }));
            if (serial === request) {
                proposal.value = text;
                await preview();
            }
        }
        catch (e) {
            if (serial === request)
                result.textContent = msg(e);
        }
        finally {
            disabled("generate", !model);
        }
    });
    click("apply", () => {
        const world = candidate;
        if (!world || encode(scene.world) !== baseline) {
            clear();
            result.textContent = "Bitte erneut prüfen.";
            return;
        }
        edit(() => {
            const index = scene.world.quests.length;
            if (world.quests.length > index)
                scene = { ...scene, world, page: "quests", selected: { kind: "quest", index } };
            else
                scene.world = world;
            tool = "select";
        });
        dialog.close();
        proposal.value = "";
        if (scene.page === "quests")
            get("catalog").scrollTop = get("catalog").scrollHeight;
    });
}
function keysDown(e) {
    if (document.querySelector("dialog[open]") || map.drag)
        return;
    const mod = e.ctrlKey || e.metaKey, k = e.key.toLowerCase();
    if (mod && k === "s") {
        e.preventDefault();
        void write();
        return;
    }
    if (tool === "plan" && k === "escape") {
        choose("select");
        return;
    }
    if (e.target.matches("input,textarea,select"))
        return;
    if (mod && (k === "z" || k === "y")) {
        e.preventDefault();
        travel(e.shiftKey || k === "y");
        return;
    }
    if (mod)
        return;
    if (k === "delete" || k === "backspace") {
        e.preventDefault();
        trash();
    }
    if (k === "0")
        map.fit();
    if (k === "v" || k === "escape")
        choose("select");
    if (k === "h")
        choose("pan");
    const d = scene.selected;
    if (d && e.key.startsWith("Arrow")) {
        const r = scene.world[scene.zone], limit = zoneRadius(scene.world, scene.zone), at = position(r, d, limit);
        if (!at)
            return;
        e.preventDefault();
        const step = Number(input("snap").value);
        const x = at.x + (k === "arrowleft" ? -step : k === "arrowright" ? step : 0);
        const z = at.z + (k === "arrowup" ? -step : k === "arrowdown" ? step : 0);
        const target = point(x, z);
        if (within(target, limit))
            edit(() => move(r, d, target, limit));
    }
}
async function start() {
    const response = await fetch("/api/pack", { headers: { Accept: cbor } });
    if (!response.ok)
        throw Error("Weltpaket nicht verfügbar.");
    negotiate(response);
    const pack = binary ? await packet(response) : await response.json();
    revision = pack.revision;
    model = pack.model;
    remote = pack.remote === true;
    name = pack.name;
    const world = decode(binary ? JSON.stringify(pack.source) : pack.source);
    scene = { world, zone: "town", page: "actors", selected: null };
    saved = encode(world);
    for (const k of keys) {
        const node = button(captions[k], () => region(k));
        node.id = k;
        node.title = zones[k];
        node.setAttribute("aria-label", zones[k]);
        get("regions").append(node);
    }
    for (const [k, title] of Object.entries(pages)) {
        const node = button(title, () => {
            const changed = k !== scene.page;
            scene.page = k;
            get("catalog").scrollTop = 0;
            choose("select");
            if (changed)
                revealPanel(get("catalog"));
        });
        node.id = k;
        get("pages").append(node);
    }
    map = new Atlas(get("atlas"), {
        scene: () => scene,
        tool: () => tool,
        snap: () => Number(input("snap").value),
        layers: () => ({
            grid: input("grid").checked,
            paths: input("paths").checked,
            solids: input("solids").checked,
        }),
        status: (p, zoom) => {
            const coords = "X " + p.x + "  ·  Z " + p.z + " dm";
            const scale = Math.round(zoom * 100) + " %";
            if (get("coords").textContent !== coords)
                get("coords").textContent = coords;
            if (get("fit").textContent !== scale)
                get("fit").textContent = scale;
        },
        select,
        changed,
        add: (at) => edit(() => {
            place(scene, tool, at);
            if (tool !== "waypoint" || regionStops() >= 16)
                tool = "select";
            get("details").scrollTop = 0;
        }),
    });
    function regionStops() {
        const r = scene.world[scene.zone];
        const id = scene.selected && r.npcs[scene.selected.index]?.id;
        return r.patrols?.find((p) => p.id === id)?.route.length ?? 0;
    }
    click("undo", () => travel());
    click("redo", () => travel(true));
    click("pan", () => choose("pan"));
    click("select", () => choose("select"));
    click("fit", () => map.fit());
    click("in", () => map.scale(1.25));
    click("out", () => map.scale(0.8));
    for (const k of ["de", "en"])
        click(k, () => {
            if (k === lang)
                return;
            lang = k;
            render();
            revealPanel(get("details"));
        });
    for (const k of ["paths", "solids", "grid"])
        input(k).onchange = () => map.draw();
    window.onkeydown = keysDown;
    setupFiles();
    assistant();
    fitActor = wardrobe(() => scene.world, (source) => post("check", source), (world) => edit(() => {
        scene.world = world;
    }));
    click("openWardrobe", () => {
        const region = scene.world[scene.zone];
        fitActor(region.npcs[scene.selected?.kind === "npc" ? scene.selected.index : 0]?.id);
    });
    armory(() => scene.world, (source) => post("check", source), (world) => edit(() => { scene.world = world; }));
    balance();
    region("town");
    await check();
}
start().catch((e) => status(msg(e), true));
