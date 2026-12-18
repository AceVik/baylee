import { button, el, revealPanel } from "./fields.js";
import { ancestry, assignAge, assignBeard, assignGender, assignOrigin, beards, bodyColors, canGrowBeard, canSculpt, colors, dress, DressingRoom, faceGroups, facePresets, hairstyle, homeland, matches, origin, outfit, parts, places, presets, sculptFace, skinPalette, slots, } from "./costume.js";
import { garment, portrait, swatch } from "./emblem.js";
import { ages, allNpcs, available, encode, people, roles, zones } from "./world.js";
import { Preview } from "./preview.js";
const tabs = {
    species: "Völker",
    body: "Körper",
    face: "Gesicht",
    looks: "Stile",
    clothing: "Kleidung",
    colors: "Farben",
};
const keys = (record) => Object.keys(record);
const population = {
    Spielervölker: keys(people).filter((key) => key !== "Stoneborn"),
    "Bergvolk · nur NPCs": ["Stoneborn"],
    "Orks und Riesen": ["Orc", "Goblin", "Troll", "Ogre"],
    "Himmel und Tiefe": ["Angel", "Demon", "Raven", "Owl", "Hawk"],
    Schuppenvölker: ["Lizard", "Drake"],
    "Wald und Wildnis": ["Wolf", "Fox", "Hare", "Stag", "Boar", "Minotaur", "Satyr", "Dryad"],
};
const display = (n) => n.name.de || n.name.en || "#" + n.id;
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
// Keep native select (including keyboard search), with single-click arrows
// to audition neighbouring pieces without opening a long list each time.
function browse(label, picker) {
    const field = el("div", "ward-picker");
    const caption = el("label", "", label);
    caption.htmlFor = picker.id;
    const cycle = (step) => {
        const arrow = button(step < 0 ? "‹" : "›", () => {
            picker.selectedIndex = (picker.selectedIndex + step + picker.length) % picker.length;
            picker.dispatchEvent(new Event("change"));
        });
        arrow.id = picker.id + (step < 0 ? "-prev" : "-next");
        arrow.setAttribute("aria-label", label + (step < 0 ? " · Vorherige Option" : " · Nächste Option"));
        return arrow;
    };
    field.append(caption, cycle(-1), picker, cycle(1));
    return field;
}
export function wardrobe(current, validate, accept) {
    const dialog = document.querySelector("#wardrobe");
    const get = (id) => dialog.querySelector("#" + id);
    const action = (id) => get(id);
    const status = get("wardStatus"), options = get("wardChoices"), roster = get("wardRoster");
    const search = get("wardSearch"), canvas = get("figure");
    const apply = action("wardApply"), compare = action("wardCompare");
    const stage = get("wardStage"), pose = get("wardPose");
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
    let neutral = false, bare = false, bareBeforeFace = false, changedOnly = false;
    let room, id, tab = "looks", group = "contour", viewer = null, checking = false;
    let copied;
    let baseline = "", version = 0, original = false;
    const selected = () => room.actors.get(id);
    const portraits = new Map();
    function updateView() {
        const n = original ? room.originals.get(id) : selected();
        const group = available(room.world).find((k) => room.world[k].npcs.includes(selected()));
        get("wardName").textContent = display(n);
        get("wardOrigin").textContent =
            ancestry[origin(n)] + " · " + roles[n.role] + " · " + zones[group];
        const scene = homeland(origin(n));
        const [place, story] = places[origin(n)];
        get("wardPlace").textContent = place;
        get("wardStory").textContent = story;
        stage.dataset.sheet = neutral ? "studio" : scene.sheet;
        stage.dataset.column = scene.column;
        stage.dataset.row = scene.row;
        viewer?.lighting(neutral ? -1 : scene.light);
        viewer?.headwear(bare);
        pressed(action("wardStudio"), neutral);
        pressed(action("wardBare"), bare);
        compare.textContent = original ? "Zum Entwurf" : "Original ansehen";
        compare.disabled = !room.changed.has(id);
        pressed(compare, original);
        viewer?.update(n);
    }
    function rosterList(reveal = false) {
        const scroll = roster.scrollTop;
        roster.replaceChildren();
        const term = search.value.trim().toLocaleLowerCase("de");
        let total = 0;
        for (const zone of available(room.world)) {
            const list = room.world[zone].npcs.filter((n) => (!changedOnly || room.changed.has(n.id)) &&
                [n.name.de, n.name.en, ancestry[origin(n)], roles[n.role], zones[zone], "#" + n.id]
                    .join(" ")
                    .toLocaleLowerCase("de")
                    .includes(term));
            if (!list.length)
                continue;
            total += list.length;
            roster.append(el("small", "", zones[zone] + " · " + list.length));
            for (const actor of list) {
                const key = origin(actor), picked = actor.id === id;
                let entry = portraits.get(actor.id);
                if (!entry || entry.key !== key) {
                    const item = choice("", "wardActor-" + actor.id, () => {
                        if (id === actor.id)
                            return;
                        id = actor.id;
                        resetFrame();
                        render(false);
                        revealPanel(get("wardName"));
                        itemFocus("wardActor-" + actor.id);
                    }, picked);
                    const label = el("span", "", display(actor));
                    label.append(el("span", "", ancestry[key] + " · #" + actor.id));
                    const mark = el("b", "", "●");
                    item.append(portrait(key), label, mark);
                    entry = { key, item, mark };
                    portraits.set(actor.id, entry);
                }
                else
                    pressed(entry.item, picked);
                entry.mark.hidden = !room.changed.has(actor.id);
                roster.append(entry.item);
            }
        }
        get("wardCount").textContent = total + (total === 1 ? " Figur" : " Figuren");
        if (!total)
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
        const key = origin(selected()), modified = room.changed.has(id);
        room.edit(id, fn);
        render(false, key !== origin(selected()) || modified !== room.changed.has(id));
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
            const picker = el("select");
            picker.id = "wardSlot-" + key;
            for (const [value, name] of Object.entries(parts[key]))
                picker.add(new Option(name, value));
            picker.value = n.costume?.[key] ?? "Auto";
            picker.onchange = () => piece(key, picker.value);
            const label = browse(slots[key], picker);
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
    function measure(n, key, name, low, high) {
        const height = key === "height";
        const age = key === "age";
        const neutral = age ? ages.default : 0;
        const facial = typeof key === "number";
        const limit = height ? 25 : 50;
        const field = el("div", age ? "measure face-age" : "measure");
        const label = el("label", "", name);
        const range = el("input");
        range.type = "range";
        range.id = label.htmlFor = (facial ? "wardSculpt-" : "wardBody-") + key;
        range.min = String(age ? ages.min : -limit);
        range.max = String(age ? ages.max : limit);
        range.step = "1";
        range.valueAsNumber = (facial ? n.appearance.sculpt?.[key] : n.appearance[key]) ?? neutral;
        const value = el("output");
        value.htmlFor.add(range.id);
        const assign = (actor, v) => {
            if (facial)
                sculptFace(actor, key, v);
            else if (age)
                assignAge(actor, v);
            else if (v)
                actor.appearance[key] = v;
            else
                delete actor.appearance[key];
        };
        const reset = button("↺", () => edit((actor) => assign(actor, neutral)));
        reset.id = "wardDefault-" + key;
        reset.title = name + " zurücksetzen";
        reset.setAttribute("aria-label", reset.title);
        const read = () => {
            const v = range.valueAsNumber;
            value.value = age ? v + " Jahre" : height ? 100 + v + " %" : v > 0 ? "+" + v : String(v);
            range.setAttribute("aria-valuetext", value.value);
            field.classList.toggle("adjusted", v !== neutral);
            reset.disabled = v === neutral;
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
            if (facial || age) {
                const sample = { ...n, appearance: { ...n.appearance } };
                assign(sample, range.valueAsNumber);
                viewer?.sample(sample);
            }
            else
                viewer?.measure(n, key, range.valueAsNumber);
        };
        range.onchange = () => {
            const next = range.valueAsNumber;
            edit((actor) => assign(actor, next));
        };
        const endpoints = el("div", "measure-ends");
        endpoints.append(el("span", "", low), el("span", "", high));
        field.append(label, value, reset, range, endpoints);
        return field;
    }
    function face(n) {
        const header = el("div", "face-base");
        const base = el("select");
        base.id = "wardFaceBase";
        facePresets(n).forEach((name, i) => base.add(new Option(name, String(i))));
        base.selectedIndex = n.appearance.face ?? 0;
        base.onchange = () => edit((actor) => (actor.appearance.face = base.selectedIndex));
        header.append(browse("Grundform", base));
        options.append(header, measure(n, "age", "Alter", String(ages.min), String(ages.max)));
        if (!canSculpt(n)) {
            section("Eigene Kopfform", "Für dieses Volk kannst du Grundform und Alter wählen. Beim Wechsel bleiben die Gesichtsregler gespeichert.");
            return;
        }
        const reset = button("Alle Regler zurücksetzen", () => edit((actor) => {
            delete actor.appearance.sculpt;
            assignAge(actor, ages.default);
        }));
        reset.id = "wardFaceReset";
        reset.title = "Alle Gesichtsregler zurücksetzen";
        reset.setAttribute("aria-label", reset.title);
        reset.disabled = !n.appearance.sculpt?.some(Boolean) &&
            (n.appearance.age ?? ages.default) === ages.default;
        header.append(reset);
        const groups = el("div", "face-groups");
        groups.setAttribute("role", "group");
        groups.setAttribute("aria-label", "Gesichtsbereich");
        for (const key of keys(faceGroups)) {
            const { title, sliders } = faceGroups[key];
            const id = "wardFace-" + key;
            const select = choice(title, id, () => {
                if (group === key)
                    return;
                group = key;
                showTab("face");
                revealPanel(options.querySelector(".face-sliders"));
                itemFocus(id);
            }, group === key);
            const adjusted = sliders.filter(([axis]) => n.appearance.sculpt?.[axis]).length;
            if (adjusted) {
                const count = el("span", "", String(adjusted));
                count.setAttribute("aria-hidden", "true");
                select.append(count);
                select.title = adjusted + " von 4 Reglern angepasst";
            }
            groups.append(select);
        }
        const controls = el("div", "face-sliders");
        for (const [axis, title, low, high] of faceGroups[group].sliders) {
            controls.append(measure(n, axis, title, low, high));
        }
        options.append(groups, controls);
    }
    function body(n) {
        const appearance = n.appearance;
        section("Proportionen");
        options.append(measure(n, "height", "Größe", "Klein", "Groß"), measure(n, "fullness", "Körperfülle", "Schlank", "Kräftig"));
        section("Körper und Gesicht");
        const grid = el("div", "cloth-grid");
        const [style, cuts, tint] = hairstyle(n);
        for (const [key, name, labels] of [
            ["gender", "Geschlecht", ["Männlich", "Weiblich"]],
            ["physique", "Körperbau", ["Ausgewogen", "Schlank", "Kräftig"]],
            ["face", "Gesicht", facePresets(n)],
            ["style", style, cuts],
            ["beard", "Bart", beards],
        ]) {
            if (key === "beard" && !canGrowBeard(n))
                continue;
            const picker = el("select");
            picker.id = "wardBody-" + key;
            labels.forEach((value, i) => picker.add(new Option(value, String(i))));
            const genders = ["Masculine", "Feminine"];
            picker.selectedIndex =
                key === "gender" ? genders.indexOf(appearance.gender ?? "Masculine") : (appearance[key] ?? 0);
            picker.onchange = () => edit((actor) => {
                if (key === "gender")
                    assignGender(actor, genders[picker.selectedIndex]);
                else if (key === "beard")
                    assignBeard(actor, picker.selectedIndex);
                else
                    actor.appearance[key] = picker.selectedIndex;
            });
            grid.append(browse(name, picker));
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
        const switched = tab !== next;
        const y = preserve ? options.scrollTop : 0;
        if ((next === "face") !== (tab === "face")) {
            const target = next === "face" ? "head" : "full";
            viewer?.focus(target);
            markFrame(target);
            if (next === "face") {
                bareBeforeFace = bare;
                bare = true;
            }
            else
                bare = bareBeforeFace;
            updateView();
        }
        tab = next;
        viewer?.sizing(tab === "body");
        for (const key of keys(tabs))
            pressed(action("wardTab-" + key), key === tab);
        options.replaceChildren();
        ({ looks: lookChoices, species: speciesChoices, clothing: clothes, colors: dyes, body, face })[tab](selected());
        options.scrollTop = y;
        if (switched)
            revealPanel(options);
    }
    function render(reveal = false, refreshRoster = true) {
        version++;
        checking = false;
        original = false;
        if (refreshRoster)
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
            resetFrame();
        }
        id = next;
        render(true);
    }
    function markFrame(frame) {
        for (const item of dialog.querySelectorAll("[data-frame]"))
            pressed(item, item.dataset.frame === frame);
    }
    function resetFrame() {
        viewer?.reset();
        if (tab === "face")
            viewer?.focus("head");
        markFrame(tab === "face" ? "head" : "full");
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
    action("wardCamera").onclick = resetFrame;
    pose.onchange = () => viewer?.pose(pose.value);
    reduced.onchange = () => {
        if (reduced.matches && pose.value === "idle") {
            pose.value = "still";
            viewer?.pose("still");
        }
    };
    action("wardBare").onclick = () => {
        bare = !bare;
        updateView();
    };
    action("wardStudio").onclick = () => {
        neutral = !neutral;
        updateView();
    };
    action("wardLibrary").onclick = () => {
        const cast = get("wardCast");
        cast.hidden = !cast.hidden;
        action("wardLibrary").setAttribute("aria-expanded", String(!cast.hidden));
        if (!cast.hidden)
            get("wardActor-" + id)?.scrollIntoView({ block: "nearest" });
    };
    action("wardChanged").onclick = () => {
        changedOnly = !changedOnly;
        pressed(action("wardChanged"), changedOnly);
        rosterList(true);
    };
    roster.onkeydown = (event) => {
        if (event.key !== "ArrowDown" && event.key !== "ArrowUp")
            return;
        const items = [...roster.querySelectorAll("button")];
        const i = items.findIndex((node) => event.target === node);
        if (i < 0)
            return;
        event.preventDefault();
        items[i + (event.key === "ArrowDown" ? 1 : -1)]?.click();
        get("wardActor-" + id)?.scrollIntoView({ block: "nearest" });
    };
    get("wardTabs").onkeydown = (event) => {
        if (event.key !== "ArrowRight" && event.key !== "ArrowLeft")
            return;
        const pages = keys(tabs);
        const i = pages.findIndex((key) => action("wardTab-" + key) === event.target);
        if (i < 0)
            return;
        event.preventDefault();
        showTab(pages[(i + (event.key === "ArrowRight" ? 1 : -1) + pages.length) % pages.length]);
        itemFocus("wardTab-" + tab);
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
        // The native close event is queued. A new dialog may already own the
        // canvas when an old event arrives after a rapid close and reopen.
        if (dialog.open)
            return;
        version++;
        viewer?.dispose();
        viewer = null;
        portraits.clear();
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
        viewer?.dispose();
        viewer = null;
        portraits.clear();
        baseline = encode(source);
        room = new DressingRoom(source);
        id = start;
        tab = startTab;
        group = "contour";
        changedOnly = false;
        pressed(action("wardChanged"), changedOnly);
        bare = startTab === "face";
        bareBeforeFace = false;
        neutral = false;
        get("wardHomeland").open = false;
        search.value = "";
        copied = undefined;
        options.scrollTop = 0;
        roster.scrollTop = 0;
        dialog.showModal();
        pose.value = reduced.matches ? "still" : "idle";
        pose.disabled = true;
        viewer = new Preview(canvas, (text, animatable) => {
            get("figureStatus").textContent = text;
            get("figureStatus").hidden = !text;
            pose.disabled = !animatable;
            if (canvas.dataset.preview === "fallback" || (canvas.dataset.preview === "ready" && !animatable))
                pose.value = "still";
        });
        viewer.pose(pose.value);
        resetFrame();
        render(true);
    };
}
