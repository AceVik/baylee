//! Reads a `classes.dex` as Android's own verifier does before it loads one
//! (`art/libdexfile/dex/dex_file_verifier.cc`), for the kinds of parts this
//! writer has. A file it refuses holds no class for Android: the client then
//! ends before its first line, and nothing on a build machine says so.

use super::{HEADER, adler32};
use sha1::{Digest, Sha1};
use std::collections::BTreeMap;

/// Why a file is refused.
pub(super) type Refused = String;

macro_rules! demand {
    ($holds:expr, $($why:tt)+) => {
        if !$holds {
            return Err(format!($($why)+));
        }
    };
}

struct Reader<'a> {
    dex: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn bytes(&mut self, count: usize) -> Result<&[u8], Refused> {
        let from = self.at;
        self.at += count;
        (self.dex.get(from..self.at)).ok_or_else(|| format!("{from:#x}: past the end"))
    }

    fn half(&mut self) -> Result<usize, Refused> {
        let bytes = self.bytes(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]).into())
    }

    fn word(&mut self) -> Result<usize, Refused> {
        let bytes = self.bytes(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize)
    }

    fn words<const N: usize>(&mut self) -> Result<[usize; N], Refused> {
        let mut words = [0; N];
        for word in &mut words {
            *word = self.word()?;
        }
        Ok(words)
    }

    fn uleb(&mut self) -> Result<usize, Refused> {
        let mut value = 0;
        for shift in (0..35).step_by(7) {
            let byte = self.bytes(1)?[0];
            value |= usize::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Ok(value);
            }
        }
        Err(format!("{:#x}: a number without an end", self.at))
    }
}

/// How many of one kind the file has, and where the first is.
type Part = (usize, usize);

/// Everything the tables of the file may name.
struct Named {
    strings: Vec<String>,
    types: usize,
    shapes: usize,
    /// Each method's class.
    methods: Vec<usize>,
}

/// Goes through the whole file, from its first byte to its last.
pub(super) fn verify(dex: &[u8]) -> Result<(), Refused> {
    let header = |at: usize| Reader { dex, at }.word();
    demand!(dex.starts_with(b"dex\n035\0"), "no dex");
    demand!(header(8)? == adler32(&dex[12..]) as usize, "the checksum");
    demand!(dex[12..32] == Sha1::digest(&dex[32..])[..], "the digest");
    demand!(header(32)? == dex.len(), "the file's size");
    demand!(header(36)? == HEADER, "the header's size");
    demand!(header(40)? == 0x1234_5678, "the order of the bytes");
    demand!((header(44)?, header(48)?) == (0, 0), "a link section");
    let (size, from) = (header(104)?, header(108)?);
    demand!(
        from.is_multiple_of(4) && size.is_multiple_of(4) && from + size == dex.len(),
        "the data"
    );

    let parts = parts(dex, from)?;
    for (kind, at) in [(1, 56), (2, 64), (3, 72), (4, 80), (5, 88), (6, 96)] {
        let told = (header(at)?, header(at + 4)?);
        let mapped = parts.get(&kind).copied().unwrap_or_default();
        demand!(
            told == mapped,
            "{kind:#x}: {told:x?} but {mapped:x?} mapped"
        );
    }
    let starts = entries(dex, &parts, from)?;
    let named = tables(dex, &parts, &starts)?;
    classes(dex, &parts, &starts, &named)
}

/// The map: every kind once, each further on than the one before.
fn parts(dex: &[u8], data: usize) -> Result<BTreeMap<usize, Part>, Refused> {
    let map = Reader { dex, at: 52 }.word()?;
    demand!(map >= data && map.is_multiple_of(4), "the map's place");
    let mut read = Reader { dex, at: map };
    let mut parts = BTreeMap::new();
    let mut last = None;
    for _ in 0..read.word()? {
        let kind = read.half()?;
        demand!(read.half()? == 0, "{kind:#x}: something in the unused half");
        let [count, at] = read.words()?;
        demand!(count > 0, "{kind:#x}: an empty part");
        demand!(last < Some(at), "{kind:#x}: out of order at {at:#x}");
        demand!(
            (at >= data) == (kind >= 0x1000),
            "{kind:#x}: a table among the data, or data among the tables"
        );
        demand!(
            parts.insert(kind, (count, at)).is_none(),
            "{kind:#x}: mapped twice"
        );
        last = Some(at);
    }
    demand!(read.at == dex.len(), "something behind the map");
    demand!(parts.get(&0) == Some(&(1, 0)), "the header is not mapped");
    demand!(parts.get(&0x1000) == Some(&(1, map)), "the map itself");
    Ok(parts)
}

