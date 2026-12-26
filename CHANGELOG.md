# Changelog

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

[0.7.0]: https://github.com/sknowledge1/Coldplate_collector/releases/tag/v0.7.0
