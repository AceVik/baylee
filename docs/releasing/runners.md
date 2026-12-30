### The macOS runner

The macOS package row can build on the owner's MacBook (M1 Max, ten
cores, 64 GB) instead of GitHub's three-core macOS image. While the
repository variable `MACOS_RUNNER` is `self-hosted`, a **push to main** (or a
dispatch, which only someone with write access can start) sends it to the
label `baylee-vm`; while `MACOS_RELEASE_RUNNER` is `self-hosted`, a **release
build** does: a version commit's push to main, or a dispatch from main that
asks for its path (`release`). A `v*` tag, which only an admin can push (the
ruleset on `refs/tags/v*`), builds nothing since 0.4.2: it promotes.
Every other run, a `ci:full` pull request included, and the other macOS job
(the nightly `build` row) stays on GitHub; with any other value, nothing
differs from before.

Releases build there since 27.11.2026, at the version commit since 0.4.2:
a release builds every row fresh in `dist` (§"The client's profile"), and on
GitHub's image (three cores, 7 GB) that
step took 3 h 50 min (x86_64), 4 h 02 (x86_64-v2) and 4 h 52 (aarch64, which
then ran out of its 300 minutes while packing) for `0.2.2-beta.o1`, against
33–78 minutes for the Linux and Windows rows. Main pushes build the quicker
`package-check` and stay on GitHub (11–29 minutes a Mac row), so the switch
for them is a variable of its own.

Since 30.10.2026 the variable is `github` (owner): with GitHub Pro's larger
cache the rows no longer start cold, and the runner's cargo lock had kept
every land waiting behind both packages of each main push (two hours on
29.10). The runner stays installed and idle, a switch back is
`gh variable set MACOS_RUNNER --body self-hosted`.

Measured over ten main pushes (20.–21.10.2026, minutes), GitHub's rows took
32–88 (aarch64) and 42–82 (x86_64), 27–54 of it the `dist` build with
dependencies restored from the cache. On the MacBook the same build took 19
cold and 16 with every workspace crate rebuilt (22.10.2026, with about two and
a half cores busy elsewhere; 9.6 GB at its peak). The rest of a main push then
ends with `test-release` (37–44).

Each job runs in a throwaway Tart VM (`crates/baylee-runner`):

- **Who can reach it.** A personal repository has no runner groups, so
  nothing on GitHub's side ties the runner to main's workflow: a fork's pull
  request brings its own YAML and could name the label. What keeps it off is
  the repository's fork policy, **approval required for all external
  contributors** (set 22.10.2026). Approve a fork's run only after reading it,
  and never one that changes `.github/` unread. Since 29.10.2026 two more
  checks stand behind it: the runner counts only this repository's pushes
  to main, its dispatches and (since 27.11.2026) its `release.yml` runs of a
  `v*` tag when it decides to start a VM, and every VM runs a job-started hook
  that fails any other job before its first step (`push` of
  `refs/tags/v*` is the one tag it admits).
- **No secrets.** The package jobs hold only the read-only `github.token`, and
  release signing stays on GitHub's Ubuntu runner, so no key touches the Mac.
  The runner registers with a fine-grained token of its own (this repository;
  Administration read and write, Actions read) from the owner's login keychain
  (service `baylee-macos-runner`); the just-in-time registration it buys
  reaches the VM on stdin and is good for one job.
