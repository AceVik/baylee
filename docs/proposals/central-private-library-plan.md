# Private replays across devices

[Documentation](../README.md) › [Plans](README.md)

**What this is.** A proposed account archive for replays. **For** developers
working on account storage and game history.

**In short.** The [private deck library](../../crates/baylee-account/src/decks/mod.rs)
stores decks. The [replay list](../../crates/baylee-client-core/src/replay/library.rs)
combines local records and games available from the gateway. A private
archive needs its own entry type and rules for access.

Start with a replay a participant is allowed to see. Preserve that perspective
through export, upload, download and deletion. Check whether an interrupted
upload can be retried without a duplicate. Decide how to identify a game from
a gateway that is no longer available.

[Replay design and acceptance tests](../history/2026-12-30-proposals/central-private-library-plan.md#replay-archive-separate-implementation) ·
[Hidden information](../overview/hidden-information.md)
