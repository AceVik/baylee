//! What the gateway remembers, and how it asks.
//!
//! Accounts, sessions, decks, confirmation links and client preferences, in
//! PostgreSQL through [`baylee_db`]. This module is the only
//! place in the gateway that knows there is a database: every route calls a
//! function here and gets a plain struct back.
//!
//! # The types are the wire, not the schema
//!
//! `Account::id` is a `String` and `Account::created_at` is unix seconds,
//! while the columns behind them are a `uuid` and a `timestamptz`. That is
//! deliberate and is the seam this module exists to hold. Those two shapes
//! are what the client parses — `DeckSummary`, `GameSummary` and the lobby's
//! JSON all read them — so a change of storage that changed them would be a
//! protocol change wearing a migration's clothes. The conversion happens
//! here, at the edge, in four small functions nobody else calls.
//!
//! # What stopped being possible
//!
//! Registering used to read "is this address taken", decide, and then write,
//! with nothing in between to stop two requests doing it at once. The
//! uniqueness now lives in the index, so the second writer is refused by the
//! database rather than by a check it had already passed.

use crate::auth;
use anyhow::Result;
use baylee_db::entity::account::Entity as Accounts;
use baylee_db::entity::client_settings::Entity as Settings;
use baylee_db::entity::deck::Entity as Decks;
use baylee_db::entity::deck_version::Entity as DeckVersions;
use baylee_db::entity::session_token::Entity as Sessions;
use baylee_db::entity::upload::Entity as Uploads;
use baylee_db::entity::{account, deck, deck_version, session_token, upload};
use sea_orm::{
    ActiveValue::{NotSet, Set},
    ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    QueryOrder, Statement, TransactionTrait,
    sea_query::{Expr, OnConflict},
};
use std::collections::{BTreeSet, HashMap, HashSet};
use time::OffsetDateTime;
use uuid::Uuid;

pub(crate) mod deck_export;

/// What asking to play as a guest supplies (#269): a name to be seen by and
/// a language, and nothing to sign in with.
#[derive(Clone, Debug)]
pub struct NewGuest {
    /// Display name shown in the lobby: `Guest` unless the player chose one.
    pub display_name: String,
    /// Created at (unix seconds).
    pub created_at: u64,
    /// The language it asked in.
    pub lang: String,
}

/// A registered account. It signs in with its username, which only its
/// owner is ever shown; the display name is shown to other players.
#[derive(Clone, Debug)]
pub struct Account {
    /// Account id (`UUIDv7`).
    pub id: String,
    /// The e-mail address as it was typed, if the account has one. Unique
    /// regardless of case: the database indexes `lower(email)`.
    pub email: Option<String>,
    /// The name it signs in with (#269). Private to its owner.
    pub username: Option<String>,
    /// Display name shown in the lobby. Not unique — [`Account::tag`] is.
    pub display_name: String,
    /// The discriminator, handed out by the database. See [`crate::handle`].
    pub tag: i32,
    /// A guest (#269): no username, no password, and gone with its session.
    pub guest: bool,
    /// An admin reset its password before the cutover (beta.8), and it never
    /// chose its own; no session of it is admitted (`moderation::admit`).
    pub must_change_password: bool,
    /// The ban an admin set on it, in force or lapsed; see
    /// [`Account::ban_in_force`].
    pub ban: Option<Ban>,
}

impl Account {
    /// Its ban, if one is in force at `now` (unix seconds).
    #[must_use]
    pub fn ban_in_force(&self, now: u64) -> Option<&Ban> {
        self.ban.as_ref().filter(|ban| ban.in_force(now))
    }
}

/// A ban an admin set on an account (beta.8,
/// `docs/protocol/administration.md` §"Acting on an account").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ban {
    /// Why, in the admin's words: what the player is shown.
    pub reason: String,
    /// Until when (unix seconds); `None` for good.
    pub until: Option<u64>,
    /// Since when.
    pub at: u64,
    /// Which admin, as the console named them.
    pub by: String,
}

impl Ban {
    /// Whether it still holds at `now`: a ban whose end has passed is none.
    #[must_use]
    pub fn in_force(&self, now: u64) -> bool {
        self.until.is_none_or(|until| until > now)
    }

    /// The ban on `row`, in force or not.
    fn of(row: &account::Model) -> Option<Self> {
        Some(Self {
            reason: row.ban_reason.clone()?,
            until: row.banned_until.map(secs),
            at: row.banned_at.map_or(0, secs),
            by: row.banned_by.clone().unwrap_or_default(),
        })
    }
}

/// Whose a live session is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// What the session is known by for as long as it lives
    /// ([`crate::sessions::Key`]): what a socket ticket or a chair remembers,
    /// because a Central session's bearer changes under them.
    pub key: Vec<u8>,
    /// The account it signs in.
    pub account_id: String,
    /// Whether that account is a guest's, which is what decides how long the
    /// session lives ([`auth::Lifetime`]) and what it may do.
    pub guest: bool,
    /// The account's ban, when one is in force: the session is refused
    /// with it ([`crate::authed_session`]). A banned registered account has
    /// no sessions left; a banned guest keeps its own, which is the guest.
    pub ban: Option<Ban>,
    /// The account must choose a new password before anything else. Its
    /// sessions went when the password was reset, so this is only ever a
    /// session that slipped in between.
    pub must_change_password: bool,
    /// Whether its account accepted the terms in force, as Baylee Central
    /// said for a Central-bound session; a local session is always
    /// [`crate::terms::Standing::Accepted`] (its acceptance is advisory).
    pub terms: crate::terms::Standing,
    /// Whether Baylee Central signed it in (`central.rs`).
    pub central: bool,
}

