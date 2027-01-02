# Which version to check

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** An index to the **normative** version notes.
**For** anyone reading a record, admitting a client or updating a host.

**In short.** Read the table's protocol for its messages, the view version
for what a seat can read and the preset for how the rules play. The engine
link tells the gateway what it can ask an engine to do.

## Layouts

| Question | Where to check |
| --- | --- |
| Can this client join? | [The handshake](connecting.md#which-side-checks-the-protocol) and [protocol changes](../../crates/baylee-protocol/src/lib.rs) through 70, which adds excluded supertypes to `ChooseCardName`. |
| Can it read this frame? | [The view changes](../../crates/baylee-view/src/lib.rs) through 122, including Archenemy and team combat. See [patches and positional fields](views.md). |
| Can this engine host it? | [The engine link](connecting.md#engine-link-revisions) and [the compatibility tests](../../crates/baylee-protocol/tests/engine_link.rs). |
| Can it replay the game? | The [record](records.md) and the [revision in the preset](rules-revision.md), including [revisions 7–9](revisions-7-9.md) and [revision 10](revision-10.md). |

[Adventure](adventure.md), [Tower](tower.md) and the [social socket](social.md)
have their own versions. Agreeing on a game protocol alone does not open them.

## Older data

- [The first envelopes](../history/2026-08-29-protocol.md) carried JSON.
  Protocol 41 and view 89 introduced the current binary game payloads.
  Protocol 42 and view 90 added patches.
- [The socket transition](../history/2026-10-31-socket-tickets.md) ended
  without changing the layout of a frame.
- [The protocol 44 boundary](../history/2026-11-12-engine-records.md)
  matters when converting training data.
- [The first nine rules revisions](../history/2026-12-30-rules-revisions.md)
  date the changes. A record's preset decides which ones apply.
