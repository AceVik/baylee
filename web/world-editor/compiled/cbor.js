// RFC 8949 subset for the editor's JSON-shaped data: definite maps with
// text keys, arrays, UTF-8, bounded integers, booleans and null. Project
// containers and provider requests are separate formats.
export const cbor = "application/cbor";
const limit = 512 * 1024;
const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
function invalid() {
    throw Error("Ungültige oder zu große Editordaten.");
}
export function encodePacket(value) {
    let out = new Uint8Array(1024), cursor = 0;
    function space(n) {
        if (cursor + n > limit)
            invalid();
        if (cursor + n <= out.length)
            return;
        const next = new Uint8Array(Math.min(limit, Math.max(cursor + n, out.length * 2)));
        next.set(out);
        out = next;
    }
    function head(type, n) {
        if (!Number.isInteger(n) || n < 0 || n > 0xffffffff)
            invalid();
        const width = n < 24 ? 0 : n < 256 ? 1 : n < 65536 ? 2 : 4;
        space(1 + width);
        out[cursor++] = type << 5 | (width === 0 ? n : width === 1 ? 24 : width === 2 ? 25 : 26);
        for (let i = width - 1; i >= 0; i--)
            out[cursor++] = n >>> (i * 8);
    }
    function write(item, depth) {
        if (depth > 48)
            invalid();
        if (item === null || typeof item === "boolean") {
            head(7, item === null ? 22 : item ? 21 : 20);
        }
        else if (typeof item === "number") {
            if (item < 0)
                head(1, -1 - item);
            else
                head(0, item);
        }
        else if (typeof item === "string") {
            if (item.length > limit || /[\ud800-\udfff]/u.test(item))
                invalid();
            const text = encoder.encode(item);
            head(3, text.length);
            space(text.length);
            out.set(text, cursor);
            cursor += text.length;
        }
        else if (Array.isArray(item)) {
            head(4, item.length);
            for (const child of item)
                write(child, depth + 1);
        }
        else if (typeof item === "object") {
            const pairs = Object.entries(item);
            head(5, pairs.length);
            for (const [key, child] of pairs) {
                write(key, depth + 1);
                write(child, depth + 1);
            }
        }
        else
            invalid();
    }
    write(value, 0);
    return out.subarray(0, cursor);
}
export function decodePacket(bytes) {
    if (bytes.length > limit)
        invalid();
    let cursor = 0;
    function read(depth) {
        if (depth > 48 || cursor === bytes.length)
            invalid();
        const first = bytes[cursor++], type = first >>> 5, extra = first & 31;
        if (first === 0xf6)
            return null;
        if (first === 0xf4 || first === 0xf5)
            return first === 0xf5;
        if (extra > 26)
            invalid();
        let n = extra;
        if (extra >= 24) {
            const width = 1 << (extra - 24);
            if (cursor + width > bytes.length)
                invalid();
            n = 0;
            for (let i = 0; i < width; i++)
                n = n * 256 + bytes[cursor++];
        }
        if (type === 0)
            return n;
        if (type === 1)
            return -1 - n;
        if (n > bytes.length - cursor)
            invalid();
        if (type === 3) {
            const start = cursor;
            cursor += n;
            return decoder.decode(bytes.subarray(start, cursor));
        }
        if (type === 4) {
            const list = [];
            for (let i = 0; i < n; i++)
                list.push(read(depth + 1));
            return list;
        }
        if (type === 5) {
            const record = Object.create(null);
            for (let i = 0; i < n; i++) {
                const key = read(depth + 1);
                if (typeof key !== "string" || Object.hasOwn(record, key))
                    invalid();
                record[key] = read(depth + 1);
            }
            return record;
        }
        return invalid();
    }
    const result = read(0);
    if (cursor !== bytes.length)
        invalid();
    return result;
}
export function isPacket(response) {
    return response.headers.get("Content-Type")?.split(";")[0] === cbor;
}
export async function packet(response) {
    if (Number(response.headers.get("Content-Length")) > limit)
        invalid();
    return decodePacket(new Uint8Array(await response.arrayBuffer()));
}
// Only an actual CBOR bootstrap opts this editor session into binary POSTs.
export let binary = false;
export function negotiate(response) {
    binary = isPacket(response);
}