/// Where each entry begins, by its kind: they lie one behind the other with
/// nothing but zeros between them, and no part reaches into the next.
fn entries(
    dex: &[u8],
    parts: &BTreeMap<usize, Part>,
    data: usize,
) -> Result<BTreeMap<usize, Vec<usize>>, Refused> {
    let mut in_order: Vec<_> = parts.iter().map(|(kind, part)| (*kind, *part)).collect();
    in_order.sort_unstable_by_key(|(_, (_, at))| *at);
    let mut starts: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut read = Reader { dex, at: 0 };
    for (kind, (count, from)) in in_order {
        for entry in 0..count {
            let end = read.at;
            // Text and what a class holds stand at any byte.
            if !matches!(kind, 0x2000 | 0x2002) {
                read.at = read.at.next_multiple_of(4);
            }
            if entry == 0 {
                demand!(
                    read.at <= from,
                    "{kind:#x}: overlaps what ends at {end:#x}, or is out of order"
                );
                demand!(
                    from - end < 4,
                    "{kind:#x}: {} bytes nobody maps",
                    from - end
                );
                read.at = from;
            }
            let start = read.at;
            demand!(
                dex[end..start].iter().all(|byte| *byte == 0),
                "{kind:#x}: no zeros before {start:#x}"
            );
            starts.entry(kind).or_default().push(start);
            pass(&mut read, kind)?;
        }
        demand!(
            kind != 6 || read.at == data,
            "the data begins elsewhere than the tables end"
        );
    }
    demand!(read.at == dex.len(), "ends at {:#x}", read.at);
    Ok(starts)
}

/// Reads over one entry.
fn pass(read: &mut Reader<'_>, kind: usize) -> Result<(), Refused> {
    let at = read.at;
    match kind {
        0 => read.at += HEADER,
        1 | 2 => read.at += 4,
        3 => read.at += 12,
        5 => read.at += 8,
        6 => read.at += 32,
        0x1000 => read.at += 12 * read.word()?,
        0x1001 => read.at += 2 * read.word()?,
        0x2000 => {
            let counts = [read.uleb()?, read.uleb()?, read.uleb()?, read.uleb()?];
            demand!(counts[..2] == [0, 0], "{at:#x}: fields");
            for _ in 0..3 * (counts[2] + counts[3]) {
                read.uleb()?;
            }
        }
        0x2001 => {
            let registers = read.half()?;
            let arguments = read.half()?;
            demand!(arguments <= registers, "{at:#x}: too few registers");
            demand!(read.half()? <= 5, "{at:#x}: too many arguments");
            demand!(read.half()? == 0, "{at:#x}: catches something");
            demand!(read.word()? == 0, "{at:#x}: debug information");
            read.at += 2 * read.word()?;
        }
        0x2002 => {
            let length = read.uleb()?;
            let text = read.bytes(length)?;
            demand!(
                text.is_ascii() && !text.contains(&0),
                "{at:#x}: not plain text"
            );
            demand!(read.bytes(1)? == [0], "{at:#x}: a text without its end");
        }
        _ => return Err(format!("{kind:#x}: a part this writer does not have")),
    }
    Ok(())
}

/// Whether `at` begins an entry of `kind`; `0` names none.
fn begins(starts: &BTreeMap<usize, Vec<usize>>, kind: usize, at: usize) -> Result<(), Refused> {
    let found = starts.get(&kind).is_some_and(|starts| starts.contains(&at));
    demand!(at == 0 || found, "{at:#x} begins no {kind:#x}");
    Ok(())
}

