import { button, el, revealPanel } from "./fields.js";
import { allNpcs, available, catalogue, encode, grade, items, templates, zones } from "./world.js";
function icon(item) {
    const image = el("img");
    image.src = "/" + item.toLowerCase() + ".png";
    image.alt = "";
    image.style.borderColor = grade[catalogue[item][2]];
    return image;
}
// Keep a working stock list per merchant. Disabled entries remember their price
// and position until the dialog closes. Only changed sources are written.
function sources(world) {
    return available(world).flatMap((zone) => {
        const region = world[zone];
        return region.npcs.map((npc, index) => {
            const gear = region.loot?.find((row) => row.id === npc.id)?.gear;
            const stock = npc.offers.map((offer) => ({ ...offer, enabled: true }));
            return { zone, npc, index, stock, gear, original: gear };
        });
    });
}
function offers(source) {
    return source.stock.filter((s) => s.enabled).map(({ item, price }) => ({ item, price }));
}
function edited(source) {
    if (source.npc.role !== "Merchant")
        return source.gear !== source.original;
    const proposed = offers(source);
    return proposed.length !== source.npc.offers.length || proposed.some(({ item, price }, i) => {
        const old = source.npc.offers[i];
        return old.item !== item || old.price !== price;
    });
}
function applySource(world, source) {
    const { zone, npc, index, gear } = source;
    const region = world[zone];
    if (npc.role === "Merchant") {
        region.npcs[index].offers = offers(source);
        return;
    }
    const row = region.loot?.find((loot) => loot.id === npc.id);
    if (row)
        row.gear = gear;
    else
        (region.loot ??= []).push({ id: npc.id, gear, gold: 6, card: false, respawn_secs: 30 });
}
function name(npc) {
    return npc.name.de || npc.name.en || "#" + npc.id;
}
export function armory(current, validate, accept) {
    const dialog = document.querySelector("#armory");
    const list = dialog.querySelector("nav");
    const search = dialog.querySelector("#armoryFind");
    const summary = dialog.querySelector(".armory-summary");
    const shops = dialog.querySelector("#shops");
    const drops = dialog.querySelector("#drops");
    const output = dialog.querySelector("output");
    const apply = dialog.querySelector("#armoryApply");
    let version = 0;
    let item = "Band";
    let original;
    let rows;
    let changed;
    function report(message, error = false) {
        output.textContent = message;
        output.classList.toggle("bad", error);
    }
    function update() {
        version++;
        changed = rows.filter(edited);
        const invalid = changed.find((s) => s.npc.role === "Merchant" && !offers(s).length);
        const badPrice = changed.flatMap(offers).find(({ price }) => !Number.isInteger(price) || price < 1 || price > 65535);
        const replaced = changed.filter((s) => s.original && s.gear).length;
        apply.disabled = !changed.length || !!invalid || !!badPrice;
        if (invalid)
            report(name(invalid.npc) + " braucht mindestens eine Ware.", true);
        else if (badPrice)
            report(items[badPrice.item] + " braucht einen Preis von 1 bis 65535 Gold.", true);
        else if (changed.length)
            report((changed.length === 1 ? "1 Quelle geändert" : changed.length + " Quellen geändert") +
                (replaced ? " · " + replaced + (replaced === 1 ? " Beutestück" : " Beutestücke") + " ersetzt" : ""));
        else
            report("Alle Änderungen werden zusammen übernommen.");
    }
    function shop(source) {
        const row = el("div", "armory-source");
        const { stock, npc } = source;
        const offer = stock.find((s) => s.item === item);
        const toggle = el("input");
        toggle.type = "checkbox";
        toggle.checked = !!offer?.enabled;
        toggle.onchange = () => {
            if (offer)
                offer.enabled = toggle.checked;
            else
                stock.push({ item, price: Math.max(5, catalogue[item][3] * 2), enabled: true });
            render(toggle.id);
        };
        toggle.id = "stock-" + npc.id;
        toggle.setAttribute("aria-label", name(npc) + " verkauft " + items[item]);
        const label = el("label", "", name(npc));
        label.htmlFor = toggle.id;
        const count = offers(source).length;
        label.append(el("span", "", "#" + npc.id + " · " + (count === 1 ? "1 Ware" : count + " Waren")));
        const price = el("input");
        price.type = "number";
        price.min = "1";
        price.max = "65535";
        price.required = true;
        price.setAttribute("aria-label", "Gold · " + name(npc));
        price.disabled = !toggle.checked;
        if (offer?.enabled) {
            price.value = Number.isFinite(offer.price) ? String(offer.price) : "";
            price.oninput = () => {
                offer.price = price.valueAsNumber;
                update();
            };
        }
        row.append(toggle, label, price);
        return row;
    }
    function drop(source) {
        const { npc, gear, original: before } = source;
        const row = el("label", "armory-source");
        const toggle = el("input");
        toggle.type = "checkbox";
        toggle.id = "drop-" + npc.id;
        toggle.checked = gear === item;
        toggle.setAttribute("aria-label", name(npc) + " hinterlässt " + items[item]);
        toggle.onchange = () => {
            source.gear = toggle.checked ? item : before === item ? null : before;
            render(toggle.id);
        };
        const info = el("div", "", name(npc));
        const status = gear !== before && before
            ? (gear ? items[gear] + " ersetzt " : "Entfernt · ") + items[before]
            : gear ? items[gear] : "Keine Ausrüstung";
        info.append(el("span", gear !== before ? "modified" : "", "#" + npc.id + " · " + status));
        row.append(toggle, info);
        if (gear)
            row.append(icon(gear));
        if (gear && gear !== item)
            row.title = items[item] + " ersetzt " + items[gear];
        return row;
    }
    function render(focus) {
        const scroll = list.scrollTop;
        list.replaceChildren();
        const filter = search.value.toLowerCase().trim();
        for (const key of templates) {
            const [title, type, rarity] = catalogue[key];
            if (![title, type, rarity].some((text) => text.toLowerCase().includes(filter)))
                continue;
            const count = rows.filter((s) => s.gear === key || s.stock.some((o) => o.item === key && o.enabled)).length;
            const select = button("", () => {
                if (item === key)
                    return;
                item = key;
                render(select.id);
                revealPanel(summary);
            }, key === item ? "active" : "");
            select.id = "item-" + key;
            select.setAttribute("aria-pressed", String(key === item));
            const caption = el("div", "", items[key]);
            caption.style.color = grade[rarity];
            const random = type === "Schatz" || (type !== "Karte" && rarity !== "Normal");
            const sources = count === 0 && random ? "Zufallsbeute"
                : count === 1 ? "1 Quelle" : count + " Quellen";
            caption.append(el("span", "", type + " · " + sources));
            select.append(icon(key), caption);
            list.append(select);
        }
        if (!list.childElementCount)
            list.append(el("p", "", "Keine Treffer"));
        list.scrollTop = scroll;
        const info = el("div");
        const [title, type, rarity, value, life, gold] = catalogue[item];
        const stats = [type, rarity];
        if (life)
            stats.push("+" + life + " Startleben");
        if (gold)
            stats.push("+" + gold + " Gold pro Sieg");
        if (value)
            stats.push("Wert " + value + " Gold");
        const heading = el("h2", "", title);
        heading.style.color = grade[rarity];
        info.append(el("small", "", stats.join(" · ")), heading);
        const wearers = allNpcs(original).filter((n) => n.equipped?.includes(item)).map(name);
        const note = type === "Karte" ? "Der Kauf fügt der Sammlung ein Exemplar hinzu."
            : type === "Schatz" ? "Bis zu 99 Stück pro Stapel. Bei Händlern verkäuflich."
                : wearers.length ? "Träger · " + wearers.join(", ") : "Von keiner Figur getragen";
        info.append(el("p", "", note));
        summary.replaceChildren(icon(item), info);
        for (const panel of [shops, drops]) {
            const top = panel.scrollTop;
            panel.replaceChildren();
            if (panel === drops && (type === "Karte" || type === "Schatz")) {
                panel.append(el("p", "", type === "Karte"
                    ? "Hier lässt sich nur der Verkauf festlegen. Kartenbeute hängt vom gegnerischen Deck ab."
                    : "Schätze sind zusätzliche Zufallsbeute. Die Chance richtet sich nach der Gegnerstufe."));
                continue;
            }
            const role = panel === shops ? "Merchant" : "Enemy";
            for (const zone of available(original)) {
                const group = rows.filter((s) => s.zone === zone && s.npc.role === role);
                if (!group.length)
                    continue;
                panel.append(el("small", "", zones[zone]));
                for (const source of group)
                    panel.append(panel === shops ? shop(source) : drop(source));
            }
            if (!panel.childElementCount)
                panel.append(el("p", "", "Keine passenden Figuren."));
            panel.scrollTop = top;
        }
        update();
        if (focus)
            document.getElementById(focus)?.focus({ preventScroll: true });
    }
    search.oninput = () => {
        list.scrollTop = 0;
        render();
    };
    document.getElementById("openArmory").onclick = () => {
        search.value = "";
        original = structuredClone(current());
        rows = sources(original);
        render();
        dialog.showModal();
        list.querySelector(".active")?.scrollIntoView({ block: "nearest" });
    };
    for (const id of ["armoryCancel", "armoryClose"])
        document.getElementById(id).onclick = () => dialog.close();
    apply.onclick = async () => {
        const serial = ++version;
        const candidate = structuredClone(original);
        for (const source of changed)
            applySource(candidate, source);
        apply.disabled = true;
        report("Weltpaket wird geprüft …");
        try {
            await validate(encode(candidate));
            if (version !== serial || !dialog.open)
                return;
            if (encode(original) !== encode(current()))
                throw Error("Entwurf geändert. Bitte neu öffnen.");
            accept(candidate);
            dialog.close();
        }
        catch (e) {
            if (version !== serial || !dialog.open)
                return;
            apply.disabled = false;
            report("Keine Übernahme · " + (e instanceof Error ? e.message : String(e)), true);
        }
    };
}
