-- The runtime role's privileges, exactly those its startup check requires
-- (docs/operations.md §"Provisioning (once, as a database superuser)").
-- Idempotent: the installer (crates/central-deploy) runs it after every
-- migration. A migration that adds a table adds its grant here. The installer
-- applies it as central_migrator, never as a superuser, and takes SQL only: it
-- refuses the file if a backslash is anywhere in it, here in a comment too.
GRANT USAGE ON SCHEMA central_identity TO central_runtime;
GRANT SELECT, INSERT ON central_identity.pending_accounts TO central_runtime;
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.accounts, central_identity.sessions,
  central_identity.private_objects TO central_runtime;
GRANT SELECT, INSERT ON central_identity.migration_archives TO central_runtime;
GRANT SELECT, INSERT, UPDATE ON central_identity.gateways TO central_runtime;
-- Administrators approve, enable and disable gateways on the website
-- (docs/administration.md §"Gateways, tokens and tags (30.10.2026)");
-- an approval is never deleted.
REVOKE INSERT ON central_identity.gateway_approvals FROM central_runtime;
GRANT SELECT, INSERT (gateway_id, enabled), UPDATE (enabled, ranked_verified) ON central_identity.gateway_approvals TO central_runtime;
-- Gateway tokens (docs/gateways/gateway-registry.md §"Gateway tokens"): stored by
-- digest; afterwards only their revocation and last use change.
GRANT SELECT, INSERT, UPDATE (revoked_at, last_used_at) ON central_identity.gateway_tokens TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.gateway_admins TO central_runtime;
-- Session tokens (docs/gateways/gateway-registry.md §"Session tokens"): a session as each gateway
-- knows it, and each gateway's revocations, which the runtime can add and age out but
-- never rewrite.
GRANT SELECT, INSERT, UPDATE ON central_identity.gateway_streams TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.gateway_sids, central_identity.gateway_revocations TO central_runtime;
GRANT UPDATE (ranked_proof_until) ON central_identity.gateway_sids TO central_runtime;
GRANT SELECT, INSERT ON central_identity.gateway_terms, central_identity.gateway_terms_texts,
  central_identity.terms_acceptances TO central_runtime;
-- Registration open or closed: read by every registration, changed by an
-- administrator (docs/accounts/registration-abuse.md); the row itself stays.
GRANT SELECT, UPDATE (open, changed_at, changed_by) ON central_identity.registration TO central_runtime;
-- Administrators' decisions are the runtime's (docs/administration.md): it
-- grants and removes roles, and writes the audit, which it can neither rewrite
-- nor delete; the operator's sweep deletes events after three years.
GRANT SELECT, INSERT, DELETE ON central_identity.account_roles TO central_runtime;
GRANT SELECT, INSERT ON central_identity.audit_events TO central_runtime;
-- Account-owned contacts: immutable blocks and bounded per-account budgets.
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.social_contacts TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.social_blocks TO central_runtime;
GRANT SELECT, INSERT, UPDATE ON central_identity.social_budgets TO central_runtime;
-- Bughunter receipts are writable only through the session-bound recorder.
GRANT SELECT ON central_identity.bughunter_totals, central_identity.bughunter_available TO central_runtime;
GRANT EXECUTE ON FUNCTION central_identity.record_bughunter(uuid, bytea, bytea) TO central_runtime;
-- Friend invites: runtime creates single-use invites and updates reservation, redemption or revocation.
GRANT SELECT, INSERT ON central_identity.friend_invites TO central_runtime;
GRANT UPDATE (pending_account_id, pending_until, redeemed_by, redeemed_at, revoked_at)
  ON central_identity.friend_invites TO central_runtime;
-- Encrypted chat: immutable public keys, signed ciphertext and delivery wraps.
GRANT SELECT, INSERT, DELETE ON central_identity.chat_devices, central_identity.chat_messages,
  central_identity.chat_deliveries TO central_runtime;
