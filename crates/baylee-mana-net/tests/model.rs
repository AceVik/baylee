//! A model is taken only when its checksum is its sidecar's, and nothing a
//! file holds makes the loader or the net panic (`MANA-CLIENT-TESTPLAN.md`
//! H1, H2).
mod common;

use baylee_mana_net::fast::kernel::Kernel;
use baylee_mana_net::fast::{Row, Scratch};
use baylee_mana_net::model::{LoadError, Model, checksum, sum_text};
use baylee_mana_net::net2::Error;
use baylee_mana_net::shape2::ROW_BYTES;
use common::Rng;

/// A model that loaded runs: ten fixture rows through every kernel (the v2
/// rows for a v2 net, the serve rows of the v3 fixture for a v3 one).
fn runs(model: &Model) {
    let mut scratch = Scratch::new(model.width());
    if let (Some(packed), Some(reference)) = (model.packed3(), model.reference3()) {
        use baylee_mana_net::fast::v3::Row;
        for row in V3_ROWS
            .as_chunks::<{ baylee_mana_net::shape3::ROW_BYTES }>()
            .0
            .iter()
            .take(10)
        {
            let parts = Row::read(row, false).expect("a v3 row");
            for kernel in Kernel::available() {
                let _ = packed.scores(kernel, &parts.situation(), &mut scratch);
            }
            let _ = reference.row_scores(row);
        }
        return;
    }
    let (Some(packed), Some(reference)) = (model.packed(), model.reference()) else {
        return;
    };
    for row in common::ROWS.as_chunks::<ROW_BYTES>().0.iter().take(10) {
        let row = Row::read(row).expect("a row");
        for kernel in Kernel::available() {
            let _ = packed.scores(kernel, &row.situation(), &mut scratch);
        }
        let _ = reference.scores(&row.situation());
    }
}

const V3_NET: &[u8] = include_bytes!("data/v3/serve/net.bmn");
const V3_ROWS: &[u8] = include_bytes!("data/v3/serve/rows.bin");

/// H1: the right sum loads; a flipped bit, an unreadable sum, a truncated
/// file and an empty one are refused, each for its own reason; and no file,
/// random or mangled, makes anything panic.
#[test]
fn a_model_is_taken_only_with_its_sum() {
    const SEED: u64 = 0x4811_5EED_0000_0001;
    let bytes = common::NET;
    let sum = sum_text(bytes);

    // (a) The right sum.
    let model = Model::verified(bytes, &sum).expect("the fixture verifies");
    assert_eq!(model.id().sum, checksum(bytes));

    // (b) One bit flipped in the body.
    let mut flipped = bytes.to_vec();
    flipped[bytes.len() / 2] ^= 0x10;
    assert_eq!(
        Model::verified(&flipped, &sum).err(),
        Some(LoadError::Sum {
            want: checksum(bytes),
            got: checksum(&flipped),
        })
    );

    // (c) A sum that is no sum.
    assert_eq!(
        Model::verified(bytes, "zz").err(),
        Some(LoadError::SumUnreadable)
    );

    // (d) The right sum of a truncated file: the file is no net.
    let truncated = &bytes[..bytes.len() - 100];
    assert!(matches!(
        Model::verified(truncated, &sum_text(truncated)).err(),
        Some(LoadError::Net(Error::Length))
    ));

    // (e) Nothing at all.
    assert!(Model::verified(&[], &sum_text(&[])).is_err());
    assert!(Model::verified(&[], &sum).is_err());

    // Random bytes, with their own sum: refused, never a panic.
    let mut rng = Rng(SEED);
    for case in 0..1_000 {
        let len = rng.below(200) as usize;
        let mut random: Vec<u8> = (0..len).map(|_| rng.byte()).collect();
        if case % 2 == 0 && len >= 4 {
            // Half of them begin as a net does.
            random[..4].copy_from_slice(b"BMN2");
        }
        if let Ok(model) = Model::verified(&random, &sum_text(&random)) {
            runs(&model);
        }
    }

    // The fixture mangled, with the mangled file's own sum: a refusal or a
    // net that runs, never a panic.
    let mut loaded = 0;
    for case in 0..1_000 {
        let mut mangled = bytes.to_vec();
        match rng.below(4) {
            0 => mangled.truncate(rng.below(bytes.len() as u64) as usize),
            1 => {
                for _ in 0..=rng.below(8) {
                    let at = rng.below(mangled.len() as u64) as usize;
                    mangled[at] = rng.byte();
                }
            }
            2 => {
                // The head: width, rounds, flags and the first layer's shape.
                for _ in 0..=rng.below(3) {
                    let at = rng.below(40) as usize;
                    mangled[at] = rng.byte();
                }
            }
            _ => {
                let at = rng.below(mangled.len() as u64) as usize;
                let extra: Vec<u8> = (0..=rng.below(16)).map(|_| rng.byte()).collect();
                mangled.splice(at..at, extra);
            }
        }
        match Model::verified(&mangled, &sum_text(&mangled)) {
            Ok(model) => {
                loaded += 1;
                runs(&model);
            }
            Err(LoadError::Net(_)) => {}
            Err(other) => panic!("seed {SEED:#x} case {case}: refused for {other:?}"),
        }
    }
    assert!(
        loaded > 0,
        "seed {SEED:#x}: some mangled weights still load"
    );
}

