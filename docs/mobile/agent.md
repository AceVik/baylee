# Running the Android release agent

[Documentation](../README.md) › [Mobile](../mobile.md)

**What this is.** The optional local signing and upload job. **For** release maintainers.

**In short.** The agent checks the signed tag before acting. Stop it before processing the same release by hand so the two jobs cannot compete.

## Optional: let the release Mac do it

For versions after 0.4.4 a Mac set up for the steps above, signing by hand
included, can do them itself. `android-follow` looks every 15 minutes, while the owner is logged
in, for the newest published version without an APK, and builds, signs,
uploads and dispatches it. It is off until the owner sets it up, and the
steps by hand stay as they are.

**What it trusts.** Only a tag signed by a key the owner lists. Before
anything of the tag is checked out, the agent checks in a clone of its own
that the tag is GitHub's, is annotated, carries its own name and a signature
by a key in the signers file (`git verify-tag` with none of the user's git
settings), and sits on main at the version's own commit: its subject is
`chore(release): <version>`, alone or followed by a space or a comma. Every
other tag stops it. So once it is on, release tags have to be signed
([releasing.md](../releasing.md#cutting-one)). It dispatches nothing while a
branch on GitHub has the tag's name.

**Where the boundary is.** The agent signs only with the key of the pinned
certificate, asks the finished APK for its certificate before the upload,
and gives its child programs none of its environment but a short list. It
builds and signs as the same user, though. Any program running as that user,
a build script of a dependency included, could replace the JDK, the SDK's
signer or the agent itself and so get at the password. The Keychain's rule
"this program only" does not prevent that. Whoever wants it prevented has to
sign under another account or on another machine.

**Setting it up**, once, on the Mac that already builds the package. Every
`android-follow` below runs in the permanent checkout of 1, which is also
where the job will run, and SIGNERS is an absolute path:

1. Keep a permanent checkout for it and make an ARM64 AVD of its own; it
   runs headless and read-only on port 5580. Sign `gh` in with an account
   that may write releases and start workflows. Build and install:

   ```text
   cargo build --locked --profile tools -p baylee-dev --features android-agent
   install -m 700 target/tools/baylee-dev ~/.local/bin/baylee-android-agent
   ```
2. Write the signers file, a line `<name> <public key>` for every SSH key
   that may sign a release tag, in the format of the server's
   ([docs/release/deploy-hooks.md](../release/deploy-hooks.md#signed-release-tags)). It must be a
   regular file that only its owner can write (`chmod 600`).
3. In Keychain Access, add a password item to the login keychain: service
   `app.baylee.android.release`, account `baylee-release`, the password of
   the release keystore (store and key share it).
4. Set the two addresses every release client is built with, as GitHub has
   them (`gh variable list --repo AceVik/baylee`).

   ```text
   export BAYLEE_FEEDBACK_PUBLIC_URL=https://feedback.baylee.app BAYLEE_REPORT_PUBLIC_URL=https://gateway.baylee.app
   ```

   The job of 5 keeps them. From the same shell it also keeps
   `BAYLEE_ANDROID_KEYSTORE`, `BAYLEE_ANDROID_ALIAS`, `GH_CONFIG_DIR`,
   `JAVA_HOME` and where Android's and Rust's tools are, if they are set; so
   use one shell for 4 and 5. It finds programs only in `~/.cargo/bin`,
   Homebrew's directories and the system's.

   Check everything. PIN is the certificate's SHA-256
   ([above](package.md)). `--keychain` reads the password, so macOS asks now, while
   somebody is there: allow it always for this program. It then compares
   the key's certificate with PIN.

   ```text
   ~/.local/bin/baylee-android-agent android-follow --after 0.4.4-beta.o1 --certificate PIN --avd AVD --signers SIGNERS --check --keychain
   ```
5. Write the job, read it and start it:

   ```text
   ~/.local/bin/baylee-android-agent android-follow --after 0.4.4-beta.o1 --certificate PIN --avd AVD --signers SIGNERS --launch-agent | plutil -convert xml1 -o ~/Library/LaunchAgents/app.baylee.android-release.plist -
   cat ~/Library/LaunchAgents/app.baylee.android-release.plist
   launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/app.baylee.android-release.plist
   ```

**A Keychain prompt nobody expects is denied.** macOS asks at step 4 and
again after you replaced the binary. While it waits, the log ends with
"waiting for Keychain approval". At any other time deny it, stop the agent and find out
what changed the binary.

**When something fails.** The log is
`~/Library/Logs/app.baylee.android-release.log`: each line has its time in
UTC, and a failure names its step. Beside the packages, in
`~/.local/share/baylee/mobile-release/agent`, `v<version>.json` holds the
step, the attempts, the last error and the next try. `--check` shows it too.
A failure is tried again after 15 minutes, one hour and four hours. After
that, or at once where trying again cannot help (no allowed signature, a tag
that is not on main, another certificate, another package in the draft), the
agent stops and posts one notification. A run that takes three hours is
ended and counts as failed. What fails before an attempt is counted (`gh`
signed out, no network, a signers file moved or open to others, an unreadable
`v<version>.json`) is only in the log and is tried again every 15 minutes
without end: after a release, look whether `android/v<version>` came. Every attempt goes
on where the last one stopped: what is built is not built again, and a
package in the draft is only dispatched. Try a stopped version again with

```text
~/.local/bin/baylee-android-agent android-follow --retry <version>
```

The agent is finished once it has started `android.yml`. If the workflow
fails, re-run its failed jobs, or all of them once its files are gone (three
days) or the draft has another package than it took.

**Agent and hand.** Stop the agent before working on a version by hand, with
`--send` or with `--sign`: two builds of one commit differ. The draft takes
one signed and one unsigned, the workflow prefers the signed, and once one
of them is published the other cannot follow. To finish what it
built, build the two tools in a clean checkout of the tag as in step 1, run
step 2 or `--sign` there with `--output
~/.local/share/baylee/mobile-release/agent`, then step 3. The agent
dispatches a signed package already sent by hand, if it has the pinned certificate,
and leaves a release alone once it has its APK. After the dispatch it deletes
its unsigned build and keeps the last three signed packages.

**Stopping and updating.** `launchctl bootout
gui/$(id -u)/app.baylee.android-release` stops it, a build in progress
included; without its plist in `LaunchAgents` it stays off. To update the
binary, stop it, build and install as in 1, repeat 4 and start it as in 5.
