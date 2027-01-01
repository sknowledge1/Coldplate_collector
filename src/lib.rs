#![deny(unsafe_code)]

use std::collections::BTreeMap;
#[cfg(target_os = "linux")]
use std::io::IsTerminal;
use std::io::{self, Write};
use std::path::PathBuf;

use coldplate_proto::devices;
use serde::Serialize;

#[cfg(target_os = "linux")]
#[path = "Linux/access.rs"]
mod access;
#[cfg(windows)]
#[path = "Windows/access.rs"]
mod access;
mod ask;
mod backup;
#[cfg(target_os = "linux")]
#[expect(
    unsafe_code,
    reason = "claiming a USB device and guarding it need calls the standard library lacks"
)]
#[path = "Linux/claim.rs"]
mod claim;
mod collect;
#[cfg(target_os = "linux")]
#[path = "Linux/comfort.rs"]
mod comfort;
mod copy;
mod demo;
mod families;
mod folder;
mod gui;
mod mask;
#[cfg(any(windows, test))]
#[path = "Windows/outline.rs"]
mod outline;
#[cfg(target_os = "linux")]
#[path = "Linux/linux.rs"]
mod platform;
#[cfg(windows)]
#[path = "Windows/windows.rs"]
mod platform;
#[cfg_attr(
    not(any(windows, test)),
    expect(dead_code, reason = "Linux only reads the configuration with it")
)]
#[path = "Windows/rebuild.rs"]
mod rebuild;
#[cfg_attr(
    windows,
    expect(dead_code, reason = "only Linux tests devices by writing")
)]
mod record;
mod send;
#[cfg(target_os = "linux")]
#[expect(
    unsafe_code,
    reason = "the standard library neither handles signals nor empties the terminal's input"
)]
#[path = "Linux/signals.rs"]
mod signals;
#[cfg(target_os = "linux")]
mod terminal;
#[cfg(target_os = "linux")]
#[path = "Linux/testing.rs"]
mod testing;
mod texts;
#[cfg(target_os = "linux")]
mod trial;
mod update;
pub use gui::window;
pub use texts::set_language;

const ISSUE: &str = "https://github.com/sknowledge1/Coldplate/issues/68";

#[derive(clap::Args, Default)]
pub struct Options {
    #[arg(long, help = "Use made-up devices without opening hardware")]
    pub demo: bool,
    #[arg(
        long,
        help = "Listen together for this many seconds (1 to 600) and count the status reports. A copy listens for 120 or more",
        value_parser = clap::value_parser!(u64).range(1..=600)
    )]
    seconds: Option<u64>,
    #[arg(
        long,
        help = "Include only the structure of an existing device backup",
        conflicts_with = "demo"
    )]
    backup: Option<PathBuf>,
    #[arg(
        long,
        value_name = "PAGE",
        help = "Name the page of the Windows software you ask for"
    )]
    wanted: Option<String>,
}

#[derive(Default, Clone, Serialize)]
struct Interface {
    number: Option<u8>,
    kind: &'static str,
    endpoints: Vec<&'static str>,
    descriptor: BTreeMap<String, usize>,
}

#[derive(Clone, Default, Serialize)]
struct Device {
    #[serde(skip)]
    key: String,
    id: char,
    product_id: u16,
    model: &'static str,
    interfaces: Vec<Interface>,
    result: &'static str,
    firmware: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status_reports: Option<usize>,
}

impl Device {
    fn new(product_id: u16) -> Self {
        Self {
            product_id,
            model: devices::lookup(product_id).map_or("Unknown model", |d| d.name),
            result: "inventory_only",
            ..Self::default()
        }
    }
}

#[derive(Serialize)]
struct Report {
    schema: u8,
    collector: &'static str,
    example: bool,
    platform: &'static str,
    package: &'static str,
    vendor_id: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    wanted: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    seconds: Option<u64>,
    devices: Vec<Device>,
    #[serde(skip_serializing_if = "Option::is_none")]
    backup: Option<backup::Outline>,
}

impl Report {
    fn new(example: bool) -> Self {
        Self {
            schema: 2,
            collector: env!("CARGO_PKG_VERSION"),
            example,
            platform: std::env::consts::OS,
            package: if cfg!(windows) {
                "portable"
            } else if std::env::var_os("FLATPAK_ID").is_some() {
                "flatpak"
            } else if std::env::var_os("APPIMAGE").is_some() {
                "appimage"
            } else {
                "native"
            },
            vendor_id: devices::USB_VENDOR_ID,
            wanted: None,
            seconds: None,
            devices: vec![],
            backup: None,
        }
    }