/// The tables: what each entry names is there, and they are sorted.
fn tables(
    dex: &[u8],
    parts: &BTreeMap<usize, Part>,
    starts: &BTreeMap<usize, Vec<usize>>,
) -> Result<Named, Refused> {
    let table = |kind: usize| {
        let (count, at) = parts.get(&kind).copied().unwrap_or_default();
        (count, Reader { dex, at })
    };
    let (count, mut read) = table(1);
    let mut strings = Vec::new();
    for _ in 0..count {
        let at = read.word()?;
        demand!(at != 0, "a string that is nowhere");
        begins(starts, 0x2002, at)?;
        let mut text = Reader { dex, at };
        let length = text.uleb()?;
        strings.push(String::from_utf8_lossy(text.bytes(length)?).into_owned());
    }
    demand!(strings.is_sorted_by(|a, b| a < b), "the strings' order");

    let (types, mut read) = table(2);
    let mut last = None;
    for _ in 0..types {
        let name = read.word()?;
        demand!(name < strings.len(), "a type without a name");
        demand!(last < Some(name), "the types' order");
        let whole = |name: &str| {
            name.len() == 1 && "VZBSCIJFD".contains(name)
                || name.starts_with('L') && name.ends_with(';')
        };
        demand!(whole(&strings[name]), "{} is no type", strings[name]);
        last = Some(name);
    }

    let (shapes, mut read) = table(3);
    let mut last = None;
    for _ in 0..shapes {
        let [short, result, list] = read.words()?;
        demand!(short < strings.len() && result < types, "a shape's names");
        begins(starts, 0x1001, list)?;
        let mut parameters = Vec::new();
        if list != 0 {
            let mut read = Reader { dex, at: list };
            for _ in 0..read.word()? {
                parameters.push(read.half()?);
            }
        }
        demand!(parameters.iter().all(|it| *it < types), "a parameter");
        demand!(
            strings[short].len() == parameters.len() + 1,
            "the short form {}",
            strings[short]
        );
        let shape = Some((result, parameters));
        demand!(last < shape, "the shapes' order");
        last = shape;
    }

    let (count, mut read) = table(5);
    let (mut methods, mut last) = (Vec::new(), None);
    for _ in 0..count {
        let (class, shape, name) = (read.half()?, read.half()?, read.word()?);
        demand!(
            class < types && shape < shapes && name < strings.len(),
            "a method's names"
        );
        demand!(last < Some((class, name, shape)), "the methods' order");
        last = Some((class, name, shape));
        methods.push(class);
    }
    Ok(Named {
        strings,
        types,
        shapes,
        methods,
    })
}

/// The classes: their lists and methods are there, and a method has code where
/// it is not in the library.
fn classes(
    dex: &[u8],
    parts: &BTreeMap<usize, Part>,
    starts: &BTreeMap<usize, Vec<usize>>,
    named: &Named,
) -> Result<(), Refused> {
    const NONE: usize = u32::MAX as usize;
    let (count, at) = parts.get(&6).copied().unwrap_or_default();
    let mut read = Reader { dex, at };
    let (mut seen, mut bodies) = (Vec::new(), Vec::new());
    for _ in 0..count {
        let [
            class,
            _,
            parent,
            interfaces,
            source,
            annotations,
            body,
            values,
        ] = read.words()?;
        demand!(class < named.types && parent < named.types, "a class");
        demand!(!seen.contains(&class), "a class written twice");
        seen.push(class);
        demand!(
            source == NONE && annotations == 0 && values == 0,
            "something this writer does not have"
        );
        begins(starts, 0x1001, interfaces)?;
        demand!(body != 0, "a class without methods");
        begins(starts, 0x2000, body)?;
        bodies.push(body);
        let mut read = Reader { dex, at: body };
        let [_, _, direct, others] = [read.uleb()?, read.uleb()?, read.uleb()?, read.uleb()?];
        for list in [direct, others] {
            let mut method = 0;
            for entry in 0..list {
                let step = read.uleb()?;
                demand!(entry == 0 || step > 0, "a method twice");
                method += step;
                let (access, code) = (read.uleb()?, read.uleb()?);
                demand!(
                    named.methods.get(method) == Some(&class),
                    "method {method} is of another class"
                );
                begins(starts, 0x2001, code)?;
                demand!(
                    (access & 0x100 != 0) == (code == 0),
                    "method {method}: both or neither in the library and here"
                );
            }
        }
    }
    bodies.sort_unstable();
    demand!(
        starts.get(&0x2000) == Some(&bodies),
        "a body without its class"
    );
    demand!(named.shapes > 0 && !named.strings.is_empty(), "no names");
    Ok(())
}
