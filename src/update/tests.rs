use super::*;

fn example(tag: &str) -> Release {
    Release {
        tag: tag.into(),
        notes: "Updates".into(),
    }
}

#[test]
fn numeric_tags_include_legacy_releases_but_never_paths() {
    assert_eq!(version("v0.14"), version("0.14.0"));
    assert!(version("V1.10.0") > version("v1.9.99"));
    assert_eq!(version("v2.0.10"), Some([2, 0, 10]));
    for tag in [
        "",
        "1",
        "vv1.2",
        "v.2",
        "v1.",
        "+1.2",
        "1.2.3.4",
        "v1.2.3-rc1",
        "v1.2#x",
        "v1.2/../../../x",
        "v1.2?next=x",
        "v1.2%20",
        "v1.2\n",
        "v1.2.99999999999",
    ] {
        assert!(version(tag).is_none(), "{tag:?}");
        assert!(url(tag).is_none());
    }
    assert!(url(VERSION).is_none());
    assert_eq!(
        url("v99.9.1").unwrap(),
        format!("https://github.com/{REPOSITORY}/releases/tag/v99.9.1")
    );
}

#[test]
fn stable_metadata_only_and_plain_text_notes() {
    let metadata = |tag: &str| {
        serde_json::to_vec(&serde_json::json!({
            "tag_name":tag, "draft":false, "prerelease":false,
            "html_url":"file:///not-a-release", "body":"## Changes\r\n- 中文\u{202e}\r\n* UX",
            "assets":[{"browser_download_url":"https://example.org/setup.exe"}]
        }))
        .unwrap()
    };
    assert_eq!(parse_release(&metadata(VERSION)), Ok(None));
    assert_eq!(parse_release(&metadata("v0.0.1")), Ok(None));
    let found = parse_release(&metadata("v99.0.1")).unwrap().unwrap();
    assert_eq!(found.notes, "Changes\n• 中文\n• UX");
    assert_eq!(found.tag, "v99.0.1");
    assert_eq!(
        parse_release(&metadata("v99.0.1-beta")),
        Err(CheckError::Invalid)
    );
    assert_eq!(parse_release(b"{}"), Err(CheckError::Invalid));
    for flag in ["draft", "prerelease"] {
        let mut entry: serde_json::Value = serde_json::from_slice(&metadata("v99.0")).unwrap();
        entry[flag] = true.into();
        assert_eq!(
            parse_release(&serde_json::to_vec(&entry).unwrap()),
            Err(CheckError::Unavailable)
        );
    }
    let no_notes = br#"{"tag_name":"v99.2","draft":false,"prerelease":false,"body":null}"#;
    assert!(parse_release(no_notes).unwrap().unwrap().notes.is_empty());
    let capped = clean_notes(&"中🌙".repeat(4000));
    assert!(capped.ends_with('…'));
    assert_eq!(capped.chars().count(), 4001);
}

#[test]
fn checks_wait_for_startup_and_obey_the_persisted_interval() {
    let mut cache = Cache::default();
    let time = 1_750_000_000;
    assert_eq!(cache.next_wake(time, true, true), Some(30));
    assert_eq!(cache.next_wake(time, true, false), None);
    assert_eq!(cache.record(Ok(None), time), Ok(false));
    assert_eq!(cache.next_wake(time + 10, true, true), Some(DAY - 10));
    assert_eq!(cache.next_wake(time + DAY - 1, true, true), Some(30));
    assert_eq!(cache.delay(time + DAY), 0);
    assert_eq!(cache.delay(time - DAY), 0);
    assert_eq!(cache.next_wake(time - DAY, true, true), Some(30));
}

#[test]
fn skip_snooze_manual_rediscovery_and_network_failure() {
    let mut checker = Checker::default();
    let mut ui = Ui::default();
    ui.updates.auto = true;
    let time = 1_750_000_000;
    let result = || Ok(Some(example("v99.1.0")));
    assert_eq!(checker.cache.record(result(), time), Ok(true));
    checker.refresh(&mut ui, time);
    assert!(ui.updates.notify && ui.updates.available.is_some());
    let _ = checker.cache.record(Err(CheckError::Network), time + 1);
    checker.refresh(&mut ui, time + 1);
    assert!(ui.updates.notify);
    checker.cache.dismissed = Some(Dismissal {
        tag: "99.1".into(),
        remind_at: None,
    });
    checker.refresh(&mut ui, time);
    assert!(!ui.updates.notify && ui.updates.available.is_none());
    // The manual dialog is driven by this result, independent of the red dot.
    assert_eq!(checker.cache.record(result(), time + 5), Ok(true));
    assert!(!checker.cache.visible(time + DAY + 5));
    checker.cache.dismissed = Some(Dismissal {
        tag: "99.1.0".into(),
        remind_at: Some(time + DAY),
    });
    assert_eq!(
        checker.cache.next_wake(time + 20, false, true),
        Some(DAY - 20)
    );
    assert_eq!(
        checker.cache.next_wake(time + 20, false, false),
        Some(DAY - 20)
    );
    assert!(!checker.cache.visible(time + DAY - 1));
    assert!(checker.cache.visible(time + DAY));
    ui.updates.auto = false;
    checker.refresh(&mut ui, time + DAY);
    assert!(ui.updates.notify);
    assert_eq!(checker.cache.next_wake(time + DAY, false, false), None);
    ui.updates.auto = true;
    checker.cache.dismissed.as_mut().unwrap().remind_at = None;
    checker
        .cache
        .record(Ok(Some(example("v99.1.1"))), time + DAY)
        .unwrap();
    checker.refresh(&mut ui, time + DAY);
    assert!(ui.updates.notify);
    assert_eq!(ui.updates.available.as_ref().unwrap().tag, "v99.1.1");
}

#[test]
fn stale_or_corrupted_caches_never_route_to_another_feed() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("luma-release-test-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let mut cache = Cache::load(&dir);
    cache.repository = REPOSITORY.into();
    cache.last_check = Some(20);
    cache.latest = Some(example("v99.0.1"));
    cache.dismissed = Some(Dismissal {
        tag: "v99.0.1".into(),
        remind_at: None,
    });
    cache.save(&dir)?;
    let saved = Cache::load(&dir);
    assert!(saved.latest.is_some());
    assert!(!saved.visible(21));
    assert_eq!(saved.last_check, Some(20));
    cache.latest = Some(example("v99.0.1/../../x"));
    cache.save(&dir)?;
    assert!(Cache::load(&dir).latest.is_none());
    cache.latest = Some(example(VERSION));
    cache.save(&dir)?;
    assert!(Cache::load(&dir).latest.is_none());
    cache.repository = "another/project".into();
    cache.save(&dir)?;
    assert!(Cache::load(&dir).last_check.is_none());
    fs::write(dir.join(FILE), b"{")?;
    assert!(Cache::load(&dir).last_check.is_none());
    fs::remove_file(dir.join(FILE))?;
    fs::remove_dir(dir)
}

#[test]
fn preview_blocks_requests_and_concurrent_checks_are_merged() {
    let mut host = Host::new(HWND::default()).unwrap();
    host.preview = true;
    host.check_updates(true);
    assert!(host.updater.pending.is_none());
    assert!(host.ui.toast.is_some());
    host.preview = false;
    let (_tx, rx) = mpsc::channel();
    host.updater.pending = Some(Pending { rx, manual: false });
    host.check_updates(true);
    assert!(host.updater.pending.as_ref().unwrap().manual);
    // Spurious messages cannot destroy or take over the in-flight request.
    unsafe {
        host.update_done();
    }
    assert!(host.updater.pending.is_some());
}