/// What saving a new deck supplies: everything but the id, which the
/// database mints.
#[derive(Clone, Debug)]
pub struct NewDeck {
    /// Whose deck it is.
    pub account_id: String,
    /// What the player called it.
    pub name: String,
    /// What it plays (`commander`, `freeform`, …).
    pub format: String,
    /// What the deck is for, in its owner's words.
    pub description: Option<String>,
    /// The deck this one was copied from, and which of its versions — both
    /// or neither, because half an answer names a deck without saying what
    /// of it was taken.
    pub origin: Option<(String, i32)>,
    /// The main deck, as `"N Card Name"` rows.
    pub cards: Vec<String>,
    /// The sideboard, in the same spelling.
    pub sideboard: Vec<String>,
    /// The commanders — none, one, or two under the partner rule.
    pub commanders: Vec<String>,
    /// Image id of the sleeve.
    pub sleeve: Option<String>,
    /// Image id of the playmat.
    pub playmat: Option<String>,
    /// Last written (unix seconds).
    pub updated_at: u64,
}

/// A player's deck (card names; resolved against the registry at use).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Deck {
    /// Deck id (`UUIDv7`).
    pub id: String,
    /// Owning account id — empty for a deck nobody owns, which is every
    /// kind but `account`.
    pub account_id: String,
    /// Stored rows are `account`, `preconstructed` or `house`. A private
    /// snapshot attached only to a room uses `submitted` and a room-local ID.
    pub kind: String,
    /// Deck name.
    pub name: String,
    /// What it plays (`commander`, `freeform`, …).
    pub format: String,
    /// What the deck is for, in its owner's words.
    pub description: Option<String>,
    /// The deck this one was copied from, and which of its versions.
    pub origin: Option<(String, i32)>,
    /// The version the cards below are. Every save that changes them leaves
    /// the state it replaced behind and raises this by one.
    pub version: i32,
    /// Card lines (`"N Card Name"`).
    pub cards: Vec<String>,
    /// Sideboard lines, in the same form. Cards outside the game a seat may
    /// reach; never shuffled into the library.
    pub sideboard: Vec<String>,
    /// The deck's commanders: none, one, or two under the partner rule
    /// (CR 702.124).
    pub commanders: Vec<String>,
    /// Image id of the sleeve this deck's cards show face-down. `None` means
    /// the client draws its own generated back.
    pub sleeve: Option<String>,
    /// Image id of the playmat this deck's seat plays on.
    pub playmat: Option<String>,
    /// Last update (unix seconds).
    pub updated_at: u64,
    /// Whether the shared listing offers it. A precon that stopped being
    /// playable is kept but withdrawn, and a copy of it is refused; a
    /// player's own deck is always `true`.
    pub offered: bool,
}

// ---------------------------------------------------------- the two edges

/// Unix seconds as a timestamp.
fn at(seconds: u64) -> OffsetDateTime {
    i64::try_from(seconds)
        .ok()
        .and_then(|s| OffsetDateTime::from_unix_timestamp(s).ok())
        .unwrap_or(OffsetDateTime::UNIX_EPOCH)
}

/// A timestamp as unix seconds. Negative is before 1970 and is clamped
/// rather than wrapped: there is no field here a pre-epoch value would be
/// meaningful in, and `u64::MAX` seconds from now is a worse answer than
/// zero.
fn secs(at: OffsetDateTime) -> u64 {
    u64::try_from(at.unix_timestamp()).unwrap_or(0)
}

/// A stored id as the gateway hands it around.
fn id(uuid: Uuid) -> String {
    uuid.to_string()
}

/// A handed-around id as the database wants it.
///
/// Answers `None` for anything that is not a `UUID`, which is how a route
/// that was given a deck id out of a URL refuses it: a malformed id is a
/// deck that does not exist, not a query that fails.
fn uuid(raw: &str) -> Option<Uuid> {
    Uuid::parse_str(raw).ok()
}

impl From<account::Model> for Account {
    fn from(row: account::Model) -> Self {
        let ban = Ban::of(&row);
        Self {
            id: id(row.id),
            email: row.email,
            username: row.username,
            display_name: row.display_name,
            tag: row.tag,
            guest: row.guest,
            ban,
            must_change_password: row.must_change_password,
        }
    }
}

impl From<deck::Model> for Deck {
    fn from(row: deck::Model) -> Self {
        Self {
            id: id(row.id),
            // A deck nobody owns carries no account, and the empty string is
            // what "nobody" reads as on this side — every route that cares
            // compares it against the account asking, and no account has an
            // empty id.
            account_id: row.account_id.map_or_default(id),
            kind: row.kind,
            name: row.name,
            // A format stored under a second name is one format from here on.
            format: baylee_cards::formats::canonical_format(&row.format).to_owned(),
            description: row.description,
            // Both halves or neither: the column pair can hold one without
            // the other and that would be an origin nobody can read.
            origin: row
                .copied_from
                .zip(row.copied_version)
                .map(|(deck, version)| (id(deck), version)),
            version: row.version,
            cards: row.cards,
            sideboard: row.sideboard,
            commanders: row.commanders,
            sleeve: row.sleeve,
            playmat: row.playmat,
            updated_at: secs(row.updated_at),
            offered: row.offered,
        }
    }
}

/// One state a deck used to hold.
#[derive(Clone, Debug)]
pub struct DeckVersion {
    /// Which version it was.
    pub version: i32,
    /// The main deck it held.
    pub cards: Vec<String>,
    /// The sideboard it held.
    pub sideboard: Vec<String>,
    /// The commanders it had.
    pub commanders: Vec<String>,
    /// What the change that replaced it was called.
    pub summary: Option<String>,
    /// When it stopped being current (unix seconds).
    pub superseded_at: u64,
}

impl From<deck_version::Model> for DeckVersion {
    fn from(row: deck_version::Model) -> Self {
        Self {
            version: row.version,
            cards: row.cards,
            sideboard: row.sideboard,
            commanders: row.commanders,
            summary: row.summary,
            superseded_at: secs(row.superseded_at),
        }
    }
}

