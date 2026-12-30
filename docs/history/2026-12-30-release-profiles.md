# Profile runs collected on 30 December 2026

See [profile-guided builds](../releasing/profiles.md) for what ships.

## Engine checks

The Tower variant's whole run passed by hand on 27.11.2026 on Linux (Ryzen 9
3900X, `cargo tools pgo engine-server tower`): 2 708 of 27 698 functions without
counts (9.8 %), all in `baylee-engine-server`'s own crates, and the profiled
build played the sixteen duels byte for byte as the plain one. A plain
comparison using a different registry or variant is not a valid semantic proof,
and profiling does not certify Tower balance.

The coverage check holds on Linux, where the servers are built. On a Mac the
same Tower run left 9 874 of 20 482 without counts (48 %) and stopped: the
profile took effect there too (the engine's and the gamehost's crates matched),
but it held 7 216 fewer function records than the Linux one: records of code the
workload never reaches do not survive the link on macOS, while Linux keeps them
with zero counts. Run the engine's steps on Linux.

Server staging requires the full set:
`baylee-engine-server` (standard), `baylee-engine-standard-loops`, and
`baylee-engine-tower`. All proofs must pass before any is handed to staging.
The releases of 27.11.2026 (`0.2.0-beta.o1`, `0.2.2-beta.o1`) built the Tower
engine plain: its workload still played the retained generation-three pack,
which the run pack refuses. Since the workload seats the run pack's own
starters, all three are profiled and proven again.
Finishing checks that every staged executable exists before stopping the
drained agent. The default agent discovers only these known siblings and
probes their exact metadata; explicit operator paths take precedence
(`docs/dev/environment.md`). A missing or mismatched capability never falls
back to another engine. No real deployment is part of the local tests.

## Renderer trials

Before the scenes it starts the fresh build once without one and waits until it
draws steadily (`warm_up`): a new binary's first window compiles its shaders, and
on 27.11.2026, with other agents' test clients and builds holding the load near
40 to 60, that held the first frames past the harness's ten seconds and the first
scene stopped before it began. Warming took 111 s then; a quiet Mac is faster.
Nothing is shipped from a step that failed. A scene that cannot take a step stops the
build, a game that stands still for 45 seconds does (the scene's own steps, such as
reading the chat at turn 6, not counted), a run that left no counts does, and so does
a profile under 50 000 functions. On a software rasteriser the scenes lay out the same
1440 × 900 window and draw it at scale 0.5, a quarter of the pixels, and a game may
stand 3 minutes and last 60, the scene's own steps not counted (`train::Pace`): the
warm-up reads the adapter from the client's `/health`, and a CPU adapter draws a few
frames a second where a GPU draws sixty. The compiler's report then has to show
at most 5 % of the functions without counts, for the whole and for `baylee_client`
alone, because a hash that differs empties that one crate and the whole's share
would not show it. Measured on the M1 Max: 5 827 of 253 812 (2.3 %) and 446 of 44 538
(1.0 %). The same profile with the pin taken out left 48 707 (19.2 %), and the
build stopped; the engine's 25 % would have let that through.
What the other targets need (28.11.2026: only `aarch64-apple-darwin` shipped from a
profile; every target needs a machine that runs its client, because the scenes
run the instrumented build):

- `x86_64-unknown-linux-gnu` ships from a profile since 0.3.2 (02.12.2026), trained
  on the laptop in its headless Sway session (§"The Linux and Windows runners"). At the
  version commit: check it out in `/var/lib/baylee-pgo/baylee`, start
  `baylee-pgo-client.service` (76 min in 0.4.3 with the bare command, 25.9 of
  them the build `--save` leaves out), then copy
  `/var/lib/baylee-pgo/out/client-x86_64-unknown-linux-gnu-<commit>.profdata`
  (the bare command leaves it as `target/pgo-profiles/client/merged.profdata`,
  to be renamed so) to the Mac and upload it there to the draft
  `client-profiles` (`gh release upload client-profiles <file> --clobber`): the
  user `baylee-pgo` has no `gh` token, so `--publish` does not run on the laptop.
- `aarch64-unknown-linux-gnu` and `aarch64-pc-windows-msvc` are to be trained in
  Parallels VMs on the owner's M1 Max (owner, 03.12.2026; Ubuntu Server 26.04 ARM64
  as on the laptop, Windows 11 on Arm), not set up yet. Linux guests get no 3D there, so
  the client draws in software (lavapipe); Windows on Arm gets no DirectX 12, so
  which adapter the client finds there is the first thing a trial reads. The
  `aarch64-pc-windows-msvc` standard library ships `profiler_builtins` (1.100.1).
  First trials (04.12.2026): lavapipe stopped the client before its first frame
  until a CPU adapter was asked for WebGPU's features only (`gpu::render_settings`
  in the client), and the whole game stood still at turn 6 while the scene read the
  chat, which the standstill rule counted until then. Windows on Arm drew through
  WARP and overflowed WARP's own threads' stacks in the whole game (1 MiB after
  about 23 s, 8 MiB after 45 s, 64 MiB not in 16 minutes), so `baylee-client`'s
  `build.rs` gives that target's executable `/STACK` 64 MiB; and `link.exe`
  stopped the instrumented build there with LNK1322, which `.cargo/config.toml`
  answers with `/arm64hazardfree` for that target. On WARP one harness step took
  about ten seconds at 1440 × 900, and the chat read at turn 6 used up the game's
  600 s: on a software rasteriser the scenes now draw at scale 0.5 and the
  scene's own steps no longer count against the game. The profile these trials give trains the client on a software
  rasteriser: the CPU's half of a frame is the same code, what bevy does for a GPU
  with more than WebGPU's features is not in it.
- `x86_64-pc-windows-msvc` needs a desktop with a GPU and `rustup component add
  llvm-tools`, and `BAYLEE_E2E_MONITOR` to keep the window on the screen meant for it.
  The tool reads the argument files cargo uses for a long command line there. Run on
  7.11.2026 on a Ryzen 9 3900X: the instrumented build took 1 h 32 min, the scenes
  about 15 minutes and `ship` 38 minutes beside two other builds, with 3 514 of 284 379
  functions without counts (1.2 %) and 71 of 45 099 in `baylee_client` (0.2 %). The
  same profile from another checkout path, with the `-Ctarget-cpu=x86-64-v3` the row
  builds with: 3 525 and 77. So a profile trained without that target applies, and
  what it gains is in `docs/perf-client.md` §"On Windows". A build of the client took
  up to 15.45 GB here, close to a free runner's 16 GB. Trained again on the build PC on
  03.12.2026 (main `ee8408563`, in the owner's console session, 102 minutes, every
  scene): 5 603 of 315 705 functions without counts (1.8 %), 198 of 61 539 in
  `baylee_client`. The row has its `profile` since then (owner, 03.12.2026), and a
  version commit builds it on the build PC (`WINDOWS_RELEASE_RUNNER`, §"The Linux and
  Windows runners"), so the build PC has to be in Windows for every release: at the
  version commit, train there and upload the profile as for Linux.
- Every row until then stays a plain build; a row without a profile is not a
  failed row. Only a row that was asked for a profile stops without one.
