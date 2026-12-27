# Coldplate Device Collector

Make a virtual copy of your Aqua Computer devices on Linux or Windows.
It lets [Coldplate](https://github.com/sknowledge1/Coldplate) developers test
fan and pump controls without owning your hardware.

> [!IMPORTANT]
> **[Independent](#independent) and community-made:** not made or
> supported by Aqua Computer GmbH & Co. KG.

**[Download for Linux or Windows](https://github.com/sknowledge1/Coldplate_collector/releases/latest)** · [Quick start](#quick-start) · [What becomes public](#what-becomes-public) · [Terminal](docs/terminal.md) · [Changelog](CHANGELOG.md)

![Coldplate logo beside the words Device Collector](docs/collector.png)

## Quick start

You can make a copy in about two minutes. You don't need to install Coldplate
or sign in to GitHub to save it locally.

1. **Open the collector.** Choose the file for your system from the
   [latest release](https://github.com/sknowledge1/Coldplate_collector/releases).
   If there are no releases yet, use [Coldplate’s unversioned downloads](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md#without-a-windows-vm).
   For versioned releases, [check the download](docs/terminal.md#check-a-download) before opening it.

   | System | File | How to open it |
   |---|---|---|
   | Linux (x86-64) | `Coldplate-Collect-VERSION-x86_64.AppImage` | Allow the file to run as a program in its properties, then open it outside Flatpak |
   | Windows | `coldplate-collect-VERSION.exe` | Double-click the file. No administrator rights needed |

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

In Coldplate 0.8 and 0.9, choose **Help → Create Device Report**. It opens
the collector that came with that version. Later versions have a
**Collector** page that downloads and starts the latest collector. For
optional tests with Flatpak, use the standalone AppImage. Older versions
only make a [text report](#the-text-report).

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
During the tests, the way back to your settings is there too. The collector
deletes it once the device has confirmed that every setting is back. If you
keep newer settings, or the collector cannot be sure of a last save, the old
ones stay as two files ending in `.done`. If a setting does not go back, they
stay as they are and wait for the next try. Version 0.7.0 and older left files
ending in `.done` for every device they tested. Delete the folder only after a
finished run. The end page names
the recording of your run, which you can delete by itself. The folder
`packages` holds the copies you have not sent. Delete one there if you do not
want to send it.

## Sending

- At startup, the collector asks GitHub which recordings exist without sending
  device details.
- Each new recording gets a folder name of its own from the model, the
  firmware, the date and four random digits, such as `octo-1021-2612250417`.
  The date is public then, the time of day is not.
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
- Without the sign-in, the window guides you through an upload in your
  browser. The terminal saves the files and names GitHub's pages for it. Both
  ask GitHub first whether the project has one of the files already.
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

A copy leaves out a model the collector does not know yet and names it.
Make [a text report](#the-text-report) of it instead.

A copy of some of your devices helps too. Choose **Try Again** or check
[Linux USB access](https://github.com/sknowledge1/Coldplate#install). You can also
[describe your device on #68](https://github.com/sknowledge1/Coldplate/issues/68).
Name the model, what it connects to and what you want to do.
Keep diagnostic output, screenshots, backups and the full recording private.
Older versions of Coldplate may suggest sharing `coldplatectl probe` output. Keep it private.

## The text report

Untick the copy on the first page for a short report instead. It names your
devices with their firmware, where the device tells it, their USB details and
whether they could be read. That takes a few seconds, or longer if a device
does not answer. It asks a device for its status only, changes nothing and is
never sent by itself. You
can paste it into [issue #68](https://github.com/sknowledge1/Coldplate/issues/68).
**Ask for This Page** on a dimmed page opens it with that page's name in it.
The report leaves out serial numbers, custom names, paths, readings and
settings.

If something happens only now and then, write below the report what happened
and when. Never trigger an alarm for it. Two [options](docs/terminal.md#options-for-the-text-report)
add to the report.

## Terminal

See the [terminal commands](docs/terminal.md) for Linux, Windows and Coldplate 0.8 or later.
Add `--demo` to practise with simulated devices. Nothing is sent.

## Help and problems

Issues live in [Coldplate's tracker](https://github.com/sknowledge1/Coldplate/issues). Report security
problems [privately](SECURITY.md). To change the collector, see
[contributing](CONTRIBUTING.md).

## Independent

The device collector is not made, endorsed, sponsored or supported by Aqua
Computer GmbH & Co. KG. Ask [here](https://github.com/sknowledge1/Coldplate/issues),
not their support. If you hold rights in something that shouldn't be here,
open an issue too; it will be dealt with promptly.

Aqua Computer, OCTO and the other product names are trademarks of Aqua
Computer GmbH & Co. KG, used only to name the hardware.

## Build from source

You need Linux, Podman and [Coldplate's development container](https://github.com/sknowledge1/Coldplate#build-from-source).
Both builds write to `dist/`.

- Linux: run `packaging/linux/build.sh`.
- Windows: the container needs `mingw64-gcc` and `mingw64-binutils`.
  Run `tools/dev rustup target add x86_64-pc-windows-gnu`, then
  `packaging/windows/build.sh`. Keep `dist/coldplate-collect-licenses/`
  with the executable.

The [window and report code](src) shares Coldplate's protocol libraries.
Cargo downloads them at the commit [Cargo.toml](Cargo.toml) names. The
[Linux](src/Linux) and [Windows](src/Windows) folders hold the device readers.

## Licence

The collector is licensed under [GPL-3.0-or-later](LICENSE). See the [font licence](ui/fonts/LICENSE-NotoSans.txt)
and [third-party notices](THIRD-PARTY-NOTICES.txt).
