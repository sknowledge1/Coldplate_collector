use std::collections::BTreeSet;
use std::ops::Range;

use coldplate_proto::aquaero4::{self, USB_PRODUCT_ID as AQUAERO_4};

use crate::families;
use crate::record::{Missing, Recording};
use crate::texts::tr_later;

pub(super) const SOME_STATUS: &str = "some status reports";
const NAMES: Range<usize> = 0x000..0x082;
const SERIAL: Range<usize> = 0x208..0x20C;
const FIRMWARE_NAME: Range<usize> = 0x1F9..0x1FF;
const CLOCK: Range<usize> = 0x171..0x174;
const DAY: i64 = 24 * 60 * 60 * 1000;
const PROOF: u64 = 65_000;
const PIECE: usize = 3;
const NOT_SET: &[u8] = b"N N ";
const PAUSE: u64 = 5_000;
const TOLERANCE: i64 = 2_500;

type Stream = Vec<(u64, Vec<u8>)>;
type Status<'a> = (u64, i64, &'a [u8]);

fn behind(ms: u64, report: &[u8]) -> i64 {
    let clock = report[CLOCK]
        .iter()
        .fold(0, |all, &part| all * 60 + i64::from(part));
    (clock * 1000 - ms as i64).rem_euclid(DAY)
}

fn unit(report: &[u8]) -> [&[u8]; 3] {
    [SERIAL, FIRMWARE_NAME, NAMES].map(|place| &report[place])
}

fn misplaced(report: &[u8]) -> bool {
    let own = |piece: &&[u8]| {
        !piece.contains(&0)
            && piece.iter().any(|&byte| byte != piece[0])
            && !NOT_SET.windows(PIECE).any(|value| value == *piece)
    };
    let names: BTreeSet<&[u8]> = report[NAMES].windows(PIECE).filter(own).collect();
    let serial = &report[SERIAL];
    let halves = serial.chunks(2).all(|half| half != [0; 2]);
    [
        &report[NAMES.end..FIRMWARE_NAME.start],
        &report[FIRMWARE_NAME.end..SERIAL.start],
        &report[SERIAL.end..],
    ]
    .iter()
    .any(|part| {
        part.windows(PIECE).any(|at| names.contains(at))
            || halves && part.windows(serial.len()).any(|at| at == serial)
    })
}

pub(super) fn aligned(recording: &Recording) -> Stream {
    let family = families::of(recording);
    let whole: Vec<Status> = recording
        .stream
        .iter()
        .filter(|(_, report)| family.is_status(report) && !misplaced(report))
        .map(|(ms, report)| (*ms, behind(*ms, report), &report[..]))
        .collect();
    let in_step = |first: &Status, other: &Status| {
        let apart = (other.1 - first.1).rem_euclid(DAY);
        apart.min(DAY - apart) <= TOLERANCE && unit(other.2) == unit(first.2)
    };
    let best = whole
        .iter()
        .max_by_key(|first| whole.iter().filter(|other| in_step(first, other)).count());
    let Some(best) = best else {
        return Vec::new();
    };
    let kept: Vec<_> = whole.iter().filter(|other| in_step(best, other)).collect();
    let runs = kept.chunk_by(|one, next| next.0.abs_diff(one.0) <= PAUSE);
    let run = runs.max_by_key(|run| run.len()).unwrap_or_default();
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        return Vec::new();
    };
    let time = first.0..=last.0;
    let arrived = recording.stream.iter();
    let arrived = arrived.filter(|(ms, _)| time.contains(ms)).count();
    if last.0 - first.0 < PROOF || run.len() * 4 < arrived * 3 {
        return Vec::new();
    }
    run.iter()
        .map(|(ms, _, report)| (*ms, report.to_vec()))
        .collect()
}

pub(super) fn without_stored_names(recording: &Recording) -> Recording {
    let mut own = recording.clone();
    if own.product != AQUAERO_4 {
        return own;
    }
    own.stream = aligned(recording);
    if own.stream.len() < recording.stream.len() {
        own.missing.push(Missing {
            what: if own.stream.is_empty() {
                "status"
            } else {
                SOME_STATUS
            }
            .into(),
            why: tr_later("it is not certain where the serial number is in them").into(),
        });
    }
    for (_, report) in &mut own.stream {
        let mut serial = report[SERIAL].to_vec();
        if serial == [0; 4] {
            serial[..2].copy_from_slice(&54_321u16.to_be_bytes());
            serial[3] = own.place;
        }
        aquaero4::blank_private(report);
        report[SERIAL].copy_from_slice(&serial);
    }
    own
}
