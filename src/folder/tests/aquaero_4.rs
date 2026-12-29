use super::*;

type Stream = Vec<(u64, Vec<u8>)>;

pub(super) fn recorded(stream: Stream) -> Recording {
    Recording {
        place: 1,
        product: AQUAERO_4,
        product_name: "aquaero 4".into(),
        reports: BTreeMap::from([(0, vec![(Kind::Input, 0, 552), (Kind::Output, 0, 376)])]),
        stream,
        ..Recording::default()
    }
}

fn running(frame: &[u8], seconds: u64) -> Stream {
    let start = 23 * 3600 + 59 * 60 + 10;
    let at = |second| {
        let clock = (start + second) % 86_400;
        let mut report = frame.to_vec();
        let parts = [clock / 3600, clock / 60 % 60, clock % 60].map(|part| part as u8);
        report[0x171..0x174].copy_from_slice(&parts);
        (second * 1_000, report)
    };
    (0..seconds).map(at).collect()
}

fn noisy(stream: &mut Stream, seed: u64) {
    let mut state = seed;
    let mut noise = |least: u64, most: u64| {
        state = state.wrapping_mul(6_364_136_223_846_793_005);
        state = state.wrapping_add(1_442_695_040_888_963_407);
        ((least + (state >> 33) % (most - least)) as u16).to_be_bytes()
    };
    for (_, report) in stream {
        for fan in 0..3 {
            report[0x1BA + 2 * fan..][..2].copy_from_slice(&noise(700, 900));
        }
        report[0x1C0..0x1C2].fill(0);
        report[0x1C2..0x1C4].copy_from_slice(&noise(9_700, 10_100));
        for sensor in 0..4 {
            report[0x1CC + 2 * sensor..][..2].copy_from_slice(&noise(280, 290));
        }
    }
}

fn shifted(stream: &Stream, by: usize) -> Stream {
    let pairs = stream.windows(2);
    let cut = |pair: &[(u64, Vec<u8>)]| {
        let two = [&pair[0].1[..], &pair[1].1].concat();
        (pair[1].0, two[by..by + 552].to_vec())
    };
    pairs.map(cut).collect()
}

fn packed(stream: Stream) -> (Package, Stream) {
    let options = Publish {
        unexplained: true,
        ..options()
    };
    let package = public(&[recorded(stream)], &Answers::default(), &options).unwrap();
    let mut files = package.files.iter();
    let lines = files.find(|(name, _)| name.ends_with("/status.jsonl"));
    let lines = read_status(&String::from_utf8_lossy(&lines.unwrap().1)).unwrap();
    let lines = lines.into_iter().map(|(ms, _, report)| (ms, report));
    (package, lines.collect())
}

#[test]
fn a_copy_holds_the_readings_but_no_serial_or_names() {
    let mut frame = aquaero4::made_up(12345 << 16 | 42);
    frame[0x1DB..0x1E1].copy_from_slice(&[0, 16, 1, 21, 43, 5]);
    let real = running(&frame, 120);
    let recording = recorded(real.clone());
    assert_eq!(
        ask::questions(std::slice::from_ref(&recording))[0].help,
        "842 rpm now"
    );
    for unexplained in [false, true] {
        let options = Publish {
            unexplained,
            ..options()
        };
        let one = std::slice::from_ref(&recording);
        let package = public(one, &Answers::default(), &options).unwrap();
        assert!(package.changes.iter().any(|line| line.contains("names")));
        for (name, data) in &package.files {
            let text = String::from_utf8_lossy(data);
            for private in ["3039002a", "526164", "Radiator", "Water", "12345-00042"] {
                assert!(!text.contains(private), "{name}: {text}");
            }
        }
        let folder = "aquaero4-107-7";
        let page = file(&package, &format!("fixtures/{folder}/README.md"));
        let page = String::from_utf8_lossy(page);
        assert!(page.contains("names stored on the device are zero"));
        let device = about(&package, folder);
        assert_eq!(device["status"]["id"], 0);
        assert_eq!(
            (&device["statuses"], &device["serial_offset"]),
            (&120.into(), &0x208.into())
        );
        let lines = file(&package, &format!("fixtures/{folder}/status.jsonl"));
        let lines = read_status(&String::from_utf8_lossy(lines)).unwrap();
        let mut expected = real[1].1.clone();
        expected[..0x82].fill(0);
        expected[0x208..0x20C].copy_from_slice(&[0x27, 0x10, 0, 1]);
        if !unexplained {
            expected[0x171..0x175].fill(0);
            expected[0x1DB..0x1F9].fill(0);
        }
        assert_eq!(lines[1], (1_000, None, expected));
    }
}

