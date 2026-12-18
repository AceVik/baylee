//! A proposal is not a seat capability. Both approvals and claims compare the
//! same revision, requester and room host under the lobby lock.
use super::{ErrorBody, HeaderMap, Json, Path, Shared, State, StatusCode, err, lobby, mcp};

/// @description An offer to run an agent on a player's device.
/// @openapi
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct McpOffer {
    /// @description Revision required to approve, dismiss or claim.
    id: String,
    /// @description Zero-based seat of the offering account.
    pub(crate) from: usize,
    /// @description Whether this is a local API adapter instead of a paired MCP companion.
    api: bool,
    /// @description Whether the host has approved this revision.
    pub(crate) approved: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Proposal {
    host: String,
    pub(crate) by: String,
    pub(crate) view: McpOffer,
}

impl Proposal {
    pub(crate) fn owned_by(&self, game: &lobby::LobbyGame, account: &str) -> bool {
        self.by == account
            && game.hosted_by(&self.host)
            && game.resumable_seat(account) == Some(self.view.from)
    }

    pub(super) fn permits(&self, game: &lobby::LobbyGame, account: &str, id: &str) -> bool {
        self.view.approved && self.view.id == id && self.owned_by(game, account)
    }
}

/// @description A new offer or a decision on an existing offer.
/// @openapi
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct McpOfferChange {
    #[expect(clippy::doc_markdown, reason = "OpenAPI literal wire values")]
    /// @description Offer a local controller, accept an offer or withdraw it.
    /// @openapi enum: [offer_mcp, offer_api, approve, dismiss]
    action: String,
    /// @description Required for approval and dismissal only.
    id: Option<String>,
}

/// @route POST /lobby/games/{id}/chairs/{seat}/mcp-offer
/// @scope public
/// @summary Propose or authorize a local agent
/// @description A seated account may offer an agent for an unoccupied casual
/// chair. Only the host approves. Either party may dismiss before assignment.
/// @tag Chairs
/// @operation-id `change_mcp_offer`
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "Game id"
/// @path-param seat: usize "Target seat counted from zero"
/// @body `$McpOfferChange`
/// @return 204: "Offer updated"
/// @return 400: `$ErrorBody` "Invalid action"
/// @return 403: `$ErrorBody` "Caller cannot make this change"
/// @return 404: `$ErrorBody` "Unknown room or chair"
/// @return 409: `$ErrorBody` "Room, chair or offer changed"
/// @return 429: `$ErrorBody` "Too many chair changes"
pub(crate) async fn change(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path((id, seat)): Path<(String, usize)>,
    Json(body): Json<McpOfferChange>,
) -> Result<StatusCode, (StatusCode, Json<ErrorBody>)> {
    let account = mcp::Reservation::authorize(&state, &headers).await?.host;
    let mut lobby = state.lobby.lock();
    let game = lobby
        .games
        .get_mut(&id)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such game"))?;
    let denied = || {
        err(
            StatusCode::FORBIDDEN,
            "only seated casual players may offer agents and only the host may approve",
        )
    };
    let conflict = || err(StatusCode::CONFLICT, "the chair or offer has changed");
    if game.state != lobby::LobbyState::Waiting {
        return Err(conflict());
    }
    if game.ranked.is_some()
        || game.lab.is_some()
        || game.world.is_some()
        || game.challenge.is_some()
    {
        return Err(denied());
    }
    let from = game.resumable_seat(&account).ok_or_else(denied)?;
    let host = game.host.as_ref().ok_or_else(denied)?;
    let chair = game
        .seats
        .get(seat)
        .filter(|_| seat < 8)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such chair"))?;
    if chair.occupied() || chair.mcp_deck_locked() {
        return Err(conflict());
    }
    let next = match (body.action.as_str(), body.id) {
        ("offer_mcp" | "offer_api", None) => {
            if &account == host {
                return Err(denied());
            }
            if chair.mcp_offer.is_some() {
                return Err(conflict());
            }
            Some(Proposal {
                by: account,
                host: host.clone(),
                view: McpOffer {
                    id: uuid::Uuid::now_v7().to_string(),
                    from,
                    api: body.action == "offer_api",
                    approved: false,
                },
            })
        }
        ("approve" | "dismiss", Some(revision)) => {
            let offer = chair
                .mcp_offer
                .as_ref()
                .filter(|o| o.view.id == revision && o.owned_by(game, &o.by))
                .ok_or_else(conflict)?;
            if &account != host && (body.action == "approve" || account != offer.by) {
                return Err(denied());
            }
            (body.action == "approve").then(|| {
                let mut next = offer.clone();
                next.view.approved = true;
                next
            })
        }
        _ => return Err(err(StatusCode::BAD_REQUEST, "invalid offer action")),
    };
    game.seats[seat].mcp_offer = next;
    drop(lobby);
    state.lobby_moved();
    Ok(StatusCode::NO_CONTENT)
}