- **Nothing stays.** Every job gets a fresh clone of the image `baylee-runner`,
  deleted afterwards. A runner killed outright (launchd's SIGKILL after 180 s)
  cannot clean up, so `serve` first deletes stopped `baylee-vm-*` VMs and the
  label's offline registrations (29.10.2026). Softnet (`--net-softnet`) lets
  the VM reach the internet and not the home network.
- **No sound.** The VM runs with `--no-audio` (28.11.2026). With Tart's audio
  passed through, a VM takes the host's default input, the owner's
  microphone, and the VM process waits on the host's sound server. In the
  `0.2.3-beta.o1` release (run 46097931272) that server answered none of its
  calls as soon as the installed client opened its sound: eight 30-second
  timeouts, and for those 240 seconds the whole guest stood still (its
  WindowServer logged `Timer delayed by 240.07s`, its GPU `Host command
  timeout`, its network retransmits). Both Mac rows failed their start test,
  and a re-run passed. The next client started in such a VM hung before its
  window at 0 % CPU (in `NSApplication` init), while the guest's
  WindowServer still logged host timeouts. Without audio the same installers
  started in 10 to 46 seconds, four times in a row.
- **The cargo lock.** The runner holds `with-cargo-lock.sh` while jobs are
  queued for it, so a CI build and a `cargo dev land` never share the CPU
  (under load the e2e timing tests fail): a land waits for both packages of a
  main push, and a job waits queued, which does not count against its
  timeout. Giving the lock back after each job, as first written, let a land
  in between the two (22.10.2026), and the second package waited for the
  whole land. Every `tart exec` under the lock is bounded and no job outlives
  three hours, since a wedged guest's exec never returns. Native process
  deadlines include stdin delivery and both output streams; timeout/drop
  kills the owned process group, including descendants holding pipes open.
  SIGINT/SIGTERM requests orderly VM and registration cleanup before releasing
  the lock. The LaunchAgent allows 180 seconds for shutdown. A failed GitHub
  busy-status lookup is unknown, not evidence that a running job is idle;
  the three-hour absolute limit still applies.
- **One VM, or two.** macOS allows two per Mac, and the runner can run
  both packages side by side (`Settings::max_vms`: 2 since 16.12.2026, owner;
  1 from 30.10.2026). Two are faster: three main pushes on 30.10.2026 had
  both packages done after 43–44 minutes, against 70 one after the other
  (run 40884505445). A first two-VM run took 68 (40950996798), while the
  disk was filling up; the owner chose one VM on that number, before the
  others were in, and two again for the releases from 0.4.2 on (their
  version commits build both Mac rows side by side; installed 17.12.2026),
  with the disk cleared (each VM may grow to its 120 GB, `vm_disk_gb`). The
  change reaches the Mac with `cargo run -p baylee-runner -- install`. With two,
  each VM waits for the one before it to reach the network or give up: two
  started together both stayed offline for twelve minutes, while the second
  one, started once the first reached github.com, had the network in two
  seconds (measured 29.10.2026).
- **Release trust.** The macOS archives a dry run promotes were built where
  that main push built them; `release verify-run` checks that they come from
  a main push run, not where the run built them. A tag's come from its
  version commit's run, and `release verify-run --release` checks where as
  well: every leg of every row passed, each on GitHub's runners (the group
  `GitHub Actions`, without `self-hosted`) or on the owner's runner that
  row's `away` names (`baylee-vm` for the Mac rows, `baylee-acenb-jammy` for
  Linux x64, `baylee-bigace` for Windows x64; `OWN_RUNNERS` in
  `baylee-tools`, held to the workflow by a test), as the jobs API reports
  them; each profile was trained by hand or on its row's training runner;
  every manifest says `dist`; every engine component is the engine its
  row's package ships (`release verify-component`: the same bytes, or on
  macOS, where packing re-signs it, the same compiled-in key). The Mac rows
  are built on that Mac while `MACOS_RELEASE_RUNNER` is `self-hosted`, in
  the same throwaway VM from the image pinned by digest, and are signed
  afterwards on GitHub's Ubuntu runner like every other row. What that does
  and does not prove (review of #621, 17.12.2026):
  - **The boundary is every runner of the run.** An artifact is bound to its
    run, not to the job that uploaded it: any job of the version commit's
    run could upload or overwrite a name another leg's promotion takes. So
    the trust a tag rests on is every runner any job of that run touched
    (GitHub's, the Mac VMs, the build PC, the laptop's container, and a training runner
    once switched on), and the YAML at the tagged commit that routes them;
    "each leg on its row's runner" bounds where the legs ran, not which job
    wrote which artifact.
  - **A write token for hours.** The run's `client-profile` waits for the
    hand-trained profiles in the draft `client-profiles`, which only write
    access can read, so it holds `contents: write` for up to 5 h 40 min and
    runs `baylee-tools` built from this commit (in `release-tools`, where no
    token is). Until the job ends that token could create, change or delete
    releases and their assets, and push commits to any branch, `main`
    included (its ruleset forbids only force pushes and deletion), though a
    push by it starts no workflow; it cannot push a `v*` tag, which only an
    admin may. The job checks nothing out and compiles nothing, and reads
    only the draft and this run's artifacts.
  - **What starts a release run.** A push to `main` whose head commit
    starts with `chore(release)`. A later one cancels the earlier run, and
    with it the profiles awaited or trained there, so a fix after the
    version commit must not use that prefix unless it is meant to be
    tagged instead.

When the Mac is away, `gh variable delete MACOS_RUNNER` (and
`MACOS_RELEASE_RUNNER` before a tag). A job already queued for `baylee-vm`
keeps waiting (up to 24 hours), so cancel
the run and re-run it: a re-run reads the variable anew. Back with
`gh variable set MACOS_RUNNER --body self-hosted`.

Setting it up, once: `brew trust --formula openai/tools/softnet && brew install
openai/tools/tart`; Softnet's SUID bit (`sudo chown root:wheel` and `chmod
u+s` on the binary); the token in the keychain (`security
add-generic-password -s baylee-macos-runner -a AceVik -w`, which prompts for
it); then `cargo run -p baylee-runner -- prepare`, which clones
`ghcr.io/cirruslabs/macos-tahoe-base` (about 25 GB) into `baylee-runner` and
adds rustup and the pinned actions runner, and `cargo run -p baylee-runner --
install`, which copies the native binary to `~/baylee-ci` and loads the
LaunchAgent `org.baylee.macos-runner` (log:
`~/Library/Logs/baylee-macos-runner.log`).
A `brew upgrade` installs Softnet anew **without** its SUID bit (0.25.0 on
2.11.2026): every VM then stops at once, the runner's log says `the guest
agent never answered` round after round, and the VM's own log
(`~/Library/Logs/baylee-vm-<name>.log`) says root privileges are required.
Set the bit again on the new binary (`$(brew --prefix softnet)/bin/softnet`)
before the next run that needs the Mac.
The installer stages the executable beside its destination and replaces it
atomically, including when invoked through the already installed binary. It
creates the log directory and XML-escapes home paths in the LaunchAgent plist.
The review regression suite uses real local subprocesses for blocked stdin,
inherited output pipes, TERM-resistant children and orderly signal handling;
Tart and GitHub lifecycle calls remain mocked. Provisioning and LaunchAgent
installation need a separate live operational check.

When the pinned actions runner is a month old, `tart delete baylee-runner`,
raise the pin and `prepare` again: an older runner downloads its update at the
start of every job. Raise the base image's digest (`Settings::base`) in the
same change; it is pinned because the macOS archives a release signs are
built in it.

### The Linux and Windows runners

On 02.12.2026 the tag `v0.3.1-beta.o1` waited because 25 CodeQL runs (each
analysing Rust for hours, several for the same pull request) held every
GitHub runner the account may use at once. Cancelling the twelve that newer
runs of the same ref had overtaken let it start within a minute. So check
`gh run list --status in_progress` first when a tag waits; the owner's two
machines below are for releases that should not wait at all.

- **The laptop** (the owner's Linux laptop, Ubuntu, label `baylee-acenb`) runs a
  tag's `version`, `legacy-archives` and `notes` while the repository
  variable `LINUX_RELEASE_RUNNER` is `self-hosted`. Those three hold no
  write token and no secret. `client-profile` and `publish` (write token),
  `signer` and `sign` (the signing key) stay on GitHub's image: the laptop's
  runner keeps its home from job to job, so a build script of an earlier job
  could still be there, and the signer is built where no earlier job ran
  (the reason it is a job of its own). Nothing that calls
  `.github/actions/linux-deps` may go there either: it runs `sudo apt-get`,
  which the runner's user cannot.
- **The laptop's 22.04 container** (label `baylee-acenb-jammy`; owner, 03.12.2026;
  being set up) builds the `x86_64-unknown-linux-gnu` client row of a version
  commit's run or a dispatch while `LINUX_CLIENT_RUNNER` is `self-hosted`. Not on the laptop itself:
  built on Ubuntu 26.04 a program needs glibc 2.43 (the laptop's `baylee-seat`
  needs 2.39) and would not start on 22.04's 2.35, so the runner lives in a
  rootless Podman container of Ubuntu 22.04 with the four libraries of
  `linux-deps` in its image, which then installs nothing. Every Linux row
  checks the floor it promises: `cargo tools release glibc-floor 2.35` over
  the four programs refuses one that needs more. The container keeps the
  toolchain and the crate downloads; each job gets a fresh build directory,
  so one job's build scripts never reach the next job's programs, and a row
  with a profile builds cold anyway (§"The client's profile"). Why move it:
  GitHub's Linux runner has 4 cores and 16 GB for this public repository, and
  the profiled Linux client needed 7.9 GB resident and 7.2 GB in swap under
  the laptop's 10 GB cap (02.12.2026), about as much as Windows' 15.45 GB.
  While `SERVER_RELEASE_RUNNER` is `self-hosted` the same container builds
  the five parts of a version commit's server package, on a push or a
  dispatch from main (§"The server
  package") for the same glibc reason. One runner is registered there
  (`acenb-jammy`, 16.12.2026), so the parts and the Linux client row take
  turns; by default the parts build on GitHub's `ubuntu-22.04`.
- **The build PC** (the owner's PC, its Windows boot, label `baylee-bigace`) builds
  a version commit's `x86_64-pc-windows-msvc` row while
  `WINDOWS_RELEASE_RUNNER` is `self-hosted` (a tag's until 0.4.1: 59
  minutes in 0.4.1). On GitHub's image that row took 92 minutes in
  `0.3.0-beta.o1`. The machine has to be booted into Windows for it; a job
  queued while it is not waits up to 24 hours, so delete the variable before
  a version commit when the build PC stays in Ubuntu or is off.
- **Training runners** (the owner's yes is needed for each, 17.12.2026;
  only the build PC's is set up, below). A version commit's `pgo (<target>)` trains that target's
  client profile in the run while its variable is `self-hosted`, on the label
  its row names (`TRAINERS` in `baylee-tools`; `release verify-run` refuses
  a profile trained anywhere else): `MACOS_TRAINING_RUNNER` (`baylee-vm`, a
  Tart VM: whether its paravirtual GPU plays every scene is untried),
  `LINUX_TRAINING_RUNNER` (`baylee-acenb-gpu`: a runner that reaches the
  headless Sway session and the render node below) and
  `WINDOWS_TRAINING_RUNNER` (`baylee-bigace-gpu`: a runner in the console
  session, since the service's session 0 draws no window). The job runs
  `cargo tools pgo client --target <triple> --save <dir>` and hands the
  profile on as an artifact; it holds no write token. The machine's screen
  is its runner's own setting (`WAYLAND_DISPLAY`, `BAYLEE_E2E_MONITOR`).
  Until a target's variable is set, its profile is trained by hand at the
  version commit and awaited from the draft (§"Cutting one").

Both are ordinary runners, not just-in-time ones like the Mac's, set up by
hand (the laptop and the build PC on 02.12.2026):

- **Who can reach them.** As for the Mac (§"The macOS runner"), the fork
  policy asks for approval of every external contributor's run, and a
  job-started hook (`ACTIONS_RUNNER_HOOK_JOB_STARTED`, set in the service, not
  in the runner's own `.env`, and owned by root or the administrators so no
  job can rewrite it) fails every job that is not this repository's push to
  main, `v*` tag or dispatch before its first step. The workflows send them
  `v*` tags only.
- **Whose rights.** The laptop: system user `gh-runner` (no sudo, no groups, home
  `/var/lib/gh-runner`), unit `gh-runner.service` (runs `runsvc.sh`; with
  `run.sh` a restart left the old listener connected), hook
  `/etc/gh-runner/job-guard.sh`. The unit hides `/home`, `/root`, MediaVault,
  the AI players' files and `/mnt` and mounts the system read-only. Its slice
  `baylee-ci.slice` sits beside the AI players' `baylee-ai.slice` under
  `baylee.slice` (a slice's name is its place: `gh-runner.slice` had landed
  under a `gh.slice` of its own and weighed as much as all the AI players):
  CPU weight 10 against their 40, at most six threads, 10 GB.
  the build PC: local account `gh-runner` (in Users only, which Program Files
  grants, hidden from the sign-in screen), service
  `actions.runner.AceVik-baylee.bigace` (automatic, delayed), everything in
  `C:\gh-runner` (runner, `work`, its own Rust in `cargo` and `rustup`), which
  only the administrators and that account may touch. The hook is
  `C:\ProgramData\gh-runner\job-guard.ps1`, named in the service's
  `Environment` value in the registry with `PSExecutionPolicyPreference`
  `RemoteSigned`, so PowerShell runs it. A service holds
  `SeImpersonatePrivilege`, the first step from a service to SYSTEM; this one
  keeps only `SeChangeNotifyPrivilege`, `SeCreateGlobalPrivilege` and
  `SeIncreaseWorkingSetPrivilege` (`sc privs`). Its `.env` and `.path` put
  Git's `bash` ahead of `C:\Windows\System32\bash.exe`, which is WSL's and
  would otherwise run every `shell: bash` step. Windows names its groups in
  the system's language (`Administratoren`), so the scripts grant by SID.
  the build PC's second runner, `bigace-gpu` (label `baylee-bigace-gpu`, the
  `WINDOWS_TRAINING_RUNNER` trainer, 17.12.2026), runs in the owner's own
  console session, under the owner's account by the owner's choice (a
  separate account was offered): a scheduled task "Baylee bigace-gpu
  runner" starts it at that account's logon, unelevated (`RunLevel
  Limited`), through `C:\ProgramData\gh-runner-gpu\start.cmd`, which only
  the administrators may change and which sets the same job-started hook
  before `run.cmd`. The owner's automatic logon brings it back after a
  restart; training needs the session unlocked. Everything else is in
  `C:\gh-runner-gpu` (runner, `w`, its own Rust in `cargo` and `rustup`),
  which only the administrators and the owner's account may touch:
  `gh-runner` may not, because `C:\gh-runner` is that account's to write and
  nothing of it may run in the owner's session (the same reason the two
  runners share no Rust). The runner package came from the release, its
  SHA-256 held to the release notes and the asset's digest.
- **Registration.** `gh api -X POST
  repos/AceVik/baylee/actions/runners/registration-token --jq .token`, piped
  over ssh into the runner's `ACTIONS_RUNNER_INPUT_TOKEN`, never an argument
  or a file. The runner updates itself, so its directory belongs to its user.
  On the build PC the account's password is made in the same PowerShell process,
  handed to `config.cmd` as `ACTIONS_RUNNER_INPUT_WINDOWSLOGONPASSWORD`, and
  kept nowhere else; reset it with `Set-LocalUser` and the service's
  log-on page if the service ever has to be set up again.

The laptop also trains the x86_64 Linux client profile (§"The client's profile")
on its Radeon 780M with the lid closed. `baylee-gpu-session.service` is a
headless Sway (wlroots' headless backend, Vulkan renderer on
`/dev/dri/renderD128`, socket `/run/baylee-gpu/wayland-1`, one output of
3840×2160, the harness's largest viewport) without a monitor, a desktop or an
install target. Every window floats there: tiled, Sway stretched the client to
the whole output and the first scene stopped ("the window stays 1920×1080
where laptop (1440×900) was asked for", 02.12.2026).
`baylee-pgo-client.service` requires it and runs as user `baylee-pgo` in
`/var/lib/baylee-pgo/baylee` (check out the commit there first), in the same
slice, and the session stops with it. It is to run `cargo tools pgo client
--save /var/lib/baylee-pgo/out`, which trains, checks the profile's own counts
and stops. The bare command, which it ran up to 0.4.3, goes on to build the
client from the profile, 25.9 min there; the Linux row makes that build and
its coverage check anyway (§"The client's profile"). `systemctl cat
baylee-pgo-client.service` says which of the two it runs. `vkcube` drew
through RADV there, not llvmpipe, and the client's first window was steady
after 10 seconds. A trial on main 933372c6b (02.12.2026) played every scene
and left 5 610 of 328 638 functions without counts (1.7 %), in 1 h 29 min
under the slice's six threads, 7.9 GB at its peak. The panel's backlight stays at 0 behind the
closed lid (`/etc/udev/rules.d/81-backlight-no-clamp.rules` lets systemd
restore 0).

