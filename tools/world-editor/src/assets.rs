//! Ship the web UI in this binary. No development server or filesystem route.
use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};

pub(super) async fn index() -> Html<&'static str> {
    Html(include_str!("../../../web/world-editor/index.html"))
}

pub(super) async fn file(Path(name): Path<String>) -> Response {
    const JS: &str = "text/javascript; charset=utf-8";
    macro_rules! script {
        ($name:literal) => {
            (
                JS,
                include_bytes!(concat!("../../../web/world-editor/compiled/", $name)).as_slice(),
            )
        };
    }
    macro_rules! icon {
        ($name:literal) => {
            (
                "image/png",
                include_bytes!(concat!(
                    "../../../crates/baylee-client/assets/world/icons/",
                    $name
                ))
                .as_slice(),
            )
        };
    }
    let (kind, body) = match name.as_str() {
        "complexion.rgba" => {
            // Share the desktop's generated linear texture across all
            // previews. The first bake runs outside the async executor.
            static SKIN: tokio::sync::OnceCell<Vec<u8>> = tokio::sync::OnceCell::const_new();
            let Ok(bytes) = SKIN
                .get_or_try_init(|| {
                    tokio::task::spawn_blocking(baylee_client_world::complexion_rgba)
                })
                .await
            else {
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            };
            ("application/octet-stream", bytes.as_slice())
        }
        "editor.css" => (
            "text/css; charset=utf-8",
            include_bytes!("../../../web/world-editor/editor.css").as_slice(),
        ),
        "wardrobe.css" => (
            "text/css; charset=utf-8",
            include_bytes!("../../../web/world-editor/wardrobe.css").as_slice(),
        ),
        "regions.png" => (
            "image/png",
            include_bytes!("../../../crates/baylee-client/assets/world/regions.png").as_slice(),
        ),
        "highlands.png" => (
            "image/png",
            include_bytes!("../../../crates/baylee-client/assets/world/highlands.png").as_slice(),
        ),
        "homelands-a.png" => (
            "image/png",
            include_bytes!("../../../crates/baylee-client/assets/world/homelands-a.png").as_slice(),
        ),
        "homelands-b.png" => (
            "image/png",
            include_bytes!("../../../crates/baylee-client/assets/world/homelands-b.png").as_slice(),
        ),
        "homelands-c.png" => (
            "image/png",
            include_bytes!("../../../web/world-editor/homelands-c.png").as_slice(),
        ),
        "homelands-d.png" => (
            "image/png",
            include_bytes!("../../../web/world-editor/homelands-d.png").as_slice(),
        ),
        "homelands-e.png" => (
            "image/png",
            include_bytes!("../../../web/world-editor/homelands-e.png").as_slice(),
        ),
        "AlegreyaSans-Medium.woff2" => (
            "font/woff2",
            include_bytes!("../../../web/site/fonts/AlegreyaSans-Medium.woff2").as_slice(),
        ),
        "app.js" => script!("app.js"),
        "cbor.js" => script!("cbor.js"),
        "costume.js" => script!("costume.js"),
        "emblem.js" => script!("emblem.js"),
        "preview.js" => script!("preview.js"),
        "wardrobe.js" => script!("wardrobe.js"),
        "armory.js" => script!("armory.js"),
        "balance.js" => script!("balance.js"),
        "construction.js" => script!("construction.js"),
        "world.js" => script!("world.js"),
        "map.js" => script!("map.js"),
        "landscape.js" => script!("landscape.js"),
        "labels.js" => script!("labels.js"),
        "fields.js" => script!("fields.js"),
        "draft.js" => script!("draft.js"),
        "human.png" => icon!("human.png"),
        "elf.png" => icon!("elf.png"),
        "dwarf.png" => icon!("dwarf.png"),
        "catfolk.png" => icon!("catfolk.png"),
        "foxfolk.png" => icon!("foxfolk.png"),
        "riverfolk.png" => icon!("riverfolk.png"),
        "stoneborn.png" => icon!("stoneborn.png"),
        "vampire.png" => icon!("vampire.png"),
        "vista.png" => icon!("vista.png"),
        _ => {
            let Some(key) = name.strip_suffix(".png") else {
                return StatusCode::NOT_FOUND.into_response();
            };
            let Some(item) = baylee_world_protocol::Item::ALL
                .into_iter()
                .find(|i| key.eq_ignore_ascii_case(i.key()))
            else {
                return StatusCode::NOT_FOUND.into_response();
            };
            ("image/png", baylee_client_world::item_png(item))
        }
    };
    ([(header::CONTENT_TYPE, kind)], body).into_response()
}

#[test]
fn offline_item_catalogue_matches_wearable_slots_and_server_stats() {
    use baylee_world_protocol::{Item, Slot};

    // The local editor must also work offline. Read the tuples it ships
    // and compare them to the authority rather than copying the stats here.
    let js = include_str!("../../../web/world-editor/compiled/world.js");
    let catalogue = js.split_once("export const catalogue = {").unwrap().1;
    let catalogue = catalogue.split_once("};").unwrap().0;
    let entries: Vec<_> = catalogue
        .lines()
        .filter_map(|row| row.trim().split_once(": "))
        .collect();
    assert_eq!(entries.len(), Item::ALL.len());
    for (item, (id, fields)) in Item::ALL.into_iter().zip(entries) {
        assert_eq!(id, item.key());
        let (_, slot, grade, value, life, gold): (&str, &str, &str, u16, u8, u16) =
            serde_json::from_str(fields.trim_end_matches(',')).unwrap();
        let expected = match item.slot() {
            Slot::Head => "Kopf",
            Slot::Shoulders => "Schultern",
            Slot::Neck => "Hals",
            Slot::Ring => "Hand",
            Slot::Feet => "Füße",
            Slot::Cargo if item.stackable() => "Schatz",
            Slot::Cargo => "Karte",
        };
        assert_eq!(slot, expected, "{item:?}");
        assert!(
            js.contains(&format!("{grade}: \"{}\"", item.rarity().hex())),
            "{item:?}"
        );
        assert_eq!(
            (value, life, gold),
            (item.value(), item.bonus(), item.gold_bonus()),
            "{item:?}"
        );
    }
}
