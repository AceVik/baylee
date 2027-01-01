# Release settings

[Documentation](../../README.md) › [Environment variables](../environment.md)

**What this is.** Settings for mobile builds, macOS runners and server
packages. **For** the maintainer and release operators.

**In short.** Set each variable only on the host that uses it. Keep
signing material separate from the services that run the result.

## Mobile release

`cargo dev mobile-release` reads these on the signing host
([the steps](../../mobile.md#the-android-package-of-a-release)). No server has
any of them, and a workflow only the two secrets named below the table.

| Environment variables | Value |
|---|---|
| `BAYLEE_MOBILE_DEVICE` | The adb serial or registered hardware UDID to train on, instead of `--device` |
| `BAYLEE_ANDROID_KEYSTORE`, `BAYLEE_ANDROID_ALIAS` | Absolute local path to the release keystore and its key alias, for `--sign` |
| `BAYLEE_IOS_TEAM`, `BAYLEE_IOS_BUNDLE` | Team ID and base bundle ID without the training suffix |
| `BAYLEE_IOS_TRAIN_PROFILE`, `BAYLEE_IOS_PROFILE` | Absolute paths to the Development and Ad Hoc mobileprovision files |
| `BAYLEE_IOS_TRAIN_IDENTITY`, `BAYLEE_IOS_IDENTITY` | 40-hex public fingerprints of the Development and Distribution certificates |

`--send` needs none of them. `--sign` lets the SDK's signer ask for the
password, unless `BAYLEE_ANDROID_STORE_PASSWORD` and the optional
`BAYLEE_ANDROID_KEY_PASSWORD` (default: the store password) hold it. Keep
passwords out of command lines and files.

GitHub's environment `mobile-release` has two secrets for `android.yml`, and
no process here reads them
([what protects them](../../mobile.md#where-the-android-key-is)):
`BAYLEE_ANDROID_STORE_PASSWORD`, the same password, and
`BAYLEE_ANDROID_KEYSTORE`, which there is the keystore itself in base64 and
not its path.

## macOS CI runner (`baylee-macos-runner`)

`docs/releasing.md` §"The macOS runner". Read by `serve`, `batch` and
`prepare`; all four are optional and exist for testing the runner elsewhere.

- `BAYLEE_RUNNER_REPO`: the repository it serves (default `AceVik/baylee`).
- `BAYLEE_RUNNER_IMAGE`: the local Tart image each job clones (default `baylee-runner`).
- `BAYLEE_RUNNER_BASE`: the upstream image `prepare` clones (default: `Settings::base`, pinned by digest).
- `BAYLEE_CARGO_LOCK`: the lock command it holds while jobs are queued (default `~/.baylee-locks/with-cargo-lock.sh`).

The fine-grained token is never a variable: it is read from the login
keychain (service `baylee-macos-runner`) and handed to each `gh` child alone.

## Server deploy (`baylee-deploy`) and the server package (`baylee-server-package`)

Read from the environment first, then from `/etc/baylee/deploy.env` (root's,
readable by the deploy user, no secrets; `docs/release/deploy-hooks.md`):

- `BAYLEE_DEPLOY_FROM`: `source` (default) builds a tag on the server;
  `release` takes the tag's signed server package, verified against
  `/etc/baylee/server-release-keys` (`docs/release/deploy-hooks.md`
  §"Release packages"). Any other value stops every deploy.
- `BAYLEE_DEPLOY_KEEP_GAMES=1`: keep running games across a deploy (see
  `docs/release/deploy-hooks.md` §"Keeping games across a deploy").
- `BAYLEE_DEPLOY_TOWER_ENGINE`: the Tower cohort's pinned engine ([Tower settings](../environment.md)).
- `DEPLOYMENT=staging` (`deploy.env` only): this server is staging's, so the page the
  deployer asks for is staging's. Absent means live; any other word fails that check.
- `BAYLEE_DEPLOY_ROOM_GRACE` (the environment only, not `deploy.env`):
  minutes a waiting room alone may hold a deploy (60).

`BAYLEE_DEPLOY_ROOT`, `BAYLEE_DEPLOY_ETC` and, only with them,
`BAYLEE_DEPLOY_HOOKS_BIN`, `BAYLEE_DEPLOY_TRUSTED_UID`,
`BAYLEE_DEPLOY_INFO_TRIES` and `BAYLEE_DEPLOY_TOWER_HEALTH` move the deploy
into a scratch tree for its tests; a server leaves them unset. `CARGO`,
`RUSTC`, `RUSTUP`, `NPM` and `TRUNK` name the tools a build here uses.

`baylee-server-package` (`docs/releasing.md` §"The server package") reads
`BAYLEE_SERVER_SIGNING_KEY` in `sign` only: base64 of the 32-byte Ed25519
seed, one a line where a release is signed with more than one key
(`docs/releasing.md` §"Rotating the server key"), the secret of the
`server-release` environment, never printed.
`part` reads `CARGO`, `RUSTC`, `RUSTUP`, `TRUNK` and `NPM` (default: the ones
on `PATH`); `pack` (and `build`, which runs every part, then `pack`) reads
`GITHUB_RUN_ID` for the manifest.
