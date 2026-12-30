//! The two classes in the package, written here because nothing else of
//! Baylee's is Java.
//!
//! Android hands an activity's answers (a chosen file, a link while the
//! client runs, the system's memory warning) to methods of its class, and
//! `NativeActivity` passes none of them on to native code. It tells native
//! code that it is over, and then waits for a game that does not end. So the
//! package carries a class of its own. Written as Java it would be:
//!
//! ```java
//! package app.baylee.client;
//! public class BayleeActivity extends NativeActivity {
//!     static { System.loadLibrary("baylee_client_android"); }
//!     public BayleeActivity() { super(); }
//!     protected native void onActivityResult(int request, int result, Intent data);
//!     protected native void onCreate(Bundle saved);
//!     protected native void onDestroy();
//!     protected native void onNewIntent(Intent intent);
//!     public native void onTrimMemory(int level);
//! }
//! ```
//!
//! The second class extends BiometricPrompt.AuthenticationCallback and implements
//! DialogInterface.OnClickListener. Its five native methods live in baylee-quick.
//! Only an unlock on API 30 or later loads it through the activity class loader.
//!
//! The activity’s native halves are `src/activity.rs` in the client. Loading the
//! library before the class is used is what lets Android find them by name,
//! however early it calls.
//!
//! The [format](https://source.android.com/docs/core/runtime/dex-format) is a
//! header, sorted tables that name each other by index, and the data they
//! point to. This writes these tables for both classes and is no general
//! writer. The indexes below are positions in `STRINGS`, `TYPES`, `PROTOS`
//! and `METHODS`; a test holds every table to the order the format asks for.

use sha1::{Digest, Sha1};

/// The class, as the manifest names it.
pub(super) const CLASS: &str = "app.baylee.client.BayleeActivity";

/// Its methods that are in the client's library.
pub(super) const NATIVE: [&str; 5] = [
    "onActivityResult",
    "onCreate",
    "onDestroy",
    "onNewIntent",
    "onTrimMemory",
];

pub(super) const BIOMETRIC_CLASS: &str = "app.baylee.client.BayleeBiometric";
pub(super) const BIOMETRIC_NATIVE: [&str; 5] = [
    "onAuthenticationError",
    "onAuthenticationFailed",
    "onAuthenticationHelp",
    "onAuthenticationSucceeded",
    "onClick",
];

/// Every name and descriptor, in the order of its bytes. All are ASCII, so
/// a string's length in UTF-16 is its length in bytes.
const STRINGS: [&str; 33] = [
    "<clinit>",
    "<init>",
    "I",
    "Landroid/app/NativeActivity;",
    "Landroid/content/DialogInterface$OnClickListener;",
    "Landroid/content/DialogInterface;",
    "Landroid/content/Intent;",
    "Landroid/hardware/biometrics/BiometricPrompt$AuthenticationCallback;",
    "Landroid/hardware/biometrics/BiometricPrompt$AuthenticationResult;",
    "Landroid/os/Bundle;",
    "Lapp/baylee/client/BayleeActivity;",
    "Lapp/baylee/client/BayleeBiometric;",
    "Ljava/lang/CharSequence;",
    "Ljava/lang/String;",
    "Ljava/lang/System;",
    "V",
    "VI",
    "VIIL",
    "VIL",
    "VL",
    "VLI",
    "baylee_client_android",
    "loadLibrary",
    "onActivityResult",
    "onAuthenticationError",
    "onAuthenticationFailed",
    "onAuthenticationHelp",
    "onAuthenticationSucceeded",
    "onClick",
    "onCreate",
    "onDestroy",
    "onNewIntent",
    "onTrimMemory",
];

const TYPES: [u16; 14] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
const INT: u16 = 0;
const NATIVE_ACTIVITY: u16 = 1;
const LISTENER: u16 = 2;
const DIALOG: u16 = 3;
const INTENT: u16 = 4;
const CALLBACK: u16 = 5;
const RESULT: u16 = 6;
const BUNDLE: u16 = 7;
const BAYLEE: u16 = 8;
const BIOMETRIC: u16 = 9;
const TEXT: u16 = 10;
const STRING: u16 = 11;
const SYSTEM: u16 = 12;
const VOID: u16 = 13;

/// The methods' shapes: the short form's string and the parameters.
const PROTOS: [(u16, &[u16]); 9] = [
    (15, &[]),
    (16, &[INT]),
    (17, &[INT, INT, INTENT]),
    (18, &[INT, TEXT]),
    (20, &[DIALOG, INT]),
    (19, &[INTENT]),
    (19, &[RESULT]),
    (19, &[BUNDLE]),
    (19, &[STRING]),
];

