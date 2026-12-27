use std::collections::BTreeMap;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

use crate::copy::{self, LOST, Source, Tap, arrived, heard};
use crate::folder::{feature_name, firmware};
use crate::record::{Fault, Kind, Recording};
use crate::{Device, Interface, demo, families, platform};

const FETCHING: Duration = Duration::from_secs(30);

pub(super) type OpenSource = Box<dyn FnOnce(bool) -> Source + Send>;

pub(super) trait Reader: Send {
    fn input(&mut self) -> Result<Option<Vec<u8>>, ()>;
    fn feature(&self, id: u8, len: usize) -> Result<Vec<u8>, Fault>;
}

pub(super) fn described(reports: &[(Kind, u8, u16)]) -> BTreeMap<String, usize> {
    let line = |&(kind, id, len): &(Kind, u8, u16)| {
        (format!("{}_{id:02x}", kind.text()), usize::from(len))
    };
    reports.iter().map(line).collect()
}

pub(super) struct Target {
    pub device: Device,
    pub source: OpenSource,
}

pub(super) type ReadPages = fn(
    recordings: &mut [Recording],
    stop: &AtomicBool,
    tell: &mut (dyn FnMut(String) + Send),
) -> Result<(), String>;

#[derive(Clone, Default)]
pub(super) struct Plan {
    pub demo: bool,
    pub copy: bool,
    pub seconds: Option<u64>,
    pub retry: Option<(String, u8)>,
}

impl Plan {
    fn length(&self) -> Duration {
        Duration::from_secs(if self.copy {
            self.seconds.unwrap_or(0).max(copy::SECONDS)
        } else {
            self.seconds.unwrap_or(10)
        })
    }
}

enum Update {
    Found(usize),
    Device(usize, Device),
    Seen(usize, Recording),
    Done(usize, Device, Option<Box<Recording>>),
}

pub(super) struct Run {
    start: Instant,
    plan: Plan,
    stop: Arc<AtomicBool>,
    updates: mpsc::Receiver<Update>,
    found: Option<usize>,
    devices: BTreeMap<usize, Device>,
    seen: BTreeMap<usize, Recording>,
    copies: BTreeMap<usize, Recording>,
}

pub(super) struct Finished {
    pub devices: Vec<Device>,
    pub copies: Vec<Recording>,
}

impl Drop for Run {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Run {
    pub fn start(plan: Plan) -> Self {
        let start = Instant::now();
        let (sender, updates) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = stop.clone();
        let wanted = plan.clone();
        std::thread::spawn(move || {
            let targets = if wanted.demo {
                examples()
            } else {
                platform::discover()
            };
            let targets: Vec<_> = targets
                .into_iter()
                .filter(|t| {
                    wanted
                        .retry
                        .as_ref()
                        .is_none_or(|(key, _)| *key == t.device.key)
                })
                .take(26)
                .collect();
            let _ = sender.send(Update::Found(targets.len()));
            for (index, target) in targets.into_iter().enumerate() {
                if cancelled.load(Ordering::Relaxed) {
                    break;
                }
                let mut device = target.device;
                device.result = "timeout";
                let _ = sender.send(Update::Device(index, device.clone()));
                let tx = sender.clone();
                let stop = cancelled.clone();
                let plan = wanted.clone();
                let place = plan
                    .retry
                    .as_ref()
                    .map_or(index as u8 + 1, |(_, place)| *place);
                std::thread::spawn(move || {
                    let seen = |recording: &Recording| {
                        let _ = tx.send(Update::Seen(index, recording.clone()));
                    };
                    let copied = read(&mut device, target.source, place, &plan, &stop, seen);
                    let _ = tx.send(Update::Done(index, device, copied.map(Box::new)));
                });
            }
        });
        Self {
            start,
            plan,
            stop,
            updates,
            found: None,
            devices: BTreeMap::new(),
            seen: BTreeMap::new(),
            copies: BTreeMap::new(),
        }
    }

    pub fn fraction(&self) -> f32 {
        let length = self.plan.length().as_secs_f32();
        (self.start.elapsed().as_secs_f32() / length).min(1.)
    }

    pub fn progress(&self) -> (f32, String) {
        let names = self
            .devices
            .values()
            .map(|d| {
                let done = if d.result == "timeout" { "…" } else { " ✓" };
                format!("{}{done}", d.model)
            })
            .collect::<Vec<_>>()
            .join("     ");
        (self.fraction(), names)
    }

    #[cfg(target_os = "linux")]
    pub fn found(&self) -> Option<usize> {
        self.found
    }

    pub fn seen(&self) -> Option<Vec<Recording>> {
        (self.found == Some(self.seen.len())).then(|| self.seen.values().cloned().collect())
    }

