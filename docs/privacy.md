# What becomes public

A copy holds USB descriptions, settings, two minutes of readings, the test
results and your answers as you typed them. On Windows it can also hold
[pages of the Windows software](guide.md#pages-of-the-windows-software).

| What | In the copy |
|---|---|
| Serial numbers | Made-up numbers such as `10000-00001` |
| Names of fans, sensors and profiles | `Name1`, `Name2` and so on. On an aquaero 4, zeros. A name shown on a page of the Windows software can stay |
| Device keys of aquastream XT, poweradjust 3, high flow USB and mps flow | Zeros |
| Pictures on a display | Left out |
| Bytes nobody can explain yet | Zeros, unless you tick the box for them. They could hold something private that we cannot recognise. A report whose unexplained bytes may hold half a serial number is then left out. Without the box, a copy lacks settings or other reports of VISION, LEAKSHIELD, AMPINEL, aquastream ULTIMATE and farbwerk USB |
| Readings, start counts and running times | As read |

If you say what a display shows, the copy also notes when you typed it, in
seconds after the first reading. This matches your answer to the readings.

The collector also looks for your user name, computer name, home folder and
mail addresses. If an answer holds one, you change it before the run goes on.
If a report holds one, the collector makes no copy and says where.
`device.json` lists the places that were replaced in the device's reports.

## What stays on your computer

The full recording holds your serial numbers and names. Do not share it. It
stays in `~/.local/state/coldplate-collect/` on Linux and
`%LOCALAPPDATA%\coldplate-collect\` on Windows, even if no copy could be made.

**Keep this folder until your [tests](tests.md) finish and your settings
are back.** It also holds the files needed for recovery.

- The collector deletes the recovery files once the device confirms that
  every setting is back. If a restore fails, it keeps them for the next try.
- If you keep newer settings or the collector cannot confirm the last save,
  the old settings stay in two `.done` files. Version 0.7.0 and earlier
  kept these files for every tested device.
- The last page names the full recording. You can delete that file separately.
  Delete any unsent copies you don't want from `packages`.
- The `updates` subfolder holds updates. The collector checks
  each update’s signature and checksum before opening it.

## Sending

- The window asks GitHub about updates on opening and existing recordings
  when starting a copy. Both checks omit device details. Demo mode stays offline.
- Each new recording gets a folder name of its own from the model, the
  firmware, the date and four random digits, such as `octo-1021-2612250417`.
  The date is public then, the time of day is not.
- Choose your earlier folder to add missing files. The collector downloads
  only what it needs for comparison.
- If that folder already has test results and you have a fuller run,
  leave the folder selector unchanged (**Not sure**, Enter in the terminal).
  Check that the new folder includes `reactions.jsonl` and send it with its setup.
  Link the earlier folder in the pull request and say it’s the same device.
  Reviewers [compare the runs](https://github.com/sknowledge1/virtual_devices/blob/main/fixtures/README.md#comparing-submissions) for new evidence. Both folders stay separate.
- GitHub opens in your browser and asks for a short code. The collector never
  asks for your password. Enter only a code your own collector shows you.
- GitHub’s sign-in gives write access to all your public repositories. There
  is no smaller choice for it. The collector uses the access once and does
  not store it. You can
  [remove it](https://github.com/settings/connections/applications/Ov23li5QGweVRWtEisM4)
  afterwards.
- You see the account, the destination, the files and your typed answers
  before the last yes.
- The pull request is public and shows your GitHub user name. Unless you own the
  project, GitHub also makes a public copy of virtual_devices in your account.
  What was public once can stay readable after you delete it.
- Choose **Upload in Your Browser…** to share the files yourself without
  giving the collector write access. The terminal saves the files and lists
  the GitHub pages to visit. Both check GitHub for existing files first.
- Without a GitHub account, the copy stays on your computer.
