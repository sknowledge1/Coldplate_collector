# Changelog

## [0.10.2] - 2027-01-01

### Changed

- Update `zbus` and `zvariant` to versions without known security problems ([#31](https://github.com/sknowledge1/Coldplate_collector/pull/31))

### Fixed

- List an empty or cut-off HID report descriptor as missing on Linux instead of saving it ([#30](https://github.com/sknowledge1/Coldplate_collector/pull/30))

## [0.10.1] - 2026-12-29

### Fixed

- Record why a test run ended early in the private recording and shared copy ([#28](https://github.com/sknowledge1/Coldplate_collector/pull/28))

## [0.10.0] - 2026-12-29

### Added

- Offer signed updates from the start page on Linux and Windows ([#26](https://github.com/sknowledge1/Coldplate_collector/pull/26))
- Open the latest verified update from the original shortcut, even offline ([#26](https://github.com/sknowledge1/Coldplate_collector/pull/26))
- Remove older updates when safe after the new window opens ([#26](https://github.com/sknowledge1/Coldplate_collector/pull/26))

## [0.9.0] - 2026-12-29

### Changed

- List what the unexplained bytes would add to a copy and what the risk is ([#22](https://github.com/sknowledge1/Coldplate_collector/pull/22))
- Offer the box for unexplained bytes only where they add something to a copy ([#22](https://github.com/sknowledge1/Coldplate_collector/pull/22))
- Keep the uptime of VISION and LEAKSHIELD in a copy ([#22](https://github.com/sknowledge1/Coldplate_collector/pull/22))
- Add to an answer about a display when it was typed ([#23](https://github.com/sknowledge1/Coldplate_collector/pull/23))
- Ask for the values of the Windows software on Windows for VISION and AMPINEL ([#23](https://github.com/sknowledge1/Coldplate_collector/pull/23))
- Leave the reports of aquaduct and tubemeter out of every copy ([#24](https://github.com/sknowledge1/Coldplate_collector/pull/24))
- Show the text about GitHub's copy only to accounts that need one ([#15](https://github.com/sknowledge1/Coldplate_collector/pull/15))

### Added

- Copy the settings and readings of an aquaero 4 without its serial and names ([#24](https://github.com/sknowledge1/Coldplate_collector/pull/24))

### Fixed

- Count every file while uploading ([#15](https://github.com/sknowledge1/Coldplate_collector/pull/15))

## [0.8.0] - 2026-12-27

### Changed

- Shorten the text report to model, firmware, USB details and result ([#6](https://github.com/sknowledge1/Coldplate_collector/pull/6))
- Count the status reports with `--seconds` instead of showing readings ([#6](https://github.com/sknowledge1/Coldplate_collector/pull/6))
- Name each recording by model, firmware, date and four digits ([#7](https://github.com/sknowledge1/Coldplate_collector/pull/7))
- Open GitHub's upload pages in the browser without searching for your fork ([#7](https://github.com/sknowledge1/Coldplate_collector/pull/7))
- Name the upload page in the terminal instead of guiding a browser upload ([#7](https://github.com/sknowledge1/Coldplate_collector/pull/7))
- Ask the last question before sending as `[y/N]` in the terminal ([#7](https://github.com/sknowledge1/Coldplate_collector/pull/7))
- Leave out models the collector does not know from a copy ([#5](https://github.com/sknowledge1/Coldplate_collector/pull/5))
- Leave `counters` and `packets` out of each recording's `device.json` ([#8](https://github.com/sknowledge1/Coldplate_collector/pull/8))
- Delete the saved settings once the device confirms every one is back ([#9](https://github.com/sknowledge1/Coldplate_collector/pull/9))
- Find devices on Linux by their USB port alone ([#10](https://github.com/sknowledge1/Coldplate_collector/pull/10))

### Added

- Say on the last page when you can delete the full recording ([#8](https://github.com/sknowledge1/Coldplate_collector/pull/8))
- Look on GitHub for files of the same name before a browser upload ([#7](https://github.com/sknowledge1/Coldplate_collector/pull/7))

### Removed

- Remove readings, settings and two minutes of listening from the text report ([#6](https://github.com/sknowledge1/Coldplate_collector/pull/6))
- Remove "Mark an Event Now" and all questions from the text report ([#6](https://github.com/sknowledge1/Coldplate_collector/pull/6))
- Remove the window's button for adding a backup's outline; `--backup` stays ([#6](https://github.com/sknowledge1/Coldplate_collector/pull/6))
- Remove the count of matching fan speeds from the question about aquabus ([#6](https://github.com/sknowledge1/Coldplate_collector/pull/6))
- Remove the self-check that rebuilt the files of a finished copy ([#8](https://github.com/sknowledge1/Coldplate_collector/pull/8))
- Remove the log file `restore.log` ([#12](https://github.com/sknowledge1/Coldplate_collector/pull/12))

### Fixed

- Count the status reports of an aquaero 4 instead of saying none arrived ([#6](https://github.com/sknowledge1/Coldplate_collector/pull/6))
- Save the names again after a crash if the device refused them ([#9](https://github.com/sknowledge1/Coldplate_collector/pull/9))

## [0.7.0] - 2026-12-27

_The collector now has its own downloads after shipping with Coldplate through version 0.6.3._

### Changed

- **Breaking:** Include the version in both download filenames ([#1](https://github.com/sknowledge1/Coldplate_collector/pull/1))

### Added

- Sign the checksums of both downloads with Coldplate's release key ([#1](https://github.com/sknowledge1/Coldplate_collector/pull/1))
- Accept command-line options for the language, design and requested page ([#1](https://github.com/sknowledge1/Coldplate_collector/pull/1))
- Report whether settings need restoring after tests with `--status` ([#1](https://github.com/sknowledge1/Coldplate_collector/pull/1))

### Fixed

- Keep the AppImage's library setting from programs it opens, see the [security notice](https://github.com/sknowledge1/Coldplate/security/advisories/GHSA-95pp-jh54-2c5f) ([#1](https://github.com/sknowledge1/Coldplate_collector/pull/1))
- Remove serial numbers and stored names from aquaero 4 copies ([#1](https://github.com/sknowledge1/Coldplate_collector/pull/1))
- Open the window on systems that lack only `libxkbcommon-x11` ([#1](https://github.com/sknowledge1/Coldplate_collector/pull/1))
- Recognise the D5 NEXT's flow correction instead of calling it unknown ([#1](https://github.com/sknowledge1/Coldplate_collector/pull/1))

[0.10.2]: https://github.com/sknowledge1/Coldplate_collector/releases/tag/v0.10.2
[0.10.1]: https://github.com/sknowledge1/Coldplate_collector/releases/tag/v0.10.1
[0.10.0]: https://github.com/sknowledge1/Coldplate_collector/releases/tag/v0.10.0
[0.9.0]: https://github.com/sknowledge1/Coldplate_collector/releases/tag/v0.9.0
[0.8.0]: https://github.com/sknowledge1/Coldplate_collector/releases/tag/v0.8.0
[0.7.0]: https://github.com/sknowledge1/Coldplate_collector/releases/tag/v0.7.0