/// The methods named: class, shape, name.
const METHODS: [(u16, u16, u16); 16] = [
    (NATIVE_ACTIVITY, 0, 1),
    (CALLBACK, 0, 1),
    (BAYLEE, 0, 0),
    (BAYLEE, 0, 1),
    (BAYLEE, 2, 23),
    (BAYLEE, 7, 29),
    (BAYLEE, 0, 30),
    (BAYLEE, 5, 31),
    (BAYLEE, 1, 32),
    (BIOMETRIC, 0, 1),
    (BIOMETRIC, 3, 24),
    (BIOMETRIC, 0, 25),
    (BIOMETRIC, 3, 26),
    (BIOMETRIC, 6, 27),
    (BIOMETRIC, 4, 28),
    (SYSTEM, 8, 22),
];
const SUPER_INIT: u16 = 0;
const LOAD_LIBRARY: u16 = 15;
const LIBRARY: u16 = 21;

const PUBLIC: u32 = 0x1;
const PROTECTED: u32 = 0x4;
const STATIC: u32 = 0x8;
const IN_LIBRARY: u32 = 0x100;
const CONSTRUCTOR: u32 = 0x1_0000;

const HEADER: usize = 0x70;
/// No entry: no source file.
const NONE: u32 = u32::MAX;

/// The class loads the library its methods are in.
const LOAD: [u16; 6] = [
    0x001a, // const-string v0
    LIBRARY,
    0x1071, // invoke-static {v0}
    LOAD_LIBRARY,
    0x0000,
    0x000e, // return-void
];
/// The constructor calls its parent's.
const CONSTRUCT: [u16; 4] = [
    0x1070, // invoke-direct {v0}
    SUPER_INIT, 0x0000, 0x000e, // return-void
];

/// A file being written, whose tables know where their data will be.
#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    /// The map: what stands where, and how many of it.
    map: Vec<(u16, u32, u32)>,
}

impl Writer {
    fn at(&self) -> u32 {
        u32::try_from(self.bytes.len()).expect("a file of a kilobyte")
    }

    fn half(&mut self, value: u16) {
        self.bytes.extend(value.to_le_bytes());
    }

    fn word(&mut self, value: u32) {
        self.bytes.extend(value.to_le_bytes());
    }

    fn uleb(&mut self, mut value: u32) {
        while value > 0x7f {
            self.bytes.push((value & 0x7f) as u8 | 0x80);
            value >>= 7;
        }
        self.bytes.push(value as u8);
    }

    fn align(&mut self) {
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
    }

    /// Begins `count` entries of one kind here.
    fn section(&mut self, kind: u16, count: usize) -> u32 {
        let at = self.at();
        let count = u32::try_from(count).expect("a handful");
        self.map.push((kind, count, at));
        at
    }

    /// A method's code: one register, which holds the argument if there is
    /// one, and calls that take one.
    fn code(&mut self, arguments: u16, code: &[u16]) -> u32 {
        self.align();
        let at = self.at();
        for value in [1, arguments, 1, 0] {
            self.half(value);
        }
        self.word(0); // no debug information
        self.word(u32::try_from(code.len()).expect("a handful"));
        for unit in code {
            self.half(*unit);
        }
        at
    }

