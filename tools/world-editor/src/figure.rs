//! Render only local templates. No content paths, model requests or world
//! writes belong here. The browser sends the visible fields of one NPC.
use axum::{
    body::Bytes,
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
};
use baylee_world_protocol::{Appearance, Item, NpcCostume, NpcRole};
use serde::Deserialize;

use super::{Data, Failure, transport, work};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Figure {
    role: NpcRole,
    appearance: Appearance,
    #[serde(default)]
    equipped: Vec<Item>,
    #[serde(default)]
    costume: NpcCostume,
}

impl Figure {
    fn bake(&self) -> Result<Vec<u8>, Failure> {
        baylee_client_world::npc_mesh(self.role, self.appearance, &self.equipped, self.costume)
            .filter(|mesh| mesh.len() <= 8 * 1024 * 1024)
            .ok_or_else(|| {
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "Die Figur hat ungültige Merkmale oder doppelt belegte Plätze.".to_owned(),
                )
            })
    }
}

pub(super) async fn preview(
    state: Data,
    headers: HeaderMap,
    body: Bytes,
) -> Result<impl IntoResponse, Failure> {
    let figure: Figure = if transport::binary(&headers) {
        baylee_world_protocol::wire::decode(&body).map_err(|_| transport::malformed())?
    } else {
        serde_json::from_slice(&body).map_err(|_| transport::malformed())?
    };
    // Dropping a browser fetch cannot cancel an already running blocking
    // worker. The worker must own the permit until the last vertex is baked.
    let permit = state.previews.clone().try_acquire_owned().map_err(|_| {
        (
            StatusCode::TOO_MANY_REQUESTS,
            "Die Vorschau ist gerade ausgelastet.".to_owned(),
        )
    })?;
    let mesh = work(move || {
        let _permit = permit;
        figure.bake()
    })
    .await?;
    Ok(([(header::CONTENT_TYPE, "application/octet-stream")], mesh))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{from_value, json};

    #[test]
    fn only_a_known_figure_with_unique_equipment_can_be_baked() {
        let mut request = json!({
            "role":"Villager",
            "appearance":Appearance::default(),
            "costume":{"species":"Owl","coat":"Oracle","trim":"Silver"}
        });
        let figure = from_value::<Figure>(request.clone()).unwrap();
        let mesh = figure.bake().unwrap();
        assert_eq!(&mesh[..4], b"BFM1");
        assert!(mesh.len() > 1024);
        request["equipped"] = json!(["Crown", "Hood"]);
        assert_eq!(
            from_value::<Figure>(request.clone())
                .unwrap()
                .bake()
                .unwrap_err()
                .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        request["equipped"] = json!([]);
        request["appearance"]["eyes"] = json!(55);
        assert!(
            from_value::<Figure>(request.clone())
                .unwrap()
                .bake()
                .is_err()
        );
        request["costume"]["mesh"] = json!("custom");
        assert!(from_value::<Figure>(request).is_err());
    }
}
