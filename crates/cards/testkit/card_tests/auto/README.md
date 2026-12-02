# Auto-Discovered Card Test Drop-In Directory

To avoid merge conflicts in `shard_*.rs` and `planeswalkers.rs` across parallel PRs,
new card tests can be dropped directly under `auto/<shard_suffix>/` without touching
any shared shard module list.

`crates/cards/tests/shard_autodiscover.rs` automatically discovers every `*.rs` file
and subdirectory in `auto/<shard_suffix>/` and emits sorted module declarations into
the corresponding shard crate's `OUT_DIR/auto_mods.rs` (and
`OUT_DIR/auto_planeswalkers_mods.rs` for `auto/planeswalkers/` inside `baylee-card-tests-misc`).

## Supported `<shard_suffix>` subdirectories
- `artifacts_1`, `artifacts_2` (`pub mod artifacts` scope)
- `creatures_1`, `creatures_2`, `creatures_3`, `creatures_4`, `creatures_5`, `creatures_6`, `creatures_7` (`pub mod creatures` scope)
- `enchantments_1`, `enchantments_2` (`pub mod enchantments` scope)
- `instants_1`, `instants_2` (`pub mod instants` scope)
- `lands_1`, `lands_2` (`pub mod lands` scope)
- `sorceries` (`pub mod sorceries` scope)
- `misc` (top-level `shard_misc` scope)
- `planeswalkers` (`planeswalkers` module scope inside `baylee-card-tests-misc`)

## Supported drop-in layouts
- **Single card test**: drop `auto/sorceries/my_card.rs` (`use super::*;` + `#[test]`).
- **Zero-boilerplate grouped folder**: drop `auto/sorceries/promo_w5/card_a.rs`, `card_b.rs` (no `mod.rs` needed; an inline `mod promo_w5 { use super::*; ... }` wrapper is generated automatically).
- **Custom grouped module**: drop `auto/sorceries/promo_w5/mod.rs` (`use super::*; mod card_a; mod card_b;`) alongside `card_a.rs`, `card_b.rs` (do not place a sibling `promo_w5.rs` next to `promo_w5/`).
