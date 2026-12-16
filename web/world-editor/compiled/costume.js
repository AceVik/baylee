// Stable wire keys in protocol order. Translations are only used in the editor.
import { ages, allNpcs, people } from "./world.js";
export const species = {
    Orc: "Ork",
    Goblin: "Goblin",
    Troll: "Troll",
    Ogre: "Oger",
    Angel: "Engel",
    Demon: "Dämon",
    Raven: "Rabe",
    Owl: "Eule",
    Hawk: "Falke",
    Lizard: "Echse",
    Drake: "Drache",
    Wolf: "Wolf",
    Fox: "Fuchs",
    Minotaur: "Minotaurus",
    Stag: "Hirsch",
    Hare: "Hase",
    Boar: "Keiler",
    Satyr: "Satyr",
    Dryad: "Dryade",
};
export const ancestry = { ...people, ...species };
const scenes = {
    Human: ["a", 0, 0], Elf: ["a", 1, 1], Dwarf: ["a", 2, 2], Catfolk: ["a", 3, 3],
    Riverfolk: ["b", 0, 4], Vampire: ["b", 1, 5], Foxfolk: ["b", 2, 6], Stoneborn: ["b", 3, 7],
    Orc: ["c", 0, 6], Goblin: ["c", 1, 4], Troll: ["c", 2, 4],
    Ogre: ["c", 3, 2], Demon: ["c", 4, 5], Raven: ["c", 5, 7],
    Owl: ["c", 6, 4], Hawk: ["c", 7, 3], Lizard: ["c", 8, 1],
    Drake: ["d", 0, 2], Wolf: ["d", 1, 4], Fox: ["d", 2, 6],
    Hare: ["d", 3, 0], Stag: ["d", 4, 6], Boar: ["d", 5, 3],
    Minotaur: ["d", 6, 3], Satyr: ["d", 7, 1], Dryad: ["d", 8, 7],
    Angel: ["e", 0, 0],
};
// Local writing prompts only. They are never assigned to the NPC or sent to the server.
export const places = {
    Human: ["Sonnenhain", "Die Fährleute erkennen ihre Fahrgäste am Schritt auf den Planken. Seit Wochen fährt einer von ihnen abends mit einem leeren Boot hinaus und kassiert den vollen Fahrpreis."],
    Elf: ["Silberfälle", "Unter dem Rauschen der Fälle hört man noch die Lieder der ersten Brückenbauer. Eine junge Sängerin kennt die fehlende Strophe."],
    Dwarf: ["Glutgrat", "Jeder Lehrling schmiedet einen Schlüssel, ehe er den Berg verlässt. Erst bei der Rückkehr erfährt er, welche Tür sich damit öffnen lässt."],
    Catfolk: ["Weiße Säulen", "Die Schatten der Säulen weisen bei Tagesanbruch zur nächsten Quelle. Heute hat jemand einen der Steine versetzt."],
    Riverfolk: ["Leuchtriff", "Nach jedem Sturm sammeln die Taucher leuchtende Muscheln für die Palastfenster. Eine davon flüstert den Namen eines verschollenen Kindes."],
    Vampire: ["Dämmerdom", "Wer eine Schuld begleicht, darf im Dom eine rote Kerze löschen. Auf der Empore brennt seit drei Jahrhunderten dieselbe Flamme."],
    Foxfolk: ["Rotahornpass", "An jeder Kehre hüten die Kitsune ein Licht für verirrte Wanderer. Wenn Nebel aufzieht, wandert das letzte Licht den Berg hinab."],
    Stoneborn: ["Amethystkamm", "Bei Frost singen die Kristalle im Fels. Seit der letzten Schneeschmelze fehlt dem Chor eine Stimme."],
    Orc: ["Rotwindfeste", "Jedes Banner am Tor steht für ein gegebenes Wort. Wer das älteste lösen will, muss erst den letzten Zeugen finden."],
    Goblin: ["Funkensteg", "Die Goblins der Grotte vermieten ihre Stege bei Nacht an den Meistbietenden. Ein Fremder bezahlt seit Jahren für einen Steg, der im Nichts endet."],
    Troll: ["Steinbogen", "Die Brückenhüter zählen im Frühling jeden Stein, den der Fluss fortträgt. Dieses Jahr haben sie einen zu viel."],
    Ogre: ["Rauchklippen", "Über den Feuerstellen der Höhlen hängen Töpfe für unerwartete Gäste. Seit gestern kocht im verlassenen oberen Dorf wieder eine Suppe."],
    Angel: ["Morgenpforte", "Auf der Treppe über den Wolken legen Boten ihre Flügel ab, bevor sie unter Sterbliche treten. Ein Paar wartet schon lange auf seine Besitzerin."],
    Demon: ["Schwarzglut", "Die Schmiede am Lavastrom gießen gebrochene Versprechen in schwarzes Glas. Manchmal hört man die Stimmen der Schuldner darin."],
    Raven: ["Sturmglocke", "Wenn die Glocke der Ruine schlägt, bringen die Raben Nachrichten aus dem Moor. Seit dem letzten Blitzschlag fehlt der Glocke der Klöppel."],
    Owl: ["Mondforst", "Unter den verschneiten Kiefern bewahren die Eulen die Träume der Winterschläfer. Ein Traum hat sich davongemacht."],
    Hawk: ["Sonnengipfel", "Die Falken kennen jeden Aufwind über dem Wolkenmeer. Seit Tagen kreisen sie über einer Stelle, an der der Wind plötzlich abwärts zieht."],
    Lizard: ["Fluttempel", "Bei Niedrigwasser führen die Stufen ins Innere des Tempels. Die Echsen lesen in den feuchten Fußspuren, wer vor ihnen dort war."],
    Drake: ["Aschenkrone", "Im Krater schlüpfen die Jungen, wenn die ersten Kristalle glühen. Die älteste Hüterin wärmt immer noch ein Ei aus ihrer eigenen Brutzeit."],
    Wolf: ["Blaufichten", "Vor Einbruch der Nacht ruft das Rudel seine Streuner heim. Gestern antwortete eine vertraute Stimme von jenseits des Gletschers."],
    Fox: ["Wurzelstube", "Im hohlen Stamm tauschen Reisende Geschichten gegen ein trockenes Lager. Wer dieselbe Geschichte zweimal erzählt, muss sie zu Ende bringen."],
    Hare: ["Kleeweiden", "An den Feldwegen markieren Gänseblümchen die Eingänge zu den Bauen. Eine frische Spur führt mitten durch die alte Steinmauer."],
    Stag: ["Bernsteinsee", "Wenn das erste Birkenblatt fällt, treffen sich die Hirsche am See. Im Wasser spiegelt sich ein Geweih mehr, als am Ufer steht."],
    Boar: ["Dornbruch", "Im Schlamm unter den Dornen wühlen die Keiler nach süßen Wurzeln. Heute kam ein versiegelter Krug voller Eicheln aus Silber zum Vorschein."],
    Minotaur: ["Mittagslabyrinth", "Bei Sonnenhöchststand verraten die Schatten der Mauern den kürzesten Weg hinaus. Ein alter Führer kennt einen längeren Weg, den er nur Freunden zeigt."],
    Satyr: ["Rebenbucht", "Zur Weinlese spielen die Satyrn von den Terrassen aus den Booten zum Tanz. Dieses Jahr antwortet eine Flöte vom Meeresgrund."],
    Dryad: ["Blauregenhof", "Die Dryaden binden Erinnerungen in die Blütentrauben über dem Wasser. Wer eine Blüte pflückt, trägt für einen Tag ein fremdes Leben mit sich."],
};
export function homeland(ancestry) {
    const [sheet, tile, light] = scenes[ancestry];
    const anchors = sheet === "e" ? ["center"] : sheet === "a" || sheet === "b"
        ? ["start", "end"] : ["start", "center", "end"];
    return {
        sheet, light, column: anchors[tile % anchors.length], row: anchors[Math.floor(tile / anchors.length)],
    };
}
// Keep the six browser swatches aligned with avatar/palette.rs and
// avatar/lineage.rs. Paint mixes in linear light before display conversion.
const pigments = {
    Orc: [102, 139, 94],
    Goblin: [141, 171, 75],
    Troll: [70, 145, 159],
    Ogre: [186, 128, 99],
    Demon: [169, 54, 59],
    Raven: [46, 52, 81],
    Owl: [164, 120, 87],
    Hawk: [159, 78, 42],
    Lizard: [62, 163, 135],
    Drake: [105, 88, 161],
    Wolf: [133, 147, 161],
    Fox: [216, 99, 32],
    Minotaur: [131, 76, 49],
    Stag: [191, 131, 73],
    Hare: [175, 140, 113],
    Boar: [104, 73, 65],
    Dryad: [131, 153, 85],
};
export const bodyColors = {
    skin: ["#e6a06f", "#ffcfa5", "#ce8557", "#a96140", "#7e432f", "#562f2a"],
    fur: ["#da7d35", "#f0dab7", "#8392a1", "#905c3f", "#56424b", "#313441"],
    fox: ["#ce5320", "#f5d8b0", "#a35330", "#754139", "#5b5965", "#312d39"],
    river: ["#5faca5", "#a9d3c2", "#69a1be", "#6b7ead", "#448182", "#3a556f"],
    vampire: ["#d6bcb7", "#e9d7d1", "#b69895", "#957070", "#6b4e53", "#473640"],
    stone: ["#8b8a96", "#c1ae92", "#99735b", "#767e82", "#675b6e", "#4b4b53"],
    hair: ["#5f2c24", "#261f2d", "#b84321", "#e8ad4e", "#dae1ee", "#5e468b"],
    eyes: ["#25ad9a", "#4d9dd4", "#8563c8", "#e59937", "#7d4c34", "#87ae4d"],
    cloak: ["#237377", "#a12934", "#593d7f", "#31588c", "#4c6e43", "#b85a25"],
};
export function skinPalette(lineage) {
    if (lineage === "Catfolk")
        return bodyColors.fur;
    if (lineage === "Foxfolk")
        return bodyColors.fox;
    if (lineage === "Riverfolk")
        return bodyColors.river;
    if (lineage === "Vampire")
        return bodyColors.vampire;
    if (lineage === "Stoneborn")
        return bodyColors.stone;
    if (!Object.hasOwn(pigments, lineage))
        return bodyColors.skin;
    const linear = (byte) => {
        const s = byte / 255;
        return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
    };
    const display = (v) => {
        const s = v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055;
        return Math.round(Math.min(1, s) * 255)
            .toString(16)
            .padStart(2, "0");
    };
    const base = pigments[lineage].map(linear);
    const tone = (scale, other, mix, gain = 1) => "#" +
        base.map((v, i) => display((v * scale * (1 - mix) + linear(other[i]) * mix) * gain)).join("");
    return [
        "#" + base.map(display).join(""),
        tone(1, [241, 233, 206], 0.45),
        tone(1.34, [238, 148, 57], 0.09),
        tone(1, [124, 68, 51], 0.26, 0.82),
        tone(1, [51, 72, 117], 0.41, 0.65),
        tone(0.27, [25, 22, 32], 0.24),
    ];
}
export const parts = {
    coat: {
        Auto: "Automatisch",
        Linen: "Leinenweste",
        Pilgrim: "Pilgerkutte",
        Oracle: "Sonnenornat",
        Astral: "Sternenrobe",
        Ranger: "Waldläuferrock",
        Brigand: "Nietenwams",
        Falconer: "Falknerweste",
        Hide: "Fellweste",
        Mail: "Kettenhemd",
        Scale: "Schuppenpanzer",
        Sentinel: "Wachpanzer",
        Cathedral: "Prunkharnisch",
    },
    head: {
        Auto: "Automatisch",
        Bare: "Unbedeckt",
        Cowl: "Gugel",
        Turban: "Turban",
        Circlet: "Stirnreif",
        RangerCap: "Jägerkappe",
        Sallet: "Schaller",
        GreatHelm: "Topfhelm",
    },
    shoulders: {
        Auto: "Automatisch",
        Bare: "Frei",
        Scarf: "Schal",
        Fur: "Fellkragen",
        Leather: "Leder",
        Lamellar: "Lamellen",
        Spaulders: "Schulterplatten",
        Sunburst: "Sonnenkranz",
    },
    arms: {
        Auto: "Automatisch",
        Wraps: "Bandagen",
        Leather: "Lederstulpen",
        Studded: "Nietenstulpen",
        Gauntlets: "Panzerhandschuhe",
        Gilded: "Goldmanschetten",
    },
    legs: {
        Auto: "Automatisch",
        Breeches: "Kniehose",
        Chaps: "Lederbesatz",
        Quilted: "Stepphose",
        Greaves: "Beinschienen",
        Tassets: "Beintaschen",
    },
    feet: {
        Auto: "Automatisch",
        Sandals: "Sandalen",
        Turnshoes: "Wendeschuhe",
        Highboots: "Schaftstiefel",
        Sabatons: "Eisenschuhe",
    },
    back: { Auto: "Automatisch", Bare: "Frei", Cape: "Umhang", Pelt: "Tierfell", Pennant: "Wimpel" },
    dye: {
        Auto: "Automatisch",
        Pearl: "Perlmutt",
        Amber: "Bernstein",
        Oxblood: "Burgunder",
        Rose: "Rose",
        Heather: "Heide",
        Indigo: "Indigo",
        Azure: "Azur",
        Lagoon: "Lagune",
        Moss: "Moos",
        Umber: "Umbra",
        Graphite: "Graphit",
    },
    trim: {
        Auto: "Automatisch",
        Brass: "Messing",
        Silver: "Silber",
        Copper: "Kupfer",
        Obsidian: "Obsidian",
        Jade: "Jade",
    },
};
export const slots = {
    coat: "Gewand",
    head: "Kopf",
    shoulders: "Schultern",
    arms: "Arme",
    legs: "Beine",
    feet: "Füße",
    back: "Rücken",
    dye: "Stoff",
    trim: "Besatz",
};
export const colors = {
    dye: {
        Auto: "#498786",
        Pearl: "#e8ddc1",
        Amber: "#dd8930",
        Oxblood: "#8b2033",
        Rose: "#cc5370",
        Heather: "#915794",
        Indigo: "#42478c",
        Azure: "#227fbc",
        Lagoon: "#208788",
        Moss: "#59834c",
        Umber: "#83513b",
        Graphite: "#373d49",
    },
    trim: {
        Auto: "#d29d55",
        Brass: "#d6a64c",
        Silver: "#cad6db",
        Copper: "#c87348",
        Obsidian: "#3a384d",
        Jade: "#48b296",
    },
};
export const presets = {
    Sonnenwache: {
        coat: "Cathedral",
        head: "Circlet",
        shoulders: "Sunburst",
        arms: "Gilded",
        legs: "Tassets",
        feet: "Sabatons",
        back: "Pennant",
        dye: "Oxblood",
        trim: "Brass",
    },
    Moospfad: {
        coat: "Ranger",
        head: "RangerCap",
        shoulders: "Leather",
        arms: "Studded",
        legs: "Chaps",
        feet: "Highboots",
        back: "Cape",
        dye: "Moss",
        trim: "Copper",
    },
    Sternenkreis: {
        coat: "Astral",
        head: "Cowl",
        shoulders: "Scarf",
        arms: "Gilded",
        legs: "Quilted",
        feet: "Turnshoes",
        back: "Cape",
        dye: "Indigo",
        trim: "Silver",
    },
    Salzkarawane: {
        coat: "Linen",
        head: "Turban",
        shoulders: "Scarf",
        arms: "Wraps",
        legs: "Breeches",
        feet: "Sandals",
        back: "Bare",
        dye: "Lagoon",
        trim: "Brass",
    },
    Winterfell: {
        coat: "Hide",
        head: "Bare",
        shoulders: "Fur",
        arms: "Leather",
        legs: "Chaps",
        feet: "Highboots",
        back: "Pelt",
        dye: "Umber",
        trim: "Silver",
    },
    Abendchor: {
        coat: "Oracle",
        head: "Circlet",
        shoulders: "Sunburst",
        arms: "Gilded",
        legs: "Breeches",
        feet: "Sandals",
        back: "Cape",
        dye: "Pearl",
        trim: "Jade",
    },
    Hochburg: {
        coat: "Sentinel",
        head: "GreatHelm",
        shoulders: "Spaulders",
        arms: "Gauntlets",
        legs: "Greaves",
        feet: "Sabatons",
        back: "Pennant",
        dye: "Azure",
        trim: "Silver",
    },
    Falkenflug: {
        coat: "Falconer",
        head: "RangerCap",
        shoulders: "Fur",
        arms: "Studded",
        legs: "Quilted",
        feet: "Highboots",
        back: "Bare",
        dye: "Amber",
        trim: "Obsidian",
    },
    Wegschrein: {
        coat: "Pilgrim",
        head: "Cowl",
        shoulders: "Bare",
        arms: "Wraps",
        legs: "Breeches",
        feet: "Sandals",
        back: "Bare",
        dye: "Heather",
        trim: "Brass",
    },
    Dornengilde: {
        coat: "Brigand",
        head: "Bare",
        shoulders: "Leather",
        arms: "Studded",
        legs: "Chaps",
        feet: "Highboots",
        back: "Cape",
        dye: "Rose",
        trim: "Obsidian",
    },
    Nachtflut: {
        coat: "Scale",
        head: "Sallet",
        shoulders: "Lamellar",
        arms: "Gauntlets",
        legs: "Greaves",
        feet: "Sabatons",
        back: "Pelt",
        dye: "Graphite",
        trim: "Jade",
    },
    Kupferbund: {
        coat: "Mail",
        head: "Sallet",
        shoulders: "Spaulders",
        arms: "Leather",
        legs: "Tassets",
        feet: "Highboots",
        back: "Pennant",
        dye: "Oxblood",
        trim: "Copper",
    },
};
export function origin(n) {
    const lineage = n.costume?.species;
    return lineage && lineage !== "Base" ? lineage : n.appearance.people;
}
export const faces = [
    "Ausgewogen", "Kantig", "Sanft", "Gezeichnet", "Oval", "Herzförmig", "Markant", "Sommersprossen",
];
export const beards = [
    "Automatisch", "Glatt rasiert", "Dreitagebart", "Schnurrbart",
    "Kinnbart", "Kurzbart", "Vollbart", "Geflochtener Bart",
];
const cuts = {
    Masculine: [
        "Seitenscheitel", "Pagenschnitt", "Samurai-Knoten", "Kriegerzöpfe", "Bürstenschnitt",
        "Irokesenschnitt", "Lockenkopf", "Pferdeschwanz", "Wellen", "Geflochtener Kamm",
    ],
    Feminine: [
        "Seitenschwung", "Bob", "Hochsteckfrisur", "Doppelzopf", "Pixie",
        "Undercut", "Lockenkranz", "Hoher Pferdeschwanz", "Lange Wellen", "Flechtkrone",
    ],
};
export function hairstyle(n) {
    switch (origin(n)) {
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
            return ["Frisur", cuts[n.appearance.gender ?? "Masculine"], "Haare"];
    }
}
export function canGrowBeard(n) {
    return n.appearance.gender !== "Feminine" &&
        ["Human", "Dwarf", "Elf", "Riverfolk", "Stoneborn", "Vampire"].includes(origin(n));
}
// The same head rig supplies both the extended hair and face catalogues.
export function facePresets(n) {
    return hairstyle(n)[1].length === 4 ? faces.slice(0, 4) : faces;
}
// Keep indices aligned with the twelve offsets carried by Appearance.sculpt.
export const faceGroups = {
    contour: {
        title: "Kontur",
        sliders: [
            [0, "Gesichtsbreite", "Schmal", "Breit"],
            [1, "Kieferbreite", "Schmal", "Breit"],
            [2, "Kinnlänge", "Kurz", "Lang"],
            [3, "Wangenknochen", "Weich", "Markant"],
        ],
    },
    eyes: {
        title: "Augen",
        sliders: [
            [4, "Augengröße", "Klein", "Groß"],
            [5, "Augenabstand", "Eng", "Weit"],
            [6, "Augenwinkel", "Fallend", "Steigend"],
            [7, "Brauenhöhe", "Tief", "Hoch"],
        ],
    },
    profile: {
        title: "Nase & Mund",
        sliders: [
            [8, "Nasenbreite", "Schmal", "Breit"],
            [9, "Nasenlänge", "Kurz", "Lang"],
            [10, "Mundbreite", "Schmal", "Breit"],
            [11, "Lippenfülle", "Schmal", "Voll"],
        ],
    },
};
export function canSculpt(n) {
    const lineage = origin(n);
    return Object.hasOwn(people, lineage) || ["Angel", "Demon", "Satyr", "Dryad"].includes(lineage);
}
export function assignAge(n, years) {
    if (!Number.isInteger(years) || years < ages.min || years > ages.max)
        throw new RangeError("Das Alter muss zwischen 18 und 80 ganzen Jahren liegen.");
    if (years === ages.default)
        delete n.appearance.age;
    else
        n.appearance.age = years;
}
export function sculptFace(n, axis, offset) {
    if (!canSculpt(n))
        return;
    if (!Number.isInteger(offset) || Math.abs(offset) > 50)
        throw new RangeError("Gesichtsregler erwarten ganze Zahlen von −50 bis +50.");
    const values = n.appearance.sculpt
        ? [...n.appearance.sculpt]
        : [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    values[axis] = offset;
    if (values.some(Boolean))
        n.appearance.sculpt = values;
    else
        delete n.appearance.sculpt;
}
export function assignGender(n, gender) {
    n.appearance.gender = gender;
    if (!canGrowBeard(n))
        delete n.appearance.beard;
}
export function assignBeard(n, index) {
    if (index && canGrowBeard(n))
        n.appearance.beard = index;
    else
        delete n.appearance.beard;
}
export function assignOrigin(n, key) {
    if (Object.hasOwn(people, key)) {
        n.appearance.people = key;
        if (n.costume)
            delete n.costume.species;
    }
    else {
        n.appearance.people = "Human";
        (n.costume ??= {}).species = key;
    }
    if (n.costume && !Object.keys(n.costume).length)
        delete n.costume;
    if (!canGrowBeard(n))
        delete n.appearance.beard;
    if (n.appearance.style >= hairstyle(n)[1].length)
        n.appearance.style = 0;
    if ((n.appearance.face ?? 0) >= facePresets(n).length)
        delete n.appearance.face;
}
export function outfit(n) {
    const copy = { ...n.costume };
    delete copy.species;
    return copy;
}
export function dress(n, clothing) {
    const selected = n.costume?.species;
    const next = { ...clothing };
    if (selected && selected !== "Base")
        next.species = selected;
    for (const slot of Object.keys(parts))
        if (next[slot] === "Auto" || next[slot] === undefined)
            delete next[slot];
    if (Object.keys(next).length)
        n.costume = next;
    else
        delete n.costume;
}
export function matches(n, clothing) {
    return Object.keys(parts).every((k) => (n.costume?.[k] ?? "Auto") === (clothing[k] ?? "Auto"));
}
function snapshot(n) {
    return structuredClone({ id: n.id, appearance: n.appearance, costume: n.costume });
}
function restore(n, state) {
    n.appearance = structuredClone(state.appearance);
    if (state.costume)
        n.costume = structuredClone(state.costume);
    else
        delete n.costume;
}
function identity(n) {
    const a = n.appearance;
    return JSON.stringify([
        origin(n),
        a.skin,
        a.eyes,
        a.hair,
        a.cloak,
        a.style,
        a.gender ?? "Masculine",
        a.face ?? 0,
        a.age ?? ages.default,
        a.sculpt?.some(Boolean) ? a.sculpt : null,
        a.beard ?? 0,
        a.physique ?? 0,
        a.height ?? 0,
        a.fullness ?? 0,
        ...Object.keys(parts).map((k) => n.costume?.[k] ?? "Auto"),
    ]);
}
export class DressingRoom {
    world;
    actors;
    originals;
    changed = new Set();
    past = [];
    future = [];
    constructor(source) {
        this.world = structuredClone(source);
        this.actors = new Map(allNpcs(this.world).map((n) => [n.id, n]));
        this.originals = new Map(allNpcs(source).map((n) => [n.id, structuredClone(n)]));
    }
    mark(n) {
        if (identity(n) === identity(this.originals.get(n.id))) {
            this.changed.delete(n.id);
            restore(n, this.originals.get(n.id));
        }
        else
            this.changed.add(n.id);
    }
    edit(id, fn) {
        const n = this.actors.get(id);
        const before = snapshot(n), start = identity(n);
        fn(n);
        if (start === identity(n)) {
            restore(n, before);
            return;
        }
        this.past.push(before);
        if (this.past.length > 100)
            this.past.shift();
        this.future = [];
        this.mark(n);
    }
    reset(id) {
        this.edit(id, (n) => restore(n, this.originals.get(id)));
    }
    travel(redo = false) {
        const [from, to] = redo ? [this.future, this.past] : [this.past, this.future];
        const state = from.pop();
        if (!state)
            return;
        const npc = this.actors.get(state.id);
        to.push(snapshot(npc));
        restore(npc, state);
        this.mark(npc);
        return npc.id;
    }
}
