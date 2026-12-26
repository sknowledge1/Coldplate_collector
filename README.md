# Coldplate Device Collector

Make a virtual copy of your Aqua Computer devices on Linux or Windows.
It lets [Coldplate](https://github.com/sknowledge1/Coldplate) developers test
fan and pump controls without owning your hardware.

> [!IMPORTANT]
> **[Independent](#independent) and community-made:** not made or
> supported by Aqua Computer GmbH & Co. KG.

**[Download for Linux or Windows](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md#without-a-windows-vm)** · [Quick start](#quick-start) · [What becomes public](#what-becomes-public) · [Terminal](docs/terminal.md) · [Changelog](CHANGELOG.md)

![Coldplate logo beside the words Device Collector](docs/collector.png)

## Quick start

You can make a copy in about two minutes. You don't need to install Coldplate
or sign in to GitHub to save it locally.

1. **Open the collector.** Choose the [download for your system](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md#without-a-windows-vm).

   | System | File | How to open it |
   |---|---|---|
   | Linux (x86-64) | `Coldplate-Collect.AppImage` | Allow the file to run as a program in its properties, then open it outside Flatpak |
   | Windows | `coldplate-collect.exe` | Double-click the file. No administrator rights needed |

2. **Choose Create Copy.** Tell the collector what's connected to each output.
   Choose **Pump and fans** if they share an output. The collector treats
   **Not sure** as a pump. Questions about displays, lights, sensors and cables
   are optional.
3. **Choose Continue Without Tests** for a read-only copy. On Linux you can
   also approve [tests](#tests) for each device. These temporarily change
   settings and take 1–30 minutes per device. Windows only reads devices.
4. **Review and save.** Untick devices you want to leave out. Check
   [what becomes public](#what-becomes-public), including your typed answers.
   Choose **Save Only…** to keep the copy on your computer.

To share your copy, choose **Sign In with GitHub**, review the files and
choose **Send Now**. This opens a [public pull request](#sending) in
[virtual_devices](https://github.com/sknowledge1/virtual_devices).
**Keep the full recording private.**

See the [steps with pictures](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md#without-a-windows-vm).
To record what individual controls change in a Windows VM, use the
[Linux recorder](https://github.com/sknowledge1/virtual_devices/blob/main/docs/recording.md).

### If you already use Coldplate

In Coldplate 0.8 or newer, choose **Help → Create Device Report**. For optional tests
with Flatpak, use the standalone AppImage. Older versions only make a
[text report](#the-text-report).

### During a run

If a recording matches your model and firmware, the collector asks whether
it's from your device. If so, the copy only adds missing data.
If that folder already has test results, yours stay on your computer.

The collector saves your copy when tests finish. If you close the window
before sending it, the collector offers the copy again next time.

If Linux blocks USB access, the collector can install
[Coldplate’s udev rule](https://github.com/sknowledge1/Coldplate#install). Your system asks for the
administrator password once. A Flatpak cannot install the rule.

Windows hides two USB descriptions. The copy holds rebuilt ones and says so.

## Tests

Tests change settings of your devices and put them back. Fans and pumps run
at different powers. This shows how fast they react and what a device does
when the computer goes silent.

- OCTO, QUADRO, D5 NEXT, high flow NEXT, aquaero 5 and 6, LEAKSHIELD,
  aquastream XT, farbwerk 360 and VISION have tests. All others are only read.
- Firmware updates, factory resets and alarms are never part of a test.
- Pumps keep at least 20 %. So does an output answered **Pump and fans** or
  left at **Not sure**. Stopping a pump for ten seconds is a separate
  question, and you watch it at the computer. It is asked only for a pump
  alone on its output. On others, the speed shown may be that of a fan.
- Your settings are saved on disk before the first change. At the end, the
  collector compares every byte.
- First, one fan has to return to 100 % by itself. If it does not, nothing
  on that device runs below 60 %. The same holds for a QUADRO unless you say
  that its alarms are off, because Coldplate cannot read them.
- You can test a device again. Only a complete new run replaces the results
  of a complete one.
- Coldplate and other programs cannot see a device during its test. Leave
  the computer on and idle. It stays awake.

### If a test stops or something goes wrong

| If | Then |
|---|---|
| The flow stops at a lower pump power | The pumps of that device run at 100 %. Once the water flows again, the test starts over and they keep at least the lowest power that had flow |
| Water, processor or graphics card gets too warm, the flow halves for another reason or does not come back, a pump loses its speed signal or an alarm goes off | The tests stop. Pumps run at 100 % first, then your settings return |
| You stop the tests or close the window | Your settings return first |
| The collector crashes | A second process puts your settings back |
| The computer hangs or restarts | Your settings return at your next login. Until then, an OCTO or QUADRO raises slowed outputs to 100 % by itself. A D5 NEXT does so when its water gets warmer. No other device ran below 60 % |
| A pump does not start again | The collector tells you at once to switch the computer off. Your settings return after the next login |
| Another program changed a setting after the tests | The collector asks before it touches that setting |

Leave the collector in its folder until the run has ended, because the login
start needs it. You can also open the collector again. It then offers to put
your settings back. Some computers show no processor temperature, so the
collector cannot watch it there. A copy without tests helps too.

## What becomes public

A copy holds USB descriptions, settings, two minutes of readings, the test
results and your answers as you typed them. On Windows it can also hold
[pages of the Windows software](#pages-of-the-windows-software).

| What | In the copy |
|---|---|
| Serial numbers | Made-up numbers such as `10000-00001` |
| Names of fans, sensors and profiles | `Name1`, `Name2` and so on. A name shown on a page of the Windows software can stay |
| Device keys of aquastream XT, poweradjust 3, high flow USB and mps flow | Zeros |
| Pictures on a display | Left out |
| Bytes nobody can explain yet | Zeros, unless you tick the box for them. They could hold something private that we cannot recognise. A report whose unexplained bytes may hold half a serial number is then left out |
| Readings, start counts and running times | As read |

The collector also looks for your user name, computer name, home folder and
mail addresses. If an answer holds one, you change it before the run goes on.
If a report holds one, the collector makes no copy and says where.
`device.json` lists the places that were replaced in the device's reports.

The full recording holds your serial numbers and names. Do not share it. It
stays in `~/.local/state/coldplate-collect/` on Linux and
`%LOCALAPPDATA%\coldplate-collect\` on Windows, even if no copy could be made.
During the tests, the way back to your settings is there too. Delete the
folder only after a finished run. Its folder `packages` holds the copies you
have not sent. Delete one there if you do not want to send it.

## Sending

- At startup, the collector asks GitHub which recordings exist without sending
  device details. If GitHub is unreachable, it dates your folder to avoid overwriting another recording.
- The collector only downloads a recording for comparison if you confirm
  it came from your device.
- GitHub opens in your browser and asks for a short code. The collector never
  asks for your password. Enter only a code your own collector shows you.
- GitHub’s sign-in gives write access to all your public repositories. There
  is no smaller choice for it. The collector uses the access once and does
  not store it. You can
  [remove it](https://github.com/settings/connections/applications/Ov23li5QGweVRWtEisM4)
  afterwards.
- You see the account, the destination, the files and your typed answers
  before the last yes.
- The pull request is public and shows your GitHub user name. So is the fork,
  your account's own copy of virtual_devices. What was public once can stay
  readable after you delete it.
- Without the sign-in, the collector guides you through an upload in your
  browser.
- Without a GitHub account, the copy stays on your computer.

## Pages of the Windows software

They show us how your device should look in Coldplate. If virtual_devices has
none of your model yet, the collector asks you for them, on Linux too.
Take part only if the Windows software already opens the pages for you. Don’t
buy, register or unlock anything for it.

1. Open the Windows software as usual, not as administrator. Close its dialogs.
2. On **Check Your Devices**, choose **Read the Pages**.
3. Leave the mouse and keyboard alone for about a minute for each device. Its
   window comes to the front and goes through the pages by itself.

The collector records only the pages of the devices you ticked. To find
them, it briefly opens two pages of every device. It chooses entries in
lists but never uses a control. It compares your settings after each page
and leaves the pages of that device out if one changed. Only pages the
Windows software shows you can be read.

If the pages of a device are missing at the end, choose **Read the Missing
Pages**. Pages that were already read stay in your copy.

## If a device is missing

A copy of some of your devices helps too. Choose **Try Again** or check
[Linux USB access](https://github.com/sknowledge1/Coldplate#install). You can also
[describe your device on #68](https://github.com/sknowledge1/Coldplate/issues/68).
Name the model, what it connects to and what you want to do.
Keep diagnostic output, screenshots, backups and the full recording private.
Older versions of Coldplate may suggest sharing `coldplatectl probe` output. Keep it private.

## The text report

Untick the copy on the first page for a short report instead. It
takes ten seconds, changes nothing and is never sent by itself. You can paste
it into [issue #68](https://github.com/sknowledge1/Coldplate/issues/68).
**Ask for This Page** on a dimmed page opens it with that page's name in it.
The report leaves out serial numbers, custom names, paths and raw USB reports.

Before **Create Report**, open **Add More Details**. You can use either option.

- Tick **Listen for two minutes** to observe normal use.
  Choose **Mark an Event Now** when something happens on its own.
  Never trigger an alarm for it.
- **Choose Backup…** reads an existing backup from the Windows software
  on your computer. Only the model, versions, item types, counts and sizes
  go into the report. **Remove Backup** leaves it out.
  See [which backup formats need checking](https://github.com/sknowledge1/Coldplate/issues/66).

## Terminal

See the [terminal commands](docs/terminal.md) for Linux, Windows and Coldplate 0.8.
Add `--demo` to practise with simulated devices. Nothing is sent.

## Help and problems

Issues live in [Coldplate's tracker](https://github.com/sknowledge1/Coldplate/issues). Report security
problems [privately](https://github.com/sknowledge1/Coldplate/blob/main/SECURITY.md). To change the collector, see
[contributing](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md).

## Independent

The device collector is not made, endorsed, sponsored or supported by Aqua
Computer GmbH & Co. KG. Ask [here](https://github.com/sknowledge1/Coldplate/issues),
not their support. If you hold rights in something that shouldn't be here,
open an issue too; it will be dealt with promptly.

Aqua Computer, OCTO and the other product names are trademarks of Aqua
Computer GmbH & Co. KG, used only to name the hardware.

## Build from source

Use the complete [Coldplate checkout](https://github.com/sknowledge1/Coldplate). The [Windows](https://github.com/sknowledge1/Coldplate/tree/main/collect_devices/source/Windows) and
[Linux](https://github.com/sknowledge1/Coldplate/tree/main/collect_devices/source/Linux) folders contain their device readers and build scripts.
They share the [window and report code](https://github.com/sknowledge1/Coldplate/tree/main/collect_devices/source), Coldplate’s protocol libraries,
fonts and translations.

From the repository root on Linux, use [the development container](https://github.com/sknowledge1/Coldplate/blob/main/README.md#build-from-source).
Both builds write to `dist/`.

- Linux needs Podman. Run `collect_devices/source/Linux/build.sh`.
- Windows needs `mingw64-gcc` and `mingw64-binutils` in the development container.
  Run `tools/dev rustup target add x86_64-pc-windows-gnu`, then
  `collect_devices/source/Windows/build.sh`. Keep `dist/coldplate-collect-licenses/`
  with the executable.

## Licence

The collector is licensed under [GPL-3.0-or-later](https://github.com/sknowledge1/Coldplate/blob/main/LICENSE). See the [font licence](https://github.com/sknowledge1/Coldplate/blob/main/crates/coldplate-ui/ui/fonts/LICENSE-NotoSans.txt)
and [third-party notices](THIRD-PARTY-NOTICES.txt).