    fn put(&mut self, at: usize, value: u32) {
        self.bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
}

/// Where the data stands that the tables name.
struct Placed {
    strings: Vec<u32>,
    parameters: Vec<u32>,
    activity: u32,
    biometric: u32,
    interfaces: u32,
}

/// Writes the code, the parameters, the strings and the class.
fn write_data(data: &mut Writer) -> Placed {
    data.section(0x2001, 3);
    let load = data.code(0, &LOAD);
    let construct = data.code(1, &CONSTRUCT);
    let callback = data.code(1, &[0x1070, 1, 0, 0x000e]);

    data.align();
    data.section(
        0x1001,
        PROTOS.iter().filter(|(_, args)| !args.is_empty()).count() + 1,
    );
    let mut parameters = Vec::new();
    for (_, types) in PROTOS {
        if types.is_empty() {
            parameters.push(0);
            continue;
        }
        data.align();
        parameters.push(data.at());
        data.word(u32::try_from(types.len()).expect("a handful"));
        for kind in types {
            data.half(*kind);
        }
    }

    // A list of types too, so it belongs before the strings' section begins.
    data.align();
    let interfaces = data.at();
    data.word(1);
    data.half(LISTENER);

    data.section(0x2002, STRINGS.len());
    let mut strings = Vec::new();
    for text in STRINGS {
        strings.push(data.at());
        data.uleb(u32::try_from(text.len()).expect("a short name"));
        data.bytes.extend(text.as_bytes());
        data.bytes.push(0);
    }

    let activity = data.section(0x2000, 2);
    // No fields, two methods of its own, five that override.
    for count in [0, 0, 2, 5] {
        data.uleb(count);
    }
    // Within a list, a method is told by its distance from the one before.
    for (step, access, code) in [
        (2, STATIC | CONSTRUCTOR, load),
        (1, PUBLIC | CONSTRUCTOR, construct),
        (4, PROTECTED | IN_LIBRARY, 0),
        (1, PROTECTED | IN_LIBRARY, 0),
        (1, PROTECTED | IN_LIBRARY, 0),
        (1, PROTECTED | IN_LIBRARY, 0),
        (1, PUBLIC | IN_LIBRARY, 0),
    ] {
        for value in [step, access, code] {
            data.uleb(value);
        }
    }

    let biometric = data.at();
    for count in [0, 0, 1, 5] {
        data.uleb(count);
    }
    for value in [9, PUBLIC | CONSTRUCTOR, callback] {
        data.uleb(value);
    }
    for step in [10, 1, 1, 1, 1] {
        data.uleb(step);
        data.uleb(PUBLIC | IN_LIBRARY);
        data.uleb(0);
    }

    Placed {
        strings,
        parameters,
        activity,
        biometric,
        interfaces,
    }
}

/// `classes.dex`, the same bytes every time.
pub(super) fn classes() -> Vec<u8> {
    // The data first, at the offsets the tables before it will leave room for.
    let ids =
        HEADER + 4 * STRINGS.len() + 4 * TYPES.len() + 12 * PROTOS.len() + 8 * METHODS.len() + 64;
    let mut data = Writer::default();
    data.bytes.resize(ids, 0);
    let placed = write_data(&mut data);

    // Then the header and the tables, in the room left for them.
    let mut dex = Writer::default();
    dex.section(0x0000, 1);
    dex.bytes.extend(b"dex\n035\0");
    dex.bytes.resize(HEADER, 0);
    let mut tables = Vec::new();
    let mut table = |dex: &mut Writer, kind, count| {
        let at = dex.section(kind, count);
        tables.push((u32::try_from(count).expect("a handful"), at));
    };
    table(&mut dex, 0x0001, STRINGS.len());
    for at in placed.strings {
        dex.word(at);
    }
    table(&mut dex, 0x0002, TYPES.len());
    for name in TYPES {
        dex.word(name.into());
    }
    table(&mut dex, 0x0003, PROTOS.len());
    for ((short, _), at) in PROTOS.into_iter().zip(placed.parameters) {
        for value in [short.into(), VOID.into(), at] {
            dex.word(value);
        }
    }
    table(&mut dex, 0x0005, METHODS.len());
    for (class, shape, name) in METHODS {
        dex.half(class);
        dex.half(shape);
        dex.word(name.into());
    }
    table(&mut dex, 0x0006, 2);
    for (class, parent, interfaces, body) in [
        (BAYLEE, NATIVE_ACTIVITY, 0, placed.activity),
        (BIOMETRIC, CALLBACK, placed.interfaces, placed.biometric),
    ] {
        for value in [
            class.into(),
            PUBLIC,
            parent.into(),
            interfaces,
            NONE,
            0,
            body,
            0,
        ] {
            dex.word(value);
        }
    }
    debug_assert_eq!(dex.bytes.len(), ids);
    dex.bytes.extend_from_slice(&data.bytes[ids..]);
    dex.map.append(&mut data.map);

    dex.align();
    let map = dex.section(0x1000, 1);
    dex.word(u32::try_from(dex.map.len()).expect("a handful"));
    for (kind, count, at) in std::mem::take(&mut dex.map) {
        dex.half(kind);
        dex.half(0);
        dex.word(count);
        dex.word(at);
    }

    // The header's words after the checksum and the digest: this file's
    // size, the header's and the byte order; no link section; the map; each
    // table, with no fields between shapes and methods; the data.
    let size = dex.at();
    let from = u32::try_from(ids).expect("a file of a kilobyte");
    let mut header = vec![size, 0x70, 0x1234_5678, 0, 0, map];
    for (index, (count, at)) in tables.into_iter().enumerate() {
        if index == 3 {
            header.extend([0, 0]);
        }
        header.extend([count, at]);
    }
    header.extend([size - from, from]);
    for (index, value) in header.into_iter().enumerate() {
        dex.put(32 + 4 * index, value);
    }
    seal(&mut dex.bytes);
    dex.bytes
}

/// Writes the digest of what follows it into the header, and the checksum.
fn seal(dex: &mut [u8]) {
    let digest = Sha1::digest(&dex[32..]);
    dex[12..32].copy_from_slice(&digest);
    let sum = adler32(&dex[12..]);
    dex[8..12].copy_from_slice(&sum.to_le_bytes());
}

/// The checksum in the header (RFC 1950).
fn adler32(bytes: &[u8]) -> u32 {
    let (a, b) = bytes.iter().fold((1, 0), |(a, b), byte| {
        let a = (a + u32::from(*byte)) % 65_521;
        (a, (b + a) % 65_521)
    });
    b << 16 | a
}

#[cfg(test)]
mod verifier;

#[cfg(test)]
mod tests {
    use super::*;

