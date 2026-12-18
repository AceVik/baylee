//! CBOR for editor values. Keep project files opaque and let the existing
//! package validator handle the exact same authoring data as the JSON UI.
use axum::{
    body::Bytes,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use baylee_world_engine::PackFormat;
use baylee_world_protocol::wire;

use super::Failure;

pub(super) const CBOR: &str = "application/cbor";

pub(super) fn accepts(headers: &HeaderMap) -> bool {
    headers.get(header::ACCEPT).is_some_and(|v| v == CBOR)
}

pub(super) fn binary(headers: &HeaderMap) -> bool {
    headers.get(header::CONTENT_TYPE).is_some_and(|v| v == CBOR)
}

pub(super) fn malformed() -> Failure {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        "Ungültige Editordaten.".into(),
    )
}

pub(super) fn project(headers: &HeaderMap, body: Bytes) -> Result<Bytes, Failure> {
    if !binary(headers) {
        return Ok(body);
    }
    // Every caller feeds this into the standard pack validator before use.
    PackFormat::frame_editor_record(&body)
        .map(Bytes::from)
        .map_err(|_| malformed())
}

pub(super) fn packet(value: &impl serde::Serialize) -> Result<Response, Failure> {
    let bytes = wire::encode(value).map_err(|_| malformed())?;
    Ok(([(header::CONTENT_TYPE, CBOR)], bytes).into_response())
}

pub(super) fn text(headers: &HeaderMap, value: String) -> Result<Response, Failure> {
    if accepts(headers) {
        packet(&value)
    } else {
        Ok(value.into_response())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn editor_accepts_one_bounded_map_and_preserves_legacy_text() {
        let mut headers = HeaderMap::new();
        let json = Bytes::from_static(br#"{ "version": 2 }"#);
        assert_eq!(project(&headers, json.clone()).unwrap(), json);
        headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(CBOR));
        let starter = baylee_world_engine::STARTER_PACK;
        let source = crate::pack::import(starter).unwrap();
        let value: serde_json::Value = serde_json::from_str(&source).unwrap();
        let record = wire::encode(&value).unwrap();
        let bytes = project(&headers, record.into()).unwrap();
        let expected = crate::pack::export(source.as_bytes()).unwrap();
        assert_eq!(crate::pack::export(&bytes).unwrap(), expected);
        for invalid in [
            json,
            Bytes::from_static(b"\xa1\x67version\x02"),
            Bytes::from_static(b"\xa0\x00"),
            Bytes::from_static(b"\x80"),
        ] {
            assert!(project(&headers, invalid).is_err());
        }
        headers.insert(header::ACCEPT, HeaderValue::from_static(CBOR));
        assert_eq!(
            text(&headers, "digest".into()).unwrap().headers()[header::CONTENT_TYPE],
            CBOR
        );
    }
}