#[test]
fn a_shifted_report_never_reaches_the_copy() {
    let serial = 12345 << 16 | 42;
    for name in [&b"aquaero 4"[..], b"aquaero", b"My PC", b"4", b""] {
        for least in [0, 26, 51] {
            for pulses in [0, 1, 2, 4] {
                let mut frame = aquaero4::made_up(serial);
                frame[0x79..0x82].fill(0);
                frame[0x79..][..name.len()].copy_from_slice(name);
                frame[0x83..0x87].fill(least);
                for fan in 0..4 {
                    frame[0x88 + 2 * fan] = pulses;
                }
                let real = running(&frame, 90);
                assert_eq!(aligned(&recorded(real.clone())).len(), 90);
                for by in 1..552 {
                    let moved = recorded(shifted(&real, by));
                    assert!(aligned(&moved).is_empty(), "{name:?} {least} {pulses} {by}");
                    assert_eq!(firmware(&moved), None);
                }
            }
        }
    }
}

#[test]
fn readings_that_look_like_a_clock_for_a_moment_prove_nothing() {
    let frame = aquaero4::made_up(12345 << 16 | 42);
    for (seconds, seeds) in [(120, 0..200), (600, 0..30)] {
        for seed in seeds {
            let mut real = running(&frame, seconds);
            noisy(&mut real, seed);
            assert_eq!(
                aligned(&recorded(real.clone())).len() as u64,
                seconds,
                "{seed}"
            );
            for by in 76..84 {
                let moved = recorded(shifted(&real, by));
                assert!(aligned(&moved).is_empty(), "{seconds} {seed} {by}");
            }
        }
    }
    for seed in 0..4 {
        let mut real = running(&frame, 120);
        noisy(&mut real, seed);
        for by in 1..552 {
            assert!(aligned(&recorded(shifted(&real, by))).is_empty(), "{by}");
        }
    }
}

#[test]
fn good_reports_stay_among_shifted_ones() {
    let mut frame = aquaero4::made_up(12345 << 16 | 42);
    frame[0x79..0x82].copy_from_slice(b"aquaero 4");
    let real = running(&frame, 300);
    let mut stream = shifted(&real, 176);
    stream.truncate(200);
    stream.insert(0, (0, real[0].1[384..].to_vec()));
    stream.extend_from_slice(&real[210..]);
    let mut other = real[205].clone();
    other.1[0x208..0x20C].fill(9);
    stream.push(other);
    let (package, lines) = packed(stream.clone());
    assert!(package.changes.concat().contains("left out some readings"));
    assert_eq!(lines.len(), 90);
    for (_, report) in lines {
        assert_eq!(report[..0x82], [0; 0x82]);
        assert_eq!(report[0x208..0x20C], [0x27, 0x10, 0, 1]);
    }
    assert_eq!(firmware(&recorded(stream)), Some(107));
}

#[test]
fn without_a_running_clock_the_readings_stay_out() {
    let frame = aquaero4::made_up(12345 << 16 | 42);
    let still = (0..120).map(|n| (n * 1_000, frame.to_vec())).collect();
    let mut longer = running(&frame, 120);
    longer.iter_mut().for_each(|(_, report)| report.push(0));
    let mut seldom = running(&frame, 600);
    for (second, (_, report)) in seldom.iter_mut().enumerate() {
        if second % 4 > 1 {
            report[0x1F9] = b'?';
        }
    }
    for stream in [still, longer, seldom, running(&frame, 60)] {
        let (package, lines) = packed(stream);
        let changes = package.changes.concat();
        let why = "left out readings, it is not certain where the serial number is in them";
        assert!(changes.contains(why), "{changes}");
        assert!(lines.is_empty());
    }
}

#[test]
fn a_device_without_a_serial_number_gets_a_placeholder() {
    let (_, lines) = packed(running(&aquaero4::made_up(0), 120));
    assert_eq!(lines.len(), 120);
    assert_eq!(lines[0].1[0x208..0x20C], [0x27, 0x10, 0, 1]);
}

