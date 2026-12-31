# Light above and below the cards

[Documentation](../README.md) › [Client](../client.md)

**What this is.** What the atmosphere control changes. **Normative.**
**For** players and graphics developers.

**In short.** Use Atmosphere to adjust the aurora and the sparks of a
themed sky. The lands you play do not change the weather. The light must
leave the cards easy to read.

## The air over the table

The [sky material](../../crates/baylee-client-table/src/sky.rs) takes the
budget from the account preference. Off gives 0, Soft gives 0.5 and Full
gives 1. Soft is the default. The graphics level can still leave an effect
out. See [the sky](sky.md) for time, layers and motion.

The [core model](../../crates/baylee-client-core/src/atmosphere.rs) also
contains a calculation from land types. The table consumes the budget
without drawing that model. The six weights and former shader belong to
[the weather record](../history/2026-12-31-weather.md).

## Which surface covers another

Keep the transparent surfaces in lift order. Bevy sorts by camera distance
plus a bias. At an oblique angle, distance alone could paint a mat over
a shadow at the other end of the table. [The table](../../crates/baylee-client-table/src/table.rs)
uses `sort_bias(lift)`, the lift times 400,000. It changes the sorting key
and leaves the depth buffer alone.
