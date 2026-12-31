# Collection checks, September 2026

For the current behaviour see [the collection](../client-lobby/collection.md).

September 2026 follow-up validation: repeated native debug runs at 1600×938,
scale 2 on M1 Max measured about 44 FPS before the follow-up and 58 FPS with
viewport row mounting (24 state samples, 250 ms apart; not a release benchmark).
Control identities stayed unchanged during idle measurement. Live checks covered
scrolling, primary commander selection/removal, printing/finish changes, offline
house copies, and signed-in house copy → sideboard save → historical restore →
restore a later version. The temporary account deck was deleted after testing;
existing account decks were not edited. Native tests cover retained pane identity,
virtual-row unmount/remount, confirmation cancellation, text-buffer edits,
printing preservation, and partner role save/load. Clippy and a wasm compile check
cover both client targets and the gateway's extended pool wire record.

A live 1600×938 debug measurement after this refinement recorded about 75 FPS
and no idle control-identity changes. Large jumps reached the final catalog rows.
