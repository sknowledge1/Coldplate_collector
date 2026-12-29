# Using the collector

![Coldplate Device Collector](collector.png)

Follow the [quick start](../README.md#quick-start) to make a copy.
To see what individual controls change in a Windows VM, use the
[Linux recorder](https://github.com/sknowledge1/virtual_devices/blob/main/docs/recording.md).

## If you already use Coldplate

Choose **Help → Create Device Report**. If the **Collector** page opens,
choose **Download and Open Collector**. Coldplate 0.8 and 0.9 open their
built-in collector. Earlier versions only make a [text report](#the-text-report).

## During a run

If a recording matches your model and firmware, the collector asks if it
came from your device. If so, your copy adds only missing data.
If that recording already has test results, yours stay on your computer.

The collector saves your copy when tests finish. If you close the window
before sending it, the collector offers the copy again next time.

Windows hides two USB descriptions. The collector marks the descriptions
it rebuilds.

## Pages of the Windows software

These pages show us how your device should look in Coldplate. If we lack
pages for your model, the collector asks for them, even on Linux.
Only take part if the Windows software already shows you the pages.
There's no need to buy, register or unlock anything.

1. On Windows, open the Windows software without administrator rights.
   Close any dialogs.
2. In the collector, choose **Read the Pages** on **Check Your Devices**.
3. Leave the mouse and keyboard alone for about a minute per device.

The collector briefly opens two pages per device to find the ones you
selected. It records only the selected devices. It selects list entries
and checks your settings after each page. If a setting changes, it leaves
out that device's pages.

Choose **Read the Missing Pages** to retry. The pages already read stay
in your copy.

## If a device is missing

Choose **Try Again**. If Linux blocks USB access, the collector can install
[Coldplate’s USB rule](https://github.com/sknowledge1/Coldplate#install)
with your administrator password. Use the standalone AppImage for this.

The collector names any models it can't copy. You can still share a copy
of the others. A copy of an aquaduct or tubemeter holds only its USB
description, because nobody knows yet where the serial number is.
For an unknown model, make a [text report](#the-text-report).

## The text report

Untick **Make a copy of my devices** and choose **Create Report**.
The report lists models, available firmware versions, USB details and
whether each device answered. It leaves out serial numbers, custom names,
paths, readings and settings. It changes nothing and stays on your computer.

You can paste the report into [issue #68](https://github.com/sknowledge1/Coldplate/issues/68).
Describe your setup and what you want to do. For intermittent problems,
say what happened and when. Never trigger an alarm for a report.
Keep diagnostic output, screenshots, backups and the full recording private.

## Independent

Aqua Computer GmbH & Co. KG does not make, endorse, sponsor or support
the collector. Aqua Computer, OCTO and the other product names are its
trademarks, used only to identify hardware. For help or rights concerns,
[contact the project](https://github.com/sknowledge1/Coldplate/issues).