GRANT USAGE ON SEQUENCE central_identity.chat_deliveries_seq_seq TO central_runtime;
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.chat_groups, central_identity.chat_members TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.chat_group_pictures TO central_runtime;
GRANT UPDATE (key, avif, png, sequence, sha256, side, set_at) ON central_identity.chat_group_pictures TO central_runtime;
-- Pairings (Baylee's deep links): the runtime starts, claims, approves and
-- redeems them, and deletes each when it is used or over.
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.pairings TO central_runtime;
-- A browser's sign-in at a gateway (docs/accounts/pairing.md, migration 000072):
-- the runtime stores a code's digest and deletes it at the first redeem, and
-- starts, renews and ends play sessions; it changes no other column of either.
-- Both tables are new, so the previous release's role check does not see them.
GRANT SELECT, INSERT, DELETE ON central_identity.play_codes, central_identity.play_sessions TO central_runtime;
GRANT UPDATE (expires_at, website_session) ON central_identity.play_sessions TO central_runtime;
-- Signing in from Baylee's own page (docs/accounts/page-sign-in.md, migration 000084):
-- the runtime stores a code's digest, seals it once and deletes it at the first
-- redeem, issues and spends socket tickets, and notes which ranked tickets the
-- page has. All three tables are new too.
GRANT SELECT, INSERT, DELETE ON central_identity.page_codes, central_identity.socket_tickets,
  central_identity.ranked_page_tickets TO central_runtime;
GRANT UPDATE (sealed, session_digest) ON central_identity.page_codes TO central_runtime;
-- Signing in with a device's own key (docs/accounts/device-sign-in.md,
-- migration 000087): the runtime adds a device, notes when it last signed in and
-- removes it; it never changes a key, a half or whose the device is. The table is
-- new.
GRANT SELECT, INSERT, DELETE ON central_identity.sign_in_devices TO central_runtime;
GRANT UPDATE (last_used_at) ON central_identity.sign_in_devices TO central_runtime;
-- Reports (docs/operations/reports.md): the runtime files them and their
-- parts once, triages them by column, and deletes them (the trash's purge
-- and the sweep); it never changes a report's words, a part or the
-- history.
GRANT SELECT, INSERT, DELETE ON central_identity.reports TO central_runtime;
GRANT UPDATE (status, issue_number, assignee, priority, labels, duplicate_of, revision,
  done_at, deleted_at, updated_at) ON central_identity.reports TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.report_parts, central_identity.report_notes,
  central_identity.report_seen TO central_runtime;
GRANT SELECT, INSERT ON central_identity.report_audit TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.report_views TO central_runtime;
GRANT UPDATE (query) ON central_identity.report_views TO central_runtime;
-- Report tokens (docs/operations/report-tokens.md, "Report tokens"): stored by digest, with
-- the rights they keep; afterwards only their revocation and last use change,
-- and none is deleted.
GRANT SELECT, INSERT (name, digest, file, read, triage, purge, created_by, created_at, expires_at),
  UPDATE (revoked_at, revoked_by, last_used_at) ON central_identity.report_tokens TO central_runtime;
-- The legacy store (docs/operations.md §"The legacy store"): its own role,
-- which reads its accounts, deletes a row when its move closes and counts the
-- lockout, and nothing else; the runtime role gets nothing in the schema.
-- The import, the deadline and the sweep stay the migrator's. Only where the
-- operator made the role: a deployment without it serves no legacy sign-in,
-- and a service configured for one refuses to start (its role check).
DO $legacy$ BEGIN
  IF EXISTS (SELECT 1 FROM pg_catalog.pg_roles WHERE rolname = 'central_legacy') THEN
    GRANT USAGE ON SCHEMA central_legacy TO central_legacy;
    GRANT SELECT, DELETE ON central_legacy.accounts TO central_legacy;
    GRANT UPDATE (failures, locked_until) ON central_legacy.accounts TO central_legacy;
    GRANT SELECT ON central_legacy.settings TO central_legacy;
  END IF;
END $legacy$;

-- Cookie-owned push preferences, bounded subscriptions and coalesced delivery hints.
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.notification_preferences, central_identity.push_subscriptions, central_identity.push_jobs TO central_runtime;
GRANT SELECT, INSERT ON central_identity.push_releases TO central_runtime;
GRANT EXECUTE ON FUNCTION central_identity.queue_push(uuid,smallint), central_identity.push_event() TO central_runtime;
-- An account's optional e-mail address (docs/accounts/email.md): the runtime names,
-- confirms, replaces and removes it, and keeps on its row what a reset code
-- by mail needs. The operator's sweep deletes addresses whose code is over.
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.account_emails,
  central_identity.account_email_pending TO central_runtime;