/// One account by id, or `None`.
///
/// # Errors
///
/// If the database refuses.
pub async fn account(db: &DatabaseConnection, account_id: &str) -> Result<Option<Account>> {
    let Some(id) = uuid(account_id) else {
        return Ok(None);
    };
    Ok(Accounts::find_by_id(id).one(db).await?.map(Into::into))
}

/// Handles for a set of account ids, for the lobby's rosters.
///
/// `Alice#af03`, not `Alice`: a display name is no longer unique, so a
/// roster of bare names would put two people called Alice at one table with
/// nothing between them. This is the only place the two halves are joined —
/// every roster and every `GameSetup` goes through here, and nothing below
/// the gateway ever learns that a tag exists.
///
/// One query rather than one per seat: a full table at eight chairs was eight
/// round trips to name eight people.
///
/// # Errors
///
/// If the database refuses.
pub async fn display_names(
    db: &DatabaseConnection,
    wanted: impl IntoIterator<Item = String>,
) -> Result<HashMap<String, String>> {
    Ok(names_and_guests(db, wanted).await?.0)
}

/// As [`display_names`], and which of them are guests.
///
/// # Errors
///
/// If the database refuses.
pub async fn names_and_guests(
    db: &DatabaseConnection,
    wanted: impl IntoIterator<Item = String>,
) -> Result<(HashMap<String, String>, HashSet<String>)> {
    let ids: Vec<Uuid> = wanted.into_iter().filter_map(|w| uuid(&w)).collect();
    if ids.is_empty() {
        return Ok((HashMap::new(), HashSet::new()));
    }
    let rows = Accounts::find()
        .filter(account::Column::Id.is_in(ids))
        .all(db)
        .await?;
    let guests = rows.iter().filter(|r| r.guest).map(|r| id(r.id)).collect();
    let names = rows
        .into_iter()
        .map(|row| {
            (
                id(row.id),
                crate::handle::handle(&row.display_name, row.tag),
            )
        })
        .collect();
    Ok((names, guests))
}

/// The account a tag names, for a player looking somebody up.
///
/// # Errors
///
/// If the database refuses.
pub async fn account_by_tag(db: &DatabaseConnection, tag: i32) -> Result<Option<Account>> {
    Ok(Accounts::find()
        .filter(account::Column::Tag.eq(tag))
        .one(db)
        .await?
        .map(Into::into))
}

/// Make a guest and its one session, answering the account (#269).
///
/// Together, in one transaction: the session is the only way into a guest,
/// so a guest written without one would be an account nobody can reach —
/// which is exactly what [`purge_guests`] deletes.
///
/// # Errors
///
/// If the database refuses.
pub async fn create_guest(
    db: &DatabaseConnection,
    new: NewGuest,
    token_hash: Vec<u8>,
    expires_at: u64,
) -> Result<Account> {
    let txn = db.begin().await?;
    let made = Accounts::insert(account::ActiveModel {
        id: NotSet,
        email: Set(None),
        username: Set(None),
        username_key: Set(None),
        display_name: Set(new.display_name),
        tag: NotSet,
        created_at: Set(at(new.created_at)),
        confirmed_at: Set(None),
        lang: Set(new.lang),
        guest: Set(true),
        terms_version: Set(None),
        terms_accepted_at: Set(None),
        must_change_password: Set(false),
        banned_at: Set(None),
        banned_until: Set(None),
        ban_reason: Set(None),
        banned_by: Set(None),
    })
    .exec_with_returning(&txn)
    .await?;
    Sessions::insert(session_token::ActiveModel {
        token_hash: Set(token_hash),
        account_id: Set(made.id),
        expires_at: Set(at(expires_at)),
    })
    .exec(&txn)
    .await?;
    txn.commit().await?;
    Ok(made.into())
}

/// How many guests there are, which is how many a session still leads to,
/// give or take the ones the next sweep deletes.
///
/// # Errors
///
/// If the database refuses.
pub async fn guest_count(db: &DatabaseConnection) -> Result<u64> {
    Ok(Accounts::find()
        .filter(account::Column::Guest.eq(true))
        .count(db)
        .await?)
}

/// How many decks `account_id` keeps.
///
/// # Errors
///
/// If the database refuses.
pub async fn deck_count(db: &DatabaseConnection, account_id: &str) -> Result<u64> {
    let Some(account) = uuid(account_id) else {
        return Ok(0);
    };
    Ok(Decks::find()
        .filter(deck::Column::AccountId.eq(account))
        .count(db)
        .await?)
}

/// What deleting accounts took (#292): the accounts, spelled as the lobby
/// and the sessions spell them, and every picture one of them claimed. A
/// picture here may still be claimed by somebody else ([`let_go`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gone {
    /// The deleted accounts' ids.
    pub accounts: Vec<String>,
    /// The ids of the pictures they claimed.
    pub pictures: Vec<String>,
}

impl From<baylee_db::accounts::Gone> for Gone {
    fn from(gone: baylee_db::accounts::Gone) -> Self {
        Self {
            accounts: gone.accounts.iter().map(Uuid::to_string).collect(),
            pictures: gone.pictures,
        }
    }
}

/// Delete every guest no live session leads to any more, or only `only`,
/// answering what went (#269). The account is gone with its decks and
/// preferences: [`baylee_db::guests::purge`].
///
/// # Errors
///
/// If the database refuses.
pub async fn purge_guests(db: &DatabaseConnection, now: u64, only: Option<&str>) -> Result<Gone> {
    let only = match only {
        None => None,
        Some(account_id) => match uuid(account_id) {
            Some(account_id) => Some(account_id),
            None => return Ok(Gone::default()),
        },
    };
    Ok(baylee_db::guests::purge(db, at(now), only).await?.into())
}

/// Delete one account and everything it owns (#292), answering what went:
/// [`baylee_db::accounts::delete`].
///
/// # Errors
///
/// If the database refuses.
pub async fn delete_account(db: &DatabaseConnection, account_id: &str) -> Result<Gone> {
    let Some(account) = uuid(account_id) else {
        return Ok(Gone::default());
    };
    Ok(baylee_db::accounts::delete(db, account).await?.into())
}

