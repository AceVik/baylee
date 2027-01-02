# Building the Android test release

[Documentation](../README.md) › [Mobile](../mobile.md)

**What this is.** The Android package, signing and recovery. **For** release maintainers.

**In short.** Build the package for a published tag. Check the signing identity before distributing it. Existing installations depend on that same identity for an update.

## The Android package of a release

A version can have an Android package, a
test version for 64-bit ARM and Android 8 or later:
`Baylee-<version>-android-arm64-test.apk`, with its `.sha256` and its
`.sig` (the Ed25519 signature every archive of a release has,
`docs/releasing.md` §"Signing"). iOS is not released and nothing here asks
for it.

**It has a release of its own**, `android/v<version>`, on the tag that is
[pushed with the version's](../releasing/cut.md#cutting-one): a pre-release that GitHub never calls the latest. Up to 0.6.0 the
package is in the version's release itself, and everything that looks for one
(`baylee_update::release::newest`, the website, the agent) finds it in
either place.

**It holds no release up.** The package is built on the owner's Mac, where
the training runs, so it may come hours after the tag. A tag neither builds
nor waits for it nor mentions a missing one, and the version's release [is not
changed](../releasing/cut.md#a-published-release-stays-as-it-is) for it; the
workflow `android.yml` signs the package and publishes it
whenever it is there. Nobody types a password: the key
is in GitHub's environment `mobile-release`
([what that protects](#where-the-android-key-is)). Three steps, at the
release commit in a clean checkout, on the Mac:

1. **Build it** (nobody's key; two long builds with a training between them,
   so start it as soon as the release commit stands):

   ```text
   export BAYLEE_FEEDBACK_PUBLIC_URL=https://feedback.baylee.app BAYLEE_REPORT_PUBLIC_URL=https://gateway.baylee.app
   cargo build --locked --profile tools -p baylee-dev -p baylee-tools --bin baylee-dev --bin baylee-tools
   target/tools/baylee-dev mobile-release android --device emulator-5554
   ```

   The two addresses are compiled in, as in the desktop packages
   (`docs/releasing.md`); without them the APK has nowhere to send a report.

   It installs an instrumented client under a random id on that device, lets
   it play a local match for 600 frames, builds the release client from the
   counts and leaves it **unsigned** in `<output>/<commit>/android-unsigned`
   with its build record. The output is
   `~/.local/share/baylee/mobile-release` unless `--output` says otherwise.
   The last lines are the command for step 2.
   Before you send it, **start the built package on a real phone**: the same
   commit under an id of its own, which leaves an installed Baylee alone, signed
   with this Mac's development key.

   ```text
   cargo dev android --release --no-dev-control --id local.baylee.trial --run --device <serial>
   ```

   The front door has to appear, and a game against the house has to reach its
   first turn. This checks that Android can load the package. Afterwards
   remove the trial with
   `adb -s <serial> uninstall local.baylee.trial`.
2. **Send it**, from any directory:

   ```text
   (cd '<that checkout>' && target/tools/baylee-dev mobile-release android --send)
   ```

   It checks the package against its build record and puts both into the
   private draft `client-profiles`, as `mobile-android-<commit>-unsigned.apk`
   and `.json`. The command can be repeated as often as it takes: what is
   sent is not sent again, and another file under one of the names stops it.
   `gh` has to be signed in as the repository's owner, because the workflow
   signs no package that anybody else uploaded. `--send --check` only looks
   whether the package is there and is what its record says.
3. **Publish it**, once the tag's release is out:

   ```text
   gh workflow run android.yml --repo AceVik/baylee --ref v<version>
   ```

   It takes the package built from exactly the tag's commit, signs it with
   the Android key in a job that runs only the SDK's `apksigner`, and checks
   in another that the build record belongs to this version, that the signed
   APK holds the built files byte for byte and nothing else but its
   signature, and that it is signed with the one certificate Baylee's
   packages have. Then it signs the APK with the update key, once the
   signer has checked its version and commit
   ([releasing](../releasing.md#signing)), makes the release on the tag
   `android/v<version>`, which has to name the same commit, with the three files and the notes at once, downloads
   them again and compares them. It can be started again after a failure: a
   draft that a broken-off run left is made anew, and a release that is out is
   only compared. (Signing
   the same package again on the same image makes the same bytes, so a second
   run meets its own files. If it ever does not, it stops and says that the
   release has another file.) Then install the published file on a real phone,
   over the version before it, and start it once: this is the first time the
   very package runs on one. A package that turns out bad is followed
   by the next version.

**The certificate** is public, and its SHA-256 is written down once, in
`CERTIFICATE` in `crates/baylee-tools/src/release/mobile.rs`, as
`apksigner verify --print-certs` reads it from the published 0.4.4 package.
The workflow's input `certificate` may be left out; one that names another
certificate stops the run, and so does a package signed with another.

**Signing by hand, the fallback.** If GitHub cannot sign, the owner does, in
the place of step 2 and in under a minute, in a terminal:

```text
(cd '<that checkout>' && target/tools/baylee-dev mobile-release android --sign)
```

The SDK's signer asks for the keystore's password; this tool never gets it.
The result is verified and goes with its record to the same draft, as
`mobile-android-<commit>.apk` and `.json`. Step 3 stays the same: a package
signed by hand comes before an unsigned one, and the run then never enters
the environment with the Android key. If a run has failed already, start a
new one, or re-run **all** its jobs: "re-run failed jobs" keeps what the
first job took and never sees the package signed since. A wrong password
signs and sends nothing. The command can be repeated: what is signed is not signed again,
what is sent is not sent again. The keystore is
`~/.config/baylee/signing/baylee-release.p12` with the key `baylee-release`,
unless `BAYLEE_ANDROID_KEYSTORE` and `BAYLEE_ANDROID_ALIAS` say otherwise.
`--sign --check` looks whether the package and the keystore are there,
without a password. The release Mac can also be set up to build, sign and
start the workflow by itself ([below](agent.md)).

### Where the Android key is

The keystore and its password are two secrets of GitHub's environment
`mobile-release`, `BAYLEE_ANDROID_KEYSTORE` (the `.p12` in base64) and
`BAYLEE_ANDROID_STORE_PASSWORD`. The keystore itself stays on the owner's
Mac and in the backup. The environment admits tags `v*` and the branch
`main`. It was stored with this, which shows nothing:

```text
base64 -i ~/.config/baylee/signing/baylee-release.p12 | gh secret set BAYLEE_ANDROID_KEYSTORE --repo AceVik/baylee --env mobile-release
```

#### What signing protects

GitHub gives the two secrets only to a job that names
the environment and runs at a `v*` tag or on `main`. A pull request, from a
fork or not, gets neither, and neither does a changed workflow on any other
branch, also when the branch is named like the tag. In `android.yml` one job
has them, `android-sign`. It checks nothing out, compiles nothing and runs
no action but the two that carry files; each secret is in one step, the
password reaches `apksigner` by the name of a variable and never as an
argument, the keystore is a file only that job's user can read, and it is
deleted before the next action runs. The signer's own output never reaches
the log, only the kind of its error. Inputs, names and commits reach the
scripts as variables and never as program text.

**What it does not.**

- Whoever can push a `v*` tag can reach the key, as with the other release
  keys (`release`, `server-release`): the workflow that runs is the tag's
  own. The ruleset "release tags: admin only" leaves that to the
  administrators. While the environment also admits `main`, the same holds
  for whoever can push to `main`; `android.yml` does not need that.
- The key signs what lies in the draft for the tag's commit, and nobody can
  tell from an unsigned package who built it. So the workflow takes one only
  if the owner's account uploaded it. That keeps out a workflow's own token,
  which may write to the draft (`ci.yml`'s `client-profile` holds one for
  hours). It does not keep out somebody who has the owner's account or Mac.
- A key that got out cannot be exchanged like the update key: every
  installed app accepts only packages of its certificate.

**Which build replaces which.** Android installs a package over another only
when both are signed with the same key, have the same id
(`app.baylee.client`) and the `versionCode` is no lower. The code therefore
comes from the version alone (`baylee_update::version::build_number`):
`major·10⁷ + minor·10⁵ + patch·10³ + stage`, where the stage is the number
of a pre-release (`0.4.4-beta.o1` is 404001) and 999 for the release itself.
0.4.4 is the first package ever published, so any code would have done for
it; every later version is higher. The word "test" is in the file name and
the app's label, never in the id, so a finished version installs over this
one.

### A lost password or keystore

Packages are out, so a new key makes every
installed one refuse the next version (the player has to uninstall first,
and loses what is only on the device). Neither can be read back from
GitHub's secrets. So keep the password in a password manager and the
keystore in an encrypted offline backup. If a new key has to be made after
all, as below, its certificate goes into `CERTIFICATE` before the next
version's tag, and both secrets are set anew.

**The signing host, once.** Install the Rust target and LLVM tools, the
Android dependencies below, SDK platform 35, build tools 35.0.0 and JDK 17,
and create the [release key](https://developer.android.com/studio/publish/app-signing)
in a private directory outside Git (mode 0700). keytool prompts for the
password.

```text
rustup target add aarch64-linux-android
rustup component add llvm-tools
keytool -genkeypair -storetype PKCS12 -keystore baylee-release.p12 -alias baylee-release -keyalg RSA -keysize 4096 -sigalg SHA256withRSA -validity 12000 -dname "CN=Baylee Android Release"
```

The training app uses the SDK's debug key. `--check` on any step verifies
what that step needs and stops. If Android times out waiting for the first
frame of the training activity, the host still waits up to ten minutes for
the completed profile.

**A trial build.** `target/tools/baylee-dev mobile-release android --trial
--output <private directory>` builds the release client of the working tree
without a profile, signs it with the SDK's debug key and prints the APK's
path, for an emulator. It has no build record, so nothing can publish it,
and no signed version installs over it: uninstall it first.

**It must keep compiling.** CI's job `android` runs `cargo check` for
`aarch64-linux-android` on every Rust change. This catches dependencies on desktop-only crates before packaging.

**The launcher icon** is rendered from the painting
(`assets/brand/baylee-icon.png`) by `cargo tools installers art` into
`scripts/installers/android/res`, which is committed and packed as it is: an
adaptive icon whose moon fills the circle no launcher mask cuts, in five
densities, and a plain one. `--review <directory>` writes previews under the
round, squircle and square masks.

### A test version, and saying so

Touch is behind the desktop's controls, so the Android client says what it
is: the app is called "Baylee Test", a small "Test" chip
stands on the sign-in screen and in the lobby's header and explains itself
on a tap, and every installed version says it once at its first start, until
the player has answered. The words are one phrase in every language
(`TestVersionNotice`, `crates/baylee-client/src/testversion.rs`); the
release's notes carry the English ones (a test holds the two together) and
the website the same. No desktop build draws any of it. The browser client
does on a phone or a tablet, and only there
(`shellkit::size::touch_first`, the `pointer: coarse` query): the same chip and
the same first start, with words that name phones and tablets
(`WebTestVersion`). Before that, and before it downloads anything, the page says
how much memory the game takes and waits for *Start anyway*
([client.md](../client/browser.md) §"Serving it at /play/").

> This is a test version for Android. It isn't as far along as the desktop
> version, touch controls above all. Some things that work on the desktop may
> not work properly here yet. For the full experience, use Baylee on Windows,
> Linux or Mac.

### Updates on Android

Android lets nobody but the player replace an app, so the client downloads
nothing. It asks GitHub like a desktop, sooner when its gateway is newer
(`docs/client/update.md` §"Updating"), waits like one for a version whose
Android package comes later, and offers the newest version **that has an
Android package**, with a button to `https://baylee.app/download`. What it
says of the version comes from the version's own release. It reads
`android/v<version>` only where our workflow or the owner published it. A
client up to 0.6.0 knows only the packages in a version's release. 0.6.0 says
for a day that a newer version is being prepared and then leads to the same
page, where the package is. An older one goes on hearing of 0.6.0, the last
version with the package in its own release, while that is among the ten newest
releases, and the page then has the newest. A server
that refuses the client as too old gets the same answer: the text names
that page instead of claiming that the client updates itself.
