use std::{collections::BTreeMap, fs, path::Path, time::Duration};

use coldplate_device::{
    hidraw::{self, Hidraw},
    usbfs,
};
use coldplate_proto::devices::USB_VENDOR_ID;
use coldplate_proto::hid_descriptor::{ReportKind, applications, report_len};

use crate::{
    Device, Interface,
    collect::{ReadPages, Reader, Target},
    record::Fault,
};

#[path = "usb.rs"]
mod usb;

pub(super) const PAGES: Option<ReadPages> = None;
const USB: &str = "/sys/bus/usb/devices";

impl Interface {
    pub fn describe(number: Option<u8>, descriptor: &[u8]) -> Self {
        let (apps, incomplete) = applications(descriptor);
        let kind = if incomplete.is_some() || apps.is_empty() {
            "unknown"
        } else if apps.iter().all(|&(page, _)| page >= 0xff00) {
            "vendor"
        } else {
            "excluded"
        };
        let mut info = Self {
            number,
            kind,
            ..Default::default()
        };
        for (name, kind) in [
            ("input", ReportKind::Input),
            ("feature", ReportKind::Feature),
            ("output", ReportKind::Output),
        ] {
            for id in 1..=255 {
                if let Some(len @ 1..=65535) = report_len(descriptor, kind, id) {
                    if info.descriptor.len() >= 32 {
                        info.kind = "unknown";
                        return info;
                    }
                    info.descriptor.insert(format!("{name}_{id:02x}"), len);
                }
            }
        }
        info
    }
}

pub(super) fn discover() -> Vec<Target> {
    let nodes = hidraw::nodes(USB_VENDOR_ID).unwrap_or_default();
    let mut found = BTreeMap::new();
    for device in usbfs::usb_devices(USB_VENDOR_ID).unwrap_or_default() {
        found.insert(device.port, device.product_id);
    }
    for node in &nodes {
        if !node.usb_device().is_empty() {
            found.insert(node.usb_device().into(), node.product_id);
        }
    }
    found
        .into_iter()
        .map(|(port, pid)| {
            let mut device = Device::new(pid);
            device.key = format!("{port}-{pid}");
            let base = Path::new(USB).join(&port);
            let mut interfaces: Vec<_> = fs::read_dir(&base)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .starts_with(&format!("{port}:"))
                })
                .take(16)
                .collect();
            interfaces.sort_by_key(|e| e.file_name());
            for entry in interfaces {
                let path = entry.path();
                let number = fs::read_to_string(path.join("bInterfaceNumber"))
                    .ok()
                    .and_then(|n| u8::from_str_radix(n.trim(), 16).ok());
                let mut interface = Interface {
                    number,
                    kind: "usb",
                    ..Default::default()
                };
                if let Some(node) = nodes.iter().find(|n| {
                    n.product_id == pid && n.usb_interface == entry.file_name().to_string_lossy()
                }) {
                    if let Ok(bytes) = hidraw::report_descriptor(node) {
                        interface = Interface::describe(number, &bytes);
                    } else {
                        interface.kind = "denied";
                    }
                }
                for endpoint in fs::read_dir(path)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|e| e.file_name().to_string_lossy().starts_with("ep_"))
                    .take(16)
                {
                    let read =
                        |file| fs::read_to_string(endpoint.path().join(file)).unwrap_or_default();
                    match (read("type").trim(), read("direction").trim()) {
                        ("Interrupt", "in") => interface.endpoints.push("interrupt_in"),
                        ("Interrupt", "out") => interface.endpoints.push("interrupt_out"),
                        ("Bulk", "in") => interface.endpoints.push("bulk_in"),
                        ("Bulk", "out") => interface.endpoints.push("bulk_out"),
                        _ => {}
                    }
                }
                interface.endpoints.sort();
                device.interfaces.push(interface);
            }
            let own: Vec<_> = nodes
                .iter()
                .filter(|n| n.product_id == pid && n.usb_device() == port)
                .cloned()
                .collect();
            Target {
                device,
                source: Box::new(move |copy| usb::source(&port, pid, &own, copy)),
            }
        })
        .collect()
}

struct Linux {
    raw: Hidraw,
}

impl Reader for Linux {
    fn input(&mut self) -> Result<Option<Vec<u8>>, ()> {
        self.raw
            .read_input_report(Duration::from_millis(150))
            .map_err(|_| ())
    }
    fn feature(&self, id: u8, len: usize) -> Result<Vec<u8>, Fault> {
        self.raw
            .get_feature_report(id, len)
            .map_err(|error| usb::fault(&error))
    }
}
