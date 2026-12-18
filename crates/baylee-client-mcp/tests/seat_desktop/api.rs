use super::*;

/// No OS credentials, billable requests or provider registrations.
#[test]
#[ignore = "opens a client window for the API chair configuration"]
fn offline_api_presets_and_masking() {
    e2e::run_with(
        Launch::new()
            .lang("en")
            .setting("reduce_motion", true.into())
            .env("BAYLEE_KEY_STORE", "off"),
        |client| {
            open_offline_duel(client)?;
            let menu = "Shared(OpenMenu(Seat(1)))";
            client.wait_until("seat menu", |s| s.control(menu).is_some())?;
            client.click(press(menu))?;
            client.click(label("Set up API"))?;
            let selector = "Room(Api(Menu(ChairAdapter)))";
            client.wait_until("API configuration", |s| s.control(selector).is_some())?;
            client.screenshot("01-api-seat")?;
            client.click(press(selector))?;
            client.wait_until("API presets", |s| s.shows("Kimi K3") && s.shows("Qwen"))?;
            client.screenshot("02-api-providers")?;
            client.click(press("Room(Api(Preset(4)))"))?;
            client.wait_until("Kimi endpoint and model", |s| {
                s.shows("api.moonshot.ai") && s.shows("kimi-k3")
            })?;
            client.click(press("Room(Api(Menu(ChairEffort)))"))?;
            client.click(press("Room(Api(Effort(1)))"))?;
            client.wait_until("selected effort", |s| s.shows("high"))?;
            client.screenshot("03-api-effort")?;
            client.click(press("Room(Api(Menu(ChairAdd)))"))?;
            client.click(press("Room(Api(Model(1)))"))?;
            client.wait_until("new model resets effort", |s| {
                s.shows("kimi-k3.1-pro") && s.shows("low")
            })?;
            client.click(press("Room(Api(Focus(Key)))"))?;
            client.type_text("fixturevalue")?;
            client.wait_until("masked test input", |s| {
                !s.shows("fixturevalue") && s.shows("••••••••••••")
            })?;
            client.screenshot("04-api-masked")?;
            Ok(())
        },
    );
}