    pub fn poll(&mut self) -> Option<Finished> {
        let limit = self.plan.length()
            + if self.plan.copy {
                FETCHING * 3
            } else {
                FETCHING / 2
            };
        loop {
            match self.updates.try_recv() {
                Ok(Update::Found(count)) => self.found = Some(count),
                Ok(Update::Device(i, device)) => {
                    self.devices.insert(i, device);
                }
                Ok(Update::Seen(i, recording)) => {
                    self.seen.insert(i, recording);
                }
                Ok(Update::Done(i, device, copied)) => {
                    self.devices.insert(i, device);
                    if let Some(copied) = copied {
                        self.seen.entry(i).or_insert_with(|| (*copied).clone());
                        self.copies.insert(i, *copied);
                    }
                }
                Err(mpsc::TryRecvError::Empty) if self.start.elapsed() < limit => return None,
                Err(_) => {
                    self.stop.store(true, Ordering::Relaxed);
                    return Some(Finished {
                        devices: std::mem::take(&mut self.devices).into_values().collect(),
                        copies: std::mem::take(&mut self.copies).into_values().collect(),
                    });
                }
            }
        }
    }
}

fn read(
    device: &mut Device,
    source: impl FnOnce(bool) -> Source,
    place: u8,
    plan: &Plan,
    stop: &AtomicBool,
    seen: impl Fn(&Recording) + Send,
) -> Option<Recording> {
    let copy = plan.copy;
    let known = families::lookup(device.product_id, "", None).known();
    if !known && !copy {
        device.result = "inventory_only";
        return None;
    }
    if stop.load(Ordering::Relaxed) {
        return None;
    }
    let Source { recording, reader } = source(copy);
    let mut recording = Recording {
        key: device.key.clone(),
        place,
        ..recording
    };
    let opened = reader.is_some();
    if let Some(reader) = reader {
        let mut tap = Tap::new(recording, reader, seen);
        if !copy {
            tap = tap.status_only();
        }
        while !stop.load(Ordering::Relaxed)
            && tap.elapsed() < plan.length()
            && (copy || plan.seconds.is_some() || !tap.heard())
        {
            if tap.input().is_err() {
                tap.lost();
                break;
            }
        }
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        recording = tap.finish(if copy {
            plan.length() + FETCHING
        } else {
            Duration::ZERO
        });
    } else {
        seen(&recording);
    }
    device.firmware = firmware(&recording);
    device.result = result(&recording, known, opened, copy);
    device.status_reports = plan.seconds.map(|seconds| arrived(&recording, seconds));
    copy.then_some(recording)
}

fn result(recording: &Recording, known: bool, opened: bool, copy: bool) -> &'static str {
    let settings = families::of(recording).settings.filter(|_| copy);
    let read = settings.map(|id| recording.files.contains_key(&feature_name(id)));
    if !known {
        "inventory_only"
    } else if recording.missing.iter().any(|m| m.what.starts_with(LOST)) {
        "disconnected"
    } else if !heard(recording) {
        if opened { "no_status" } else { "access_denied" }
    } else {
        match read {
            Some(true) => "readings_and_settings",
            Some(false) => "settings_unavailable",
            None => "readings",
        }
    }
}

