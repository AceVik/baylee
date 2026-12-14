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
        "editor.css" => (
            "text/css; charset=utf-8",
            include_bytes!("../../../web/world-editor/editor.css").as_slice(),
        ),
        "wardrobe.css" => (
            "text/css; charset=utf-8",
            include_bytes!("../../../web/world-editor/wardrobe.css").as_slice(),
        ),
        "app.js" => script!("app.js"),
        "costume.js" => script!("costume.js"),
        "emblem.js" => script!("emblem.js"),
        "preview.js" => script!("preview.js"),
        "wardrobe.js" => script!("wardrobe.js"),
        "armory.js" => script!("armory.js"),
        "construction.js" => script!("construction.js"),
        "world.js" => script!("world.js"),
        "map.js" => script!("map.js"),
        "fields.js" => script!("fields.js"),
        "draft.js" => script!("draft.js"),
        "human.png" => icon!("human.png"),
        "elf.png" => icon!("elf.png"),
        "dwarf.png" => icon!("dwarf.png"),
        "catfolk.png" => icon!("catfolk.png"),
        "vista.png" => icon!("vista.png"),
        "band.png" => icon!("band.png"),
        "boots.png" => icon!("boots.png"),
        "charm.png" => icon!("charm.png"),
        "hood.png" => icon!("hood.png"),
        "mantle.png" => icon!("mantle.png"),
        "crown.png" => icon!("crown.png"),
        "pauldrons.png" => icon!("pauldrons.png"),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([(header::CONTENT_TYPE, kind)], body).into_response()
}
