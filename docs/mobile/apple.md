# An experimental iOS client

[Documentation](../README.md) › [Mobile](../mobile.md)

**What this is.** Private builds, the simulator and screen bounds. **For** platform developers.

**In short.** Use the simulator to check the landscape layout and the keyboard. There is no public iOS release target.

## A private iOS build

Not part of any release. `target/tools/baylee-dev mobile-release ios
--device <UDID> --output <private directory>` trains on a registered iPhone
and signs an Ad Hoc IPA for the registered devices. It needs an isolated,
trusted Apple silicon host with Xcode, a signed-in Apple Developer team, an
unlocked signing keychain, a paired iPhone with Developer Mode, and the
target `aarch64-apple-ios`.

In the Apple developer account, [register the devices](https://developer.apple.com/help/account/devices/register-a-single-device/).
Create explicit iOS identifiers and matching certificates in the same team.
The host needs the identities with their private keys. Obtain public
certificate fingerprints with `security find-identity -v -p codesigning`.

| Build and bundle | Certificate and provisioning profile |
| --- | --- |
| Training `app.baylee.client.pgo` | Apple Development, [iOS App Development](https://developer.apple.com/help/account/provisioning-profiles/create-a-development-provisioning-profile/) including the training iPhone |
| Testers `app.baylee.client` | Apple Distribution, [Ad Hoc](https://developer.apple.com/help/account/provisioning-profiles/create-an-ad-hoc-provisioning-profile/) including the registered test devices |

Keep both profiles outside the checkout and the IPA private, because its
embedded profile identifies devices. Install it via Apple Configurator on
the registered devices. The environment guide lists
[the variables](../dev/environment.md#mobile-release).

## iOS simulator

```sh
cargo dev ios-sim --device "iPhone 15 Pro"
```

No Xcode project, deliberately: a simulator app is a directory with a Mach-O
binary and an `Info.plist`, nothing is signed, and `simctl install` takes it as
it is. A project would be a second place for the build settings to live in.
dev-control needs no forwarding here — the client binds *this* machine's
loopback. With Xcode 27.2, open Device Hub from Xcode's Applications
directory to see the running simulator. If the device is shown upright,
use Rotate Left so the landscape client is upright in the device frame.

**A phone's run loop is not a desktop's**, and this is the one line of code
the two phone targets needed. `WinitSettings::default()` is `game()`, which
asks for `UpdateMode::Continuous`; on iOS winit hands the thread to
`UIApplicationMain`, and nothing there wakes the run loop again — the client
drew the table once and then sat in `CFRunLoopRun` at 3 % CPU, alive, never
asked for another frame, with every dev-control request answering
`{"error":"no answer within 10s"}` because `pump` runs once per frame and
there were no more frames. `standalone::run` now inserts
`WinitSettings::mobile()` on android and ios: a 1/60 s `Reactive` wait, which
is a timer the run loop honours by itself, and which bevy's own
`winit_config.rs` names "default settings for mobile".

## The browser, as the fallback

`trunk serve index.html --release` from `crates/baylee-client/`, then the
phone's browser at `http://<LAN IP>:8080/?gateway=http://<LAN IP>:28766`. It
has no dev-control and it has one trap: the client renders through **WebGPU**,
which browsers only expose in a secure context, and a LAN `http://` origin is
not one. Chrome on Android will treat it as one if the origin is listed under
`chrome://flags/#unsafely-treat-insecure-origin-as-secure`; Safari has no such
switch, so on iOS this needs HTTPS or the native build.

In landscape, keep the controls clear of the larger of the two lateral
safe insets. Reserve the home indicator at the bottom only. The glass
header and modal shade reach the screen edges. On explicit activation,
a main-thread UIKit `UITextField` handles composition, secure input and
selection. The keyboard layout guide drives the same form lift as on
Android. To check dismissal, type on the simulator's software keyboard,
tap Done and verify that the value remains visible and the keyboard stays
closed. The winit view can otherwise reclaim focus and open it again.
