use super::{predicate, scan::*, *};

fn stands(predicate: &str) -> String {
    predicate::read(&predicate.parse().unwrap()).stands()
}

fn separates(predicate: &str) -> bool {
    predicate::read(&predicate.parse().unwrap()).separates()
}

/// `(line, where, kind, name, own)` of every place.
fn read(source: &str) -> Vec<(usize, String, &'static str, String, bool)> {
    places(source)
        .unwrap()
        .into_iter()
        .map(|p| {
            let stands = p.predicate.stands();
            (p.line, stands, p.kind.word(), p.name.clone(), !p.follows())
        })
        .collect()
}

fn markers(source: &str) -> Vec<Option<Marker>> {
    places(source).unwrap().iter().map(|p| p.marker).collect()
}

#[test]
fn a_predicate_says_where_the_code_stands() {
    for (predicate, wanted) in [
        (r#"target_arch = "wasm32""#, "browser"),
        (r#"not(target_arch = "wasm32")"#, "not browser"),
        (
            r#"not(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))"#,
            "desktop",
        ),
        (r#"any(target_os = "android", target_os = "ios")"#, "phones"),
        (
            r#"not(any(target_os = "android", target_os = "ios"))"#,
            "not phones",
        ),
        (
            r#"all(feature = "dev-control", not(target_arch = "wasm32"))"#,
            "not browser",
        ),
        (r#"any(test, not(target_arch = "wasm32"))"#, "not browser"),
        (r#"all(test, not(target_arch = "wasm32"))"#, "not browser"),
        (
            r#"any(feature = "embedded-host", target_arch = "wasm32")"#,
            "browser or by feature",
        ),
        (
            r#"any(target_os = "macos", target_os = "ios")"#,
            "macos+ios",
        ),
    ] {
        assert_eq!(stands(predicate), wanted, "{predicate}");
        assert!(separates(predicate), "{predicate}");
    }
}

/// "On the desktops" is "not on a phone" in other words; one desktop against
/// the others, a feature and the processor are nobody's difference here.
#[test]
fn a_condition_counts_by_what_it_means_and_not_only_by_its_words() {
    assert!(separates(
        r#"any(windows, target_os = "macos", target_os = "linux")"#
    ));
    for predicate in [
        "windows",
        "unix",
        "test",
        "debug_assertions",
        r#"target_os = "macos""#,
        r#"not(target_os = "linux")"#,
        r#"feature = "dev-control""#,
        r#"target_arch = "aarch64""#,
    ] {
        assert!(!separates(predicate), "{predicate}");
    }
}

#[test]
fn every_form_of_a_condition_is_found_with_what_it_governs() {
    let source = r#"
#[cfg(not(target_arch = "wasm32"))]
mod central;
struct S {
    #[cfg(target_arch = "wasm32")]
    web: Web,
}
#[cfg_attr(target_os = "android", inline)]
fn f<A, B>() -> Result<A, B> {
    if cfg!(target_arch = "wasm32") {}
    spawn!((
        #[cfg(not(target_arch = "wasm32"))]
        Badge(1),
        Name,
    ));
    cfg_select! {
        target_arch = "wasm32" => { page() }
        _ => { window() }
    }
}
#[cfg(target_os = "ios")]
pub(crate) async fn g() {}
"#;
    let found: Vec<_> = read(source)
        .into_iter()
        .map(|(line, stands, kind, name, own)| {
            assert!(own, "line {line}");
            format!("{line} {stands} {kind} {name}")
        })
        .collect();
    assert_eq!(
        found,
        [
            "2 not browser mod central",
            "5 browser part web",
            "8 android attribute inline",
            "10 browser cfg! ",
            "12 not browser part Badge (…) ,",
            "17 browser code cfg_select!",
            "21 ios fn g",
        ]
    );
}

/// An import, a silenced lint, a pair's second half and a test are there
/// because of another place, and go with it.
#[test]
fn what_only_follows_another_place_is_not_counted() {
    let source = r#"
#[cfg(not(target_arch = "wasm32"))]
use native::{Job, Vault};
#[cfg_attr(target_arch = "wasm32", allow(dead_code, unused))]
fn both() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        native()
    }
    // What a page does instead.
    #[cfg(target_arch = "wasm32")]
    {
        page()
    }
}
#[cfg(test)]
mod tests {
    #[cfg(not(target_arch = "wasm32"))]
    fn helper<A, B>(_: A, _: B) {}
}
#[cfg(target_arch = "wasm32")]
fn last() {}
"#;
    let own: Vec<_> = read(source)
        .into_iter()
        .filter_map(|(line, .., own)| own.then_some(line))
        .collect();
    assert_eq!(own, [6, 21]);
}

/// Two fields side by side are two things although their conditions exclude
/// each other, and two neighbours with one condition are two as well.
#[test]
fn neighbours_are_a_pair_only_where_they_are_the_same_thing() {
    let source = r#"
struct S {
    #[cfg(not(target_arch = "wasm32"))]
    central: Option<Map<A, B>>,
    #[cfg(target_arch = "wasm32")]
    web: Web,
    #[cfg(target_arch = "wasm32")]
    page: bool,
}
"#;
    assert!(read(source).iter().all(|place| place.4));
    let pair = r#"
#[cfg(not(target_arch = "wasm32"))]
fn take() {}
#[cfg(target_arch = "wasm32")]
fn take() {}
"#;
    assert_eq!(read(pair).iter().filter(|place| place.4).count(), 1);
}

#[test]
fn a_marker_stands_on_the_place_or_directly_above_it() {
    let source = r#"
// PLATFORM(browser): a page has no files.
#[cfg(not(target_arch = "wasm32"))]
mod disk;

/// What it is for.
// PLATFORM-TODO(browser, mobile): the mixer needs its files over HTTP.
#[allow(unused)]
#[cfg(not(target_arch = "wasm32"))]
fn a() {}

let x = cfg!(target_arch = "wasm32"); // PLATFORM(browser): one thread.

// PLATFORM(browser): too far away.

#[cfg(target_arch = "wasm32")]
fn b() {}
"#;
    assert_eq!(
        markers(source),
        [
            Some(Marker::Needed),
            Some(Marker::Todo),
            Some(Marker::Needed),
            None
        ]
    );
}

/// One comment serves a pair, and a row of neighbours with one condition.
#[test]
fn a_marker_serves_the_neighbours_it_speaks_for() {
    let source = r#"
struct S {
    // PLATFORM(browser): the page holds no account.
    #[cfg(not(target_arch = "wasm32"))]
    a: A,
    #[cfg(not(target_arch = "wasm32"))]
    b: B,
    #[cfg(target_os = "ios")]
    c: C,
}
"#;
    assert_eq!(
        markers(source),
        [Some(Marker::Needed), Some(Marker::Needed), None]
    );
}

#[test]
fn a_marker_without_a_platform_or_a_reason_is_malformed() {
    let source = "// PLATFORM(wasm): why\n// PLATFORM(browser):\n// PLATFORM-TODO(ios) later\n\
                  // PLATFORM(android): fine\n/// `PLATFORM(<platform>):` in prose\nMY_PLATFORM(x);\n";
    assert_eq!(malformed_markers(source), [1, 2, 3]);
}

fn krate(source: &str) -> Crate {
    Crate {
        places: places(source)
            .unwrap()
            .into_iter()
            .map(|place| (PathBuf::from("a.rs"), place))
            .collect(),
        malformed: malformed_markers(source)
            .into_iter()
            .map(|line| (PathBuf::from("a.rs"), line))
            .collect(),
    }
}

/// The macro's arms are attributes in its arguments, and those are read.
#[test]
fn an_arm_of_cfg_if_is_a_place() {
    let found = read(
        "cfg_if::cfg_if! {\n    if #[cfg(target_arch = \"wasm32\")] {\n        page();\n    } \
         else {\n        native();\n    }\n}\n",
    );
    let stands: Vec<_> = found
        .iter()
        .map(|(_, stands, ..)| stands.as_str())
        .collect();
    assert_eq!(stands, ["browser"]);
}

/// A dependency goes with the code that needs it: it is listed, not counted.
#[test]
fn a_manifests_target_tables_are_listed_and_follow() {
    let found = super::scan::target_tables(
        "[dependencies]\na = \"1\"\n\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\n\
         b = \"1\"\n\n[target.'cfg(windows)'.build-dependencies]\nc = \"1\"\n",
    );
    let said: Vec<_> = found
        .iter()
        .map(|place| (place.line, place.predicate.stands(), place.name.as_str()))
        .collect();
    assert_eq!(said, [(4, "browser".into(), "dependencies")]);
    assert!(found.iter().all(super::scan::Place::follows));
}

/// The change that breaks a ceiling can also lift it; then it says why.
#[test]
fn a_raised_ceiling_gives_its_reason() {
    let of = |places, unmarked, raised: Option<&str>| {
        Ceilings::from([(
            "c".to_owned(),
            Ceiling {
                places,
                unmarked,
                raised: raised.map(str::to_owned),
            },
        )])
    };
    let main = of(3, 2, None);
    let says = raises(&of(4, 2, None), Some(&main));
    assert!(
        says.contains("from 3 places") && says.contains("to 4"),
        "{says}"
    );
    assert!(says.contains("raised = "), "{says}");
    assert!(!raises(&of(3, 3, Some(" ")), Some(&main)).is_empty());
    assert_eq!(raises(&of(4, 2, Some("why")), Some(&main)), "");
    assert_eq!(raises(&of(2, 2, None), Some(&main)), "");
    let told = of(4, 2, Some("why"));
    assert_eq!(raises(&told, Some(&told)), "", "nothing rose since");
    assert!(
        !raises(&of(5, 2, Some("why")), Some(&told)).is_empty(),
        "the reason on main was for the raise before"
    );
    assert_eq!(raises(&of(5, 2, Some("and why")), Some(&told)), "");
    let new = raises(&main, Some(&Ceilings::new()));
    assert!(new.contains("from 0 places"), "a new crate rises: {new}");
    assert_eq!(raises(&of(9, 9, None), None), "", "no main to compare with");
}

#[test]
fn the_ceiling_holds_from_both_sides_and_says_what_to_do() {
    let may = |places, unmarked| Tally { places, unmarked };
    let bare = krate("#[cfg(target_arch = \"wasm32\")]\nfn a() {}\n");
    assert_eq!(complaint("c", &bare, may(1, 1)), None);

    let new = complaint("c", &bare, may(1, 0)).unwrap();
    assert!(new.contains("// PLATFORM(browser): "), "{new}");
    assert!(new.contains("// PLATFORM-TODO(browser): "), "{new}");
    assert!(new.contains("list --unmarked --krate c"), "{new}");
    assert!(!new.contains("only sinks"), "{new}");

    let marked = krate("// PLATFORM(browser): why\n#[cfg(target_arch = \"wasm32\")]\nfn a() {}\n");
    assert_eq!(complaint("c", &marked, may(1, 0)), None);
    let over = complaint("c", &marked, may(0, 0)).unwrap();
    assert!(over.contains("only sinks"), "{over}");
    let slack = complaint("c", &marked, may(1, 1)).unwrap();
    assert!(slack.contains("cargo tools platform lower"), "{slack}");

    let wrong = krate("// PLATFORM(wasm): why\n");
    let says = complaint("c", &wrong, may(0, 0)).unwrap();
    assert!(says.starts_with("a.rs:1: "), "{says}");
}

#[test]
fn the_platforms_only_grow_together() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ceilings = read_ceilings(&root).unwrap();
    let mut places = 0;
    let wrong = check(&root, &ceilings, |_, have, _| places += have.places).unwrap();
    assert!(wrong.is_empty(), "\n{wrong}");
    assert!(places > 0, "the scan found nothing");
}

/// Without a `main` nothing is compared, and that is an error with its reason
/// and not the same answer as "nothing rose".
#[test]
fn a_tree_without_a_main_says_that_it_was_not_compared() {
    let dir = std::env::temp_dir().join(format!("baylee-no-main-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .arg(&dir)
        .status()
        .unwrap();
    let came = on_main(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(init.success());
    let why = came.unwrap_err().to_string();
    assert!(why.contains("merge-base"), "{why}");
}
