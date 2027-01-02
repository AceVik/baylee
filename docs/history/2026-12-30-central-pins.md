# Central dependency reviews collected on 30 December 2026

For the version Baylee uses, see [the workspace](../../Cargo.toml).
For the current review rule see [the advisory scope](../central-login.md#bigint-advisory-scope).

## Bigint advisory scope

On 2.1.2027 Baylee pins Central `cba9ab3d438871881a59ed85ba6d2c12e5b90bba` (its main
branch, #238): the question a host asks before a friend may watch a ranked duel, and
pictures of up to eight megabytes in private chat. No migration goes with it. The tree
of `crates/central-crypto` is `e3184df06e06b548383544d270beafd42504d0c1`, the same as at
the pin before it, so nothing was reviewed again.

The pin before it was `13fbf61929b76f92f37cf174a84a20aa529fca0b` (its main
branch, #234) for sealed files in private chat, which its service document leaves
switched off. Migrations 000093 and 000094 go with it. The tree of
`crates/central-crypto` is `e3184df06e06b548383544d270beafd42504d0c1`, the same as at
the pin before it, so nothing was reviewed again.

The pin before it was `5c9d76bd6c181708250599a40a6c165664c0ff7e` (#233), for the page an
account has about itself, for what the administration in the client may ask and
change, and for the seven orders to a gateway that came with it. Migrations 000091 and
000092 went with it. Against the pin before that one only the words of `jwt`'s order
claim grew. Arithmetic, signatures, OPAQUE suite and bigint dependencies were unchanged.

For its side of staging (docs/central-login.md §"Staging") Baylee pinned Central's `main` at
`c365ae1258de5800ec8ecae58912321cdb710a1d`, the merge of its pull request 232. The
tree of `crates/central-crypto` there is `e6245bb832b1498dd71a54096dbbd4a78cd7cc6c`,
the same as at the pin before it, so nothing was reviewed again. Baylee's reverse
edges are unchanged. `baylee-ops` now reads the names of the deployments from
`central-api`, which has no `central-crypto` below it.

On 30.12.2026 Baylee pins Central `90f9f9eaf24b599de2c861a0c0c766d4298c1480`
(its main branch, #229) for another player's book: past seasons, deck covers, the
public names at a gateway's table and the ranked games a gateway hosted. The
central-crypto tree `e6245bb832b1498dd71a54096dbbd4a78cd7cc6c` differs from the one
before in its description and in the paths its comments name, not in code, OPAQUE
suite or bigint dependencies.

On 30.12.2026 Baylee pinned Central `01eb08554553fb9b631dacef276f94b8857bc402`
for device sign-in and password proof on a live session. The central-crypto
tree `375b4b55ac9f809f8f1a863c941cd4e6d1d6a2b2` adds the device message,
Ed25519 verification and a borrow of the master key. Its manifest, OPAQUE
suite and bigint dependencies are unchanged.

On 30.12.2026 Baylee pinned Central `557e577e6e27f4c4bce127d7f08d2a6a1e9384a9` (its
main branch, #221) for the question the zone dialog asks the assistant
(`central:docs/assistant.md`): `Ask::ZoneHelp`, its answer, and `Declined::TooLarge`.
Nothing changed in central-crypto.

On 29.12.2026 Baylee pinned Central `c5a99a1f69105a3c5a1e4c0250a781c0fce1ed1d` (its
main branch, #220) for ranked matches that go on when one of their two hosts is gone
(`central:docs/ranked.md` §"When one host stays away"). Nothing changed in the crates
Baylee links: only the server its tests start is another, with migration 000086.

On 29.12.2026 Baylee pinned Central `9f42822d5efaab134ac2240f68112eb3f75ddf5c` (its
main branch, with #217 to #219) for the orders about a gateway itself: their words
in `central_api::gateway_order`, the same words in the claim
`central_crypto::jwt::OrderClaim`, and `ProveAgain` for the client; and for what an
administrator of Central's orders from the client (`Change::SignOut`, `BarRanked`,
`LiftRankedBar`, `SetAiDailyGames`, `StopRankedHosting`), the seasons they read
(`Ask::Seasons`) and the player's own question why a search was refused
(`ranked::Request::Barred`). In central-crypto `jwt` changed in what a claim may
say; its arithmetic and its signatures are those of the pin below, and its tree was
`4f8778ea44a766e49ba8fb40f5cd5a0788162ac5`. #218 raised its `thiserror` and
Central's `tokio`, which Baylee's lock file follows. OPAQUE, VOPRF, `elliptic-curve`
and `crypto-bigint` stay at the reviewed versions, and curve25519-dalek 4.1.4 under
them was in Baylee's lock file already. Migration 000085 goes with it.

On 29.12.2026 Baylee pinned Central `2840d69bd6d35a34e8af539acfe09d09f0a781f0`
(its main branch, #216) for the sign-in of Baylee's own page
(`central:docs/page-sign-in.md`). central-crypto gained a wrapper of the
master key under Central's half, for the page's reload, and nothing of its
arithmetic changed; its tree was `b2b9f42f3b57f86c1f61338596cb0bb049926f9c`.
Migrations 000083 and 000084 go with it. From the same line comes what its
own administrators are told of a ranked game once its operator allows it
(`admin_ranked_players`): who sits in it (`Ask::Seated`) and what the two
players wear. Its `SeatedGame` is read by the
client alone. The other versions Central locks are those of the pin below; what
#211 adds are Central's own release tools, which nothing here uses.

On 28.12.2026 Baylee pinned Central `e9c9ad83bc5d28af776754f0bf156205ed9cdda0`
(its main branch, with #207, #208 and #209) for hosts that come back on another
build and keep their running ranked matches (`docs/protocol.md` §"An update and
the ranked matches that run"). The crates the client and the gateway use are
unchanged from the pin below, the central-crypto tree and the migrations among
them; only the server the tests start is another. Central's own lock file moved
with #209, its Ristretto packages did not.

On 26.12.2026 Baylee pinned Central `b25eb082cfbcd3bdb7ce518da926c3d39ef0041b`
(Central's branch `claude/admin-suite` on top of #205) for the order tokens of a
gateway's administrators (`GatewayOrderToken`), for whether an account is one of
them (`GatewayAdministrator`) and for what Central's own administrators ask from
the game client (`AdminClient`), its sums among them.
Central's locked dependencies are unchanged from the pin below, and its
migrations 000081 (#205) and 000082 (two new tables) go with it; the central-crypto tree is `821a07372372882f00d14aa0583c3e2df05fdb87`.

On 24.12.2026 Baylee pinned Central `fdd334a83c29294fe1f3999668a1c4908d5d77c6`
(Central #200, #201, #203 and #204) for the finished ranked games a player shows
in public (`OwnGames`, `PlayerGames`), which the profile book reads. The
central-crypto tree remains `58e1a6378dc0e5bc015882e9bf3111a671b2a1d6`; Central's
locked dependencies, its migrations and its database grants are unchanged from
the pin below.

Earlier on 24.12.2026 Baylee pinned Central
`7085a88148baafccdae4d0742050605ba201a444` (Central #197, #198 and #199) for a person's own ranked games in the replay list
(`docs/protocol.md` §"A person's own ranked games"), for the AIs of the upper
leagues (what an AI's runner asks of its setup, reports and says of the ways to
its model) and for the awards (`own_awards`, `player_awards`). The central-crypto
tree remains `58e1a6378dc0e5bc015882e9bf3111a671b2a1d6`, and Central's locked
dependencies are unchanged from the pin below. Central's migration 000080 and its
database grants go with it.

On 23.12.2026 Baylee pinned Central `c69deb6593bd709f9daf3f8d5fc738fbd8d93aae`
(Central #194, #195 and #196) for the room's assistant and the administrator's
acts at a gateway. The central-crypto tree is now
`58e1a6378dc0e5bc015882e9bf3111a671b2a1d6`: what changed in it is the claims of a
gateway token, which name one act on one game and last 60 seconds then, and
their tests. The password exchange and everything that reaches the bigint
crates is as reviewed. The manifests, the locked dependencies, the migrations
and the database grants are unchanged from the pin below.

Earlier on 23.12.2026 Baylee pinned Central `1b0d09b7aa4140cd026ec76d83fe956b215c546b`
(Central #191, #193 and #192). The client's account page needs #191: its
picture, display name, sessions and public page. The others change Central's
own ranked rules and its administration; on the wire they add four optional
fields to the ranked export. The central-crypto tree remains
`09c4427e0baa415cb689a9e5da58f80222d23d7d`. The manifests of the crates
Baylee builds are unchanged from the pin below, and so are the locked
dependencies and the reviewed crypto consumers.

On 21.12.2026 Baylee pins Central `2a5c64f248a6ab9f669fe0a1625aba8ceff647fb`.
The SDK adds the personal gift label and negotiates inherited placement
progress in ranked table summaries. The central-crypto tree remains
`09c4427e0baa415cb689a9e5da58f80222d23d7d`. Manifests, locked dependencies
and the reviewed crypto consumers are unchanged from the pin below.
The pinned service fixture includes migration 000074. Edited deck versions
retain placement through 75% replacement. The client negotiates this
separately from wins, losses and draws. Older Central services are probed
without a title before falling back to the original table request.

On 20.12.2026 Baylee pins Central `64ac0ea48bdd39fc8d3a772b0d6e7c62c291e61e`
for the browser's sign-in at a gateway (Central #183). The central-crypto tree
remains `09c4427e0baa415cb689a9e5da58f80222d23d7d`; Central's manifests and
lockfile are unchanged since the pin below. The local service fixture requires
migration 000072 and its database grants.

On 19.12.2026 Baylee pins Central `226ccd040ce01e4a921bd190433df811aeed8f6e`
for the optional `TableDecks` seat operation. The central-crypto tree remains
`09c4427e0baa415cb689a9e5da58f80222d23d7d`. The client and API changes
add the match-specific display data and validate the response. The manifests
and dependency versions in Central are unchanged. The local service fixture
requires migration 000071 and the matching database grants.

On 18.12.2026 Baylee pins Central main `463ac7d6582e82b5035b0f643822a725c2d52537`,
after #180 replaced the log-review branch. The central-crypto tree is still
`09c4427e0baa415cb689a9e5da58f80222d23d7d`, the same as at the structured
log SDK pin below, and Central's lockfile resolves the same crypto
versions. The locked all-feature reverse tree for crypto-bigint 0.5.5
still runs only through elliptic-curve 0.13.8 in the voprf and opaque-ke
chain (`crypto-bigint-scope`).

The structured log SDK pins `5ad177d112367f8d9cdbe0d01764f33c17b49793`.
Compared with the previous log pin, central-crypto changes only its hpke
manifest requirement from 0.15.2 to 0.15.3. The crate tree is
`09c4427e0baa415cb689a9e5da58f80222d23d7d`. The locked all-feature reverse
tree for crypto-bigint 0.5.5 still runs through elliptic-curve 0.13.8
in the voprf and opaque-ke chain.

The game log SDK pin `b317ad69c7e69af10d767a33759b72c6d1a8e136` adds
only the two assistant tasks in central-api/src/assistant.rs over the artwork
pin below. The central-crypto tree is still
`247d20fd65e4bd0ee252b10e6ea5ab42bfd48e79`. The locked all-feature
reverse tree and the manifests are unchanged.

On 17.12.2026 the single-representation artwork transport pins Central at
`a7e98dbd84fe6f281da12f4376e16c6f5592c680`. Against the pin below the
changes are limited to artwork authorization, variants, the related
migrations, grants and tests. The crypto tree remains
`247d20fd65e4bd0ee252b10e6ea5ab42bfd48e79`. No Central manifest or
lockfile changed. The all-feature reverse tree still reaches
`crypto-bigint` 0.5.5 only through `elliptic-curve` 0.13.8.

On 13.12.2026 we checked the table-presentation branch's Central pin
`d8afa04951df3ff6f4b2e480f98cbf365c1a3d28` against `06a65f3f`. The diff
is confined to the assistant's loop policies, their tests and documentation.
Both revisions have the same `crates/central-crypto` Git tree
(`247d20fd65e4bd0ee252b10e6ea5ab42bfd48e79`), manifests and lockfile.
`cargo tree --locked --workspace --all-features -i crypto-bigint` shows
the same versions and reverse paths as the review below.

The waiting-room branch (12.12.2026) pins Central at
`06a65f3f8871bd29080fe78cf36f1afda733182e` for the optional
`room` assistant task. Against the 10.12 pin, the SDK diff comprises
the assistant API and transport tests. The crypto tree is unchanged.
Central instances without the task still support local starting positions.

Since 10.12.2026 (0.3.4-beta.o2) Baylee pins Central at
`8d67725ee0e51b64e4078c6f5de130c65224ca7d`. Against the pin below, the
three SDK crates changed only their licence (`MIT OR Apache-2.0`, with
`LICENSE-MIT` and `LICENSE-APACHE` beside each manifest) and not one line
of code (`git diff eff93a60 8d67725e -- crates/central-{api,client,crypto}`),
so the RUSTSEC-2026-0387 review stands; the `central-crypto` tree is now
`247d20fd65e4bd0ee252b10e6ea5ab42bfd48e79`. Central's source-available
crates name `LicenseRef-Baylee-Central-Source-Available-1.2` (`deny.toml`).

Since 09.12.2026 Baylee pins Central's `main` at
`eff93a60f68ebee0363be73c2787230d18105e25`: on top of the serde pin below,
the site's touch targets (#154), guides (#156), `resvg` 0.51 for profile
pictures (#157, which Baylee does not link) and the dependency upgrade of
9 December (#155, Central's `docs/dependency-proposal/upgrade-2026-12-09.md`:
`sha2` 0.11.3, `hpke` 0.15.2, `getrandom` 0.4.4, `rustls` 0.23.48). No
migration; `ops/grants.sql` is unchanged. The `central-crypto` Git tree is now
`a59d6f652acaebdff7faee0da71e4dc53bceb0f0`: its manifest's three pins move,
with Central's source fingerprint renewed on the owner's go; the OPAQUE
suite, its versions and the reverse graph down to `crypto-bigint` are
unchanged. `rustls` 0.23.48 deprecates the *ring* provider; Baylee keeps
*ring* for 0.3.4, and its four uses (the client table's socket TLS and its
security test, the process default of the seat and of its ranked runner)
say so in an `expect(deprecated)`. In Baylee's lock file the `central-*`
entries, `getrandom`, `hpke`, `r-efi`, `rustls` and `sha2` move.

The serde pin of 09.12.2026 moves Central to its `main` at
`7121dc2c114f3285ef1586a55b15fe80cb1cd09b`: pull requests 149 to 153 on top
of the MCP pin below, of which only #150 reaches what Baylee links
(`serde` 1.0.230 in place of the yanked 1.0.229; the others change the
website, its guides and the changelog). No migration comes with it;
`ops/grants.sql` is unchanged. The `central-crypto` Git tree is now
`bc1a7b8ebe10233b109eeb508a88d2536539a64c`: its manifest's optional `serde`
pin moves, with Central's source fingerprint renewed in the same pull
request; the OPAQUE suite, its versions and the reverse graph down to
`crypto-bigint` are unchanged. In Baylee's lock file the `central-*` entries
and `serde` move; Central protocol 3 and the game protocol are unchanged.

The MCP pin of 08.12.2026 moves Central to its `main` at
`7f4834c81420e4c2172de99401f1c480c816df43`: Central's MCP pull requests 144
to 146 (public reads and operator telemetry, the model runner's seat handoff,
consented account reads) and #148. Its `central-crypto` directory has the same
Git tree as the weekly dependency pin below. The shipping gate verifies the exact OPAQUE suite's reverse graph.

The dependency pin of 07.12.2026 moves Central to its `main` at
`707253e17355cd6d39d7d885eece588b9e285f42`: pull requests 139 to 142, the
`serde_json` 1.0.157 security update (RUSTSEC-2026-0649 and -0650) and the
weekly dependency upgrade of 7 December (#147, Central's
`docs/dependency-proposal/upgrade-2026-12-07.md`: `hyper` 1.13.1, `rustls`
0.23.47, Leptos 0.9.0-rc2). No migration comes with it; `ops/grants.sql` is
unchanged. The `central-crypto` Git tree is now
`308272a6b589a91725c3153295b507de7df5a81c`: its manifest's optional
`serde_json` pin moves to 1.0.157, with Central's source fingerprint renewed in
the same commit; the OPAQUE suite, its versions and the reverse graph down to
`crypto-bigint` are unchanged, and Central's `cargo xtask crypto-scope` passes
at this tree. In Baylee's lock file the `central-*` entries, `hyper`,
`rustls` and `serde_json` move; Central protocol 3 and the game protocol are
unchanged.

The administration pin of 04.12.2026 (0.3.3-beta.o1) moves Central to its
`main` at `f698b52ba51f0bc42b9a68d3547e2da4af6b41b1`: pull requests 132 to 138
on top of the ranked clock pin below (the strip's people and AIs online,
local model servers and Anthropic's Messages API for the assistant, PGO for
`central-service`, the start page, crawlers, and the administration area
without reloads). Migrations 000060, 000062 and 000063 come with it (the
assistant's local servers, its Anthropic kind and wider CHECK ranges);
`ops/grants.sql` is unchanged. The `central-crypto` Git tree is still
`777bf43ba1223ed4b783a65557a6cd96e010b037`, byte for byte the reviewed one,
so the OPAQUE suite, its versions and the reverse graph down to
`crypto-bigint` are unchanged; only the `central-*` entries of Baylee's lock
file moved, and Central protocol 3 and the game protocol are unchanged.

The ranked clock pin of 03.12.2026 moved Central to its `main` at
`8cbd58a1b073a761c180a55a56d015b7f37c605d`: pull requests 122 to 126 and 129
on top of the Advent completion pin below (Ko-fi tips, the privacy notice of
02.12.2026, the website strip, the assistant served by Central, five minutes a
ranked question and the host's `HostRequest::AiSeats`, which
`baylee-gateway/src/ranked/mod.rs` asks at launch). Migration 000059 (the
assistant's settings) and its grant come with it, the integration fixture's
copy of `ops/grants.sql` following. The `central-crypto` Git tree is now
`777bf43ba1223ed4b783a65557a6cd96e010b037`: pull request 125 adds
`sealed.rs` (XChaCha20-Poly1305 under an HKDF-SHA512 key derived from the
service's OPAQUE setup, for the assistant's provider key) with no manifest
change, so the OPAQUE suite, its versions and the reverse graph down to
`crypto-bigint` are unchanged, and Central's `cargo xtask crypto-scope` passes
at this tree. Only the `central-*` entries of Baylee's lock file moved; Central
protocol 3 and the game protocol are unchanged; the native shipping gate
checks the all-feature reverse dependency graph at this pin.

The Advent completion pin of 02.12.2026 moved Central to its `main` at
`13e192c78dce92376018affcfc5582494a0e9fe3`: pull request 121 alone on top of
the dependency run below, Central's `POST /v1/advent/complete`, where the
official gateway attests an Advent door its replay verified
(`baylee-gateway/src/routes/advent.rs`). It brings no migration, no grant, no
manifest or lock file change; the `central-crypto` Git tree and this review
stand, and only the `central-*` entries of Baylee's lock file moved.

The dependency run of 30.11.2026 moved Central to its `main` at
`96ed52115dc9bc857464058a1c18a9443d8dbaba`: pull requests 105 to 120 on top of
the AI players' pin below (season-finish awards, the ranked leaderboards on
the website, leagues by Elo alone, the AI players' carousel and seat budget,
the browser-to-client pairing handoff, the restored `sha2` 0.11.1 and the
weekly dependency update). Its migrations 000056 to 000058 and their grants
come with it, the integration fixture's copy of `ops/grants.sql` following.
Upstream yanked `sha2` 0.11.2, so Central went back to 0.11.1: the
`central-crypto` Git tree is now `12800587ce7e65d6c5c86e45a4ffeff490db0256`,
which differs from the AI players' pin (`fecfee3b…`) only in that manifest
line, and Central's source check pins the crate's earlier reviewed fingerprint
again (`82d4fdc9…`, Central's `docs/crypto-proposal/bigint-advisory.md`). The
OPAQUE suite, its `opaque-sha2` 0.10.9 and `rand` 0.8.8 and every production
source are unchanged. Baylee's lock file follows to `sha2` 0.11.1; Central
protocol 3 and game protocol 70 are unchanged; the native shipping gate checks
the all-feature reverse dependency graph at this pin.

The AI players' pin of 27.11.2026 moves Central to its `main` at
`d93c46daff0a0b13581be076b3f3a9e3dc88d81c`: pull request 98 (AI players in
Ranked), squashed on top of 104 (the privacy policy of 27.11.2026, Tower
Echoes), on top of the open-beta pin below. Its migration 000055 and grants
come with it, the integration fixture's copy of `ops/grants.sql` following. The
`central-crypto` Git tree is unchanged
(`fecfee3b4b4433a4bfd5a57ae9b1fb4154c141f8`), and so is Central's own lock
file, so this review stands; only the `central-*` entries of Baylee's lock
file moved.

The open-beta release of 27.11.2026 pinned Central to
`8d6ac023040b2e3c31189df4c3fa4903b2333056`: Central's pull requests 92 to 103
on top of the pin below, without 95 and 98 (minimum age 13, the `bgt_` token
prefix, feedback report tokens, erasure after a restore, Rust 1.100, the ranked
privacy texts and terms, ranked data in the account download, pruned queue
tickets and the friend-invite link). Its `central-crypto` Git tree is still
`fecfee3b4b4433a4bfd5a57ae9b1fb4154c141f8` and Central's lock file is
unchanged, so the advisory scope below holds as it is. Baylee's lock file
moves only the Central crates' source revision, and the gateway's copy of
Central's runtime grants follows its `ops/grants.sql` (report tokens).

The dependency upgrade of 25.11.2026 pinned Central to
`e96792ffd170a62fe038444fb7fe1a14a85f6e35` (Central's pull request 91 on top
of its test pull request 90). Against the ranked-seat pin below, the
`central-crypto` Git tree (now `fecfee3b4b4433a4bfd5a57ae9b1fb4154c141f8`)
differs in three files: two test-only additions (`src/context.rs`'s
`#[cfg(test)]` module and `src/jwt/tests.rs`) and one manifest line, `sha2`
0.11.1 → 0.11.2, the hash its vaults and chat use. The OPAQUE suite, its
`opaque-sha2` 0.10.9 and `rand` 0.8.8 and every production source are
unchanged, and Central's own source check pins the crate's new fingerprint
(Central's `docs/crypto-proposal/bigint-advisory.md`). Baylee's lock file
follows to `hyper` 1.13.0 and `sha2` 0.11.2; the native shipping gate checks
the all-feature reverse dependency graph at this pin.

## Earlier SDK revisions and protocol checks

The SDK that opens ranked seats with game protocol 70 pinned Central to
`10f565b3ac80c5a5ddd06ab8afa2e0a7f05a45e4`. From the Advent and division
cosmetics pin `fa3c1475cce4db0002af42ed93eefc00d8f9a332` it differs in the
relay's version constant, that constant's test and one sentence of Central's
operations manual. Both have the same complete `central-crypto` Git tree
(`651a67f5f17c9ed57caa2b63922cef9e01362a90`), crate manifest and
workspace lockfile as the reviewed replicated ranked revision below. The native
shipping gate checks the all-feature reverse dependency graph at this pin.

The replicated ranked SDK pins Central to
`41ea44171665507ab23eb81232132d77ee08ae21`. Compared with
`52f8bd30`, four files in `central-crypto` change. Gateway JWT validation
checks the new seat purpose, alias, generation and absence of identifying
fields. The existing token lifetime constant moves to the crate root and its
former module re-exports it. The crate manifest, OPAQUE suite and Ed25519
signing and verification routines are byte-identical across the two pins.
Baylee checks the exact Git revision and the all-feature reverse dependency
graph. Central's source check binds the whole reviewed crypto crate to SHA-256
`fa10ed2a3713c2f3625bce90f1cda9bbd037d2b714e9b9ba495d1f272e66449a`.
[Central's review at the pinned revision](https://github.com/AceVik/baylee-central/blob/41ea44171665507ab23eb81232132d77ee08ae21/docs/crypto-proposal/bigint-advisory.md#ranked-seat-credentials-and-scoped-proof-23-november-2026)

The ranked SDK revision `52f8bd3049b7bf804516d4e9dc6277b152834634`
adds an exact match identifier to ranked admission
and an optional source digest to legacy migration. Within `central-crypto`
the changes are confined to the JWT claims and their tests. We reviewed the
changes from the earlier November 22 pin and verified the same reverse
dependency paths to bigint. Central checks the reviewed source fingerprint
`f626b2a4fa0ede961db84fafe99112bfed8e943fb30b20b2d10ae1948cf70e17`.

[RUSTSEC-2026-0387](https://github.com/RustSec/advisory-db/blob/main/crates/crypto-bigint/RUSTSEC-2026-0387.md)
reports variable-time arithmetic in `crypto-bigint`, fixed in 0.7.6. The
current dependency chain contains 0.5.5 through `elliptic-curve` 0.13.8,
`voprf` 0.5.0 and `opaque-ke` 4.0.1. The elliptic-curve dependency requires
bigint 0.5, so changing the lockfile to 0.7.6 is not a compatible upgrade.

For `0.1.0-beta.9c`, the Central dependency migration was reviewed again:
`Suite` still fixes both the OPRF and TripleDH group to Ristretto255, using
the explicit SHA-512 0.10 compatibility type required by OPAQUE 4. The fixed
Argon2 KSF moves to 0.6 with unchanged salt, parameters and wiped work memory;
its output is compared against OPAQUE's previous Argon2 0.5 implementation.
The current SHA/HKDF/HMAC APIs used by vaults and chat do not add a bigint
consumer. Central pins the reviewed crypto source fingerprint to
`399770971518b98546ad6380b7579245b933489e12efd2cc1075b8b7fdb19946`.
Baylee's shipping guard still requires the exact Central Git revision and
the same OPAQUE/VOPRF/elliptic-curve/bigint versions and reverse graph. This
is a renewed scope review, not a claim that bigint 0.5 has been patched.

The Daily/Weekly SDK pin was reviewed again on 13 November 2026, from
`2f2bf720672cc6b26be3f93274fed7f0be5da4c8` to
`072312d4fa23fa8a9b9ab29c45a0cc505835d803`. The crypto source diff adds only
`proof.rs` and its module declaration: registration's owner-approved Argon2id
proof of work over public nonce/counter inputs. The crate manifest and OPAQUE
sources are unchanged; the production path uses existing Argon2 APIs and no
group or bigint operation. Relevant dependency versions, checksums and callers
are unchanged, although Central's full lockfile gained unrelated web/image crates.
Central's source fingerprint at the new pin is
`823835c3ae4a69df21a07a4c2975e57ee7c4bd51473d1fa28ea5437f9ffc1e10`.
An independent agent's read-only source review found no expansion of the exception.
The shipping guard still checks the exact Git pin and complete all-feature reverse
graph, including inactive optional consumers; no check or advisory is waived.

The Tower SDK pin was reviewed on 14 November 2026, from
`072312d4fa23fa8a9b9ab29c45a0cc505835d803` to
`88612dc0d31a9bb94a9d08d6460db72fbdce39bb`. The entire `central-crypto`
tree (manifest included), Central's lockfile and its bigint advisory scope
document are byte-for-byte unchanged between these commits. The fingerprint
above and the same Ristretto-only source argument therefore remain applicable.
The shipping guard advances only its exact Git identity; all package versions,
source checks and the all-feature reverse-consumer graph remain mandatory.

The separate Tower identity capability advances that pin to
`913a3bed81b6187b30529d4114cd8334d15e30ce` on 14 November 2026. The three
SDK manifests and the entire `central-crypto` tree are unchanged from the
previous pin. The added SDK operations delegate the existing opaque token
type to a distinct operator-configured Tower origin with online session
introspection. They add no cryptographic primitives or dependency features.
The same exact-source and reverse-consumer checks remain in force.

The Tower accomplishments SDK pin advances to
`4b14dcf05c770639deb49443e34d23e3536e8c74` on 15 November 2026. All three SDK
manifests, Central's root manifest and lockfile, and the entire
`central-crypto` tree remain byte-for-byte unchanged from
`913a3bed81b6187b30529d4114cd8334d15e30ce`; the diff adds only `tower_awards`
JSON wire types in `central-api` and HTTP transport methods in
`central-client`. The same exact-source and reverse-consumer checks remain in
force.

The contact status pin advances to
`7c2a801c862e836cad0a292344bb62d5d5add301` on 19 November 2026, and this one
is not byte-for-byte: it was read again. Each of the three SDK manifests
changes one line, the `zeroize` pin from 1.9.1 to 1.9.2, and that line is the
whole diff of the `central-crypto` tree; no source file, feature or other
dependency of the crate changed, and Central renewed its source fingerprint
for it to `90a16779381ae9646d5c460fd42db79c060e91b3fd40738f58a9359990aa865c`.
`central-api` gains the status's own types (`presence.rs`), the funding and
released-export wire types and further JSON wire types; `central-client`
gains the three status requests (`presence.rs`). None of it is cryptography
and none adds a dependency. Central's lockfile did change, for its dependency
upgrade of 18 November 2026, but `crypto-bigint` 0.5.5, `elliptic-curve`
0.13.8, `voprf` 0.5.0 and `opaque-ke` 4.0.1 stand in it as before, and its
own advisory document says who reaches them. In Baylee's lockfile the pin
moves `zeroize` to 1.9.2 and `ureq` to 3.5.2 and adds `central-funding` with
`roxmltree` under `central-identity`, gives `central-http` the `sha1` 0.11.0
and `base64` 0.22.1 already in the lock (the push socket's handshake) and
lets `central-migration` depend on `sea-orm` instead of `sea-orm-migration`;
these are crates the gateway and the local provisioning build and the client
does not. No edge to the affected arithmetic is added. The same exact-source
and reverse-consumer checks remain in force.

The shared-table pin advances to
`5e14290b74afdebb7dc704cf37ded110044cc50a` on 19 November 2026 (Central #76: a friend's
table through presence, `docs/client.md` §"The contact status"). The three
SDK manifests, Central's root manifest and lockfile, its `ops/grants.sql` and
the entire `central-crypto` tree are byte-for-byte unchanged from
`7c2a801c862e836cad0a292344bb62d5d5add301`. `central-api` gains the shared
table (`presence::Table` with its bounds, `table_frame`) and
`ReportPresence`'s optional `table`; `central-client` gives
`report_presence` the table as a fourth argument and adds `read_table`. None
of it is cryptography and none adds a dependency; in Baylee's lockfile only
the Central Git sources move (the eight pinned crates and `central-funding`,
`central-mail` and `central-picture` under them), and no registry package.
The same exact-source and reverse-consumer checks remain in force.

The profile-pictures pin advances to
`7e6c6a65a3aefa3d37645a0e31fc92058b29259e` on 19 November 2026 (native
`SocialRequest::Pictures` keys, M6, and the SVT-AV1 animated-picture encoder
fallback). The three SDK manifests, Central's root manifest and lockfile, its
`ops/grants.sql`, `central-api` and the entire `central-crypto` tree are
byte-for-byte unchanged from `5e14290b74afdebb7dc704cf37ded110044cc50a`.
`central-identity` permits `SocialRequest::Pictures` on the native listener
while still refusing picture reports, `central-picture-codec` falls back to
`libsvtav1` for opaque animations where ffmpeg lacks `libaom-av1`, and
`central-client` updates its picture doc comments. None of it is cryptography
and none adds a dependency; in Baylee's lockfile only the Central Git sources
move (the eight pinned crates and `central-funding`, `central-mail` and
`central-picture` under them), and no registry package. The same exact-source
and reverse-consumer checks remain in force.

The 22 November 2026 pin `92832704d56f6c915c669305c9fbfa2ccde598aa`
updates `url` to 2.5.9 for RUSTSEC-2026-0592 and `form_urlencoded` to 1.2.3.
Central updates its lockfile, the manifests of `central-api`,
`central-postgres` and `central-funding`, the approved dependency versions
and the generated browser WASM and its checksum. The reviewed `central-crypto`
tree is identical to the 19 November revision. The shipped-features check
verifies its exact Git source and the Ristretto dependency graph.

The former Central revision
`0a941953f8c0d5573e82e0979e7faf1fb9e40299` contains the `central-crypto`
source tree reviewed independently by two models on 24.10.2026, with two
additions. The 31.10.2026 pin (Central #54, and #52's version) adds the
pairing of the website with this client: `central-crypto::pairing` seals the
master key with RFC 9180 HPKE (hpke 0.15.1 over x25519-dalek 3.0.0 and
curve25519-dalek 5.0.0, which Baylee's graph already held; the owner's
approval of 30.10.2026), and `vault::derived` derives the key check and a
local vault's key with HKDF-SHA-512. Neither touches the OPAQUE suite, and
none of those crates depends on `elliptic-curve` or `crypto-bigint`; a second
model reviewed the pairing, and Central's guard pins the fingerprint again.
The 30.10.2026 pin added the legacy store's sign-in, whose
`central-crypto::legacy` (behind `server`, which the client does not enable)
derives the official gateway's Argon2id with argon2 0.5.3, the version
opaque-ke already uses, and touches no suite, group, OPRF or key-exchange
type. An independent agent reviewed that change for this scope without a
finding. The same day argon2's `zeroize` feature came on (owner's approval),
named by `central-crypto` directly: argon2 wipes its own blocks for that
check and the OPAQUE stretch alike, and the lockfile gains only the edges
`argon2 → zeroize` and `central-crypto → argon2`. Central's own guard pins
the crate's new fingerprint (baylee-central
`docs/crypto-proposal/bigint-advisory.md`). The 28.10.2026 pin had added the
memorial website and that fail-closed source/graph guard for Central's
matching advisory exception. The 30.10.2026 pins also bring gateway tokens,
the account area and the administration (Central #48, #49), the website's
follow-ups (#50) and the official gateway's move to gateway.baylee.app with
sign-in by token before approval (#51), over password change, roles, reset,
deletion and export (#42 to #47); `git diff 3ae5035 0f8005d --
crates/central-crypto` is empty, so the crypto crate changes only by the
two additions above. Argon High
reviewed the reached Ristretto/hash-expansion sources again without a
confirmed finding. Its private, fixed `central-crypto::opaque::Suite`
selects Ristretto255 for OPRF and Triple-DH, with SHA-512. Both upstream
Ristretto implementations use `curve25519-dalek` points and scalars for the
secret arithmetic, including reduction and inversion. The reached
`elliptic-curve::hash2curve::ExpandMsgXmd` helper and its domain handling use
hashes, byte arrays, XOR and public lengths; they perform no bigint arithmetic.
Its `U256` is a typenum length, not `crypto_bigint::U256`. The affected
arithmetic is therefore unreachable through this reviewed fixed suite; this
is not a general safety claim for bigint 0.5.5.

The crypto source at `24bf90dae9ae0175c6bcd4701bdebd87dd3e19d1` was re-reviewed
by the implementing agent on 2026-11-02; this is not an independent audit. The
fixed suite and all OPAQUE operations are unchanged. Its only OPAQUE source changes
make the existing Argon2 work-buffer guard crate-visible for legacy verification.
The added HPKE pairing uses X25519/HKDF/ChaCha, and chat uses Ed25519/X25519 and
XChaCha20-Poly1305. Neither added path calls the affected arithmetic. The actual
all-feature graph retains exactly the reverse edges below. Central's own
`cargo xtask crypto-scope` additionally pins the complete crypto source fingerprint
`399770971518b98546ad6380b7579245b933489e12efd2cc1075b8b7fdb19946`
and exact curve/signature features; its review is in
`docs/crypto-proposal/bigint-advisory.md` at that immutable revision. The native
guard now pins the merged Central main revision
`df00faf8d9f434cfa2bf030b99e11edd04b08e25` (Central PR #61), which includes
the finished PWA used by the deployment hook, migration/logout fixes and the
reviewed beta.9c dependency migration described above. The previous PWA-inclusive
pin `2b54a3944150a1aecbc20b94854966d787d31cd5` had identical crypto sources
and dependencies to `f66568b985656eb1677c33c6f6515e107b126c93`; beta.9c
requires the renewed source review and fingerprint. No scanner ignore or
allowed reverse edge was broadened.

Baylee's session tokens (§"Sessions") pin Central's working branch
`c42/session-tokens` at `2f2bf720672cc6b26be3f93274fed7f0be5da4c8`, until it is
merged and the pin moves to Central's `main`. That revision adds
`central_crypto::jwt` behind a feature of its own, Ed25519 by the
`ed25519-dalek` the crate already used, and pins the source fingerprint again in
Central's guard, to
`aea8b222bd01ea3e0faa2682007a2050ef89c34613e07b45b582d1462c7f4904`. No OPAQUE, OPRF
or key-exchange code changed.