/// H1 for `BMN3`: a truncated, mangled, extended or oversized-by-header v3
/// file is refused or loads as a net that runs; nothing panics and nothing is
/// allocated by what the header merely declares.
#[test]
fn a_mangled_v3_file_is_refused_or_runs_and_never_panics() {
    use baylee_mana_net::net3;
    const SEED: u64 = 0x4811_5EED_0000_0003;
    let bytes = V3_NET;
    Model::unverified(bytes).expect("the fixture loads");
    runs(&Model::unverified(bytes).expect("the fixture loads"));

    // (a) Cut anywhere: always a refusal (a v3 file has no valid prefix).
    let cuts = (0..300).chain((300..bytes.len()).step_by(61));
    for cut in cuts {
        assert!(
            matches!(Model::unverified(&bytes[..cut]), Err(LoadError::Net(_))),
            "cut at {cut}"
        );
    }

    // (b) Anything appended: refused as of the wrong length.
    for extra in [1, 2, 4, 100] {
        let mut longer = bytes.to_vec();
        longer.resize(bytes.len() + extra, 0);
        assert!(matches!(
            Model::unverified(&longer),
            Err(LoadError::Net(Error::Length))
        ));
    }

    // (c) Declared lengths no file could hold: the version, width, rounds and
    // the first layer's rows and columns, each at its extremes. All refused,
    // before anything the header declares is allocated.
    for field in [4_usize, 8, 12, 20, 24] {
        for value in [0_u32, 1, 255, 257, 1 << 16, u32::MAX - 1, u32::MAX] {
            let mut declared = bytes.to_vec();
            declared[field..field + 4].copy_from_slice(&value.to_le_bytes());
            // A field set to what it was is the fixture itself.
            let same = declared == bytes;
            let loaded = Model::unverified(&declared);
            if !same {
                assert!(
                    matches!(loaded, Err(LoadError::Net(_))),
                    "field at {field} = {value}"
                );
            }
        }
    }
    // The first layer's shift: none, or past what an accumulator holds.
    for value in [0_u32, 64, u32::MAX] {
        let mut shifted = bytes.to_vec();
        shifted[28..32].copy_from_slice(&value.to_le_bytes());
        assert!(matches!(
            Model::unverified(&shifted),
            Err(LoadError::Net(_))
        ));
    }
    // The shape errors are the format's, not a panic's.
    let mut wide = bytes.to_vec();
    wide[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        net3::Net::from_bytes(&wide),
        Err(Error::Shape | Error::Length)
    ));

    // (d) Every bit of the header and the first layer's, flipped.
    for at in 0..64 {
        for bit in 0..8 {
            let mut flipped = bytes.to_vec();
            flipped[at] ^= 1 << bit;
            if let Ok(model) = Model::unverified(&flipped) {
                runs(&model);
            }
        }
    }

    // (e) Random mangling, as for v2.
    let mut rng = Rng(SEED);
    for case in 0..300 {
        let mut mangled = bytes.to_vec();
        match rng.below(3) {
            0 => mangled.truncate(rng.below(bytes.len() as u64) as usize),
            1 => {
                for _ in 0..=rng.below(8) {
                    let at = rng.below(mangled.len() as u64) as usize;
                    mangled[at] = rng.byte();
                }
            }
            _ => {
                let at = rng.below(mangled.len() as u64) as usize;
                let extra: Vec<u8> = (0..=rng.below(16)).map(|_| rng.byte()).collect();
                mangled.splice(at..at, extra);
            }
        }
        match Model::unverified(&mangled) {
            Ok(model) => runs(&model),
            Err(LoadError::Net(_) | LoadError::CensusInputs) => {}
            Err(other) => panic!("seed {SEED:#x} case {case}: refused for {other:?}"),
        }
    }

    // (f) Random bytes that begin as a v3 net does.
    for _ in 0..500 {
        let len = rng.below(300) as usize;
        let mut random: Vec<u8> = (0..len).map(|_| rng.byte()).collect();
        if len >= 8 {
            random[..4].copy_from_slice(b"BMN3");
            random[4..8].copy_from_slice(&3_u32.to_le_bytes());
        }
        if let Ok(model) = Model::unverified(&random) {
            runs(&model);
        }
    }
}

