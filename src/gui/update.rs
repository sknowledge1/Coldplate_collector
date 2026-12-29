use std::thread;

use semver::Version;
use slint::ComponentHandle;

use super::Collector;
use crate::texts::tr;
use crate::update::{self, Failure, Updates};

pub(super) fn wire(ui: &Collector, updates: Updates) {
    let weak = ui.as_weak();
    thread::spawn(move || {
        if let Some(version) = update::check() {
            let _ = weak.upgrade_in_event_loop(move |ui| offer(&ui, updates, version));
        }
    });
}

fn offer(ui: &Collector, updates: Updates, version: Version) {
    ui.set_update_version(version.to_string().into());
    let weak = ui.as_weak();
    ui.on_update(move || {
        let Some(ui) = weak.upgrade() else { return };
        if !ui.get_can_update() {
            return;
        }
        ui.set_updating(true);
        ui.set_update_error("".into());
        let weak = ui.as_weak();
        let version = version.clone();
        let updates = updates.clone();
        thread::spawn(move || {
            let result = updates.install(&version);
            let _ = weak.upgrade_in_event_loop(move |ui| finish(&ui, result));
        });
    });
}

fn finish(ui: &Collector, result: Result<(), Failure>) {
    let message = match result {
        Ok(()) => {
            let _ = ui.hide();
            return;
        }
        Err(Failure::Network) => {
            tr("Couldn’t download the update. Check your connection and try again.")
        }
        Err(Failure::Invalid) => {
            tr("Couldn’t verify the update. Keep using this version and try again later.")
        }
        Err(Failure::Save) => {
            tr("Couldn’t save the update. Check the free space on this computer and try again.")
        }
        Err(Failure::Start) => tr("Couldn’t open the update. You can keep using this version."),
    };
    ui.set_update_error(message.into());
    ui.set_updating(false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::{TestsState, send::tests::offscreen};

    #[test]
    fn the_button_waits_for_an_idle_start_page_and_returns_after_a_failure() {
        offscreen();
        let ui = Collector::new().unwrap();
        assert!(!ui.get_can_update());
        ui.set_busy(true);
        ui.set_update_version("1.0.0".into());
        assert!(!ui.get_can_update());
        ui.set_busy(false);
        ui.set_asking(true);
        assert!(!ui.get_can_update());
        ui.set_asking(false);
        ui.set_step(1);
        assert!(!ui.get_can_update());
        ui.set_step(0);
        let tests = ui.global::<TestsState>();
        tests.set_settling(true);
        assert!(!ui.get_can_update());
        tests.set_settling(false);
        assert!(ui.get_can_update());
        ui.set_updating(true);
        assert!(!ui.get_can_update());
        finish(&ui, Err(Failure::Invalid));
        assert!(ui.get_can_update());
        assert!(!ui.get_update_error().is_empty());
    }
}
