// Original, locally drawn catalogue art. These badges identify a lineage or
// fabric in compact lists; the main fitting room uses the actual game mesh.
import { colors, species } from "./costume.js";
const tones = {
    Orc: "#77a056",
    Goblin: "#9bb966",
    Troll: "#56a6a2",
    Ogre: "#d59779",
    Angel: "#f8dab8",
    Demon: "#db5646",
    Raven: "#7387b9",
    Owl: "#e9c79d",
    Hawk: "#db9050",
    Lizard: "#74b68c",
    Drake: "#df6c52",
    Wolf: "#a0b7bc",
    Fox: "#e88842",
    Minotaur: "#bb814e",
    Stag: "#cf9a53",
    Hare: "#ebd1b3",
    Boar: "#b4786e",
    Satyr: "#c06943",
    Dryad: "#8cb866",
};
const crest = {
    Orc: "M-7 -4L-23 -13L-18 2L-10 7Z",
    Goblin: "M-5 -3Q-22 -8 -27 -17Q-23 5 -10 7Z",
    Troll: "M-5 -13L-19 -18L-12 -7L-24 -5L-13 6L-6 7Z",
    Ogre: "M-9 -5Q-26 -13 -20 2Q-17 9 -9 5Z",
    Angel: "M-3 -8Q-21 -12 -24 -20Q-24 -9 -19 -7L-25 -9Q-19 8 -8 3Z",
    Demon: "M-5 -8Q-13 -13 -16 -25Q-24 -11 -12 1L-20 1L-10 10Z",
    Raven: "M0 -12L-11 -19L-9 -13L-19 -14L-14 -7L-22 -6L-12 8Z",
    Owl: "M0 -5L-19 -17L-17 -7Q-26 8 -7 14L0 8Z",
    Hawk: "M0 -6L-18 -14L-16 -6L-23 -7L-17 2L-22 2L-10 10Z",
    Lizard: "M0 -13L-14 -21L-10 -10L-24 -11L-14 3L-23 4L-10 10Z",
    Drake: "M-5 -9L-17 -23L-14 -9L-25 -11L-16 7L-8 12Z",
    Wolf: "M-6 -10L-18 -20L-18 -3L-23 8L-11 5L-14 13L0 19Z",
    Fox: "M-4 -9L-20 -19L-17 -1L-23 4L-4 14Z",
    Minotaur: "M-7 -9Q-23 -5 -21 -20Q-30 2 -11 1L-21 5L-9 10Z",
    Stag: "M-6 -6L-17 -11L-21 -21L-16 -17L-14 -25L-12 -14L-7 -11L-9 -23L-4 -16L-3 -7L-21 -5L-13 3Z",
    Hare: "M-9 -2Q-25 -25 -15 -25Q-7 -25 -2 -5Z",
    Boar: "M-6 -7L-21 -14L-19 -2L-22 5L-16 13L-5 9Z",
    Satyr: "M-3 -9C-24 -32 -28 0 -16 1L-12 -7Q-15 -15 -8 -4Z",
    Dryad: "M-2 -3Q-21 -3 -20 -21L-12 -13L-7 -25Q0 -17 -2 -3L-24 -5L-13 7Z",
};
const ink = "#112025";
const gold = "#f4cf89";
function art(width, height) {
    const canvas = document.createElement("canvas");
    canvas.width = width * 2;
    canvas.height = height * 2;
    canvas.setAttribute("aria-hidden", "true");
    const c = canvas.getContext("2d");
    c.scale(2, 2);
    c.translate(width / 2, height / 2);
    c.lineJoin = "round";
    function path(d, fill, border = "", weight = 1) {
        const outline = new Path2D(d);
        c.fillStyle = fill;
        c.fill(outline);
        if (border) {
            c.strokeStyle = border;
            c.lineWidth = weight;
            c.stroke(outline);
        }
    }
    function oval(x, y, rx, ry, fill) {
        c.fillStyle = fill;
        c.beginPath();
        c.ellipse(x, y, rx, ry, 0, 0, Math.PI * 2);
        c.fill();
    }
    function pair(draw) {
        c.save();
        draw();
        c.scale(-1, 1);
        draw();
        c.restore();
    }
    return { canvas, c, path, oval, pair };
}
const seals = new Map();
function heraldry(key) {
    const existing = seals.get(key);
    if (existing)
        return existing;
    const { canvas, c, path, oval, pair } = art(64, 64);
    const coat = tones[key], bird = ["Raven", "Owl", "Hawk"].includes(key);
    oval(0, 0, 32, 32, "#b79762");
    oval(0, 0, 30, 30, ink);
    oval(0, 0, 27, 27, coat + "30");
    path("M0 -26L25 0L0 26L-25 0Z", ink, "#c39d6375", 1);
    c.translate(0, 2);
    pair(() => {
        path(crest[key], ["Minotaur", "Stag", "Satyr", "Angel"].includes(key) ? gold : coat, ink, 1.3);
        path(crest[key], "#ffffff20");
    });
    path("M-15 -2L-10 -11L0 -14L10 -11L15 -2L10 11L0 19L-10 11Z", coat);
    path("M0 -14L10 -11L15 -2L10 11L0 19Z", "#00000038");
    path("M-9 -10L0 -14L9 -10L0 -7Z", "#ffffff50");
    pair(() => {
        if (key === "Owl" || key === "Goblin") {
            oval(-8, 0, 7, 7, ink);
            oval(-8, 0, 4.1, 4.1, gold);
            oval(-7, 0, 2.4, 2.8, ink);
        }
        else {
            path("M-15 -5L-1 0L-6 5L-12 3Z", ink);
            path("M-11 -1L-4 1L-7 3L-10 2Z", "#ffe499");
        }
        if (["Boar", "Orc", "Troll", "Ogre"].includes(key))
            path("M-8 14L-13 7L-16 3L-14 12L-10 15Z", "#ffe5b6", ink);
        if (key === "Fox" || key === "Wolf" || key === "Hare")
            path("M-13 3L-4 7L0 16L-8 13Z", "#f8dcba");
    });
    if (bird)
        path("M0 0L6 6L0 17L-6 6Z", gold, ink, 1.3);
    else if (key === "Boar") {
        oval(0, 10, 9, 6, "#efab87");
        pair(() => oval(-3, 10, 1.5, 2.5, ink));
    }
    else if (key === "Angel" || key === "Dryad" || key === "Demon") {
        path("M0 -13L4 -9L0 -4L-4 -9Z", gold, ink);
        path("M-4 11L4 11L0 13Z", ink);
    }
    else
        path("M-5 8L5 8L0 13Z", ink);
    seals.set(key, canvas);
    return canvas;
}
export function portrait(key) {
    if (!Object.hasOwn(species, key)) {
        const img = new Image();
        img.alt = "";
        img.src = "/" + key.toLowerCase() + ".png";
        return img;
    }
    const source = heraldry(key);
    const copy = document.createElement("canvas");
    copy.width = source.width;
    copy.height = source.height;
    copy.getContext("2d").drawImage(source, 0, 0);
    copy.setAttribute("aria-hidden", "true");
    return copy;
}
export function swatch(color, automatic = false) {
    const { canvas, c, oval } = art(40, 40);
    const sheen = c.createLinearGradient(-14, -18, 14, 18);
    sheen.addColorStop(0, "#ffffff55");
    sheen.addColorStop(0.42, "#ffffff05");
    sheen.addColorStop(1, "#00000066");
    oval(0, 0, 19, 19, color);
    c.fillStyle = sheen;
    c.fill();
    if (automatic) {
        c.fillStyle = "#ffffff";
        c.font = "bold 17px Georgia";
        c.textAlign = "center";
        c.fillText("A", 0, 6);
    }
    return canvas;
}
// Small front view of a costume, intentionally separate from the figure preview.
export function garment(outfit) {
    const { canvas, c, path, oval, pair } = art(90, 94);
    const fabric = colors.dye[outfit.dye ?? "Auto"], edge = colors.trim[outfit.trim ?? "Auto"];
    const mail = ["Mail", "Cathedral", "Sentinel", "Scale"].includes(outfit.coat ?? "");
    const long = ["Astral", "Oracle", "Pilgrim"].includes(outfit.coat ?? "");
    const leather = ["Hide", "Ranger", "Falconer", "Brigand"].includes(outfit.coat ?? "");
    const core = mail ? "#62707e" : leather ? "#91583b" : fabric;
    const shoulder = outfit.shoulders === "Fur" ? "#c3a389" : mail ? "#929a9c" : core;
    const bottom = long ? 40 : 32;
    path("M-19 -24L-30 38L0 32L30 38L19 -24Z", outfit.back === "Bare" ? "#00000040" : fabric);
    path("M-19 -24L-30 38L0 32L30 38L19 -24Z", "#03090d88");
    pair(() => {
        path("M-14 -28L-25 -22L-34 7L-24 13L-11 -9Z", fabric, ink);
        path("M-33 5L-25 10L-28 22L-36 19Z", "#544433", edge, 1.5);
        path("M-12 -28L-21 -29L-29 -22L-31 -13L-11 -17Z", shoulder, edge, 2);
        if (outfit.shoulders === "Sunburst")
            path("M-18 -28L-20 -37L-23 -29L-32 -32L-27 -25L-37 -24L-30 -18Z", edge);
        if (outfit.shoulders === "Fur")
            path("M-11 -26L-21 -31L-28 -27L-34 -12L-27 -18L-28 -12L-18 -20L-13 -16Z", shoulder);
        if (outfit.shoulders === "Spaulders" || outfit.shoulders === "Lamellar")
            path("M-15 -22L-30 -19L-34 -11L-18 -14Z", "#455368", edge);
    });
    path("M-12 -30L-22 -17L-13 4L-21 " +
        bottom +
        "L0 " +
        (bottom + 4) +
        "L21 " +
        bottom +
        "L13 4L22 -17L12 -30Z", fabric, edge, 1.6);
    path("M-12 -30L-21 -17L-13 2L0 8L13 2L21 -17L12 -30Z", core);
    path("M-12 -31L0 -12L12 -31L4 -37L-4 -37Z", ink, edge, 1.6);
    path("M-16 -26L-10 -31L0 -15L10 -31L16 -26L0 -9Z", fabric, edge);
    pair(() => {
        path("M-20 -16L-7 -7L-9 9L-15 " + (bottom - 1) + "L-21 " + bottom + "L-13 4Z", "#04131a46");
        path("M0 8L-10 15L-7 " + (bottom - 2) + "L0 " + bottom + "Z", "#06090e44");
        if (mail)
            path("M-19 -13L-4 -7L-5 -4L-17 -8Z", edge);
    });
    if (leather)
        path("M-17 2L17 -27L20 -20L-12 6Z", "#482f26", edge);
    if (outfit.coat === "Astral")
        for (let i = 0; i < 5; i++) {
            c.save();
            c.translate(((i * 7) % 21) - 8, i * 5 + 12);
            path("M0 -3L1 -1L3 0L1 1L0 3L-1 1L-3 0L-1 -1Z", edge);
            c.restore();
        }
    path("M-14 1L0 3L14 1L14 8L0 11L-14 8Z", "#362825", edge);
    oval(0, 6, 4, 4, edge);
    oval(0, 6, 2, 2, fabric);
    if (outfit.head === "Cowl")
        path("M-16 -23Q-10 -43 0 -43Q10 -43 16 -23L9 -29L0 -32L-9 -29Z", fabric, edge);
    return canvas;
}
