//! The event pictures of a followed table (`src/manage/looks.rs`), served to an
//! administrator as to the seats of the table, and to nobody else with the same
//! request.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;
use crate::e2e_manage::{ADMIN, COLLEAGUE, House, PLAYER};
use crate::stub_central::pictures;
use central_api::advent::table::Proof;
use central_api::advent::{AssetPage, Response};
use common::http;

const PAGE: &str = r#"{"seat":0,"kind":"sleeve","offset":0}"#;

/// A game against the house in which `key` wears the event's sleeve.
struct Worn {
    player: String,
    game: String,
    seat: String,
    _socket: common::Socket,
}

impl Worn {
    async fn by(house: &House, key: u8) -> Self {
        let player = house.plays(key);
        let (game, seat) = house.game(&player, "");
        let socket = common::dial_seat(house.port(), &game, &seat).await;
        let proof = Proof::generate().expect("random");
        let body = serde_json::json!({ "proof": proof }).to_string();
        let path = format!("/games/{game}/event-look");
        let (status, body) = http(house.port(), "POST", &path, Some(&seat), &body);
        assert_eq!(status, 204, "{body}");
        Self {
            player,
            game,
            seat,
            _socket: socket,
        }
    }

    /// What the seat itself is served.
    fn own(&self, house: &House) -> (u16, String) {
        let path = format!("/games/{}/event-art", self.game);
        http(house.port(), "POST", &path, Some(&self.seat), PAGE)
    }

    /// What `bearer` is served as an administrator.
    fn followed(&self, house: &House, bearer: &str, page: &str) -> (u16, String) {
        let path = format!("/manage/games/{}/look-art", self.game);
        http(house.port(), "POST", &path, Some(bearer), page)
    }
}

/// An administrator is served the very page the seat is. The same request, with
/// one thing different each time, is refused: by a player, by an administrator
/// who sits there, and by one Central has not vouched for lately.
#[tokio::test(flavor = "multi_thread")]
async fn an_administrator_is_served_the_picture_a_seat_wears() {
    let house = House::new("manage_look_art");
    let _agent = common::attach_agent(&house.gw).await;
    let worn = Worn::by(&house, PLAYER).await;
    let admin = house.admin();

    let (status, body) = worn.followed(&house, &admin, PAGE);
    assert_eq!(status, 200, "{body}");
    assert_eq!((status, body.clone()), worn.own(&house));
    let Response::Asset {
        page: AssetPage { asset, bytes, .. },
    } = serde_json::from_str(&body).expect("a page")
    else {
        panic!("not a page: {body}");
    };
    assert_eq!(asset, pictures::sleeve());
    assert_eq!(bytes, pictures::SLEEVE);
    let known = serde_json::json!({
        "seat": 0, "kind": "sleeve", "offset": 0, "cached": asset.digest,
    });
    let (status, body) = worn.followed(&house, &admin, &known.to_string());
    assert_eq!(status, 200, "{body}");
    assert!(matches!(
        serde_json::from_str(&body),
        Ok(Response::Cached { .. })
    ));
    // Nothing is worn there.
    let mat = PAGE.replace("sleeve", "playmat");
    assert_ne!(worn.followed(&house, &admin, &mat).0, 200);

    // A player: no session of theirs opens the administration.
    assert_eq!(worn.followed(&house, &worn.player, PAGE).0, 401);
    assert_eq!(worn.followed(&house, &worn.seat, PAGE).0, 401);
    // An administrator Central vouched for sixteen minutes ago, and a new word.
    let lapsed = house.stub.sign_in_admin(house.port(), COLLEAGUE, 16 * 60);
    assert_eq!(worn.followed(&house, &lapsed, PAGE).0, 401);
    let colleague = house.stub.sign_in_admin(house.port(), COLLEAGUE, 0);
    assert_eq!(worn.followed(&house, &colleague, PAGE).0, 200);
    // An administrator who sits there, though another reads the same picture.
    let theirs = Worn::by(&house, ADMIN).await;
    assert_eq!(theirs.own(&house).0, 200);
    assert_eq!(theirs.followed(&house, &colleague, PAGE).0, 200);
    assert_eq!(theirs.followed(&house, &admin, PAGE).0, 403);
}

/// Where nobody may follow a game, nobody reads what its seats wear either.
#[tokio::test(flavor = "multi_thread")]
async fn no_picture_is_served_where_no_game_is_followed() {
    let off = ("BAYLEE_ADMIN_WATCH", "off".to_owned());
    let house = House::with("manage_look_off", &[off]);
    let _agent = common::attach_agent(&house.gw).await;
    let worn = Worn::by(&house, PLAYER).await;
    let admin = house.admin();
    assert_eq!(worn.own(&house).0, 200, "the seat reads its own");
    assert_eq!(worn.followed(&house, &admin, PAGE).0, 403);
    let looks = format!("/manage/games/{}/looks", worn.game);
    assert_eq!(house.get(Some(&admin), &looks).0, 404);
    assert_eq!(house.get(Some(&admin), "/manage/overview").0, 200);
}
