# Inspecting a gateway

[Documentation](../README.md) › [Administration](orders.md)

**What this is.** The **normative** reference for additional read-only
requests from an administrator's client. **For** operators and client authors.

**In short.** Every route below uses GET under `/manage`, with the
[usual checks](orders.md#administration-from-the-client) before parsing.
Queries have at most 2,048 bytes. An older gateway answers 404.
A client must accept missing fields and unknown values.

## One game

Use `/manage/games/{id}/` with one of these endings.

| Ending | Answer |
| --- | --- |
| `running` | Engine, local or remote, samples by Unix second, two hosts, seat sockets and spectator count. Where the caller may follow the game, its turn, active seat, life, action count and last 100 public log lines (32 KiB). Unanswered questions and their ages in milliseconds also require permission to see hidden cards. |
| `timeline` | The last public life and hand and library counts of each turn, the time used by seat, where verification stopped and the path to the tape. |
| `tape` | A gzip [public tape](replays.md), numbered seats only. The usual projection limits and errors apply. |
| `record?offset=0` | Up to 100 [record](records.md) lines as JSON objects. Continue with `next` until null. Human controller numbers are zeroed and model identifiers blotted. |

An engine sends `GameProgress` on its link (envelope 57) at most once
a second when play changes. The first update carries the public log
as a spectator sees it. Later updates start at the first new or changed
line (`first`). A repeated event can change a line because this read
does not seal the log. Older engines give no progress. The gateway opens
no seat frame. At a ranked table only operating figures are available.

Finished games require watching enabled, a complete record of a room,
draft or lab and a caller outside the game and its players' current tables
and drafts. During play the answer is 409. A refused or missing game
answers 404. The record page also requires `BAYLEE_ADMIN_WATCH_EVERYTHING`
and excludes Hidden Teams. The maximum record is 8 MiB packed, 32 MiB
unpacked and 200,000 lines. The gateway keeps one decoded record and one
projection in memory for a minute and checks access again on every read.
A tape may unpack to 128 MiB and span 10,000 turns. Time used assigns
the interval between successive recorded inputs to the seat that answered
last in that interval. It includes delay and gives no time before the
first input.

## Configuration

`/manage/configuration` gives `rows` and the same values as `toml`.
Each row names the setting, its value, source, default and purpose.
Database limits and switches use the gateway's live values. The operator's
environment wins over a saved choice. The supervisor can read an update
choice from a file. Only numbers and fixed words on the public list can
appear. A masked row says only `set` or `not set`. For another program's
settings this means presence in the gateway process alone.

## Log and errors

`/manage/log` also accepts an exact `part` (128 bytes) and UTC Unix seconds
`from` inclusive and `until` exclusive. Use `after=cursor` instead of
`before` to follow in ascending order, starting at zero for the oldest.
The cursor counts microseconds. Each line retains `said` alongside the
message and values split at field names after blotting.
`/manage/log/download` uses the same filters and order for at most 5,000
JSON lines. `/manage/errors?days=7&hourly=true` keeps hourly steps for
any of the three allowed periods.

## One account

`/manage/players/{id}/activity` gives each open socket's start in Unix
seconds and finished play by UTC hour, format, commander and colours.
The first 2,048 groups include wins, connections lost, responses timed
and total nanoseconds from action to answer. Missing measurements are
null. A gateway restart leaves only partial timings for a resumed game.
Any group containing it shows null for both timing totals.
Use `before=next` for older bans, twenty per page.

Use `player=id` on `/manage/orders` for orders about them and on
`/manage/games` for their games. Alongside kind, format and page cursor,
games take `against` (another account) and `result` (won, lost, drawn or
unfinished). With `reported=true` somebody reported the game. The gateway
has no link between a report and either its author or its subject.

## Search

`/manage/search?q=...` takes 1 to 64 characters. A hit has a `kind`,
an `id` and a `label`. Use a player id to open an account, a running,
finished or table id to open the corresponding game, a decimal card
index to open the card, a setting or switch variable to find its row,
a log part to filter the log and an order id to find its audit entry.
At most eight of each kind are returned. Cards need two characters.
Player matches use display names and tags, never sign-in names or
addresses. Log and order matches use parts and action names, never
the words somebody wrote. Ranked chairs are anonymous.

## Database

`/manage/database/detail` reports up to 512 tables of this schema with
estimated live and dead rows, bytes including indexes, bytes in indexes
and scan counts since statistics reset. `readings` groups these series.

| Series | Label | Amount |
| --- | --- | --- |
| migration | Version | Applied at, Unix seconds, newest 512 |
| growth | UTC day | Mean of quarter-hour size samples in bytes, newest 90 days |
| connection | State | Connections other than this one |
| statement | Kind from a fixed list | Active statements |
| lock | Type, mode and held or waiting | Locks, at most 256 groups |

`oldest_secs` is the longest running statement or the longest wait for a
lock in that group. No statement text leaves the database. Backup age
refers to the reading time. `drill_ok` gives the last restore drill's
result where reported. Use `tested_at` for the last known good restore.

## Comparing days

`/manage/statistics/range?from=2026-10-01&until=2026-12-31` takes
1 to 400 UTC days, including both ends. Append `&csv=true` to download
the rows. `current=false` is the same number of days just before.
Rows give a series, optional day, label, count and, where known, eligible
population, average length in seconds and mean last turn. Missing dates
have zero events. The gateway keeps one comparison for a minute, up to
32,000 rows and 8 MiB in memory. JSON says `more` if either bound cut
the list short or the separate return counts were unavailable. Those
counts have a 150 ms statement timeout. The other rows remain available
in JSON and CSV.

- `all`, `daily`, `format`, `kind`, `type`, `hour` and `weekday` count
  finished games by start time. Monday is 1. `left` groups games by
  abandonment, concession or interruption and last turn.
- `return_1`, `return_7` and `return_30` count people who played on that
  exact day after their first recorded play, by the Monday of the week
  they started. Only complete follow-up days count towards `eligible`.
  Ranked pseudonyms cannot be followed across games. `created` counts
  remaining guest and regular accounts by creation. The gateway has no
  guest-to-account link, so `conversions` is null.
- `house` and `model` count seats by level or model. `commander`,
  `deck` and `card` count people's decks. These lists show at most 50
  each per period. Each UTC day must meet the [minimum number of
  decks](orders.md#what-the-numbers-mean) before its count contributes. Deck
  numbers identify equal lists across these two periods only. Game
  types and deck counts are available as records are tallied. Older
  tallies without game type use the public replay type where available.

## Orders

`/manage/orders` accepts `id`, `player`, `who` (up to 100 characters of a
display name and tag or console name), `what` (the exact action, up to 40
characters), `from` and `until` (Unix seconds, end exclusive). The page
cursor is still `before`. Each order may have `was` and `became`, the
states observed just before and after the operation. For a request to
a service these report acceptance. Account state, counts and switches
can be compared without recording what was typed. Unknown states,
including old entries, are null.

## Machine resources

`/manage/machine/resources` gives the gateway and up to 512 engines at
the last sample. `history` gives an hour in five-second steps for the
gateway, or with `game=id` for one engine while measured. It includes
cores, resident bytes (anonymous, file-backed and shared), number of
open descriptors, bytes read or written since process start and game
traffic relayed per second. Network receive and send rates cover the
gateway's host. An engine's relay counts game traffic in both directions.
A remote agent sends the extra process figures in optional fields of
`EngineUsage.Engine`. To keep up to 512 engines within the frame
bound an agent can leave out the two storage counters. A process
without these counters has nulls.

Disk figures separate state, packages, pictures, cached art and the
database where measured. They may lie on different machines. See
`/manage/database/detail` for the tables and indexes. With `days=1`
through `90`, daily means include host network and disk, gateway memory
and files, and totals over the measured engines. No process id, game id
or filename goes into the daily figures.
