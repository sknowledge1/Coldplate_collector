# Rules for coding agents

This is the device collector of [Coldplate](https://github.com/sknowledge1/Coldplate),
independent Linux fan and pump control for compatible Aqua Computer
hardware. It makes virtual copies of people's devices for Coldplate's tests.
Coldplate's [AGENTS.md](https://github.com/sknowledge1/Coldplate/blob/main/AGENTS.md)
and [CONTRIBUTING.md](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md)
hold here too. This page adds what differs.

## Devices

- A run without tests only reads. Only the [tests](README.md#tests) write,
  and only after the person agreed on their own screen. Never agree for them.
- Every write goes through the [safety check](src/trial/safety.rs), and the
  [way back](src/trial/keep.rs) is on disk before it. Keep both.
- The Windows program has no code that writes to a device.
- Use `--demo` for automated input. Set `HOME`, `XDG_STATE_HOME` and
  `XDG_CONFIG_HOME` to scratch folders when you try a restore. Where a
  user service manager runs, the login start is looked up in its
  configuration folder or under `HOME`, not in your `XDG_CONFIG_HOME`.
  Never try one in a login that has a real unfinished test.
- Stop only a process you started. A second collector process may be
  putting someone's settings back.

## The contract with Coldplate

Coldplate downloads this program, checks its signature and starts it. Read
[the contract](docs/contract.md) before you touch an option, a file name, a
restore variable or the release files. Options are only added. Never remove
or change one.

## Read first

| Before work on | Read |
|---|---|
| Anything | [Contributing](CONTRIBUTING.md) |
| What a person sees or what becomes public | [README](README.md) |
| How a test, the guard and the restore work | [Coldplate's architecture](https://github.com/sknowledge1/Coldplate/blob/main/docs/06_architecture.md#device-collector) |
| A device's reports | [Protocol notes](https://github.com/sknowledge1/Coldplate/tree/main/docs/devices) |
| German texts | [Glossary](lang/de/glossary.md) |
| A release | [Release steps](docs/releasing.md) |

## Words, data and Git

- Never name the manufacturer's Windows software. Say "the Windows software".
- Commit no recordings, real serial numbers or personal details. Tests use
  made-up serials such as `10000-00001`.
- Commit titles name the area, then what holds now: `Sending: asks once`.
- Tags and releases need the owner's word.
- Add no workflow that runs on a push or a pull request.