    fn word(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }

    fn index(bytes: &[u8], at: usize) -> usize {
        word(bytes, at) as usize
    }

    /// What Android's verifier asks of the header, the two sums and the map.
    #[test]
    fn the_file_is_a_dex_whose_sums_and_map_are_right() {
        let dex = classes();
        assert_eq!(dex, classes(), "the same bytes every time");
        assert_eq!(&dex[..8], b"dex\n035\0");
        assert_eq!(word(&dex, 8), adler32(&dex[12..]));
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398, "RFC 1950's sum");
        assert_eq!(dex[12..32], Sha1::digest(&dex[32..])[..]);
        assert_eq!(index(&dex, 32), dex.len());
        assert_eq!(index(&dex, 36), HEADER);
        assert_eq!(word(&dex, 40), 0x1234_5678);
        let (data, from) = (index(&dex, 104), index(&dex, 108));
        assert_eq!(from + data, dex.len());
        assert!(data.is_multiple_of(4) && from.is_multiple_of(4));

        // The map lists every part once, in order, and agrees with the header.
        let map = index(&dex, 52);
        let parts: Vec<(u16, usize, usize)> = (0..index(&dex, map))
            .map(|part| {
                let at = map + 4 + 12 * part;
                let kind = u16::from_le_bytes([dex[at], dex[at + 1]]);
                (kind, index(&dex, at + 4), index(&dex, at + 8))
            })
            .collect();
        assert!(parts.is_sorted_by(|a, b| a.2 < b.2), "{parts:?}");
        let part = |kind: u16| {
            let found: Vec<_> = parts.iter().filter(|part| part.0 == kind).collect();
            assert_eq!(found.len(), 1, "{kind:#x} in {parts:?}");
            (found[0].1, found[0].2)
        };
        for (kind, header) in [(1, 56), (2, 64), (3, 72), (5, 88), (6, 96)] {
            assert_eq!(part(kind), (index(&dex, header), index(&dex, header + 4)));
        }
        assert_eq!((index(&dex, 80), index(&dex, 84)), (0, 0), "no fields");
        assert_eq!(part(0), (1, 0));
        assert_eq!(part(0x1000), (1, map));
        assert_eq!(map + 4 + 12 * parts.len(), dex.len(), "nothing after it");
        for aligned in [0x1000, 0x1001, 0x2001] {
            assert!(part(aligned).1.is_multiple_of(4));
        }
    }

    /// Android refuses a file for less than these tests used to see: a list of
    /// types behind the beginning of the strings, and no phone started the client.
    #[test]
    fn androids_verifier_takes_the_file() {
        verifier::verify(&classes()).unwrap();
    }