/// Whether nobody claims the picture `image_id` any more (#292), and if so,
/// takes it off every deck that still names it, so that no deck points at a
/// file about to go. A player's deck names that player's own pictures,
/// claimed when uploaded or by the migration's backfill, so what this finds
/// is a deck of nobody's, or one given an id its player never uploaded.
///
/// # Errors
///
/// If the database refuses.
pub async fn let_go(db: &DatabaseConnection, image_id: &str) -> Result<bool> {
    let claimed = Uploads::find()
        .filter(upload::Column::ImageId.eq(image_id))
        .count(db)
        .await?
        > 0;
    if claimed {
        return Ok(false);
    }
    for column in [deck::Column::Sleeve, deck::Column::Playmat] {
        Decks::update_many()
            .col_expr(column, Expr::value(Option::<String>::None))
            .filter(column.eq(image_id))
            .exec(db)
            .await?;
    }
    Ok(true)
}

/// Every stored picture something still claims (#301): an owner, or a deck
/// that shows it ([`baylee_db::pictures::claimed`]).
///
/// # Errors
///
/// If the database refuses.
pub async fn claimed_pictures(db: &DatabaseConnection) -> Result<BTreeSet<String>> {
    Ok(baylee_db::pictures::claimed(db).await?)
}

/// Records that `account_id` owns the stored picture `image_id` (#292).
///
/// A picture is stored once however many players upload it, so this is one
/// row per owner, and the same owner uploading it again changes nothing.
///
/// # Errors
///
/// If the database refuses.
pub async fn own_upload(
    db: &DatabaseConnection,
    image_id: &str,
    account_id: &str,
    kind: &str,
) -> Result<()> {
    let Some(account) = uuid(account_id) else {
        return Ok(());
    };
    Uploads::insert(upload::ActiveModel {
        image_id: Set(image_id.to_owned()),
        account_id: Set(account),
        kind: Set(kind.to_owned()),
        created_at: Set(OffsetDateTime::now_utc()),
    })
    .on_conflict(
        OnConflict::columns([upload::Column::ImageId, upload::Column::AccountId])
            .do_nothing()
            .to_owned(),
    )
    .exec_without_returning(db)
    .await?;
    Ok(())
}

/// Whether `account_id` uploaded the picture `image_id` (#292).
///
/// # Errors
///
/// If the database refuses.
pub async fn claims_upload(
    db: &DatabaseConnection,
    image_id: &str,
    account_id: &str,
) -> Result<bool> {
    let Some(account) = uuid(account_id) else {
        return Ok(false);
    };
    Ok(Uploads::find()
        .filter(upload::Column::ImageId.eq(image_id))
        .filter(upload::Column::AccountId.eq(account))
        .count(db)
        .await?
        > 0)
}

/// Resolve a bearer token to whose session it is, sliding the expiry.
///
/// # Why the renewal is not on every request
///
/// The file-backed version bumped `expires_at` each time a token was seen,
/// which cost nothing because the whole store was already in memory. Against
/// a database it is an `UPDATE` per authenticated request — every deck list,
/// every lobby poll, every settings read — to move a deadline that is twelve
/// hours away.
///
/// So it renews only once [`auth::Lifetime::renew_every`] has passed since
/// the last renewal: six hours for an account's session, a day for a
/// guest's. A session is still kept alive by use, which is the whole point
/// of a sliding expiry, and the write happens once per that interval instead
/// of once per request. The cost is stated rather than hidden: a token that
/// is used constantly and then abandoned lapses up to that interval earlier
/// than it would have, which is the direction an error should go.
///
/// The account is read with the session, in the same statement, because
/// which lifetime applies is the account's to say.
///
/// # Errors
///
/// If the database refuses.
/// Resolve a session known only by its digest: what a lobby
/// socket's ticket remembers of the session that asked for it (#294), so
/// the upgrade can ask whether it still stands without the token itself
/// having been kept anywhere.
///
/// # Errors
///
/// If the database refuses.
pub async fn resolve_digest(
    db: &DatabaseConnection,
    hash: Vec<u8>,
    now: u64,
) -> Result<Option<Session>> {
    let Some((row, owner)) = Sessions::find_by_id(hash.clone())
        .find_also_related(Accounts)
        .one(db)
        .await?
    else {
        return Ok(None);
    };
    let expires = secs(row.expires_at);
    if expires < now {
        Sessions::delete_by_id(hash).exec(db).await?;
        return Ok(None);
    }

    let guest = owner.as_ref().is_some_and(|account| account.guest);
    let ban = owner
        .as_ref()
        .and_then(Ban::of)
        .filter(|ban| ban.in_force(now));
    let must_change_password = owner
        .as_ref()
        .is_some_and(|account| account.must_change_password);
    let lifetime = auth::Lifetime::of(guest);
    // A refused session is not kept alive by being refused: a banned
    // guest's lapses as an unused one does, and the guest goes with it.
    if ban.is_none() && lifetime.renews(expires.saturating_sub(now)) {
        Sessions::update_many()
            .col_expr(
                session_token::Column::ExpiresAt,
                Expr::value(at(now + lifetime.ttl.as_secs())),
            )
            .filter(session_token::Column::TokenHash.eq(hash.clone()))
            .exec(db)
            .await?;
    }
    Ok(Some(Session {
        key: hash,
        account_id: id(row.account_id),
        guest,
        ban,
        must_change_password,
        terms: crate::terms::Standing::Accepted,
        central: false,
    }))
}

/// Sign one session out, answering whose it was.
///
/// # Errors
///
/// If the database refuses.
pub async fn drop_token(db: &DatabaseConnection, token: &str) -> Result<Option<String>> {
    let hash = auth::token_digest(token);
    let owner = Sessions::find_by_id(hash.clone())
        .one(db)
        .await?
        .map(|row| id(row.account_id));
    Sessions::delete_by_id(hash).exec(db).await?;
    Ok(owner)
}

