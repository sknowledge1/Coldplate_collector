# The contract with Coldplate

Coldplate's Collector page downloads the newest collector from GitHub,
checks it and starts it. Any released Coldplate may meet any later
collector. So everything here stays as it is. New options may be added.

It holds from version 0.7.0. [A test](../tests/contract.rs) runs what each
released Coldplate passes.

## A release

The tag is `vVERSION`. The release is neither a draft nor a pre-release and
has these files:

| File | Content |
|---|---|
| `Coldplate-Collect-VERSION-x86_64.AppImage` | The Linux program |
| `coldplate-collect-VERSION.exe` | The Windows program |
| `Coldplate-Collect-VERSION-SHA256SUMS` | Both checksums, as `sha256sum` writes them |
| `Coldplate-Collect-VERSION-SHA256SUMS.minisig` | The signature with [Coldplate's release key](../packaging/release-key.pub). Its trusted comment is exactly `Coldplate Collector VERSION` |

## Options

| Option | Meaning |
|---|---|
| `--language CODE` | Coldplate's language. With an unknown code, the collector uses the system's language |
| `--design light` or `dark` | Coldplate's design |
| `--demo` | Made-up devices and a made-up GitHub account |
| `--wanted PAGE` | The page of the Windows software someone asked for |
| `--cli`, also with `--demo`, `--seconds N` or `--backup FILE` | The run in a terminal, or a text report in a pipe |
| `--status` | Prints one line of JSON and exits with 0. It opens no device, network or window |

```json
{"version":"0.7.0","unfinished":false}
```

`unfinished` is true while a test's way back to someone's settings is still
on disk, or its login start is installed. The login start runs the very file
that ran the tests. So replace or delete a collector only while it is false
and no collector started from that file is running. An open collector can
start tests later. Without its file, their login start would point into the
AppImage's temporary mount, which is gone after a restart.

## Restoring settings

| Variable | Meaning |
|---|---|
| `COLDPLATE_COLLECT_RESTORE=1` | The login start sets it. The collector restores settings and exits, whatever its other options. With `--status` it only answers |
| `COLDPLATE_COLLECT_GUARD` | Set by the collector for its own second process |

Coldplate 0.8.0 and 0.9.0 write their login start with the first variable,
in one of three forms:

| Tests started from | The login start runs |
|---|---|
| The window | `coldplate --collect …`, with the AppImage's own path in place of `coldplate` there |
| The command line | `coldplatectl collect …` |
| The command line in the AppImage | `<AppImage> coldplatectl collect …` |

A later Coldplate may pass both variables on to this program, from each of
the three.
