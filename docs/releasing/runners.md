# Choosing a release runner

[Documentation](../README.md) › [Releasing](../releasing.md)

**What this is.** How the workflows select machines and how promotion
checks them. **For** operators scheduling builds and profile training.

**In short.** Use the allowed runner for the job and target. Review
every change to a workflow before allowing it onto a maintained machine.
Keep signing separate from the builds.

## Release trust

Use [the policy](../../crates/baylee-tools/src/release/policy.rs) alongside
[the packaging matrix](../../.github/workflows/client-packages.yml).
A target absent from `OWN_RUNNERS` builds on GitHub's runners.
`TRAINERS` is a separate list. Keep the two in step with the workflows
and their tests. A manually trained profile must come from the same
commit on a machine that runs the target.

- Require approval for all external contributors. Review the workflow
  as well as the code. A label alone cannot restrict the source of a job.
  Keep job-start hooks independent of the checkout. Refuse work outside
  the approved repository, refs and events before the first step, and a
  dispatch by anybody but the repository's owner.
- Treat every runner in the source run as trusted for the release.
  Checking the runner for each leg proves where the leg ran. Artifact
  names belong to the run, so that check cannot prove which job uploaded
  a particular file.
- Give build jobs read access only. Build release tools separately from
  jobs that need to read private draft assets. Keep the latter free of
  checkout and compilation. Keep signing credentials in their respective
  signing jobs. Verify the signer before running it.
- Reserve the `chore(release)` prefix for the version commit. It has a
  separate concurrency group so ordinary merges cannot cancel it. A new
  version push cancels the previous one, including its profile wait.

## The macOS runner

`MACOS_RUNNER` selects the optional self-hosted builder for eligible
pushes and dispatches. `MACOS_RELEASE_RUNNER` selects it for release
builds on main. Check the row's `away` expression before dispatching.
A full pull request stays on GitHub's runners.

Use a fresh disposable VM from the approved image for each job.
Disable audio, isolate networking and discard the guest afterwards.
Keep the host's Cargo lock while building so local landing and CI do
not contend. Check the host's VM capacity before adding parallel jobs.
The [runner service definition](../../scripts/macos-runner/org.baylee.macos-runner.plist)
names the program to inspect if a job stays queued.

## The Linux and Windows runners

Check `LINUX_CLIENT_RUNNER`, `WINDOWS_RELEASE_RUNNER` and
`SERVER_RELEASE_RUNNER` against the jobs they select. The Linux client
and server builders must meet the glibc floor. Check it with
`cargo tools release glibc-floor 2.35`. Keep build accounts unprivileged,
their workspaces separate and the job-start hook outside their control.

Enable a training runner only with the owner's approval. Training needs
a graphics session. On Linux keep the headless compositor's windows
floating so the harness can set each viewport. On Windows the training
job needs an interactive graphics session. Verify the adapter and the
window size before diagnosing a failed scene.

Use [profile training](profiles.md#the-clients-profile) for a manual run
or when a machine is unavailable. Changing a switch does not reschedule
a job already queued for a particular label. Dispatch a fresh check for
the changed configuration.