#[test]
fn only_the_run_is_kept_and_the_firmware_stays_known() {
    let frame = aquaero4::made_up(12345 << 16 | 42);
    let real = running(&frame, 130);
    let mut stream = real[..100].to_vec();
    stream.extend_from_slice(&real[110..]);
    let kept = aligned(&recorded(stream));
    assert_eq!((kept[0].0, kept[kept.len() - 1].0), (0, 99_000));

    for seconds in [66, 67, 120] {
        let mut stream = running(&frame, seconds);
        if seconds == 120 {
            let moved = shifted(&stream, 80);
            stream[60..63].clone_from_slice(&moved[59..62]);
        }
        let one = recorded(stream);
        let package = public(&[one], &Answers::default(), &options()).unwrap();
        about(&package, "aquaero4-107-7");
    }
}

#[test]
fn a_report_that_lost_bytes_on_the_way_shows_no_name() {
    let mut frame = aquaero4::made_up(12345 << 16 | 42);
    frame[..11].copy_from_slice(b"Living room");
    frame[0x79..0x82].fill(0xFF);
    frame[0x1D4..0x1D8].fill(0xFF);
    let real = running(&frame, 72);
    assert_eq!(aligned(&recorded(real.clone())).len(), 72);
    let bytes: Vec<u8> = real.iter().flat_map(|(_, report)| report.clone()).collect();
    let words = [
        &b"Liv"[..],
        b"ing",
        b"oom",
        b"Pum",
        b"Loo",
        b"Wat",
        b"col",
        b"war",
    ];
    let place = 40 * 552;
    let mut losses = vec![vec![(place, 400), (place + 704, 152)]];
    losses.push(vec![
        (place + 0x210, 24),
        (place + 0x210 + 24 + 24 + 8, 528),
    ]);
    for first in (0..1104).step_by(88) {
        for size in (8..552).step_by(72) {
            for after in (0..552).step_by(152) {
                let second = place + first + size + after;
                losses.push(vec![(place + first, size), (second, 552 - size)]);
            }
        }
    }
    for lost in losses {
        let gone = |at: usize| {
            lost.iter()
                .any(|&(from, size)| (from..from + size).contains(&at))
        };
        let near = place - 1104..place + 4 * 552;
        let left: Vec<u8> = near.filter(|&at| !gone(at)).map(|at| bytes[at]).collect();
        let mut stream = real[..38].to_vec();
        let ms = |n: usize| (38 + n as u64) * 1_000;
        let read = left.chunks(552).enumerate();
        stream.extend(read.map(|(n, report)| (ms(n), report.to_vec())));
        stream.extend(
            real[44..]
                .iter()
                .map(|(ms, report)| (ms - 1_000, report.clone())),
        );
        for (_, report) in aligned(&recorded(stream)) {
            let shown = |word: &&[u8]| report[0x82..].windows(3).any(|at| at == *word);
            assert!(!words.iter().any(shown), "{lost:?}");
        }
    }
}

#[test]
fn a_clock_near_midnight_and_a_late_report_change_nothing() {
    let mut frame = aquaero4::made_up(12345 << 16 | 42);
    frame[0x171..0x174].fill(0);
    let mut stream = running(&frame, 170).split_off(50);
    for (n, (ms, _)) in stream.iter_mut().enumerate() {
        *ms = *ms - 50_000 + (n as u64 % 3) * 400;
    }
    assert_eq!(aligned(&recorded(stream)).len(), 120);
}

#[test]
fn a_good_device_is_kept_whatever_its_names_and_serial_are() {
    for name in [
        &b"FAN NOCTUA"[..],
        b"FAN N      ",
        b"Fan N 1",
        b"\xF5\xE1\xEF 1",
        b"X",
    ] {
        for serial in [0, 5, 12345 << 16 | 42] {
            let mut frame = aquaero4::made_up(serial);
            frame[..11].fill(0);
            frame[..name.len()].copy_from_slice(name);
            assert_eq!(aligned(&recorded(running(&frame, 120))).len(), 120);
        }
    }
}

#[test]
fn a_serial_number_in_another_place_leaves_the_report_out() {
    let frame = aquaero4::made_up(12345 << 16 | 42);
    for at in [0x090, 0x128, 0x1D8, 0x220] {
        let mut stream = running(&frame, 120);
        stream[40].1.copy_within(0x208..0x20C, at);
        let (package, lines) = packed(stream);
        assert_eq!(lines.len(), 119);
        assert!(package.changes.concat().contains("left out some readings"));
    }
}