/// H2: a build without the model says so, and the heuristic pays.
#[cfg(not(feature = "embedded-model"))]
#[test]
fn a_build_without_a_model_has_none() {
    assert_eq!(Model::embedded().err(), Some(LoadError::NoneEmbedded));
}

/// The two formats load as what their magic says, and a v3 net trained on the
/// labeler's resolved answers is refused: the client cannot compute what it reads.
#[test]
fn the_magic_names_the_format_and_a_census_net_is_refused() {
    let v2 = Model::unverified(common::NET).expect("a v2 net");
    assert_eq!(v2.id().version, 2);
    assert!(v2.packed().is_some() && v2.packed3().is_none());

    let serve = include_bytes!("data/v3/serve/net.bmn");
    let v3 = Model::verified(serve, &sum_text(serve)).expect("a v3 net");
    assert_eq!(v3.id().version, 3);
    assert!(v3.packed3().is_some() && v3.reference3().is_some() && v3.packed().is_none());
    assert!(v3.id().to_string().starts_with("bmn3-w"));

    let census = include_bytes!("data/v3/census/net.bmn");
    assert_eq!(
        Model::verified(census, &sum_text(census)).err(),
        Some(LoadError::CensusInputs)
    );
    // The flag is the header's: the serve net with it set is refused as well.
    let mut flagged = serve.to_vec();
    flagged[16] |= 2;
    assert_eq!(
        Model::unverified(&flagged).err(),
        Some(LoadError::CensusInputs)
    );
}

/// The shipped model is a v3 net trained on serve inputs, and the v2 fallback
/// still loads: the files, their sidecars and the constants agree.
#[cfg(feature = "embedded-model")]
#[test]
fn the_shipped_model_is_a_serve_v3_net_and_the_fallback_is_the_v2_one() {
    let shipped = Model::embedded().expect("the shipped model verifies");
    assert_eq!(shipped.id().version, 3);
    assert!(!shipped.reference3().expect("v3").census_inputs());
    assert_eq!(shipped.id().sum, checksum(baylee_mana_net::model::EMBEDDED));
    let fallback = Model::fallback_v2().expect("the fallback verifies");
    assert_eq!(fallback.id().version, 2);
    assert_eq!(
        baylee_mana_net::model::FALLBACK_V2,
        common::NET,
        "the fallback is the fixture's net"
    );
}

/// The contrary test nets load as the format they say, whatever the width.
#[test]
fn the_contrary_nets_load_in_both_formats() {
    use baylee_mana_net::model::{contrary, contrary3};
    for width in [16, 32, 64] {
        let v2 = Model::unverified(&contrary(width)).expect("a v2 net");
        assert_eq!((v2.id().version, v2.width()), (2, width as usize));
        let v3 = Model::unverified(&contrary3(width)).expect("a v3 net");
        assert_eq!((v3.id().version, v3.width()), (3, width as usize));
        assert!(!v3.reference3().expect("v3").census_inputs());
        assert!(v3.reference3().expect("v3").reads_planner());
    }
}
