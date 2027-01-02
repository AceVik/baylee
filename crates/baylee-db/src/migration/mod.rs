//! Schema migrations, in order.
//!
//! The list below is the schema's history and is append-only. A migration
//! that has run somewhere is never edited — it is followed by another one —
//! because the only thing a migrator knows about a database is which names
//! in this list it has already applied.

use sea_orm_migration::prelude::*;

mod decklist;
mod house_decks;
mod m20260915_000001_account_side;
mod m20260916_000002_deck_kinds_and_history;
mod m20260918_000003_real_decks;
mod m20260918_000004_astra_decks;
mod m20260924_000005_drop_standing_answer;
mod m20260924_000006_usernames;
mod m20260925_000007_guests;
mod m20260925_000008_upload_owners;
mod m20260927_000009_game_records;
mod m20260927_000010_invites;
mod m20260929_000011_maik_deck;
mod m20260930_000012_precons;
mod m20261006_000013_delegated_seats;
mod m20261006_000014_sessions_by_account;
mod m20261007_000015_terms;
mod m20261012_000016_account_moderation;
mod m20261012_000016_card_blocks;
mod m20261013_000017_social;
mod m20261013_000018_replays;
mod m20261013_000019_llm_access;
mod m20261013_000019_replay_shares;
mod m20261019_000020_central_accounts;
mod m20261019_000021_retire_legacy_passwords;
mod m20261019_000022_central_gateway_sessions;
mod m20261019_000023_bind_migration_credentials;
mod m20261020_000024_gateway_terms;
mod m20261030_000025_central_link;
mod m20261030_000026_end_password_sessions;
mod m20261030_000027_auth_mode;
mod m20261104_000028_banlists;
mod m20261106_000029_central_sessions_in_memory;
mod m20261110_000030_drop_invites;
mod m20261113_000031_challenges;
mod m20261119_000032_drop_account_password;
mod m20261122_000033_ranked;
mod m20261123_000034_ranked_replication;
mod m20261125_000035_drop_old_friends;
mod m20261126_000036_running_games;
mod m20261209_000037_mana_streams;
mod m20261212_000038_mana_compare;
mod m20261213_000039_world_encounter;
mod m20261216_000040_world_life;
mod m20261216_000041_world_foes;
mod m20261219_000042_browser_sessions;
mod m20261223_000043_format_lists;
mod m20261225_000044_administration;
mod m20261226_000045_tallies;
mod m20261227_000046_ranked_opening;
mod m20261229_000047_central_unlinked;
mod m20261229_000048_administration_desk;
mod m20261230_000049_player_replays;
mod m20270101_000050_answers;
mod m20270101_000051_play;
mod m20270101_000052_audit_states;
mod m20270101_000053_range;
mod m20270101_000054_friend_watch;
mod m20270101_000055_replay_links;
mod m20270102_000056_wanted_cards;

/// The migrator the gateway runs on connect.
pub struct Migrator;

/// [`Migrator`] on a database that a later release has migrated: it applies
/// what is missing of its own and reads over what it does not know, where the
/// plain one refuses the database.
pub(crate) struct Tolerant;

#[async_trait::async_trait]
impl MigratorTrait for Tolerant {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        Migrator::migrations()
    }

    async fn get_migration_models<C>(
        db: &C,
    ) -> Result<Vec<sea_orm_migration::seaql_migrations::Model>, DbErr>
    where
        C: sea_orm::ConnectionTrait,
    {
        let known = names();
        let mut applied = Migrator::get_migration_models(db).await?;
        applied.retain(|migration| known.contains(&migration.version));
        Ok(applied)
    }
}

/// Every migration's name, in order (`baylee-gateway schema`).
#[must_use]
pub fn names() -> Vec<String> {
    Migrator::migrations()
        .iter()
        .map(|migration| migration.name().to_owned())
        .collect()
}

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260915_000001_account_side::Migration),
            Box::new(m20260916_000002_deck_kinds_and_history::Migration),
            Box::new(m20260918_000003_real_decks::Migration),
            Box::new(m20260918_000004_astra_decks::Migration),
            Box::new(m20260924_000005_drop_standing_answer::Migration),
            Box::new(m20260924_000006_usernames::Migration),
            Box::new(m20260925_000007_guests::Migration),
            Box::new(m20260925_000008_upload_owners::Migration),
            Box::new(m20260927_000009_game_records::Migration),
            Box::new(m20260927_000010_invites::Migration),
            Box::new(m20260929_000011_maik_deck::Migration),
            Box::new(m20260930_000012_precons::Migration),
            Box::new(m20261006_000013_delegated_seats::Migration),
            Box::new(m20261006_000014_sessions_by_account::Migration),
            Box::new(m20261007_000015_terms::Migration),
            Box::new(m20261012_000016_account_moderation::Migration),
            Box::new(m20261012_000016_card_blocks::Migration),
            Box::new(m20261013_000017_social::Migration),
            Box::new(m20261013_000018_replays::Migration),
            // Two lanes both took 000019; each name is its own row in
            // `seaql_migrations`, so neither is renamed, and this order is
            // the one they run in (as with the two 000016s).
            Box::new(m20261013_000019_llm_access::Migration),
            Box::new(m20261013_000019_replay_shares::Migration),
            Box::new(m20261019_000020_central_accounts::Migration),
            Box::new(m20261019_000021_retire_legacy_passwords::Migration),
            Box::new(m20261019_000022_central_gateway_sessions::Migration),
            Box::new(m20261019_000023_bind_migration_credentials::Migration),
            Box::new(m20261020_000024_gateway_terms::Migration),
            Box::new(m20261030_000025_central_link::Migration),
            Box::new(m20261030_000026_end_password_sessions::Migration),
            Box::new(m20261030_000027_auth_mode::Migration),
            Box::new(m20261104_000028_banlists::Migration),
            Box::new(m20261106_000029_central_sessions_in_memory::Migration),
            Box::new(m20261110_000030_drop_invites::Migration),
            Box::new(m20261113_000031_challenges::Migration),
            Box::new(m20261119_000032_drop_account_password::Migration),
            Box::new(m20261122_000033_ranked::Migration),
            Box::new(m20261123_000034_ranked_replication::Migration),
            Box::new(m20261125_000035_drop_old_friends::Migration),
            Box::new(m20261126_000036_running_games::Migration),
            Box::new(m20261209_000037_mana_streams::Migration),
            Box::new(m20261212_000038_mana_compare::Migration),
            Box::new(m20261213_000039_world_encounter::Migration),
            Box::new(m20261216_000040_world_life::Migration),
            Box::new(m20261216_000041_world_foes::Migration),
            Box::new(m20261219_000042_browser_sessions::Migration),
            Box::new(m20261223_000043_format_lists::Migration),
            Box::new(m20261225_000044_administration::Migration),
            Box::new(m20261226_000045_tallies::Migration),
            Box::new(m20261227_000046_ranked_opening::Migration),
            Box::new(m20261229_000047_central_unlinked::Migration),
            Box::new(m20261229_000048_administration_desk::Migration),
            Box::new(m20261230_000049_player_replays::Migration),
            Box::new(m20270101_000050_answers::Migration),
            Box::new(m20270101_000051_play::Migration),
            Box::new(m20270101_000052_audit_states::Migration),
            Box::new(m20270101_000053_range::Migration),
            Box::new(m20270101_000054_friend_watch::Migration),
            Box::new(m20270101_000055_replay_links::Migration),
            Box::new(m20270102_000056_wanted_cards::Migration),
        ]
    }
}
