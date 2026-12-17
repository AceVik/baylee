//! Flavor names as a way *in*: what `Catalog::flavor_names` hands the deck
//! builder, asked of a real catalog.
//!
//! A flavor name is the in-world name a Universes Beyond or Secret Lair
//! printing carries instead of the card's own. The builder resolves a typed
//! or pasted name through it, so the two rules that keep that safe are
//! questions about every card in the catalog at once, and only Postgres can
//! answer them: an alias that spells a real card's name is no alias, and an
//! alias two cards print names neither.
//!
//! Each test runs in a schema of its own, as `search.rs`'s do and for the
//! reasons its header gives. Without `DATABASE_URL` they fail rather than
//! skip. Every card below is a fixture row written here, not catalog data.

use baylee_catalog::{Catalog, FlavorName, scryfall};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use std::sync::atomic::{AtomicU32, Ordering};

struct Sandbox {
    catalog: Catalog,
    admin: DatabaseConnection,
    schema: String,
}

static NTH: AtomicU32 = AtomicU32::new(0);

impl Sandbox {
    async fn open(what: &str, cards: &[scryfall::Card]) -> Self {
        let url = std::env::var("DATABASE_URL")
            .ok()
            .filter(|u| !u.is_empty())
            .unwrap_or_else(|| {
                panic!(
                    "DATABASE_URL is not set, and these tests are about PostgreSQL.\n  \
                     docker compose up -d\n  \
                     export DATABASE_URL=postgres://baylee:baylee@127.0.0.1:5432/baylee"
                )
            });
        let schema = format!(
            "t_flavor_{what}_{}_{}",
            std::process::id(),
            NTH.fetch_add(1, Ordering::Relaxed)
        );
        let admin = Database::connect(&url).await.expect("connecting");
        admin
            .execute_unprepared(&format!("CREATE SCHEMA \"{schema}\""))
            .await
            .expect("creating a schema");
        let sep = if url.contains('?') { '&' } else { '?' };
        let scoped = format!("{url}{sep}options=-c%20search_path%3D{schema},public");
        let catalog = Catalog::connect(&scoped).await.expect("connecting scoped");
        catalog
            .migrate()
            .await
            .expect("building the catalog schema");
        catalog.upsert(cards).await.expect("upserting");
        Self {
            catalog,
            admin,
            schema,
        }
    }

    async fn close(self) {
        self.admin
            .execute_unprepared(&format!("DROP SCHEMA \"{}\" CASCADE", self.schema))
            .await
            .expect("dropping the schema");
    }
}

const VALAKUT: &str = "1bc44216-4e06-4f66-89b7-5c327004604e";
const BOLT: &str = "4457ed35-7c10-48c8-9776-456485fdf070";
const VAULT: &str = "eeeeeeee-0000-4000-8000-000000000001";
const SHADOWED: &str = "eeeeeeee-0000-4000-8000-000000000002";
const TOWER: &str = "eeeeeeee-0000-4000-8000-000000000003";
const BEACON: &str = "eeeeeeee-0000-4000-8000-000000000004";

/// One English printing; the ids are made up, the shape is Scryfall's.
fn printing(id: u32, oracle: &str, name: &str, flavor: Option<&str>) -> scryfall::Card {
    scryfall::Card {
        id: format!("00000000-0000-4000-8000-{id:012}"),
        oracle_id: Some(oracle.to_string()),
        lang: "en".to_string(),
        set: "tst".to_string(),
        collector_number: id.to_string(),
        released_at: Some("2025-11-21".to_string()),
        name: name.to_string(),
        flavor_name: flavor.map(str::to_string),
        type_line: Some("Land".to_string()),
        ..scryfall::Card::default()
    }
}

fn catalog() -> Vec<scryfall::Card> {
    vec![
        // The card the live smoke test of 0.4.1 could not find, twice: a
        // plain printing and the one with a flavor name.
        printing(1, VALAKUT, "Valakut, the Molten Pinnacle", None),
        printing(
            2,
            VALAKUT,
            "Valakut, the Molten Pinnacle",
            Some("Volcano of Roku's Island"),
        ),
        // Two real cards, one of them with an accent.
        printing(3, BOLT, "Lightning Bolt", None),
        printing(4, VAULT, "Lim-Dûl's Vault", None),
        // A card whose flavor names spell those two: one exactly, one with
        // another case and without the accent. Whoever types either means
        // the real card, so neither may be an alias.
        printing(5, SHADOWED, "Shadowed Land", Some("Lightning Bolt")),
        printing(6, SHADOWED, "Shadowed Land", Some("LIM-DUL'S VAULT")),
        // One name on two cards, spelled in two cases.
        printing(7, TOWER, "Fixture Tower", Some("Cybertron")),
        printing(8, BEACON, "Fixture Beacon", Some("CYBERTRON")),
    ]
}

fn ids(cards: &[&str]) -> Vec<String> {
    cards.iter().map(|id| (*id).to_string()).collect()
}

/// A card is reached through the name its printing carries, once, and only
/// the cards asked about come back.
#[tokio::test]
async fn a_flavor_name_is_filed_on_its_card() {
    let sandbox = Sandbox::open("filed", &catalog()).await;
    let found = sandbox
        .catalog
        .flavor_names(&ids(&[VALAKUT]))
        .await
        .expect("listing flavor names");
    assert_eq!(
        found,
        vec![FlavorName {
            oracle_id: VALAKUT.to_string(),
            name: "Volcano of Roku's Island".to_string(),
            shared: false,
        }]
    );
    sandbox.close().await;
}

/// A flavor name that spells a real card's name, exactly or folded the way
/// the search folds, is no alias: it would take that card's name away.
#[tokio::test]
async fn a_flavor_name_that_spells_a_real_card_is_no_alias() {
    let sandbox = Sandbox::open("shadow", &catalog()).await;
    let found = sandbox
        .catalog
        .flavor_names(&ids(&[SHADOWED, BOLT, VAULT]))
        .await
        .expect("listing flavor names");
    assert!(found.is_empty(), "an alias shadows a real name: {found:?}");
    sandbox.close().await;
}

/// One name on two cards names neither, and says so on each, also when
/// only one of them was asked about: the other is still a card the player
/// may have meant.
#[tokio::test]
async fn a_flavor_name_two_cards_print_is_shared() {
    let sandbox = Sandbox::open("shared", &catalog()).await;
    let both = sandbox
        .catalog
        .flavor_names(&ids(&[TOWER, BEACON]))
        .await
        .expect("listing flavor names");
    assert_eq!(both.len(), 2, "{both:?}");
    assert!(both.iter().all(|f| f.shared), "{both:?}");

    let one = sandbox
        .catalog
        .flavor_names(&ids(&[TOWER]))
        .await
        .expect("listing flavor names");
    assert_eq!(
        one,
        vec![FlavorName {
            oracle_id: TOWER.to_string(),
            name: "Cybertron".to_string(),
            shared: true,
        }]
    );
    sandbox.close().await;
}
