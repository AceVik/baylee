import { button, el } from "./fields.js";
import { ancestry, assignOrigin, bodyColors, colors, dress, DressingRoom, matches, origin, outfit, parts, presets, skinPalette, slots, } from "./costume.js";
import { garment, portrait, swatch } from "./emblem.js";
import { allNpcs, available, encode, roles, zones } from "./world.js";
import { Preview } from "./preview.js";
const tabs = {
    species: "Völker",
    body: "Körper",
    looks: "Stile",
    clothing: "Kleidung",
    colors: "Farben",
};
function hairstyle(key) {
    switch (key) {
        case "Hawk":
        case "Raven":
        case "Owl":
            return ["Federkrone", ["Kurz", "Leicht erhöht", "Hoch", "Sehr hoch"], "Federn"];
        case "Lizard":
        case "Drake":
            return ["Kopfkamm", ["Einzelspitze", "Fächer", "Hoher Kamm", "Breiter Kamm"], "Kammfarbe"];
        case "Orc":
        case "Goblin":
        case "Troll":
            return ["Haarkamm", ["Kurz", "Mittel", "Hoch", "Sehr hoch"], "Haare"];
        case "Ogre":
            return ["Haarknoten", ["Zurückgelegt", "Links", "Hochgesteckt", "Rechts"], "Haare"];
        case "Wolf":
        case "Fox":
        case "Hare":
        case "Stag":
        case "Boar":
        case "Minotaur":
            return ["Stirnlocke", ["Natürlich", "Seitlich", "Aufgestellt", "Geflochten"], "Mähne"];
        default:
            return ["Frisur", ["Windzerzaust", "Bob", "Hochsteckfrisur", "Flechtzopf"], "Haare"];
    }
}
const population = {
    Grundvölker: ["Human", "Catfolk", "Elf", "Dwarf"],
    "Orks und Riesen": ["Orc", "Goblin", "Troll", "Ogre"],
    "Himmel und Tiefe": ["Angel", "Demon", "Raven", "Owl", "Hawk"],
    Schuppenvölker: ["Lizard", "Drake"],
    "Wald und Wildnis": ["Wolf", "Fox", "Hare", "Stag", "Boar", "Minotaur", "Satyr", "Dryad"],
};
const display = (n) => n.name.de || n.name.en || "#" + n.id;
const keys = (record) => Object.keys(record);
function pressed(node, on) {
    node.classList.toggle("active", on);
    node.setAttribute("aria-pressed", String(on));
}
function choice(label, id, run, selected) {
    const item = button(label, run);
    item.id = id;
    pressed(item, selected);
    return item;
}
export function wardrobe(current, validate, accept) {
    const dialog = document.querySelector("#wardrobe");
    const get = (id) => dialog.querySelector("#" + id);
    const action = (id) => get(id);
    const status = get("wardStatus"), options = get("wardChoices"), roster = get("wardRoster");
    const search = get("wardSearch"), canvas = get("figure");
    const apply = action("wardApply"), compare = action("wardCompare");
    let room, id, tab = "looks", viewer = null, checking = false;
    let copied;
    let baseline = "", version = 0, original = false;
    const selected = () => room.actors.get(id);
    function updateView() {
        const n = original ? room.originals.get(id) : selected();
        const group = available(room.world).find((k) => room.world[k].npcs.includes(selected()));
        get("wardName").textContent = display(n);
        get("wardOrigin").textContent =
            ancestry[origin(n)] + " · " + roles[n.role] + " · " + zones[group];
        compare.textContent = original ? "Zum Entwurf" : "Original ansehen";
        compare.disabled = !room.changed.has(id);
        pressed(compare, original);
        viewer?.update(n);
    }
    function rosterList(reveal = false) {
        const scroll = roster.scrollTop;
        roster.replaceChildren();
        const term = search.value.trim().toLocaleLowerCase("de");
        for (const zone of available(room.world)) {
            const list = room.world[zone].npcs.filter((n) => [n.name.de, n.name.en, ancestry[origin(n)], "#" + n.id]
                .join(" ")
                .toLocaleLowerCase("de")
                .includes(term));
            if (!list.length)
                continue;
            roster.append(el("small", "", zones[zone] + " · " + list.length));
            for (const actor of list) {
                const key = origin(actor), picked = actor.id === id;
                const item = choice("", "wardActor-" + actor.id, () => {
                    if (id === actor.id)
                        return;
                    id = actor.id;
                    viewer?.reset();
                    markFrame("full");
                    render(false);
                    itemFocus("wardActor-" + actor.id);
                }, picked);
                const label = el("span", "", display(actor));
                label.append(el("span", "", ancestry[key] + " · #" + actor.id));
                item.append(portrait(key), label);
                if (room.changed.has(actor.id))
                    item.append(el("b", "", "●"));
                roster.append(item);
            }
        }
        if (!roster.childElementCount)
            roster.append(el("p", "", "Keine passende Figur."));
        roster.scrollTop = scroll;
        if (reveal)
            get("wardActor-" + id)?.scrollIntoView({ block: "nearest" });
    }
    function itemFocus(nodeId) {
        get(nodeId)?.focus({ preventScroll: true });
    }
    function edit(fn) {
        const active = document.activeElement?.id;
        room.edit(id, fn);
        render();
        if (active)
            itemFocus(active);
    }
    function piece(key, value) {
        edit((n) => dress(n, { ...outfit(n), [key]: value }));
    }
    function section(title, description = "") {
        options.append(el("h3", "", title));
        if (description)
            options.append(el("p", "", description));
    }
    function lookChoices(n) {
        section("Vollständige Outfits", "Ein Klick tauscht Kleidung und Farben. Volk und Körper bleiben erhalten.");
        const grid = el("div", "look-grid");
        for (const [name, look] of Object.entries(presets)) {
            const card = choice("", "wardStyle-" + look.coat, () => edit((actor) => dress(actor, look)), matches(n, look));
            const text = el("span", "", name);
            text.append(el("span", "", parts.coat[look.coat]));
            card.title = Object.values(slots)
                .map((label, i) => {
                const key = keys(slots)[i];
                return label + " · " + parts[key][look[key]];
            })
                .join("\n");
            card.append(garment(look), text);
            grid.append(card);
        }
        options.append(grid);
        const clear = button("Automatische Kleidung und Farben", () => edit((actor) => dress(actor, {})), "wide");
        clear.disabled = matches(n, {});
        options.append(clear);
    }
    function speciesChoices(n) {
        options.append(el("p", "", "Die zusätzlichen Völker sind für Weltfiguren reserviert. Die Kleidung bleibt beim Wechsel erhalten."));
        for (const [group, entries] of Object.entries(population)) {
            section(group);
            const set = el("div", "species-grid");
            for (const key of entries) {
                const item = choice(ancestry[key], "wardSpecies-" + key, () => edit((actor) => assignOrigin(actor, key)), key === origin(n));
                item.prepend(portrait(key));
                set.append(item);
            }
            options.append(set);
        }
    }
    function clothes(n) {
        section("Sieben Kleidungsstücke", "Einzelteile haben Vorrang vor getragener Ausrüstung. Automatisch folgt Rolle und Ausrüstung.");
        const grid = el("div", "cloth-grid");
        for (const key of ["coat", "head", "shoulders", "arms", "legs", "feet", "back"]) {
            const label = el("label", "", slots[key]);
            const picker = el("select");
            picker.id = "wardSlot-" + key;
            for (const [value, name] of Object.entries(parts[key]))
                picker.add(new Option(name, value));
            picker.value = n.costume?.[key] ?? "Auto";
            picker.onchange = () => piece(key, picker.value);
            label.append(picker);
            if (key === "coat") {
                const demo = el("div", "cloth-sample");
                demo.append(garment(outfit(n)), label);
                grid.append(demo);
            }
            else
                grid.append(label);
        }
        options.append(grid);
        section("Feinabstimmung", "Mit „Unbedeckt“ oder „Frei“ blendest du Kopfbedeckung, Schulterteil oder Rückenschmuck aus.");
        const reset = button("Alle Teile auf Automatisch", () => edit((actor) => dress(actor, { dye: n.costume?.dye, trim: n.costume?.trim })), "wide");
        reset.disabled = keys(slots)
            .filter((k) => k !== "trim" && k !== "dye")
            .every((k) => !n.costume?.[k] || n.costume[k] === "Auto");
        options.append(reset);
    }
    function dyes(n) {
        for (const k of ["dye", "trim"]) {
            section(k === "dye" ? "Stofffarbe" : "Zierbesatz", k === "dye"
                ? "Automatisch übernimmt die Umhangfarbe der Figur."
                : "Die zweite Farbe betont Kanten, Schnallen und Schmuck.");
            const set = el("div", "color-grid");
            for (const [value, name] of Object.entries(parts[k])) {
                const shade = choice(name, "ward-" + k + "-" + value, () => piece(k, value), value === (n.costume?.[k] ?? "Auto"));
                const color = value === "Auto" && k === "dye"
                    ? bodyColors.cloak[n.appearance.cloak]
                    : colors[k][value];
                shade.prepend(swatch(color, value === "Auto"));
                set.append(shade);
            }
            options.append(set);
        }
    }
    function measure(n, key) {
        const height = key === "height";
        const name = height ? "Größe" : "Körperfülle";
        const limit = height ? 25 : 50;
        const field = el("div", "measure");
        const label = el("label", "", name);
        const range = el("input");
        range.type = "range";
        range.id = label.htmlFor = "wardBody-" + key;
        range.min = String(-limit);
        range.max = String(limit);
        range.step = "1";
        range.valueAsNumber = n.appearance[key] ?? 0;
        const value = el("output");
        value.htmlFor.add(range.id);
        const reset = button("↺", () => edit((actor) => delete actor.appearance[key]));
        reset.id = "wardDefault-" + key;
        reset.title = name + " zurücksetzen";
        reset.setAttribute("aria-label", reset.title);
        const read = () => {
            const v = range.valueAsNumber;
            value.value = height ? 100 + v + " %" : v > 0 ? "+" + v : String(v);
            range.setAttribute("aria-valuetext", value.value);
            reset.disabled = !v;
        };
        read();
        // Keep the thumb under the pointer. The provisional figure is never
        // written to the draft and releasing the thumb creates one undo step.
        range.oninput = () => {
            read();
            if (original) {
                original = false;
                updateView();
            }
            viewer?.measure(n, key, range.valueAsNumber);
        };
        range.onchange = () => {
            const next = range.valueAsNumber;
            edit((actor) => {
                if (next)
                    actor.appearance[key] = next;
                else
                    delete actor.appearance[key];
            });
        };
        const endpoints = el("div", "measure-ends");
        endpoints.append(el("span", "", height ? "Klein" : "Schlank"), el("span", "", height ? "Groß" : "Kräftig"));
        field.append(label, value, reset, range, endpoints);
        return field;
    }
    function body(n) {
        const appearance = n.appearance;
        section("Proportionen");
        options.append(measure(n, "height"), measure(n, "fullness"));
        section("Körper und Gesicht");
        const grid = el("div", "cloth-grid");
        const [style, cuts, tint] = hairstyle(origin(n));
        for (const [key, name, labels] of [
            ["gender", "Geschlecht", ["Neutral", "Männlich", "Weiblich"]],
            ["physique", "Körperbau", ["Ausgewogen", "Schlank", "Kräftig"]],
            ["face", "Gesicht", ["Ausgewogen", "Kantig", "Sanft", "Gezeichnet"]],
            ["style", style, cuts],
        ]) {
            const label = el("label", "", name), picker = el("select");
            picker.id = "wardBody-" + key;
            labels.forEach((value, i) => picker.add(new Option(value, String(i))));
            const genders = ["Neutral", "Masculine", "Feminine"];
            picker.selectedIndex =
                key === "gender" ? genders.indexOf(appearance.gender ?? "Neutral") : (appearance[key] ?? 0);
            picker.onchange = () => edit((actor) => {
                if (key === "gender")
                    actor.appearance.gender = genders[picker.selectedIndex];
                else
                    actor.appearance[key] = picker.selectedIndex;
            });
            label.append(picker);
            grid.append(label);
        }
        options.append(grid);
        for (const [key, title] of [
            ["skin", "Haut, Fell oder Schuppen"],
            ["eyes", "Augen"],
            ["hair", tint],
            ["cloak", "Umhang · Grundfarbe"],
        ]) {
            section(title);
            const row = el("div", "body-swatches");
            const palette = key === "skin" ? skinPalette(origin(n)) : bodyColors[key];
            palette.forEach((color, index) => {
                const shade = choice("", "ward-" + key + "-" + index, () => edit((actor) => (actor.appearance[key] = index)), index === appearance[key]);
                shade.title = title + " " + (index + 1);
                shade.setAttribute("aria-label", shade.title);
                shade.append(swatch(color));
                row.append(shade);
            });
            options.append(row);
        }
    }
    function showTab(next, preserve = false) {
        const y = preserve ? options.scrollTop : 0;
        tab = next;
        viewer?.sizing(tab === "body");
        for (const key of keys(tabs))
            pressed(action("wardTab-" + key), key === tab);
        options.replaceChildren();
        ({ looks: lookChoices, species: speciesChoices, clothing: clothes, colors: dyes, body })[tab](selected());
        options.scrollTop = y;
    }
    function render(reveal = false) {
        version++;
        checking = false;
        original = false;
        rosterList(reveal);
        updateView();
        showTab(tab, true);
        const count = room.changed.size;
        status.classList.remove("bad");
        status.textContent = count
            ? (count === 1 ? "1 Figur geändert" : count + " Figuren geändert") +
                " · Übernahme als ein Schritt."
            : "Änderungen bleiben bis zur Übernahme in der Garderobe.";
        apply.disabled = !count;
        action("wardUndo").disabled = !room.past.length;
        action("wardRedo").disabled = !room.future.length;
        action("wardReset").disabled = !room.changed.has(id);
        action("wardPaste").disabled = !copied;
        action("wardPaste").title = copied
            ? "Kleidung von " + copied.name + " übernehmen"
            : "Erst Kleidung kopieren";
    }
    function travel(redo = false) {
        const next = room.travel(redo);
        if (next == null)
            return;
        if (id !== next) {
            search.value = "";
            viewer?.reset();
            markFrame("full");
        }
        id = next;
        render(true);
    }
    function markFrame(frame) {
        for (const item of dialog.querySelectorAll("[data-frame]"))
            pressed(item, item.dataset.frame === frame);
    }
    for (const item of dialog.querySelectorAll("[data-frame]")) {
        const frame = item.dataset.frame;
        item.onclick = () => {
            viewer?.focus(frame);
            markFrame(frame);
        };
    }
    for (const k of keys(tabs)) {
        const item = button(tabs[k], () => showTab(k));
        item.id = "wardTab-" + k;
        get("wardTabs").append(item);
    }
    action("wardLeft").onclick = () => viewer?.rotate(-30);
    action("wardRight").onclick = () => viewer?.rotate(30);
    action("wardOut").onclick = () => viewer?.zoom(0.8);
    action("wardIn").onclick = () => viewer?.zoom(1.25);
    action("wardCamera").onclick = () => {
        viewer?.reset();
        markFrame("full");
    };
    action("wardCopy").onclick = () => {
        const actor = selected();
        copied = { name: display(actor), outfit: outfit(actor) };
        action("wardPaste").disabled = false;
        action("wardPaste").title = "Kleidung von " + copied.name + " übernehmen";
        status.textContent =
            "Kleidung von " + copied.name + " kopiert. Andere Figur wählen und einfügen.";
    };
    action("wardPaste").onclick = () => {
        if (copied)
            edit((n) => dress(n, copied.outfit));
    };
    action("wardReset").onclick = () => {
        room.reset(id);
        render();
    };
    action("wardUndo").onclick = () => travel();
    action("wardRedo").onclick = () => travel(true);
    search.oninput = () => rosterList();
    compare.onclick = () => {
        original = !original;
        updateView();
    };
    dialog.onkeydown = (e) => {
        if (e.target === search || (!e.ctrlKey && !e.metaKey))
            return;
        const key = e.key.toLowerCase();
        if (key === "z" || key === "y") {
            e.preventDefault();
            travel(e.shiftKey || key === "y");
        }
    };
    for (const key of ["wardCancel", "wardClose"])
        action(key).onclick = () => dialog.close();
    dialog.onclose = () => {
        version++;
        viewer?.dispose();
        viewer = null;
    };
    apply.onclick = async () => {
        if (checking || !room.changed.size)
            return;
        const serial = ++version;
        checking = true;
        apply.disabled = true;
        status.textContent = "Weltpaket wird geprüft …";
        try {
            await validate(encode(room.world));
            if (serial !== version || !dialog.open)
                return;
            if (baseline !== encode(current()))
                throw Error("Entwurf geändert. Bitte neu öffnen.");
            accept(room.world);
            dialog.close();
        }
        catch (e) {
            if (serial !== version || !dialog.open)
                return;
            checking = false;
            apply.disabled = false;
            status.classList.add("bad");
            status.textContent = "Keine Übernahme · " + (e instanceof Error ? e.message : String(e));
        }
    };
    return (actor, startTab = "looks") => {
        if (dialog.open)
            return;
        const source = current();
        const start = actor ?? allNpcs(source)[0]?.id;
        if (!start)
            return;
        baseline = encode(source);
        room = new DressingRoom(source);
        id = start;
        tab = startTab;
        search.value = "";
        copied = undefined;
        options.scrollTop = 0;
        roster.scrollTop = 0;
        dialog.showModal();
        viewer = new Preview(canvas, (text) => {
            get("figureStatus").textContent = text;
            get("figureStatus").hidden = !text;
        });
        markFrame("full");
        render(true);
    };
}