/// Remove every lapsed session, answering how many went.
///
/// One `DELETE ... WHERE expires_at <= $1` on the index the migration made
/// for it, instead of the whole map walked in memory.
///
/// # Errors
///
/// If the database refuses.
pub async fn sweep_tokens(db: &DatabaseConnection, now: u64) -> Result<u64> {
    Ok(Sessions::delete_many()
        .filter(session_token::Column::ExpiresAt.lte(at(now)))
        .exec(db)
        .await?
        .rows_affected)
}

// -------------------------------------------------------- confirmations

/// Remove every expired confirmation link, answering how many went (#293).
///
/// # Errors
///
/// If the database refuses.
pub async fn sweep_confirmations(db: &DatabaseConnection, now: u64) -> Result<u64> {
    Ok(baylee_db::confirmations::sweep(db, at(now)).await?)
}

/// One account's decks, newest first.
///
/// # Errors
///
/// If the database refuses.
pub async fn decks_of(db: &DatabaseConnection, account_id: &str) -> Result<Vec<Deck>> {
    let Some(id) = uuid(account_id) else {
        return Ok(Vec::new());
    };
    Ok(Decks::find()
        .filter(deck::Column::AccountId.eq(id))
        .order_by_desc(deck::Column::UpdatedAt)
        .all(db)
        .await?
        .into_iter()
        .map(Into::into)
        .collect())
}

/// One deck by id.
///
/// # Errors
///
/// If the database refuses.
pub async fn deck(db: &DatabaseConnection, deck_id: &str) -> Result<Option<Deck>> {
    let Some(id) = uuid(deck_id) else {
        return Ok(None);
    };
    Ok(Decks::find_by_id(id).one(db).await?.map(Into::into))
}

/// Several decks by id, in one query.
///
/// Used where a table's seats each name one: a rematch reads every played
/// deck at once rather than once per chair.
///
/// # Errors
///
/// If the database refuses.
pub async fn decks_by_id(
    db: &DatabaseConnection,
    wanted: impl IntoIterator<Item = String>,
) -> Result<HashMap<String, Deck>> {
    let ids: Vec<Uuid> = wanted.into_iter().filter_map(|w| uuid(&w)).collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(Decks::find()
        .filter(deck::Column::Id.is_in(ids))
        .all(db)
        .await?
        .into_iter()
        .map(|row| (id(row.id), row.into()))
        .collect())
}

/// Save a new deck and answer with the id the database gave it.
///
/// Separate from [`put_deck`] because the two are different statements once
/// the id is the database's: this one inserts and reads the key back, and
/// `put_deck` is the upsert that an edit of an existing deck goes through.
/// One function doing both would have to decide which it was by looking at
/// whether an id was set, which is exactly the "is it there yet" reasoning
/// the id moved to the database to be rid of.
///
/// # Errors
///
/// If the database refuses.
pub async fn create_deck(db: &DatabaseConnection, new: NewDeck) -> Result<Option<String>> {
    let Some(account_id) = uuid(&new.account_id) else {
        return Ok(None);
    };
    let (copied_from, copied_version) = match new.origin {
        Some((deck, version)) => (uuid(&deck), Some(version)),
        None => (None, None),
    };
    let made = Decks::insert(deck::ActiveModel {
        id: NotSet,
        account_id: Set(Some(account_id)),
        // This route is a player saving their own deck, and that is the only
        // thing it can make. A house or preconstructed deck is seeded, not
        // posted, so `kind` is not something a request may choose — a route
        // that took it would let any account publish a deck to everybody.
        kind: Set(deck::KIND_ACCOUNT.to_string()),
        name: Set(new.name),
        format: Set(new.format),
        description: Set(new.description),
        copied_from: Set(copied_from),
        copied_version: Set(copied_version),
        version: Set(1),
        cards: Set(new.cards),
        sideboard: Set(new.sideboard),
        commanders: Set(new.commanders),
        sleeve: Set(new.sleeve),
        playmat: Set(new.playmat),
        updated_at: Set(at(new.updated_at)),
        // A player's deck: no sync wrote it, and nothing withdraws it.
        source: Set(None),
        offered: Set(true),
    })
    .exec_with_returning(db)
    .await?;
    Ok(Some(id(made.id)))
}

/// How many past states of a deck are kept: the newest ones. Every save a
/// player makes is free, so what they leave behind has to end somewhere.
pub const DECK_HISTORY: i32 = 50;

/// Write a deck, replacing one of the same id, and leave what it held
/// behind.
///
/// The history is written **here** and not by a route, because a save that
/// forgot to archive would be a change nobody can roll back and nothing
/// would say so. One transaction: read what is there, copy it into
/// `deck_version` under the version number it was, write the new state one
/// version higher, and let go of what is now older than [`DECK_HISTORY`].
///
/// A save that changes nothing about the cards writes no version. Renaming a
/// deck, describing it or picking a new sleeve is not an edit anybody wants
/// to undo, and a row for each of those would bury the ones that are — see
/// [`deck::Model::same_cards`].
///
/// `summary` is what the change was called, in the words of whoever made it.
///
/// # Errors
///
/// If the database refuses.
pub async fn put_deck(db: &DatabaseConnection, saved: Deck, summary: Option<String>) -> Result<()> {
    put_deck_versioned(db, saved, summary, true)
        .await
        .map(|_| ())
}

