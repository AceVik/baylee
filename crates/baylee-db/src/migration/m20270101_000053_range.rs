//! Leave existing games to the running gateway. Only empty tables get an
//! index here. On a populated store the worker builds it concurrently.
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared(
            "CREATE TABLE first_play (
                account_id uuid PRIMARY KEY REFERENCES account(id) ON DELETE CASCADE,
                first_day date NOT NULL,
                days integer NOT NULL
             );
             CREATE INDEX first_play_day ON first_play (first_day);
             CREATE TABLE range_day (
                day date NOT NULL, series text NOT NULL, label text NOT NULL,
                n bigint NOT NULL, seconds double precision NOT NULL, lengths bigint NOT NULL,
                turns bigint NOT NULL, known_turns bigint NOT NULL,
                PRIMARY KEY (day, series, label)
             );
             REVOKE ALL ON first_play, range_day FROM PUBLIC;
             ALTER TABLE game_record ADD COLUMN summed boolean NOT NULL DEFAULT false;
             ALTER TABLE tower_game ADD COLUMN summed boolean NOT NULL DEFAULT false;
             ALTER TABLE game_record_seat ADD COLUMN timing_partial boolean;
             DO $indexes$ BEGIN
                IF EXISTS (SELECT FROM game_record) OR EXISTS (SELECT FROM tower_game) THEN
                    INSERT INTO administration_fill (what) VALUES ('indexes') ON CONFLICT DO NOTHING;
                ELSE
                    CREATE INDEX game_record_unsummed ON game_record (tallied, game_id) WHERE NOT summed;
                    CREATE INDEX tower_game_unsummed ON tower_game (game_id) WHERE NOT summed;
                END IF;
             END $indexes$",
        ).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE game_record_seat DROP COLUMN timing_partial;
             ALTER TABLE tower_game DROP COLUMN summed;
             ALTER TABLE game_record DROP COLUMN summed;
             DO $drop$ BEGIN EXECUTE format('DROP TABLE %1$I.range_day, %1$I.first_play',
                 current_schema()); END $drop$",
            )
            .await?;
        Ok(())
    }
}