    fn render(&mut self) -> String {
        let mut text = String::from("**Coldplate device report**");
        if self.example {
            text.push_str(", example only");
        }
        text.push_str(", ");
        text.push_str(self.platform);
        text.push_str("\n\n");
        if let Some(page) = &self.wanted {
            text.push_str(&format!("**Page wanted:** {page}\n\n"));
        }
        for (device, id) in self.devices.iter_mut().zip('A'..) {
            device.id = id;
            text.push_str(&format!("- {id}, {}", device.model));
            if let Some(version) = device.firmware {
                text.push_str(&format!(", firmware {version}"));
            }
            text.push_str(&format!(", {}", device.result.replace('_', " ")));
            if let (Some(count), Some(seconds)) = (device.status_reports, self.seconds) {
                text.push_str(&format!(", {count} status reports in {seconds} seconds"));
            }
            text.push('\n');
        }
        if self.backup.is_some() {
            text.push_str("- Backup structure included\n");
        }
        let data = serde_json::to_string_pretty(&self).expect("a report of plain values");
        text.push_str(&format!(
            "\n<details><summary>Technical details</summary>\n\n```json\n{data}\n```\n\n</details>\n"
        ));
        text
    }
}

#[derive(Serialize)]
struct Status {
    version: &'static str,
    unfinished: bool,
}

pub fn status() -> String {
    #[cfg(target_os = "linux")]
    let unfinished = claim::left_unfinished();
    #[cfg(not(target_os = "linux"))]
    let unfinished = false;
    let status = Status {
        version: env!("CARGO_PKG_VERSION"),
        unfinished,
    };
    serde_json::to_string(&status).unwrap_or_default()
}

pub fn restore_instead() {
    #[cfg(target_os = "linux")]
    if let Some(done) = claim::started_for_restore() {
        std::process::exit(i32::from(!done));
    }
}

pub fn print_report(options: Options) -> Result<(), Box<dyn std::error::Error>> {
    let backup = options.backup.as_deref().map(backup::read).transpose()?;
    #[cfg(target_os = "linux")]
    if io::stdin().is_terminal() && io::stdout().is_terminal() {
        let mut talk = terminal::Talk::new(io::stdin().lock(), io::stderr());
        return talk.run(options, backup, io::stdout());
    }
    let length = options
        .seconds
        .map_or_else(String::new, |seconds| format!(" for {seconds} seconds"));
    eprintln!("Reading your devices{length}. Nothing will be sent.");
    let mut run = collect::Run::start(collect::Plan {
        demo: options.demo,
        seconds: options.seconds,
        ..Default::default()
    });
    let devices = loop {
        if let Some(done) = run.poll() {
            break done.devices;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    print(options, backup, devices, &mut io::stdout().lock())
}

fn print(
    options: Options,
    backup: Option<backup::Outline>,
    devices: Vec<Device>,
    out: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    if devices.is_empty() && backup.is_none() {
        return Err(format!("No accessible USB devices. Check the connection and device permissions. You can also describe your device at {ISSUE}").into());
    }
    if devices.iter().any(|d| d.result == "access_denied") {
        eprintln!("Some details were unavailable. Check USB access.");
    }
    let mut report = Report {
        wanted: options.wanted,
        seconds: options.seconds,
        devices,
        backup,
        ..Report::new(options.demo)
    };
    out.write_all(report.render().as_bytes())?;
    if !report.example {
        eprintln!("Review this text before sharing it in a comment at {ISSUE}");
    }
    Ok(())
}

#[cfg(test)]
impl Options {
    fn new(demo: bool) -> Self {
        Self {
            demo,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_real_report_names_both_devices_and_nothing_private() {
        let mut run = collect::Run::start(collect::Plan {
            demo: true,
            ..Default::default()
        });
        let mut devices = loop {
            if let Some(done) = run.poll() {
                break done.devices;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        for device in &mut devices {
            device.key = String::from("/home/ben/dev/hidraw3");
        }
        let mut out = Vec::new();
        print(Options::default(), None, devices, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains(", QUADRO, firmware 1034, readings\n"),
            "{text}"
        );
        assert!(text.contains(", OCTO, firmware 1021, readings\n"), "{text}");
        assert!(text.contains("\"example\": false"));
        assert!(!text.contains("example only"));
        let mut private = ["/home", "hidraw", "Radiator", "Front fan"]
            .map(String::from)
            .to_vec();
        for recording in demo::recordings() {
            private.extend(recording.serial.split('-').map(String::from));
        }
        assert_eq!(private.len(), 8);
        for word in private {
            assert!(!text.contains(&word), "{word}: {text}");
        }
    }

    #[test]
    fn a_report_holds_the_structure_of_a_backup_but_not_its_contents() {
        let path = std::env::temp_dir().join(format!("coldplate-outline-{}", std::process::id()));
        let xml = "<DeviceBackup><DeviceType>octo</DeviceType><Software>1021</Software>\
            <DataVersion>7</DataVersion><Data><DeviceDataItem><Name>settings</Name>\
            <Data>UmFkaWF0b3I=</Data></DeviceDataItem></Data></DeviceBackup>";
        std::fs::write(&path, xml).unwrap();
        let outline = backup::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let mut out = Vec::new();
        print(Options::default(), Some(outline), Vec::new(), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("- Backup structure included\n"));
        assert!(text.contains("\"settings\": 8"), "{text}");
        assert!(!text.contains("UmFk") && !text.contains("Radiator"));
        assert!(print(Options::default(), None, Vec::new(), &mut Vec::new()).is_err());
    }
}
