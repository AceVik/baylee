# Design register on 30 December 2026

[Documentation](../../README.md) › [Open proposals](../../proposals/README.md)

These are the original plans and reports, including their status **at the
time of writing**. A working feature below means the main path was present
in the source. It says nothing about deployment or optional extensions.

## Working features

| Original design | Where to check what was built |
| --- | --- |
| [AI players](ai-players.md) | [Opponent choice and badges](../../../crates/baylee-client-core/src/aiplayers.rs). The local count of games against them is device-specific. |
| [Deliberation](baylee-ai-thinking.md) | [Thinking during play](../../../crates/baylee-train/src/netplay4/thinking.rs). Support depends on the model. |
| [Browser sign-in](browser-sign-in.md) | [Sign-in](../../central-login.md). Central also has the gateway consent page in `central-web/src/islands/authorize.rs`. |
| [Sessions](central-session-tokens.md) and [links from the website](deep-links.md) | [Account reference](../../central-login.md) and [link reader](../../../crates/baylee-client-core/src/deeplink.rs), including pairing |
| [Desktop MCP](client-mcp.md) and [hosted seats](hosted-mcp.md) | [Client MCP](../../client-mcp.md), [hosted seat worker](../../../crates/baylee-client-mcp/src/seat/hosted.rs) and [gateway](../../../crates/baylee-gateway/src/hosted_mcp/mod.rs) |
| [Daily and Weekly](daily-weekly-challenges.md) | [Challenge packages](../../challenges.md) and [execution material](../../../crates/baylee-challenges/src/lib.rs) |
| [Game log and absence](game-log-design.md) | [Seat log](../../../crates/baylee-client-core/src/gamelog.rs) and [absence rules](../../overview/a-game.md#when-somebody-goes-missing). The client renders entries in the current language. |
| [Recovery](games-survive-restarts.md) | [Gateway keeper](../../../crates/baylee-gateway/src/keep/mod.rs) and [updates](../../overview/gateway-update.md) |
| [Search from a seat](lookahead-design.md) | [Forking a simulation](../../../crates/baylee-engine/src/engine/simulation.rs) |
| [Card query](query-spec.md) | [Parser and writer](../../../crates/baylee-client-core/src/cardquery.rs). Unknown keys survive a round trip. |
| [Ranked replication](ranked-replication.md) | [Two-engine test](../../../crates/baylee-gamehost/src/session/tests/twins.rs) and [ranked protocol](../../protocol.md#gateway-hosted-ranked-duels) |
| [View updates](view-patches.md) | [Patch tests](../../../crates/baylee-gamehost/tests/view_patches.rs) |
| [Tower run](tower-run-redesign.md) | [Run rules](../../../crates/baylee-tower/src/lib.rs), [authority](../../../crates/baylee-tower-service/src/lib.rs) and [Tower reference](../../tower.md) |

## Parts still open

| Original | What to use now |
| --- | --- |
| [Adventure format](adventure-format.md) | [Loan decks and group play](../../proposals/adventure-format.md) |
| [Model version six](baylee-ai-v6.md) | [Model evaluation](../../proposals/baylee-ai-v6.md) |
| [Card tests](card-tests-split.md) | [Rule numbering](../../proposals/card-tests-split.md) |
| [Private library](central-private-library-plan.md) | [Replay archive](../../proposals/central-private-library-plan.md) |
| [Signed media](signed-media.md) | [Key rotation](../../proposals/signed-media.md) |
| [Tower market](tower-echoes-market.md) | [Candidate items](../../proposals/tower-echoes-market.md) |

## Replaced designs

| Original | What superseded it |
| --- | --- |
| [Gateway vault](account-e2e-sync.md) | [Central account storage](../../central-login.md) |
| [Life sketch](adventure-life.md) | [Character statistics](../../../crates/baylee-world-protocol/src/rpg/stats.rs) |
| [Table redesign](redesign-proposal.md) and [visual programme](design.md) | [Client reference](../../client.md) |
| [Lobby and Tower](lobby-and-tower.md), [Echoes](tower-echoes.md) and [second design](tower-echoes-v2.md) | [Tower](../../tower.md), including the contracts for saved runs |
| [Fourth model](trained-ai-v4.md) and [phase plan](trained-ai-v6-plan.md) | [Trained AI](../../trained-ai.md). The phase name does not select a model. |

## Reviews, experiments and handovers

- [Client quality plan](client-quality-20261212.md) and [results](../client-quality-20261212.md)
- [House strength trials](house-ai-strength.md) and [training experiments](trained-ai-v5-refactor-training.md)
- [Open beta checklist](legal-open-beta.md). See [privacy](../../privacy.md) for current practice.
- [Tower preparation](tower-echoes-preparation.md), [readiness](tower-echoes-readiness.md) and [playtest checklist](tower-polish-20261116.md)
