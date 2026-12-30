# Changing the media key

[Documentation](../README.md) › [Plans](README.md)

**What this is.** Choices for future updates to the media trust policy.
**For** release and media maintainers.

**In short.** The [catalogue](../../crates/baylee-media/src/lib.rs) uses a
separately supplied public key and a minimum revision. Follow the
[media runbook](../dev/media.md) to publish artwork.

The [design](../history/2026-12-30-proposals/signed-media.md) considers
multiple signatures, expiry and key rotation. Before changing the format,
specify how a client that missed several revisions learns the current key.
Test that path alongside offline use and updates from the preceding release.
