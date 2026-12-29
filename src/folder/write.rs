use std::collections::BTreeMap;
use std::ops::Range;

use coldplate_proto::checksum::report_checksum_is_valid;
use serde_json::{Value, json};

use super::{AQUAERO_4, About, Packed, Publish, VERSION, feature_name};
use crate::ask::Answers;
use crate::families;
use crate::mask::Mask;
use crate::record::{Kind, Recording};

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn bytes(hex: &str) -> Option<Vec<u8>> {
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok())
        .collect()
}

pub(super) fn spans(old: &[u8], new: &[u8]) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = Vec::new();
    for (at, _) in old.iter().zip(new).enumerate().filter(|(_, (a, b))| a != b) {
        match found.last_mut() {
            Some(span) if span.end == at => span.end += 1,
            _ => found.push(at..at + 1),
        }
    }
    found
}

pub(super) fn runs(old: &[u8], new: &[u8]) -> Value {
    spans(old, new)
        .into_iter()
        .map(|span| json!([span.start, hex(&new[span])]))
        .collect()
}

pub(super) fn status_lines(lines: &[(u64, u8, Vec<u8>)], status: u8) -> String {
    let mut last: BTreeMap<u8, &[u8]> = BTreeMap::new();
    let mut text = String::new();
    for (at, id, report) in lines {
        let what = match last.insert(*id, report) {
            Some(old) if old.len() == report.len() => runs(old, report),
            _ => Value::String(hex(report)),
        };
        let line = if *id == status {
            json!([at, what])
        } else {
            json!([at, what, id])
        };
        text.push_str(&format!("{line}\n"));
    }
    text
}

type Line = (u64, Option<u8>, Vec<u8>);

fn status_report(last: Option<&Vec<u8>>, what: &Value) -> Option<Vec<u8>> {
    if let Value::String(whole) = what {
        return bytes(whole);
    }
    let mut report = last?.clone();
    for run in what.as_array()? {
        let at = usize::try_from(run[0].as_u64()?).ok()?;
        let new = bytes(run[1].as_str()?)?;
        report.get_mut(at..at + new.len())?.copy_from_slice(&new);
    }
    Some(report)
}

pub(super) fn read_status(text: &str) -> Option<Vec<Line>> {
    let mut last: BTreeMap<Option<u8>, Vec<u8>> = BTreeMap::new();
    text.lines()
        .map(|line| {
            let line: Value = serde_json::from_str(line).ok()?;
            let id = match line.get(2) {
                Some(id) => Some(u8::try_from(id.as_u64()?).ok()?),
                None => None,
            };
            let report = status_report(last.get(&id), &line[1])?;
            last.insert(id, report.clone());
            Some((line[0].as_u64()?, id, report))
        })
        .collect()
}

fn period(lines: &[(u64, u8, Vec<u8>)], status: u8) -> u64 {
    let times: Vec<u64> = lines
        .iter()
        .filter(|(_, id, _)| *id == status)
        .map(|(at, _, _)| *at)
        .collect();
    let mut gaps: Vec<u64> = times.windows(2).map(|pair| pair[1] - pair[0]).collect();
    gaps.sort_unstable();
    let middle = gaps.len() / 2;
    match gaps.len() {
        0 => 1000,
        n if n % 2 == 1 => gaps[middle],
        _ => (gaps[middle - 1] + gaps[middle]).div_ceil(2),
    }
    .max(1)
}

fn save_kind(recording: &Recording, kind: Kind, len: usize) -> Kind {
    let listed = |kind: Kind| {
        recording
            .reports
            .get(&recording.interface)
            .is_some_and(|all| {
                all.iter()
                    .any(|&(k, id, n)| (k, id, usize::from(n)) == (kind, 2, len))
            })
    };
    match (listed(Kind::Output), listed(Kind::Feature)) {
        (true, false) => Kind::Output,
        (false, true) => Kind::Feature,
        _ => kind,
    }
}

