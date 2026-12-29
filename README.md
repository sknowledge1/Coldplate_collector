<a name="coldplate-device-collector"></a>

# ![Coldplate Device Collector](docs/collector.png)

Make a virtual copy of your Aqua Computer devices in **about two minutes**.
Share it to help [Coldplate](https://github.com/sknowledge1/Coldplate)
developers test fan and pump controls without owning your hardware.

<p align="center">
  <a href="https://github.com/sknowledge1/Coldplate_collector/releases/download/v0.10.0/Coldplate-Collect-0.10.0-x86_64.AppImage"><img src="docs/download-linux.svg" alt="Download for Linux (AppImage, x86-64)"></a>
  <a href="https://github.com/sknowledge1/Coldplate_collector/releases/download/v0.10.0/coldplate-collect-0.10.0.exe"><img src="docs/download-windows.svg" alt="Download for Windows (EXE, x64)"></a>
  <br>
  <a href="https://github.com/sknowledge1/Coldplate_collector/releases/tag/v0.10.0">v0.10.0</a> ·
  <a href="docs/terminal.md#check-a-download">Verify download</a> ·
  <a href="https://github.com/sknowledge1/Coldplate_collector/releases">All releases</a>
</p>

[![latest release](https://img.shields.io/github/v/release/sknowledge1/Coldplate_collector)](https://github.com/sknowledge1/Coldplate_collector/releases/latest)
[![platform: Linux / Windows](https://img.shields.io/badge/platform-Linux%20%2F%20Windows-blue)](#quick-start)
[![languages: EN / DE](https://img.shields.io/badge/languages-EN%20%2F%20DE-blue)](docs/terminal.md)

[![demo: nothing sent](https://img.shields.io/badge/demo-nothing%20sent-008578)](docs/terminal.md)
[![installation: not required](https://img.shields.io/badge/installation-not%20required-success)](#quick-start)
[![device reading: ~2 min](https://img.shields.io/badge/device%20reading-~2%20min-7952b3)](#quick-start)

[![Coldplate: not required](https://img.shields.io/badge/Coldplate-not%20required-success)](#quick-start)
[![VM: not required](https://img.shields.io/badge/VM-not%20required-success)](#quick-start)
[![asset downloads](https://img.shields.io/github/downloads/sknowledge1/Coldplate_collector/total?label=asset%20downloads&color=blue)](https://github.com/sknowledge1/Coldplate_collector/releases)

[![Coldplate: ecosystem](https://img.shields.io/badge/Coldplate-ecosystem-7952b3)](https://github.com/sknowledge1/Coldplate)
[![licence: GPL-3.0-or-later](https://img.shields.io/badge/licence-GPL--3.0--or--later-blue)](LICENSE)

## Quick start

You can save a copy without installing Coldplate or signing in to GitHub.

1. **Open the collector.** On Linux, open the AppImage’s properties, allow it
   to run as a program and launch it outside Flatpak. On Windows, double-click
   the `.exe` file.
2. Choose **Create Copy** and say what’s connected to each output. Choose
   **Pump and fans** if they share one. **Not sure** counts as a pump.
3. For a **read-only copy** on Linux, choose **Continue Without Tests** if
   offered. Windows is always read-only.
4. **Review and save.** Untick any devices you want to leave out.
   Check your answers and choose **Save Only…** to keep the copy on your computer.

[Picture guide](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md#without-a-windows-vm) ·
[Privacy](#what-becomes-public) ·
[Get help](#help-and-problems)

## Updates

The AppImage and Windows program check GitHub when the window opens.
If a newer version is available, choose **Update**. The collector checks
the signature and opens the new version for you. Keep using the same
file or shortcut, even offline. Once the new window opens, the collector
removes older updates unless they’re running or needed for recovery.

You can ignore the notice and start your copy. A failed update leaves your
version usable. [Where updates are kept](docs/privacy.md#what-stays-on-your-computer)

## Tests

Optional Linux tests temporarily change settings, including fan and pump
speeds. You approve each device separately. Stopping a pump for ten seconds
requires separate permission. The collector saves your settings first and
restores them afterwards. [Read about tests](docs/tests.md) before you start.
<a name="if-a-test-stops-or-something-goes-wrong"></a>[If a test stops, follow the recovery guide](docs/tests.md#if-a-test-stops-or-something-goes-wrong).

## What becomes public

If you send a copy, it includes [device settings, readings and test
results](docs/privacy.md), plus **your answers exactly as typed**.
The collector replaces serial numbers, but names can remain on Windows pages.
**Keep the [full recording](docs/privacy.md#what-stays-on-your-computer) private.**
It contains real serial numbers.

## Sending

Choose **Sign In with GitHub**, review the files and choose **Send Now**.
This opens a public pull request under your username in
[virtual_devices](https://github.com/sknowledge1/virtual_devices).
Signing in gives the collector write access to all your public repositories.
You can also [upload in your browser](docs/privacy.md#sending) without granting access.

## Help and problems

- <a name="if-you-already-use-coldplate"></a>[Open the collector from Coldplate](docs/guide.md#if-you-already-use-coldplate)
- <a name="during-a-run"></a>[What happens during a run](docs/guide.md#during-a-run)
- <a name="pages-of-the-windows-software"></a>[Pages of the Windows software](docs/guide.md#pages-of-the-windows-software)
- <a name="if-a-device-is-missing"></a>[If a device is missing](docs/guide.md#if-a-device-is-missing)
- <a name="the-text-report"></a>[Create a text report](docs/guide.md#the-text-report)
- <a name="terminal"></a>[Terminal](docs/terminal.md)
- <a name="build-from-source"></a>[Build from source](CONTRIBUTING.md#build-from-source)
- [Changelog](CHANGELOG.md)
- [Report a problem](https://github.com/sknowledge1/Coldplate/issues) or [report a security issue privately](SECURITY.md)

<a name="independent"></a>This [independent community project](docs/guide.md#independent)
is not made or supported by Aqua Computer GmbH & Co. KG.
<a name="licence"></a>[GPL-3.0-or-later](LICENSE)
