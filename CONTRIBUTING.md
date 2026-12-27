# Contributing to the device collector

To share a copy of your devices, you need no code. Follow the
[README](README.md). To change the collector itself, read on.

- Issues live in [Coldplate's tracker](https://github.com/sknowledge1/Coldplate/issues).
  Issues are switched off here.
- Coldplate's [contributing guide](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md)
  holds here too: what gets fixed, what blocks a merge, borrowed work,
  real devices, and looks, words and keys.
- Keep [the contract with Coldplate](docs/contract.md). Options are only added.

## Build from source

You need Linux, Podman and [Coldplate's development container](https://github.com/sknowledge1/Coldplate#build-from-source).
Both builds write to `dist/`.

- On Linux, run `packaging/linux/build.sh`.
- For Windows, the container needs `mingw64-gcc` and `mingw64-binutils`.
  Run `tools/dev rustup target add x86_64-pc-windows-gnu`, then
  `packaging/windows/build.sh`. Keep `dist/coldplate-collect-licenses/`
  with the executable.

The [window and report code](src) shares Coldplate's protocol libraries.
Cargo downloads them at the commit [Cargo.toml](Cargo.toml) names. The
[Linux](src/Linux) and [Windows](src/Windows) folders hold the device readers.

## Check a change

[Coldplate's container](https://github.com/sknowledge1/Coldplate#build-from-source)
has all the tools, apart from the Windows ones under
[Build from source](#build-from-source). `tools/dev` runs a command
in it.

```sh
tools/dev cargo run -- --demo
tools/check.sh --fast
tools/check.sh
```

`--fast` leaves out the compiler. The full run adds Clippy for Linux and
Windows, the tests and the licences. Walk through a changed page with
`--demo`, in light and dark and with `--language de`.

- **No comments,** except `// i18n:` notes for translators and `// SAFETY:`
  notes. `tools/lint-comments.py` refuses the rest.
- **Long files** get split, or a budget with `tools/lint-size.py --write`.
- **`CHANGELOG.md`** is written at [release time](docs/releasing.md).

## What comes from Coldplate

| What | How |
|---|---|
| `coldplate-i18n`, `coldplate-proto`, `coldplate-device`, `coldplate-ipc` | Cargo takes them from one Coldplate commit, the `rev` in [Cargo.toml](Cargo.toml) |
| The theme, fonts, icon, licence, toolchain, release key and build image | Copies. `tools/copies.py` compares them with that same commit. Change them in Coldplate, never here |

To move the pin, put the new full commit in all four `rev` entries. Then run
`tools/dev cargo update --workspace`, `tools/copies.py --write` and
`tools/third-party-notices.sh`, and the full checks.

## Texts

Write texts in English and mark them with `tr`, `trf`, `trn` or `trc` from
`crate::texts`, or `@tr` in Slint. Then run `tools/extract-texts.py`. It
writes [the template](lang/coldplate-collect.pot). With `--sync` it also
brings the catalogues in step.
[Coldplate's guide](https://github.com/sknowledge1/Coldplate/blob/main/docs/07_translating.md)
explains marking and translating.

- German follows [its glossary](lang/de/glossary.md).
- A text missing from the collector's catalogue is looked up in Coldplate's.
  The names of devices and sensors come from there.
- `tools/extract-texts.py --new fr Français` starts a language. Coldplate
  must have it too, because the shared libraries bring their own texts.

## Licences

After dependencies change, run `tools/third-party-notices.sh`.
[about.toml](about.toml) and [deny.toml](deny.toml) hold the allowed licences.
The Boost Software License 1.0 is allowed only for `clipboard-win` and
`error-code` on Windows. Keep the [notices](THIRD-PARTY-NOTICES.txt) with the
programs. See the [font licence](ui/fonts/LICENSE-NotoSans.txt).

The collector is under the GNU General Public License, version 3 or later,
and so is your contribution.
