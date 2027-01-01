# Which checks run

[Documentation](../README.md) › [Releasing](../releasing.md)

**What this is.** How GitHub selects jobs and how a release proves they
ran. **For** contributors changing a check or investigating a missing job.

**In short.** Land after the local gates. A pull request usually checks
only affected areas. A release must have a successful main push at the
tagged commit with every required job present.

## CI

Read [ci.yml](../../.github/workflows/ci.yml) with the
[path classifier](../../crates/baylee-dev/src/changes.rs). The `changes`
job decides what follows. To see the classification for a list of changed
paths, give `cargo dev ci-changes` one path per line.

| Event | Work to expect |
| --- | --- |
| Pull request | Formatting and the relevant fast checks, including debug tests, Clippy, validation, dependency policy, shipped features and the feedback UI. |
| Pull request with `ci:full` or a CI change | The full set of checks. |
| Main push | The fast checks: formatting, Clippy, validation, dependency policy and shipped features, and the feedback UI where it changed. The change was tested locally and on [staging](../staging.md) before it came here. |
| Main push that changes the CI itself | The full set, as for a version push. |
| Scheduled run, every night | Full checks, including optimized tests, benchmarks and audit, plus the platform build matrix. |
| Version push | Full checks, and the release packages, profiles and server parts described in [build reuse](builds.md). |
| Manual CI run with `release` on main | Exercise the release build. A dispatch cannot supply a tag's packages. |

The browser ships with the server. Run the separate [pre-release checks](cut.md#cutting-one).
Android's CI check is separate from [publishing the test app](../mobile.md).
Development features are tested locally. Keep `shipped-features` in CI
because a test hook reaching a shipped binary breaks that separation.
It also checks the [reviewed dependency scope](../central-login.md#bigint-advisory-scope).

## Test groups

Use `cargo dev ci-groups` to see which packages belong together.
The [assignment](../../crates/baylee-dev/src/ci_groups.rs) must cover
every eligible package once. The debug and optimized matrices use the
same five groups. For one group, pass arguments through
`cargo dev ci-groups run <group> -- nextest run …` or
`cargo dev ci-groups benches <group> -- test …`.

The two training packages in `NOT_CI` run locally. Their dependencies
remain in the workspace lockfile and dependency checks. Keep engine
and house tests in CI even when training also exercises them.

When changing a job name or group, update both matrices and
[`REQUIRED_JOBS`](../../crates/baylee-tools/src/release/policy.rs).
A missing job has no failure result, so release verification checks
exact names. Pin actions by full commit SHA and keep the version in
a comment. Check the repository's allowed actions before adding one.

## The PostgreSQL test image

The two test matrices and [the Central fixture](../../crates/baylee-dev/src/fixture.rs)
use the same digest of the official multi-platform image mirrored at
`ghcr.io/acevik/postgres`. A public mirror lets a fresh runner pull
the image before the first step, without a login.

To change it, copy the complete index with
`docker buildx imagetools create` from the official image at its digest.
Use `docker buildx imagetools inspect` to compare the destination digest.
Check an anonymous pull before updating both jobs and `POSTGRES_IMAGE`.
A new package starts private. Make only the public mirror readable.