/// [`put_deck`], answering whether the history grew; with `versioned` false
/// the current version is updated where it stands and it never does.
///
/// That is how a builder session is one entry: it saves with `versioned`
/// until an answer says a state was kept, and in place from then on. What a
/// row holds is only ever read from the deck here, in this transaction, so
/// no body can write into the history, and the state a session started from
/// is kept before anything can overwrite it.
///
/// # Errors
///
/// If the database refuses.
pub async fn put_deck_versioned(
    db: &DatabaseConnection,
    saved: Deck,
    summary: Option<String>,
    versioned: bool,
) -> Result<bool> {
    let Some(id) = uuid(&saved.id) else {
        return Ok(false);
    };
    let account_id = uuid(&saved.account_id);
    let (copied_from, copied_version) = match &saved.origin {
        Some((deck, version)) => (uuid(deck), Some(*version)),
        None => (None, None),
    };

    let tx = db.begin().await?;
    let before = Decks::find_by_id(id).one(&tx).await?;
    let archived = versioned
        && before
            .as_ref()
            .is_some_and(|row| !row.same_cards(&saved.cards, &saved.sideboard, &saved.commanders));
    let version = match &before {
        Some(row) if archived => {
            DeckVersions::insert(deck_version::ActiveModel {
                deck_id: Set(id),
                version: Set(row.version),
                cards: Set(row.cards.clone()),
                sideboard: Set(row.sideboard.clone()),
                commanders: Set(row.commanders.clone()),
                summary: Set(summary),
                superseded_at: Set(at(saved.updated_at)),
            })
            .exec(&tx)
            .await?;
            DeckVersions::delete_many()
                .filter(deck_version::Column::DeckId.eq(id))
                .filter(deck_version::Column::Version.lte(row.version - DECK_HISTORY))
                .exec(&tx)
                .await?;
            // No `ON CONFLICT`: the primary key is `(deck_id, version)`, so
            // two saves racing on one deck make the second one fail here
            // rather than quietly writing a second past for the same number.
            row.version + 1
        }
        Some(row) => row.version,
        None => 1,
    };

    Decks::insert(deck::ActiveModel {
        id: Set(id),
        account_id: Set(account_id),
        kind: Set(saved.kind),
        name: Set(saved.name),
        format: Set(saved.format),
        description: Set(saved.description),
        copied_from: Set(copied_from),
        copied_version: Set(copied_version),
        version: Set(version),
        cards: Set(saved.cards),
        sideboard: Set(saved.sideboard),
        commanders: Set(saved.commanders),
        sleeve: Set(saved.sleeve),
        playmat: Set(saved.playmat),
        updated_at: Set(at(saved.updated_at)),
        // Left to the database, and left out of the update below: a save is
        // a player's, and whether a deck is synced or offered is the sync's.
        source: NotSet,
        offered: NotSet,
    })
    .on_conflict(
        OnConflict::column(deck::Column::Id)
            .update_columns([
                deck::Column::Name,
                deck::Column::Format,
                deck::Column::Description,
                deck::Column::Version,
                deck::Column::Cards,
                deck::Column::Sideboard,
                deck::Column::Commanders,
                deck::Column::Sleeve,
                deck::Column::Playmat,
                deck::Column::UpdatedAt,
            ])
            .to_owned(),
    )
    .exec(&tx)
    .await?;
    tx.commit().await?;
    Ok(archived)
}

/// One deck's history, newest first — the last [`DECK_HISTORY`] states it no
/// longer holds.
///
/// The current cards are not in it; they are on the deck itself, at
/// [`Deck::version`]. A caller drawing a timeline puts the deck at the top
/// and these underneath it.
///
/// # Errors
///
/// If the database refuses.
pub async fn deck_history(db: &DatabaseConnection, deck_id: &str) -> Result<Vec<DeckVersion>> {
    let Some(id) = uuid(deck_id) else {
        return Ok(Vec::new());
    };
    Ok(DeckVersions::find()
        .filter(deck_version::Column::DeckId.eq(id))
        .order_by_desc(deck_version::Column::Version)
        .all(db)
        .await?
        .into_iter()
        .map(Into::into)
        .collect())
}

/// One superseded state of one deck.
///
/// # Errors
///
/// If the database refuses.
pub async fn deck_at_version(
    db: &DatabaseConnection,
    deck_id: &str,
    version: i32,
) -> Result<Option<DeckVersion>> {
    let Some(id) = uuid(deck_id) else {
        return Ok(None);
    };
    Ok(DeckVersions::find_by_id((id, version))
        .one(db)
        .await?
        .map(Into::into))
}

/// The decks that belong to nobody and are offered: what the house
/// publishes and what came in a box, never a precon the build withdrew.
///
/// Its own query rather than a filter on [`decks_of`], because it is a
/// different question with a different index — `deck_account_recent` is on
/// `account_id`, which is null for every row this asks about. The query is
/// [`baylee_db::precons::shared_decks`], where the precon sync's tests read
/// it too.
///
/// # Errors
///
/// If the database refuses.
pub async fn shared_decks(db: &DatabaseConnection) -> Result<Vec<Deck>> {
    Ok(baylee_db::precons::shared_decks(db)
        .await?
        .into_iter()
        .map(Into::into)
        .collect())
}

/// Delete one of an account's decks, answering whether it was theirs to
/// delete.
///
/// The ownership is part of the `DELETE` rather than a read before it: a
/// check and then a write is two statements another request can slip
/// between, and this way the row is only ever removed by the account that
/// owns it.
///
/// # Errors
///
/// If the database refuses.
pub async fn delete_deck(db: &DatabaseConnection, deck_id: &str, account_id: &str) -> Result<bool> {
    let (Some(id), Some(owner)) = (uuid(deck_id), uuid(account_id)) else {
        return Ok(false);
    };
    Ok(Decks::delete_many()
        .filter(deck::Column::Id.eq(id))
        .filter(deck::Column::AccountId.eq(owner))
        .exec(db)
        .await?
        .rows_affected
        > 0)
}

// ---------------------------------------------------------------- terms