-- Profile pictures (docs/accounts/profile-pictures.md): the runtime sets, replaces
-- and deletes an account's picture (never its account), files picture
-- reports and decides them by column but never deletes one, keeps the
-- person's notice and block, and counts uploads. The operator's sweep
-- deletes decided reports a year after their decision.
GRANT SELECT, INSERT, DELETE ON central_identity.pictures TO central_runtime;
GRANT UPDATE (key, avif, png, sequence, sha256, side, set_at) ON central_identity.pictures TO central_runtime;
GRANT SELECT, INSERT ON central_identity.picture_reports TO central_runtime;
GRANT UPDATE (state, decided_at, decided_by) ON central_identity.picture_reports TO central_runtime;
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.picture_notices TO central_runtime;
GRANT SELECT, INSERT, UPDATE ON central_identity.picture_budgets TO central_runtime;

-- Global daily/weekly tasks: frozen publications may only be withdrawn.
GRANT SELECT, INSERT ON central_identity.challenges TO central_runtime;
GRANT SELECT, INSERT ON central_identity.tower_seasons, central_identity.tower_nodes TO central_runtime;
GRANT UPDATE (published, withdrawn) ON central_identity.tower_seasons TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.tower_actions TO central_runtime;
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.tower_participation,
    central_identity.tower_runs, central_identity.tower_scores,
    central_identity.tower_accomplishments TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.tower_access TO central_runtime;
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.mcp_account_grants TO central_runtime;
GRANT SELECT ON central_identity.tower_award_issuers TO central_runtime;
GRANT UPDATE (last_used_at) ON central_identity.tower_award_issuers TO central_runtime;
GRANT SELECT, INSERT, UPDATE ON central_identity.tower_award_runs,
    central_identity.tower_award_progress TO central_runtime;
GRANT SELECT, INSERT ON central_identity.tower_award_receipts TO central_runtime;
GRANT UPDATE (withdrawn) ON central_identity.challenges TO central_runtime;
GRANT SELECT, INSERT, UPDATE, DELETE ON central_identity.challenge_participation,
    central_identity.challenge_attempts, central_identity.challenge_completions TO central_runtime;

