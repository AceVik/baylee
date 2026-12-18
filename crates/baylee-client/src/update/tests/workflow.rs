//! Regression coverage for the card with no network worker or installer.

use super::*;
use bevy::picking::pointer::PointerButton;

fn header(app: &mut App, wanted: UpdateFold) -> Entity {
    let world = app.world_mut();
    world
        .query::<(Entity, &UpdateFold)>()
        .iter(world)
        .find_map(|(id, fold)| (*fold == wanted).then_some(id))
        .expect("visible update section")
}

#[test]
fn disclosing_notes_retains_the_other_section_and_footer_and_clamps_scroll() {
    let mut fixture = NoticeLayout::new(UVec2::new(720, 440), Some(56.), Lang::De, 1.);
    fixture
        .app
        .world_mut()
        .entity_mut(fixture.window)
        .insert(bevy::window::PrimaryWindow);
    {
        let mut notice = fixture.app.world_mut().resource_mut::<UpdateNotice>();
        notice.offered = Some(Offered {
            version: ready().version().to_owned(),
            notes: Some("## Ein neuer Abschnitt\n- Eine längere Änderung mit Text\n".repeat(18)),
            target: "x86_64-pc-windows-msvc".into(),
            ..default()
        });
    }
    let toast = fixture.show(Some(ready()), UpdatePlace::default());
    let restart = button(&mut fixture.app, &UpdateButton::RestartNow);
    let pinned = fixture.rect(restart);
    let notes = header(&mut fixture.app, UpdateFold::Notes);
    let details = header(&mut fixture.app, UpdateFold::Details);
    let world = fixture.app.world_mut();
    let body = world
        .query_filtered::<Entity, (With<ToastScroll>, Without<ToastActions>)>()
        .single(world)
        .unwrap();
    let node = world.get::<ComputedNode>(body).unwrap();
    assert!(
        node.content_size().y <= node.size().y + 1.,
        "collapsed card must not scroll through empty space"
    );
    click(&mut fixture.app, notes);
    fixture.settle();
    assert_eq!(marked::<UpdateToast>(&mut fixture.app), toast);
    assert_eq!(header(&mut fixture.app, UpdateFold::Notes), notes);
    assert_eq!(header(&mut fixture.app, UpdateFold::Details), details);
    assert_eq!(fixture.rect(restart), pinned);
    assert!(fixture.rect(notes).min.y >= fixture.rect(body).min.y - 1.);
    fixture.wheel(body, -100.);
    let end = fixture.app.world().get::<ScrollPosition>(body).unwrap().y;
    assert!(end > 200.);
    click(&mut fixture.app, details);
    fixture.settle();
    assert!(fixture.app.world().get::<ScrollPosition>(body).unwrap().y >= end);
    let facts = marked::<card::transfer::DetailTransfer>(&mut fixture.app);
    click(&mut fixture.app, notes);
    fixture.settle();
    assert_eq!(
        marked::<card::transfer::DetailTransfer>(&mut fixture.app),
        facts
    );
    assert_eq!(fixture.rect(restart), pinned);
    click(&mut fixture.app, details);
    fixture.settle();
    assert!(fixture.app.world().get::<ScrollPosition>(body).unwrap().y < 1.);
    assert_eq!(fixture.rect(restart), pinned);
    fixture.assert_buttons_clear(toast, 16., 424.);
}

#[test]
fn paired_actions_wrap_as_whole_controls_on_narrow_windows() {
    for lang in [Lang::De, Lang::En] {
        let mut fixture = NoticeLayout::new(UVec2::new(320, 620), Some(56.), lang, 1.);
        let toast = fixture.show(Some(ready()), UpdatePlace::default());
        let restart = button(&mut fixture.app, &UpdateButton::RestartNow);
        let quit = button(&mut fixture.app, &UpdateButton::Later);
        let remind = button(&mut fixture.app, &UpdateButton::Defer);
        let first = fixture.rect(restart);
        let second = fixture.rect(quit);
        let last = fixture.rect(remind);
        assert!(first.max.y <= second.min.y && second.max.y <= last.min.y);
        assert!(first.width() > 225. && (first.width() - last.width()).abs() < 1.);
        fixture.assert_buttons_clear(toast, 16., 604.);
    }
}

#[test]
fn a_paused_cancel_needs_no_more_replies_and_only_primary_clicks_act() {
    let mut app = headless();
    {
        let mut notice = app.world_mut().resource_mut::<UpdateNotice>();
        notice.show(fetching(Fetch::Paused));
        notice.progress = Some(reading(50_000_000));
    }
    app.update();
    let cancel = button(&mut app, &UpdateButton::Cancel);
    click_with(&mut app, cancel, PointerButton::Secondary);
    assert!(requests(&mut app).is_empty());
    click(&mut app, cancel);
    assert_eq!(requests(&mut app), [UpdateRequest::Cancel]);
    let notice = app.world().resource::<UpdateNotice>();
    assert!(matches!(
        notice.shown,
        Some(Shown::Available {
            why: Why::Cancelled,
            ..
        })
    ));
    assert!(notice.progress.is_none());
    let download = button(&mut app, &UpdateButton::Resume);
    click(&mut app, download);
    assert!(app.world().resource::<UpdateNotice>().reading().is_none());
    assert_eq!(requests(&mut app), [UpdateRequest::Resume]);
}

#[test]
fn checking_from_settings_reveals_a_hidden_transfer_and_does_not_queue_another() {
    let mut notice = UpdateNotice::default();
    notice.show(fetching(Fetch::Downloading));
    notice.hidden = true;
    assert!(!notice.begin_check());
    assert!(!notice.hidden);
    notice.show(fetching(Fetch::Paused));
    assert!(notice.begin_check());
    assert_eq!(notice.asked, Some(Asked::Checking));
    assert!(!notice.begin_check());
}

