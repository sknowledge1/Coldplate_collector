use super::*;

const FIXED: usize = 3;

fn left_by_a_crash() -> (Device, Device, Folder) {
    let device = Device::new(OCTO, 1020);
    let (moments, _) = moments(&device);
    let pump = board(OCTO).unwrap().outs[6].control;
    let moment = moments
        .iter()
        .rev()
        .find(|m| m.device.settings[pump] == 2 && m.device.settings != device.settings)
        .unwrap();
    let folder = Folder::new();
    for (name, bytes) in &moment.files {
        fs::write(folder.keep().folder().join(name), bytes).unwrap();
    }
    (device, moment.device.clone(), folder)
}

fn fixed(device: &Device, power: u16) -> Device {
    let mut newer = device.clone();
    let out = board(OCTO).unwrap().outs[FIXED];
    newer.change(|s| {
        s[out.control + MODE] = 0;
        put(s, out.control + PRESET, power);
    });
    newer
}

fn again(keep: &Keep, device: Device, how: How) -> (Restored, Device) {
    let world = World::new(vec![device]);
    world.wait(Duration::from_secs(2));
    let kept = keep.pending().pop().unwrap();
    let (end, ..) = restore(&kept, world.link(0).as_mut(), &world, how).unwrap();
    (end, world.device(0))
}

fn by_hand(choice: Option<Choice>) -> How {
    How {
        by_hand: true,
        choice,
        ..How::default()
    }
}

#[test]
fn settings_made_after_the_tests_are_asked_about_even_if_a_test_used_the_same() {
    let (device, crashed, folder) = left_by_a_crash();
    let keep = folder.keep();
    let (end, now) = again(&keep, crashed, by_hand(None));
    assert_eq!(end, Restored::Done);
    assert_back(&now, &device, "right after the crash");

    for power in [REST, 7_500, FULL] {
        let newer = fixed(&device, power);
        let (end, now) = again(&keep, newer.clone(), by_hand(None));
        assert_eq!(end, Restored::Ask(vec!["output 4".into()]));
        assert_eq!(now.settings, newer.settings);
        let (end, now) = again(&keep, newer.clone(), by_hand(Some(Choice::KeepNew)));
        assert_eq!(end, Restored::Nothing);
        assert_eq!(now.settings, newer.settings);
        let (_, now) = again(&keep, newer, by_hand(Some(Choice::PutBack)));
        assert_back(&now, &device, "after the answer");
    }
}

#[test]
fn a_restore_that_ended_with_a_question_never_changes_anything_at_later_logins() {
    let (device, crashed, folder) = left_by_a_crash();
    let keep = folder.keep();
    let (end, now) = again(&keep, fixed(&crashed, 5_550), How::default());
    assert_eq!(end, Restored::Ask(vec!["output 4".into()]));
    assert!(keep.waits());
    keep.mark_asked(&keep.pending()[0]).unwrap();
    assert!(!keep.waits());
    assert_eq!(keep.pending().len(), 1);

    let newer = fixed(&now, REST);
    let (end, now) = again(&keep, newer.clone(), How::default());
    assert_eq!(end, Restored::Ask(vec!["output 4".into()]));
    assert_eq!(now.settings, newer.settings);
    let (_, now) = again(&keep, newer, by_hand(Some(Choice::PutBack)));
    assert_back(&now, &device, "after the answer");
}

#[test]
fn settings_from_before_the_tests_stay_on_disk_when_newer_ones_are_kept() {
    let (device, _, folder) = left_by_a_crash();
    let keep = folder.keep();
    let before = files(keep.folder());
    keep.set_aside(OCTO, &device.serial()).unwrap();
    assert!(keep.pending().is_empty() && !keep.unfinished(OCTO, &device.serial()));
    let after = files(keep.folder());
    assert_eq!((before.len(), after.len()), (2, 2));
    for (name, bytes) in &before {
        assert!(!after.contains_key(name) && after.values().any(|kept| kept == bytes));
    }
}

#[test]
fn settings_stay_on_disk_while_the_last_save_or_an_override_is_not_confirmed() {
    let saves = |device: &Device, refused: usize| {
        let (world, folder) = (World::new(vec![device.clone()]), Folder::new());
        let count = Arc::new(Mutex::new(0));
        let seen = count.clone();
        world.open().hook = Some(Box::new(move |_, _, write| {
            let mut seen = seen.lock().unwrap();
            *seen += usize::from(matches!(write, Write::Output(_)));
            (*seen == refused).then_some(Trouble::Refuse)
        }));
        let report = go(&world, &folder, &Table::default());
        assert_eq!(report.units[0].restored, Ok(()));
        assert_back(&world.device(0), device, "after the run");
        let count = *count.lock().unwrap();
        (count, files(folder.keep().folder()))
    };
    let mut device = Device::new(OCTO, 1021);
    let (last, left) = saves(&device, usize::MAX);
    assert!(last > 0 && left.is_empty());
    let (_, left) = saves(&device, last);
    assert_eq!(left.len(), 2);
    assert!(left.keys().all(|name| name.ends_with(".done")));

    device.overrides[FIXED] = [0, 500, 1_000];
    let (moments, _) = moments(&device);
    let moment = moments
        .iter()
        .rev()
        .find(|m| m.device.overrides != device.overrides)
        .unwrap();
    let kept = planned(moment).unwrap();
    for cut in [false, true] {
        let mut left = moment.device.clone();
        if cut {
            left.power_cut();
        }
        let world = World::new(vec![left]);
        world.wait(Duration::from_secs(2));
        let (_, _, sure) = restore(&kept, world.link(0).as_mut(), &world, How::default()).unwrap();
        assert_eq!(sure, !cut);
        assert_eq!(world.device(0).overrides == device.overrides, !cut);
    }
}
