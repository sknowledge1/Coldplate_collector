# Tests on Linux

Choose **Continue Without Tests** for a read-only copy. If you want to
run tests, allow 1–30 minutes per device and leave the computer on and idle.
Use the standalone AppImage if you run Coldplate in Flatpak.

The collector shows what will change and asks for permission for each device.
Tests measure how quickly fans and pumps respond to changes in power and
what happens when the computer stops sending data.

- OCTO, QUADRO, D5 NEXT, high flow NEXT, aquaero 5 and 6, LEAKSHIELD,
  aquastream XT, farbwerk 360 and VISION have tests. All others are only read.
- Tests never update firmware or reset a device. A test can briefly change
  the limit of an alarm that is switched off.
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
- Coldplate and other programs cannot see a device during its test. The
  computer stays awake.

## If a test stops or something goes wrong

When recorded tests end early, the first line of `reactions.jsonl` gives a
`stopped` reason in both the private recording and the shared copy.
For example, `low-flow` means flow protection ended the run. A dip that
the collector recovers from leaves no stop reason.

| If | Then |
|---|---|
| The flow stops at a lower pump power | The pumps of that device run at 100 %. Once the water flows again, the test starts over and they keep at least the lowest power that had flow |
| Water, processor or graphics card gets too warm, the flow halves for another reason or does not come back, a pump loses its speed signal or an alarm goes off | The tests stop. Pumps run at 100 % first, then your settings return |
| You stop the tests or close the window | Your settings return first |
| The collector crashes | A second process puts your settings back |
| The computer hangs or restarts | Your settings return at your next login. Until then, an OCTO or QUADRO raises slowed outputs to 100 % by itself. A D5 NEXT does so when its water gets warmer. No other device ran below 60 % |
| A pump does not start again | The collector tells you at once to switch the computer off. Your settings return after the next login |
| Another program changed a setting after the tests | The collector asks before it touches that setting |

Keep the collector in its folder until your settings are back.
The next login needs that file to finish an interrupted test. You can also
reopen the collector and choose to restore your settings.

Some computers report no processor temperature, so the collector cannot
monitor it there. A copy without tests helps too.