#[test]
fn an_unknown_archive_size_never_reads_as_a_completed_download() {
    let mut notice = UpdateNotice::default();
    notice.show(fetching(Fetch::Downloading));
    notice.progress = Some(Progress::default());
    assert!(!menu_text(&notice, Lang::En).contains("100%"));
    let (width, share, caption) = meter(Fetch::Downloading, notice.progress.as_ref(), Lang::En);
    assert!(width.abs() < f32::EPSILON);
    assert!(share.is_empty());
    assert_eq!(caption, Phrase::UpdateConnecting.text(Lang::En));
}

#[test]
fn a_new_release_never_inherits_a_previous_download_or_notes() {
    let mut notice = UpdateNotice::default();
    notice.show(fetching(Fetch::Downloading));
    notice.progress = Some(reading(45_000_000));
    notice.offered = Some(Offered {
        version: "0.1.0-beta.9".into(),
        ..default()
    });
    notice.folds.notes = true;
    notice.show(ready());
    assert!(notice.reading().is_none());
    assert!(!notice.folds.notes);
    assert!(notice.offered.is_none());
}

#[test]
fn a_retry_removes_the_stale_eta_and_open_details_track_the_download() {
    let mut app = headless();
    {
        let mut notice = app.world_mut().resource_mut::<UpdateNotice>();
        notice.show(fetching(Fetch::Downloading));
        notice.folds.details = true;
        notice.progress = Some(reading(45_000_000));
    }
    app.update();
    let toast = marked::<UpdateToast>(&mut app);
    let details = marked::<card::transfer::DetailTransfer>(&mut app);
    assert_eq!(
        app.world().get::<Node>(details).unwrap().display,
        Display::None
    );
    {
        let mut notice = app.world_mut().resource_mut::<UpdateNotice>();
        let progress = notice.progress.as_mut().unwrap();
        progress.average = Some(2_000_000);
        progress.elapsed_ms = 9_000;
        notice.retry = Some(Retrying {
            attempt: 2,
            of: 6,
            wait_secs: 2,
            why: "HTTP 503".into(),
            at: 45_000_000,
        });
    }
    app.update();
    let line = marked::<ProgressLine>(&mut app);
    assert_eq!(text_of(&app, line), "45 of 150 MB");
    assert!(text_of(&app, details).contains("9 s"));
    app.world_mut().resource_mut::<UpdateNotice>().retry = None;
    app.update();
    assert_eq!(marked::<UpdateToast>(&mut app), toast);
    assert!(text_of(&app, line).contains("30 s left"));
}

#[test]
fn transfer_card_and_actions_stay_still_through_rate_samples_and_retry() {
    let mut fixture = NoticeLayout::new(UVec2::new(1280, 800), Some(56.0), Lang::De, 1.0);
    let toast = fixture.show(Some(fetching(Fetch::Downloading)), UpdatePlace::default());
    let pause = button(&mut fixture.app, &UpdateButton::Pause);
    let card = fixture.rect(toast);
    let action = fixture.rect(pause);
    let world = fixture.app.world_mut();
    let steps: Vec<_> = world
        .query::<(Entity, &Text)>()
        .iter(world)
        .filter_map(|(entity, text)| {
            Step::ALL
                .iter()
                .any(|s| text.0 == s.phrase().text(Lang::De))
                .then_some(entity)
        })
        .collect();
    assert_eq!(steps.len(), 4);
    for step in steps {
        let label = fixture.rect(step);
        assert!(
            label.width() > 50. && label.height() < 30.,
            "step label must fit on one line: {label:?}"
        );
    }
    for (n, rate) in [0, 800_000, 55_000_000, 0, 3_000_000]
        .into_iter()
        .enumerate()
    {
        let mut notice = fixture.app.world_mut().resource_mut::<UpdateNotice>();
        let mut progress = reading(45_000_000 + u64::try_from(n).unwrap() * 1_000_000);
        progress.rate = (rate > 0).then_some(rate);
        progress.average = progress.rate;
        progress.peak = progress.rate;
        progress.streams = 4;
        progress.reused = 12_000_000;
        notice.retry = (n == 3).then(|| Retrying {
            attempt: 2,
            of: 6,
            wait_secs: 2,
            why: "HTTP 503".into(),
            at: progress.received,
        });
        notice.progress = Some(progress);
        for _ in 0..4 {
            fixture.app.update();
            assert_eq!(fixture.rect(pause), action, "button jumped on sample {n}");
            assert_eq!(fixture.rect(toast), card, "card moved on sample {n}");
        }
    }
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
#[test]
fn a_failed_resume_cannot_leave_an_endless_or_empty_transfer() {
    use baylee_update::{check::Outcome, progress::Stage, service::Report};
    let mut notice = UpdateNotice::default();
    notice.show(fetching(Fetch::Downloading));
    notice.asked = Some(Asked::Checking);
    notice.progress = Some(reading(45_000_000));
    native::take(
        &mut notice,
        Report::Stage(Stage::Found {
            version: "0.1.0-beta.9".into(),
            page: "p".into(),
            size: 150_000_000,
        }),
    );
    assert_eq!(notice.progress.unwrap().received, 45_000_000);
    native::finish(&mut notice, Outcome::Unknown("offline".into()));
    assert!(matches!(notice.shown, Some(Shown::Failed { .. })));
    assert_eq!(notice.asked, Some(Asked::Failed));
    notice.asked = Some(Asked::Checking);
    native::finish(&mut notice, Outcome::UpToDate);
    assert!(notice.shown.is_none());
    assert_eq!(notice.asked, Some(Asked::UpToDate));
}