-- Donations (docs/operations.md §"Donations", migration 000032): the runtime
-- adds a row once and converts one that came without a rate, and reads the
-- sums and the day the count began. It never changes an amount and never
-- deletes a row or writes a sum: the operator's sweep folds rows older than
-- 40 days into the sums under the migrator's login.
GRANT SELECT, INSERT ON central_identity.donations TO central_runtime;
GRANT UPDATE (euro_cents) ON central_identity.donations TO central_runtime;
GRANT SELECT ON central_identity.donation_sums, central_identity.donation_count TO central_runtime;
-- The administration's activity counts (migration 000069, docs/administration.md
-- "Statistics (18 December 2026)"): the operator's sweep writes them, the
-- runtime only reads.
GRANT SELECT ON central_identity.activity_days, central_identity.activity_weeks TO central_runtime;
-- Chat messages of a day, taken and refused (docs/administration.md §"From the
-- game client (25 December 2026)"): the runtime only ever adds to them.
GRANT SELECT, INSERT, UPDATE (messages) ON central_identity.chat_days TO central_runtime;
-- How long a match's players had waited, written with the match (same section).
GRANT SELECT, INSERT ON central_identity.ranked_waits TO central_runtime;
-- The installer's word that no new match is made (migration 000083): only read.
GRANT SELECT ON central_identity.ranked_pause TO central_runtime;
-- Whom an administrator keeps out of ranked matches, until when and why (migration
-- 000085, docs/administration.md §"From the game client (25 December 2026)").
GRANT SELECT, INSERT, DELETE, UPDATE (set_at, until, reason)
  ON central_identity.ranked_bars TO central_runtime;
-- The country counts (migration 000070, docs/administration.md "Countries (18
-- December 2026)"): the runtime adds to a month's count and changes nothing
-- else; the sweep deletes.
GRANT SELECT, INSERT (month, country, event, count), UPDATE (count)
  ON central_identity.country_counts TO central_runtime;
GRANT SELECT, INSERT, UPDATE (last_country,source,words,birth,signed_in_by,first_sign_in,client_language,system,machine,version)
  ON central_identity.account_about TO central_runtime;
GRANT SELECT, INSERT ON central_identity.account_days TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.suspensions, central_identity.announcements TO central_runtime;
GRANT SELECT ON central_identity.heartbeat_history, central_identity.sweep_status TO central_runtime;
GRANT EXECUTE ON FUNCTION central_identity.change_season(uuid,uuid,text) TO central_runtime;

-- Ranked authority. Direct season writes belong to the operator. The host offer and the
-- two occupied seats can change during a match, but its identity, players,
-- commitments remain immutable across verified routing changes. Receipts are append-only.
GRANT SELECT ON central_identity.ranked_seasons, central_identity.ranked_hosts,
  central_identity.ranked_matches, central_identity.ranked_tickets TO central_runtime;
GRANT SELECT, INSERT (match_id, host_id) ON central_identity.ranked_host_aliases TO central_runtime;
GRANT SELECT, INSERT (match_id, host_id, seat, epoch, origin, version, digest, allowed),
  UPDATE (epoch, origin, version, digest, allowed)
  ON central_identity.ranked_host_permissions TO central_runtime;
GRANT INSERT (host_id, ranked_epoch, capacity, seen_at, compatibility), UPDATE (ranked_epoch, capacity, seen_at, continuity_since, compatibility)
  ON central_identity.ranked_hosts TO central_runtime;
GRANT INSERT (season_id, format, account_a, account_b, commitment_a, commitment_b, host_id, ranked_epoch, origin),
  UPDATE (claimed_a, claimed_b, game_id, start_fingerprint, deck_a, deck_b, state, outcome, finished_at, lease_until, host_id, ranked_epoch, origin)
  ON central_identity.ranked_matches TO central_runtime;
GRANT INSERT (account_id, request_id, season_id, format, commitment, queue_elo, replicable), UPDATE (state, match_id)
  ON central_identity.ranked_tickets TO central_runtime;
-- A seat's deck title for the table (migration 000071): added once. The
-- update that ends the match removes it, through the migration's trigger.
GRANT SELECT, INSERT ON central_identity.ranked_table_titles TO central_runtime;
GRANT SELECT, INSERT, UPDATE (elo, queue_elo, score, placement, allowance, games, wins, losses, draws, league, division, last_at)
  ON central_identity.ranked_ratings TO central_runtime;
GRANT SELECT, INSERT, UPDATE (elo, anchor) ON central_identity.ranked_deck_versions TO central_runtime;
-- The edit deduction a deck still owes (migration 000075).
GRANT SELECT, INSERT, UPDATE (owed) ON central_identity.ranked_deck_deductions TO central_runtime;
-- What the variants of a deck have lost (migration 000079).
GRANT SELECT, INSERT, UPDATE (lost) ON central_identity.ranked_deck_lines TO central_runtime;
-- The games that counted nothing for a deck (migration 000079).
GRANT SELECT, INSERT, UPDATE (games) ON central_identity.ranked_deck_uncounted TO central_runtime;
-- What a deck was before the operator's lift, for its owner's export.
GRANT SELECT ON central_identity.ranked_deck_lifts TO central_runtime;
GRANT SELECT, INSERT (match_id,standby_id,standby_epoch,compatibility),
  UPDATE (seed,generation,standby_id,standby_epoch,primary_until,standby_until,paused_until,phase,position,head_digest,state_digest,opening_chain,setup,initial_pools,initial_evidence,evidence,journal_bytes,retire_at)
  ON central_identity.ranked_replicas TO central_runtime;
-- Which stretches of a match one host confirmed by itself (migration 000086):
-- begun once and ended once, never removed but with the match.
GRANT SELECT, INSERT (match_id,generation,host_id,from_position), UPDATE (until_position)
  ON central_identity.ranked_alone TO central_runtime;
-- Which host a match had to stop for (migration 000086): added, never changed.
GRANT SELECT, INSERT (match_id,host_id,generation,position,shared,cause,against_id)
  ON central_identity.ranked_stops TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (evidence) ON central_identity.ranked_commands TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.ranked_witnesses TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (checkpoint) ON central_identity.ranked_clocks TO central_runtime;
GRANT SELECT, INSERT, UPDATE (elo, games, season_games, wins, losses, draws, league, division, last_at)
  ON central_identity.ranked_deck_ratings TO central_runtime;
GRANT SELECT, INSERT ON central_identity.ranked_receipts TO central_runtime;
GRANT SELECT, INSERT, UPDATE (published_on, finalized) ON central_identity.ranked_publications TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.ranked_champions TO central_runtime;
GRANT SELECT, INSERT, UPDATE (place) ON central_identity.ranked_badge_peaks TO central_runtime;
-- AI players (docs/play/ai-players.md): an administrator or the operator creates,
-- changes and switches them; the kind, the profile and who created one never
-- change, and no row is deleted but with its account (by cascade, as the
-- table's owner), so a played AI stays one. A runner renews its offers; a
-- person's consent and how a match was made are written once.
GRANT SELECT, INSERT, UPDATE (label, enabled, max_games, daily_games, changed_at, changed_by)
  ON central_identity.ai_players TO central_runtime;
REVOKE DELETE ON central_identity.ai_players FROM central_runtime;
GRANT SELECT, UPDATE (fill_in, fill_in_after, drain_minutes, global_seats, host_reserve, carousel_games,
  carousel_daily, changed_at, changed_by) ON central_identity.ai_settings TO central_runtime;
GRANT SELECT, UPDATE (enabled, api, base_url, model, provider, low_offered, low_effort, low_tokens,
  low_secs, medium_offered, medium_effort, medium_tokens, medium_secs, high_offered, high_effort,
  high_tokens, high_secs, daily_per_account, running, daily_all, key_sealed, key_host, key_set_at,
  revision, changed_at, changed_by) ON central_identity.assistant_settings TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (session_digest, commitment, renewed_at, expires_at)
  ON central_identity.ai_offers TO central_runtime;
GRANT SELECT, INSERT ON central_identity.ranked_ticket_ai, central_identity.ai_matches TO central_runtime;
-- An AI's carousel search (migration 000058): begun and asked again by the
-- AI itself, never deleted but with the AI.
GRANT SELECT, INSERT, UPDATE (since, asked_at) ON central_identity.ai_searches TO central_runtime;
-- How an AI plays (docs/play/ai-players.md sections 11 and 12): its setup, decks,
-- prompts and the ratings set by hand. Versions, prompts and rating changes
-- are written once; of a version only the runner's check changes. A removed
-- deck stays, so none of these is deleted but with its AI. What an offer
-- holds, the minds and the ready-made decks are replaced by the runner.
GRANT SELECT, INSERT, UPDATE (revision, cards_per_day, colours, card_sets, forbidden, read_revision,
  read_at, problem, problem_at) ON central_identity.ai_setups TO central_runtime;
GRANT SELECT, INSERT, UPDATE (name, version, in_draw, removed_at) ON central_identity.ai_decks TO central_runtime;
GRANT SELECT, INSERT, UPDATE (checked_at, commitment, earlier, problems)
  ON central_identity.ai_deck_versions TO central_runtime;
GRANT SELECT, INSERT ON central_identity.ai_guidance, central_identity.ai_rating_changes TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.ai_offer_decks, central_identity.ai_minds TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (name, cards, seen_at) ON central_identity.ai_templates TO central_runtime;
-- League AIs (docs/play/ai-setup.md section 13, migration 000080): an
-- administrator keeps the models, the leagues' places, what a provider may be
-- used for and who holds a place; the leagues and providers themselves are
-- the migration's, their ready decks the operator's. When a model or its
-- effort changed, who else finished a match and what AIs noticed is written
-- once; how the ways to a model stand is the runner's to replace. What a deck
-- may take in, what a model may exchange and the names it proposed stand
-- beside the older tables, whose rights stay as they were.
GRANT SELECT, INSERT, DELETE, UPDATE (model, label, from_league, paths, plays, substitute, changed_at,
  changed_by) ON central_identity.ai_models TO central_runtime;
GRANT SELECT, UPDATE (players, effort, changed_at, changed_by) ON central_identity.ai_leagues TO central_runtime;
GRANT SELECT, UPDATE (subscription_daily, subscription_at_once, month_cents, day_cents, changed_at,
  changed_by) ON central_identity.ai_providers TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (league, model, start_elo, named)
  ON central_identity.ai_league_players TO central_runtime;
GRANT SELECT ON central_identity.ai_league_decks TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (state, until, games_today, month_cents, seen_at)
  ON central_identity.ai_paths TO central_runtime;
GRANT SELECT, INSERT ON central_identity.ai_mind_changes, central_identity.ai_match_substitutes,
  central_identity.ai_match_houses, central_identity.ai_fault_sightings TO central_runtime;
GRANT SELECT, INSERT, UPDATE (cards) ON central_identity.ai_deck_reserves TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (after_loss, after_drop)
  ON central_identity.ai_exchange_rules TO central_runtime;
GRANT SELECT, INSERT, UPDATE (wanted, ideas) ON central_identity.ai_names TO central_runtime;
GRANT SELECT, INSERT, UPDATE (report_id) ON central_identity.ai_faults TO central_runtime;
-- AI runner tokens (docs/play/ai-players.md section 2): stored by digest with the
-- accounts they list; afterwards only their revocation and last use change,
-- and none is deleted. Each exchange is kept 90 days and then pruned.
GRANT SELECT, INSERT (name, digest, created_by, created_at, expires_at),
  UPDATE (revoked_at, revoked_by, last_used_at) ON central_identity.ai_runner_tokens TO central_runtime;
GRANT SELECT, INSERT ON central_identity.ai_runner_accounts TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.ai_runner_signins TO central_runtime;

-- Only the operator stages a legacy source. The authenticated transfer advances or retires it.
GRANT SELECT, DELETE, UPDATE (next_page) ON central_identity.legacy_deck_transfers TO central_runtime;

-- Only the offline publisher provisions campaign data. Players can insert
-- their first solution/claim and present their selected deck slots through Central.
GRANT SELECT ON central_identity.playmat_framing,central_identity.advent_art,central_identity.advent_campaigns,central_identity.advent_doors TO central_runtime;
GRANT SELECT, INSERT (account_id,year,door) ON central_identity.advent_solutions TO central_runtime;
GRANT SELECT, INSERT (account_id,year,door,art_id) ON central_identity.advent_entitlements TO central_runtime;
GRANT SELECT ON central_identity.cosmetic_collection, central_identity.ranked_cosmetic_catalog,
  central_identity.ranked_cosmetic_unlocks TO central_runtime;
GRANT SELECT, INSERT(account_id,art_id,advent_id,league,division,bughunter_id) ON central_identity.cosmetic_equip_rights TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.advent_ranked_looks TO central_runtime;
GRANT SELECT, DELETE, INSERT (proof,account_id,gateway_id,sid,game,seat,sleeve,playmat),
      UPDATE (confirmed,expires_at) ON central_identity.advent_table_looks TO central_runtime;
GRANT SELECT, DELETE, INSERT (account_id,gateway_id,game,seat,stream,sleeve,playmat)
  ON central_identity.advent_table_outfits TO central_runtime;
-- Public card catalog (operator-ingested, read-only at runtime).
GRANT SELECT ON central_identity.card_printings, central_identity.card_search_names TO central_runtime;

-- The owner replaces the list. Only withdrawal and account deletion remove data outside that write.
GRANT SELECT, INSERT, UPDATE (revision) ON central_identity.deck_cover_lists TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.deck_covers TO central_runtime;

-- Administrator notifications. Only the trigger records first play.
GRANT SELECT, UPDATE ON central_identity.telegram_state TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.telegram_codes TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (german, switches, next_send) ON central_identity.telegram_targets TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (message_id, amount, due, attempts, lease)
  ON central_identity.telegram_jobs TO central_runtime;
GRANT SELECT ON central_identity.telegram_enabled TO central_runtime;

GRANT SELECT, INSERT, DELETE, UPDATE (active) ON central_identity.media_starts TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.chat_media TO central_runtime;
GRANT SELECT, DELETE ON central_identity.media_unlink TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (uploads, refusals) ON central_identity.media_days TO central_runtime;
GRANT SELECT, INSERT, UPDATE (submitter, evidence, bytes, sha256) ON central_identity.media_reports TO central_runtime;
GRANT SELECT ON central_identity.media_desk, central_identity.media_space TO central_runtime;
GRANT SELECT, INSERT, DELETE ON central_identity.media_report_starts TO central_runtime;
GRANT SELECT, INSERT, DELETE, UPDATE (bytes) ON central_identity.media_report_days TO central_runtime;
GRANT INSERT ON central_identity.media_reported TO central_runtime;