    /// Each fault is found by itself: the sums are made right again after it.
    #[test]
    fn a_file_with_any_fault_is_refused() {
        let dex = classes();
        let map = index(&dex, 52);
        let mapped = |kind: u16| {
            let at = (0..index(&dex, map)).map(|part| map + 4 + 12 * part);
            at.into_iter()
                .find(|at| dex[*at..at + 2] == kind.to_le_bytes())
                .unwrap()
        };
        let strings = mapped(0x2002) + 8;
        let first = index(&dex, strings);
        let class = index(&dex, 100);
        for (what, at, value) in [
            ("the strings begin in the list before", strings, first - 8),
            ("the strings begin a letter late", strings, first + 1),
            (
                "one string more than there is",
                strings - 4,
                STRINGS.len() + 1,
            ),
            ("one string less", strings - 4, STRINGS.len() - 1),
            (
                "one list less",
                mapped(0x1001) + 4,
                index(&dex, mapped(0x1001) + 4) - 1,
            ),
            ("one code less", mapped(0x2001) + 4, 2),
            ("one class less", mapped(6) + 4, 1),
            ("a string named inside another", index(&dex, 60), first + 1),
            ("interfaces that are no list", class + 32 + 12, first),
            (
                "a class with another's methods",
                class + 24,
                index(&dex, class + 32 + 24),
            ),
            ("the methods in the header", 88, METHODS.len() - 1),
            ("the data's size", 104, index(&dex, 104) - 4),
        ] {
            let mut broken = dex.clone();
            broken[at..at + 4].copy_from_slice(&u32::try_from(value).unwrap().to_le_bytes());
            seal(&mut broken);
            assert!(verifier::verify(&broken).is_err(), "{what}");
        }
        for (what, at) in [
            ("the checksum", 8),
            ("the digest", 12),
            ("a text", first + 1),
        ] {
            let mut broken = dex.clone();
            broken[at] ^= 1;
            assert!(verifier::verify(&broken).is_err(), "{what}");
        }
        let mut longer = dex.clone();
        longer.extend([0; 4]);
        seal(&mut longer);
        assert!(
            verifier::verify(&longer).is_err(),
            "something behind the map"
        );
    }

    /// The format wants each table sorted and without a double, and refuses
    /// the file otherwise.
    #[test]
    fn every_table_is_in_the_order_the_format_asks_for() {
        assert!(STRINGS.iter().all(|text| text.is_ascii()));
        assert!(STRINGS.is_sorted_by(|a, b| a < b));
        assert!(TYPES.is_sorted_by(|a, b| a < b));
        // Every shape returns nothing, so its parameters decide.
        assert!(PROTOS.is_sorted_by(|a, b| a.1 < b.1));
        assert!(METHODS.is_sorted_by(|a, b| (a.0, a.2, a.1) < (b.0, b.2, b.1)));
    }