/// Records that an account accepted this version of the terms of use, now.
///
/// # Errors
///
/// If the database refuses.
pub async fn accept_terms(db: &DatabaseConnection, account_id: &str, version: &str) -> Result<()> {
    let Some(id) = uuid(account_id) else {
        return Ok(());
    };
    Accounts::update_many()
        .col_expr(account::Column::TermsVersion, Expr::value(version))
        .col_expr(
            account::Column::TermsAcceptedAt,
            Expr::value(OffsetDateTime::now_utc()),
        )
        .filter(account::Column::Id.eq(id))
        .exec(db)
        .await?;
    Ok(())
}

// ----------------------------------------------- an admin's acts (beta.8)

/// Every session of `account`, signed out: a ban revokes them
/// (`docs/protocol/administration.md` §"Acting on an account").
pub(crate) async fn drop_sessions_of<C: ConnectionTrait>(db: &C, account: Uuid) -> Result<u64> {
    Ok(Sessions::delete_many()
        .filter(session_token::Column::AccountId.eq(account))
        .exec(db)
        .await?
        .rows_affected)
}

/// What banning an account found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Banned {
    /// No such account.
    Nobody,
    /// A registered account, banned, its sessions signed out.
    Account,
    /// A guest, banned. Its sessions stay, refused while the ban holds:
    /// the session is the guest, and a guest has no sign-in to be told the
    /// reason at.
    Guest,
}

/// Bans `account_id` for `reason` until `until` (unix seconds, `None` for
/// good), by the admin `by`, replacing any ban it had; a registered
/// account's sessions are signed out in the same transaction.
///
/// # Errors
///
/// If the database refuses.
pub async fn ban(
    db: &DatabaseConnection,
    account_id: &str,
    reason: &str,
    until: Option<u64>,
    by: &str,
) -> Result<Banned> {
    let Some(id) = uuid(account_id) else {
        return Ok(Banned::Nobody);
    };
    let tx = db.begin().await?;
    let Some(row) = Accounts::find_by_id(id).one(&tx).await? else {
        return Ok(Banned::Nobody);
    };
    // Its history first: it reads there which ban this one replaces.
    let now = OffsetDateTime::now_utc();
    baylee_db::manage::players::banned(&tx, id, reason, now, until.map(at), by).await?;
    Accounts::update_many()
        .col_expr(account::Column::BannedAt, Expr::value(now))
        .col_expr(account::Column::BannedUntil, Expr::value(until.map(at)))
        .col_expr(account::Column::BanReason, Expr::value(reason))
        .col_expr(account::Column::BannedBy, Expr::value(by))
        .filter(account::Column::Id.eq(id))
        .exec(&tx)
        .await?;
    let banned = if row.guest {
        Banned::Guest
    } else {
        drop_sessions_of(&tx, id).await?;
        Banned::Account
    };
    tx.commit().await?;
    Ok(banned)
}

/// Lifts the ban on `account_id`, lapsed or not, as `by`; `false` when it had
/// none.
///
/// # Errors
///
/// If the database refuses.
pub async fn unban(db: &DatabaseConnection, account_id: &str, by: &str) -> Result<bool> {
    let Some(id) = uuid(account_id) else {
        return Ok(false);
    };
    let none: Option<OffsetDateTime> = None;
    let no_text: Option<String> = None;
    let tx = db.begin().await?;
    baylee_db::manage::players::lifted(&tx, id, OffsetDateTime::now_utc(), by).await?;
    let lifted = Accounts::update_many()
        .col_expr(account::Column::BannedAt, Expr::value(none))
        .col_expr(account::Column::BannedUntil, Expr::value(none))
        .col_expr(account::Column::BanReason, Expr::value(no_text.clone()))
        .col_expr(account::Column::BannedBy, Expr::value(no_text))
        .filter(account::Column::Id.eq(id))
        .filter(account::Column::BannedAt.is_not_null())
        .exec(&tx)
        .await?
        .rows_affected
        > 0;
    tx.commit().await?;
    Ok(lifted)
}

// ------------------------------------------------------------- settings

/// One account's client preferences, if it has written any.
///
/// # Errors
///
/// If the database refuses.
pub async fn settings_of(
    db: &DatabaseConnection,
    account_id: &str,
) -> Result<Option<serde_json::Value>> {
    let Some(id) = uuid(account_id) else {
        return Ok(None);
    };
    Ok(Settings::find_by_id(id).one(db).await?.map(|row| row.doc))
}

/// What a [`merge_settings`] did.
#[derive(Debug, PartialEq, Eq)]
pub enum SettingsMerge {
    /// Written; the merged document is this many bytes of JSON.
    Stored(usize),
    /// The merged document would have been over the limit, and nothing was
    /// written.
    TooLarge,
}

