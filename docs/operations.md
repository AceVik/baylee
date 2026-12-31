# Releasing Baylee with Central

[Documentation](README.md) › [Releases](release/README.md)

**What this is.** Where to look when a release waits for Baylee Central.
**For** the person running `cargo tools release central-await`.

**In short.** The command names a page in Central's repository. Check the
revision required by [Baylee's release](releasing/cut.md#central-first)
before retrying the job.

## Updates from signed packages

Follow [Central's update instructions](https://github.com/AceVik/baylee-central/blob/main/docs/operations.md#updates-from-signed-packages).
Central installs its own package. The Baylee release can proceed once the
live revision includes the commit Baylee links.