    /// The class read back out of the bytes by the names the tables give,
    /// not by the indexes they were written with.
    #[test]
    #[allow(clippy::too_many_lines)] // One file, read from its header to its code.
    fn the_file_holds_both_classes_with_their_methods() {
        let dex = classes();
        let string = |at: usize| {
            let from = index(&dex, index(&dex, 60) + 4 * at);
            let length = usize::from(dex[from]);
            assert!(length < 0x80 && dex[from + 1 + length] == 0);
            std::str::from_utf8(&dex[from + 1..=from + length]).unwrap()
        };
        let kind = |at: usize| string(index(&dex, index(&dex, 68) + 4 * at));
        let half = |at: usize| usize::from(u16::from_le_bytes([dex[at], dex[at + 1]]));
        let shape = |at: usize| {
            let at = index(&dex, 76) + 12 * at;
            assert_eq!(kind(index(&dex, at + 4)), "V");
            let list = index(&dex, at + 8);
            let types: Vec<_> = match list {
                0 => Vec::new(),
                list => (0..index(&dex, list))
                    .map(|entry| kind(half(list + 4 + 2 * entry)))
                    .collect(),
            };
            // The short form is the result and each parameter's first letter.
            let short: String = std::iter::once("V")
                .chain(types.iter().map(|name| &name[..1]))
                .collect();
            assert_eq!(string(index(&dex, at)), short);
            types.join("")
        };
        let method = |at: usize| {
            let at = index(&dex, 92) + 8 * at;
            let (class, name) = (kind(half(at)), string(index(&dex, at + 4)));
            format!("{class}{name}({})", shape(half(at + 2)))
        };

        assert_eq!(index(&dex, 96), 2);
        let class = index(&dex, 100);
        let descriptor = format!("L{};", CLASS.replace('.', "/"));
        assert_eq!(kind(index(&dex, class)), descriptor);
        assert_eq!(word(&dex, class + 4), PUBLIC);
        assert_eq!(kind(index(&dex, class + 8)), "Landroid/app/NativeActivity;");

        assert_eq!(index(&dex, class + 12), 0);
        let read = |class: usize, direct: usize| {
            let mut at = index(&dex, class + 24);
            let mut uleb = || {
                let (mut value, mut shift) = (0usize, 0);
                loop {
                    let byte = dex[at];
                    at += 1;
                    value |= usize::from(byte & 0x7f) << shift;
                    shift += 7;
                    if byte < 0x80 {
                        return value;
                    }
                }
            };
            assert_eq!([uleb(), uleb(), uleb(), uleb()], [0, 0, direct, 5]);
            let mut found = Vec::new();
            for list in [direct, 5] {
                let mut which = 0;
                for _ in 0..list {
                    which += uleb();
                    let (access, code) = (uleb(), uleb());
                    found.push((method(which), access, code));
                }
            }
            assert!(found[direct..].iter().all(|(.., code)| *code == 0));
            found
        };
        let found = read(class, 2);
        let names: Vec<_> = found
            .iter()
            .map(|(name, access, _)| (name.trim_start_matches(&descriptor), *access))
            .collect();
        assert_eq!(
            names,
            [
                ("<clinit>()", 0x1_0008),
                ("<init>()", 0x1_0001),
                ("onActivityResult(IILandroid/content/Intent;)", 0x104),
                ("onCreate(Landroid/os/Bundle;)", 0x104),
                ("onDestroy()", 0x104),
                ("onNewIntent(Landroid/content/Intent;)", 0x104),
                ("onTrimMemory(I)", 0x101),
            ]
        );
        assert!(found[2..].iter().all(|(.., code)| *code == 0), "native");
        assert!(
            names[2..]
                .iter()
                .zip(NATIVE)
                .all(|((name, _), native)| name.split('(').next() == Some(native))
        );

        // What the two written ones do.
        let code = |at: usize| -> Vec<usize> {
            assert!(at.is_multiple_of(4));
            (0..index(&dex, at + 12))
                .map(|unit| half(at + 16 + 2 * unit))
                .collect()
        };
        let load = code(found[0].2);
        assert_eq!((load[0], string(load[1])), (0x1a, "baylee_client_android"));
        assert_eq!(
            (load[2], method(load[3]).as_str(), &load[4..]),
            (
                0x1071,
                "Ljava/lang/System;loadLibrary(Ljava/lang/String;)",
                &[0, 0xe][..]
            )
        );
        let construct = code(found[1].2);
        assert_eq!(
            (construct[0], method(construct[1]).as_str(), &construct[2..]),
            (
                0x1070,
                "Landroid/app/NativeActivity;<init>()",
                &[0, 0xe][..]
            )
        );

        let class = class + 32;
        let descriptor = "Lapp/baylee/client/BayleeBiometric;";
        assert_eq!(
            descriptor,
            format!("L{};", BIOMETRIC_CLASS.replace('.', "/"))
        );
        assert_eq!(kind(index(&dex, class)), descriptor);
        assert_eq!(word(&dex, class + 4), PUBLIC);
        assert_eq!(
            kind(index(&dex, class + 8)),
            "Landroid/hardware/biometrics/BiometricPrompt$AuthenticationCallback;"
        );
        let interfaces = index(&dex, class + 12);
        assert_eq!(index(&dex, interfaces), 1);
        assert_eq!(
            kind(half(interfaces + 4)),
            "Landroid/content/DialogInterface$OnClickListener;"
        );
        let found = read(class, 1);
        let names: Vec<_> = found
            .iter()
            .map(|(name, access, _)| (name.strip_prefix(descriptor).unwrap(), *access))
            .collect();
        assert_eq!(
            names,
            [
                ("<init>()", 0x1_0001),
                ("onAuthenticationError(ILjava/lang/CharSequence;)", 0x101),
                ("onAuthenticationFailed()", 0x101),
                ("onAuthenticationHelp(ILjava/lang/CharSequence;)", 0x101),
                (
                    "onAuthenticationSucceeded(Landroid/hardware/biometrics/BiometricPrompt$AuthenticationResult;)",
                    0x101
                ),
                ("onClick(Landroid/content/DialogInterface;I)", 0x101),
            ]
        );
        for ((name, _), native) in names[1..].iter().zip(BIOMETRIC_NATIVE) {
            assert_eq!(name.split('(').next(), Some(native));
        }
        let construct = code(found[0].2);
        assert_eq!(
            (construct[0], method(construct[1]).as_str(), &construct[2..]),
            (
                0x1070,
                "Landroid/hardware/biometrics/BiometricPrompt$AuthenticationCallback;<init>()",
                &[0, 0xe][..]
            )
        );
    }
}