fn examples() -> Vec<Target> {
    let target = |recording: Recording| {
        let mut device = Device::new(recording.product);
        device.key.clone_from(&recording.key);
        device.interfaces.push(Interface {
            number: Some(recording.interface),
            kind: "vendor",
            endpoints: vec!["interrupt_in"],
            descriptor: described(&recording.reports[&recording.interface]),
        });
        Target {
            device,
            source: Box::new(move |_| Source {
                recording,
                reader: None,
            }),
        }
    };
    demo::recordings().into_iter().map(target).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Reports {
        input: Option<Vec<u8>>,
        copy: bool,
        given: u16,
    }

    impl Reader for Reports {
        fn input(&mut self) -> Result<Option<Vec<u8>>, ()> {
            std::thread::sleep(Duration::from_millis(20));
            self.given += 1;
            if self.copy && self.given > 3 {
                return Err(());
            }
            let report = self.input.clone().ok_or(())?;
            Ok(Some(report).filter(|report| !report.is_empty()))
        }

        fn feature(&self, id: u8, len: usize) -> Result<Vec<u8>, Fault> {
            assert!(self.copy, "a report without a copy asked for {id}");
            Ok([vec![id], vec![0; len - 1]].concat())
        }
    }

    fn reading(
        product: u16,
        input: Option<Option<Vec<u8>>>,
        copy: bool,
        stop: &AtomicBool,
    ) -> (Device, Option<Recording>) {
        let mut device = Device::new(product);
        let source = move |whole| {
            assert_eq!(whole, copy);
            let listed = vec![(Kind::Input, 1, 327), (Kind::Feature, 3, 1631)];
            Source {
                recording: Recording {
                    product,
                    interface: 1,
                    reports: BTreeMap::from([(1, listed)]),
                    ..Recording::default()
                },
                reader: input.map(|input| {
                    let given = 0;
                    Box::new(Reports { input, copy, given }) as Box<dyn Reader>
                }),
            }
        };
        let plan = Plan {
            copy,
            ..Plan::default()
        };
        let copied = read(&mut device, source, 1, &plan, stop, |_| {});
        (device, copied)
    }

    #[test]
    fn a_report_says_what_became_of_each_device() {
        let mut status = vec![0; 327];
        status[0] = 1;
        status[13..15].copy_from_slice(&1100_u16.to_be_bytes());
        for (product, input, result, firmware) in [
            (0xf011, Some(Some(status)), "readings", Some(1100)),
            (0xf011, Some(None), "disconnected", None),
            (0xf011, Some(Some(vec![])), "no_status", None),
            (0xf011, None, "access_denied", None),
            (0xffff, None, "inventory_only", None),
        ] {
            let (device, copied) = reading(product, input, false, &AtomicBool::new(false));
            assert_eq!((device.result, device.firmware), (result, firmware));
            assert!(copied.is_none());
        }
    }

    struct StatusOnly(Option<(Kind, u8)>);

    impl Reader for StatusOnly {
        fn input(&mut self) -> Result<Option<Vec<u8>>, ()> {
            Ok(match self.0 {
                Some((Kind::Feature, _)) => None,
                Some((_, id)) => Some(vec![id; 64]),
                None => Some(vec![1; 64]),
            })
        }

        fn feature(&self, id: u8, len: usize) -> Result<Vec<u8>, Fault> {
            assert_eq!(self.0, Some((Kind::Feature, id)), "not the status");
            Ok(vec![id; len])
        }
    }

    #[test]
    fn a_report_asks_every_model_for_its_status_and_nothing_else() {
        for family in families::FAMILIES {
            let listed = (0..=12).map(|id| (Kind::Feature, id, 64)).collect();
            let source = |_| Source {
                recording: Recording {
                    product: family.product,
                    product_name: family.key.into(),
                    interface: 1,
                    reports: BTreeMap::from([(1, listed)]),
                    ..Recording::default()
                },
                reader: Some(Box::new(StatusOnly(family.status))),
            };
            let mut device = Device::new(family.product);
            let stop = AtomicBool::new(false);
            read(&mut device, source, 1, &Plan::default(), &stop, |_| {});
            assert_eq!(device.result, "readings", "{}", family.key);
        }
    }

    #[test]
    fn a_model_whose_status_is_not_known_yet_counts_as_read() {
        let status = Some(Some(b"Radiator and more".to_vec()));
        let (device, _) = reading(0xf0b0, status, false, &AtomicBool::new(false));
        assert_eq!((device.model, device.result), ("aquaero 4", "readings"));
        assert_eq!((device.firmware, device.status_reports), (None, None));
    }

    #[test]
    fn a_report_listens_as_long_as_asked_and_counts_the_status_reports() {
        let mut octo = Recording {
            product: 0xf011,
            stream: (0..5).map(|n| (n * 400, vec![1; 327])).collect(),
            ..Recording::default()
        };
        octo.stream[1].1[0] = 2;
        let source = |_| Source {
            recording: octo,
            reader: None,
        };
        let plan = Plan {
            seconds: Some(1),
            ..Plan::default()
        };
        let mut device = Device::new(0xf011);
        read(
            &mut device,
            source,
            1,
            &plan,
            &AtomicBool::new(false),
            |_| {},
        );
        assert_eq!(device.status_reports, Some(2));
        for (copy, seconds, length) in [
            (false, None, 10),
            (false, Some(1), 1),
            (false, Some(600), 600),
            (true, None, 120),
            (true, Some(1), 120),
            (true, Some(600), 600),
        ] {
            let plan = Plan {
                copy,
                seconds,
                ..Plan::default()
            };
            assert_eq!(plan.length(), Duration::from_secs(length));
        }
    }

    #[test]
    fn a_copy_keeps_the_readings_of_an_unknown_model() {
        let input = Some(Some(vec![1; 327]));
        let (device, copied) = reading(0xffff, input, true, &AtomicBool::new(false));
        assert_eq!(device.result, "inventory_only");
        assert_eq!(copied.unwrap().stream.len(), 3);
    }

    #[test]
    fn a_stopped_reading_opens_no_device() {
        for copy in [false, true] {
            let mut device = Device::new(0xf011);
            let source = |_| panic!("the device was opened");
            let stop = AtomicBool::new(true);
            let plan = Plan {
                copy,
                ..Plan::default()
            };
            assert!(read(&mut device, source, 1, &plan, &stop, |_| {}).is_none());
        }
    }

    #[test]
    fn settings_are_named_only_when_the_copy_holds_them() {
        let mut octo = Recording {
            product: 0xf011,
            stream: vec![(0, vec![1; 327])],
            ..Recording::default()
        };
        let mut flow = octo.clone();
        flow.product = 0xf003;
        flow.stream[0].1[0] = 2;
        assert_eq!(result(&flow, true, true, true), "readings");
        assert_eq!(result(&octo, true, true, true), "settings_unavailable");
        octo.files.insert("feature-03.bin".into(), vec![3]);
        assert_eq!(result(&octo, true, true, true), "readings_and_settings");
        assert_eq!(result(&octo, true, true, false), "readings");
    }
}