/// Merges a patch into one account's client preferences, per top-level key.
///
/// Every key the patch names replaces that key's value whole (no deeper
/// merge: a keymap is one value), a key whose value is `null` is removed, and
/// a key the patch does not name is left alone. That last clause is the
/// point (M4-7): a client from before a preference existed sends its whole
/// struct without that key, and must not erase what a newer client on the
/// player's other device wrote under it.
///
/// One statement, under the row's lock, so two saves with different keys
/// both land whichever commits first. A `null` is removed only at the top
/// level: a nested `null` is a value (`jsonb_strip_nulls` would recurse,
/// which is why it is not used). The limit bounds the **merged** document,
/// measured as the gateway serialises it, so many small patches cannot grow
/// it past what one large one may; over it, the transaction is rolled back
/// and the store is as it was.
///
/// # Errors
///
/// If the database refuses.
pub async fn merge_settings(
    db: &DatabaseConnection,
    account_id: &str,
    patch: serde_json::Map<String, serde_json::Value>,
    limit: usize,
) -> Result<SettingsMerge> {
    let Some(id) = uuid(account_id) else {
        return Ok(SettingsMerge::Stored(2));
    };
    let (removed, kept): (Vec<_>, Vec<_>) = patch.into_iter().partition(|(_, v)| v.is_null());
    let removed: Vec<String> = removed.into_iter().map(|(key, _)| key).collect();
    let kept = serde_json::Value::Object(kept.into_iter().collect());
    let txn = db.begin().await?;
    let row = txn
        .query_one_raw(Statement::from_sql_and_values(
            txn.get_database_backend(),
            "INSERT INTO client_settings (account_id, doc, updated_at) \
             VALUES ($1, $2, $3) \
             ON CONFLICT (account_id) DO UPDATE \
             SET doc = (client_settings.doc || EXCLUDED.doc) - $4::text[], \
                 updated_at = EXCLUDED.updated_at \
             RETURNING doc",
            [
                id.into(),
                kept.into(),
                OffsetDateTime::now_utc().into(),
                removed.into(),
            ],
        ))
        .await?
        .ok_or_else(|| anyhow::anyhow!("the settings upsert returned no row"))?;
    let merged: serde_json::Value = row.try_get("", "doc")?;
    let bytes = serde_json::to_string(&merged).map_or(usize::MAX, |s| s.len());
    if bytes > limit {
        txn.rollback().await?;
        return Ok(SettingsMerge::TooLarge);
    }
    txn.commit().await?;
    Ok(SettingsMerge::Stored(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deck_row(
        name: &str,
        cards: &[&str],
        sideboard: &[&str],
        commanders: &[&str],
    ) -> deck::Model {
        deck::Model {
            id: Uuid::nil(),
            account_id: None,
            kind: "account".into(),
            name: name.into(),
            format: "commander".into(),
            description: None,
            copied_from: None,
            copied_version: None,
            version: 1,
            cards: cards.iter().map(|s| (*s).to_string()).collect(),
            sideboard: sideboard.iter().map(|s| (*s).to_string()).collect(),
            commanders: commanders.iter().map(|s| (*s).to_string()).collect(),
            sleeve: None,
            playmat: None,
            updated_at: OffsetDateTime::UNIX_EPOCH,
            source: None,
            offered: true,
        }
    }

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_string()).collect()
    }

    /// The two edges this module exists to hold: the client reads unix
    /// seconds and the column is a `timestamptz`, so the pair has to be a
    /// round trip or a deck's date drifts every time it is saved.
    #[test]
    fn a_timestamp_survives_both_directions() {
        for seconds in [0u64, 1, 1_700_000_000, 4_102_444_800] {
            assert_eq!(secs(at(seconds)), seconds, "{seconds}");
        }
    }

    /// Before 1970 is clamped rather than wrapped. There is no field here a
    /// pre-epoch value would be meaningful in, and `u64::MAX` seconds from
    /// now — which is what a wrap produces — is a worse answer than zero:
    /// it sorts a row to the end of every list it appears in and expires
    /// nothing.
    #[test]
    fn a_time_before_the_epoch_is_zero_and_not_the_end_of_the_universe() {
        let before = OffsetDateTime::UNIX_EPOCH - time::Duration::days(1);
        assert!(before.unix_timestamp() < 0);
        assert_eq!(secs(before), 0);
        assert_eq!(secs(OffsetDateTime::UNIX_EPOCH), 0);
    }

    /// And the other direction: a number no timestamp can hold is the epoch
    /// rather than a panic, because the value came in over a socket.
    #[test]
    fn a_number_no_timestamp_can_hold_is_the_epoch() {
        assert_eq!(at(u64::MAX), OffsetDateTime::UNIX_EPOCH);
        assert_eq!(at(1_700_000_000).unix_timestamp(), 1_700_000_000);
    }

    /// A malformed id is a deck that does not exist, not a query that
    /// fails: every route that takes an id out of a URL leans on this,
    /// which is why it answers `None` instead of erroring.
    #[test]
    fn an_id_that_is_not_a_uuid_is_simply_not_found() {
        let made = Uuid::from_u128(0x1234_5678_9abc_def0_1234_5678_9abc_def0);
        assert_eq!(uuid(&id(made)), Some(made), "the round trip holds");
        for raw in ["", "42", "not-a-uuid", "../../etc/passwd", "' OR 1=1 --"] {
            assert_eq!(uuid(raw), None, "{raw}");
        }
    }

    /// What counts as a change to a deck, and deliberately only the cards:
    /// a version row per rename would bury the ones somebody actually wants
    /// to roll back to. The owner asked for the history of the **cards**.
    #[test]
    fn renaming_a_deck_is_not_an_edit_to_its_cards() {
        let before = deck_row("Old Name", &["4 Lightning Bolt"], &["1 Pyroblast"], &[]);
        let mut renamed = before.clone();
        renamed.name = "New Name".into();
        renamed.description = Some("now with a description".into());
        renamed.sleeve = Some("sleeve.png".into());

        assert!(renamed.same_cards(
            &strings(&["4 Lightning Bolt"]),
            &strings(&["1 Pyroblast"]),
            &[]
        ));
        assert!(!before.same_cards(
            &strings(&["3 Lightning Bolt"]),
            &strings(&["1 Pyroblast"]),
            &[]
        ));
        assert!(
            !before.same_cards(&strings(&["4 Lightning Bolt"]), &[], &[]),
            "emptying the sideboard is an edit"
        );
        assert!(
            !before.same_cards(
                &strings(&["4 Lightning Bolt"]),
                &strings(&["1 Pyroblast"]),
                &strings(&["1 Kenrith, the Returned King"])
            ),
            "and so is naming a commander"
        );
    }

    /// The comparison is between the lists as they were written, so a
    /// reordered decklist is a new version. That is a property of storing a
    /// deck as an ordered array — the order is what the owner sees when
    /// they open it again.
    #[test]
    fn a_reordered_list_is_a_different_list() {
        let before = deck_row("Deck", &["4 Lightning Bolt", "4 Brainstorm"], &[], &[]);
        assert!(!before.same_cards(&strings(&["4 Brainstorm", "4 Lightning Bolt"]), &[], &[]));
    }
}