pub(super) fn device_json(
    recording: &Recording,
    about: &About,
    packed: &Packed,
    options: &Publish,
) -> String {
    let family = families::of(recording);
    let (status_kind, status) = family.status.unwrap_or((Kind::Input, 1));
    let present = |id: Option<u8>| id.filter(|&id| packed.files.contains_key(&feature_name(id)));
    let (settings, names) = (
        present(family.settings),
        present(family.names.map(|n| n.report)),
    );
    let save = family
        .save
        .map(|(kind, data)| (save_kind(recording, kind, data.len()), data));
    let kind_text = |kind: Kind| {
        if kind == Kind::Output {
            "output"
        } else {
            "feature"
        }
    };
    let sealed = settings.or(names).is_some_and(|id| {
        recording
            .files
            .get(&feature_name(id))
            .is_some_and(|report| report_checksum_is_valid(report))
    });
    let reports: BTreeMap<String, Vec<Value>> = recording
        .reports
        .iter()
        .map(|(number, all)| {
            let all = all
                .iter()
                .map(|&(kind, id, len)| json!([kind as u8, id, len]));
            (number.to_string(), all.collect())
        })
        .collect();
    let changed: Vec<Value> = packed
        .changed
        .iter()
        .map(|&(kind, id, at, len, why)| {
            json!({"report": [kind as u8, id], "offset": at, "length": len, "why": why.text()})
        })
        .collect();
    let missing: Vec<Value> = packed
        .missing
        .iter()
        .map(|m| json!({"what": m.what, "why": m.why}))
        .collect();
    let statuses = packed
        .lines
        .iter()
        .filter(|(_, id, _)| *id == status)
        .count();
    let rows = [
        ("format", json!(2)),
        ("name", json!(recording.product_name)),
        ("model", json!(about.model)),
        ("product", json!(recording.product)),
        ("firmware", json!(about.firmware)),
        ("unit", json!(about.unit)),
        ("interface", json!(recording.interface)),
        ("reports", json!(reports)),
        (
            "byteorder",
            json!(if family.little { "little" } else { "big" }),
        ),
        ("firmware_offset", json!(family.firmware)),
        ("serial_offset", json!(family.serial)),
        ("serial_size", json!(family.serial_size)),
        (
            "status",
            json!({
                "kind": if status_kind == Kind::Feature { "feature" } else { "input" },
                "id": status,
                "period_ms": period(&packed.lines, status),
            }),
        ),
        ("settings", json!(settings)),
        ("names", json!(names)),
        (
            "save",
            json!(save.map(|(kind, data)| json!({"kind": kind_text(kind), "data": hex(data)}))),
        ),
        (
            "save_kind",
            json!(kind_text(save.map_or(Kind::Output, |(kind, _)| kind))),
        ),
        ("checksum", json!(if sealed { "crc16_usb" } else { "none" })),
        ("changed", Value::Array(changed)),
        ("missing", Value::Array(missing)),
        ("software", json!(recording.software)),
        ("recorded", json!(options.recorded)),
        ("statuses", json!(statuses)),
        (
            "made_with",
            json!(format!("collector {VERSION} {}", std::env::consts::OS)),
        ),
    ];
    let mut text = String::from("{\n");
    for (n, (key, value)) in rows.iter().enumerate() {
        let value = match value {
            Value::Array(items) if items.iter().any(Value::is_object) => {
                let items: Vec<_> = items.iter().map(|item| format!("    {item}")).collect();
                format!("[\n{}\n  ]", items.join(",\n"))
            }
            value => value.to_string(),
        };
        let comma = if n + 1 < rows.len() { "," } else { "" };
        text.push_str(&format!("  \"{key}\": {value}{comma}\n"));
    }
    text.push_str("}\n");
    text
}

pub(super) fn readme(recording: &Recording, about: &About, options: &Publish) -> String {
    let firmware = match about.firmware {
        0 => String::from("firmware unknown"),
        firmware => format!("firmware {firmware}"),
    };
    let seen = if options.example {
        "**Made up** by `--demo`, not a real device,"
    } else {
        "**Seen** on a real device"
    };
    let unexplained = if options.unexplained {
        "Bytes nobody can explain yet are published as read, because the owner agreed to that."
    } else {
        "Bytes nobody can explain yet are zero, or their whole report is left out. `changed` and `missing` in `device.json` list them."
    };
    let stored = if recording.product == AQUAERO_4 {
        "The names stored on the device are zero in every status report here. `changed` does not list them.\n"
    } else {
        ""
    };
    format!(
        "# {}, {firmware}\n\n\
         {seen} on {}, read with Coldplate's device collector {VERSION}.\n\
         The collector replaced the serial numbers and names it found in the reports.\n{stored}\
         A name shown on a page of the Windows software can remain.\n{unexplained}\n",
        recording.product_name, options.recorded,
    )
}

pub(super) fn setup(
    included: &[(&Recording, About)],
    answers: &Answers,
    mask: &Mask,
    options: &Publish,
) -> Value {
    let position = |place: u8| included.iter().position(|(r, _)| r.place == place);
    let devices: Vec<Value> = included
        .iter()
        .map(|(recording, about)| {
            let mut device = serde_json::Map::new();
            device.insert("folder".into(), json!(about.folder));
            if let Some(answer) = answers.devices.get(&recording.place) {
                if !answer.outputs.is_empty() {
                    let outputs: Vec<_> = answer.outputs.iter().map(|o| o.key()).collect();
                    device.insert("outputs".into(), json!(outputs));
                }
                let said: serde_json::Map<String, Value> = answer
                    .said()
                    .into_iter()
                    .map(|(key, text)| {
                        let mut text = mask.words(&text);
                        if about.new
                            && let Some(at) = answer.typed_at(key, recording.began)
                        {
                            text.push_str(&format!(" ({at})"));
                        }
                        (key.to_owned(), json!(text))
                    })
                    .collect();
                if !said.is_empty() {
                    device.insert("said".into(), Value::Object(said));
                }
            }
            Value::Object(device)
        })
        .collect();
    let mut found = json!({
        "format": 1,
        "recorded": options.recorded,
        "collector": VERSION,
        "system": std::env::consts::OS,
        "devices": devices,
    });
    let aquabus: Vec<Value> = answers
        .aquabus
        .iter()
        .filter_map(|(&(from, to), said)| {
            Some(json!({"from": position(from)?, "to": position(to)?, "said": said.key()}))
        })
        .collect();
    if !aquabus.is_empty() {
        found["aquabus"] = Value::Array(aquabus);
    }
    found
}
