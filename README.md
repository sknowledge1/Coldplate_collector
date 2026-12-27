<a name="coldplate-device-collector"></a>

# ![Coldplate Device Collector](docs/collector.png)

Make a virtual copy of your Aqua Computer devices in about two minutes.
It helps [Coldplate](https://github.com/sknowledge1/Coldplate) developers
test fan and pump controls without owning your hardware.

**[Download for Linux or Windows](https://github.com/sknowledge1/Coldplate_collector/releases/latest)**
and [check the download](docs/terminal.md#check-a-download).
You can save a copy without installing Coldplate or signing in to GitHub.

## Quick start

1. **Open the collector.** On Linux x86-64, allow the AppImage to run in
   its file properties, then open it outside Flatpak. On Windows, double-click
   the `.exe`.
2. Choose **Create Copy** and say what's connected to each output.
   Choose **Pump and fans** if they share one. **Not sure** counts as a pump.
3. For a read-only copy on Linux, choose **Continue Without Tests** if
   offered. Windows is always read-only.
4. Untick any devices you want to leave out. Review your answers and
   choose **Save Only…** to keep the copy on your computer.

[See the steps with pictures](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md#without-a-windows-vm).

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
