# Run the collector from a terminal

Run the command in your download folder.
Replace `VERSION` with the version in your file name.

| System | Command |
|---|---|
| Linux download | `./Coldplate-Collect-VERSION-x86_64.AppImage --cli` |
| Windows PowerShell | `.\coldplate-collect-VERSION.exe --cli` |
| Coldplate 0.8 or later, installed | `coldplatectl collect` |
| Coldplate 0.8 or later as an AppImage | `./Coldplate-0.9.0-x86_64.AppImage coldplatectl collect` |
| Coldplate 0.8 or later as a Flatpak | `flatpak run --command=coldplatectl io.github.sknowledge1.Coldplate collect` |

Before Coldplate 0.8.0, `coldplatectl collect` makes only a text report. Use
the download to make a copy there.

On Linux, the terminal goes through the same steps as the window. Only for an
upload without the sign-in, it names the pages instead of guiding you. With its
input or output in a file or pipe, it prints the text report and changes
nothing. On Windows, it always prints the text report. Open the window there
to make a copy.

Add `--demo` to try the whole run with made-up devices and a made-up GitHub
account. It touches no device and sends nothing. Keep reports marked
**example only** and copies of made-up devices for practice.

`--language de` and `--design dark` choose the language and the design.
`--help` lists every option.

## Options for the text report

| Option | What it does |
|---|---|
| `--seconds N` | Listens to all devices together for 1 to 600 seconds and says how many status reports each one sent. A copy listens for 120 seconds, or longer with a higher number |
| `--backup FILE` | Reads an existing backup from the Windows software on your computer. Only the model, versions, item types, counts and sizes go into the report. See [which backup formats need checking](https://github.com/sknowledge1/Coldplate/issues/66) |

## Check a download

Each release has a list of checksums, signed with
[Coldplate's release key](../packaging/release-key.pub). If Coldplate downloads
the collector for you, it checks both itself. If you download it yourself,
use [minisign](https://jedisct1.github.io/minisign/).

Save the release key, the checksum file and its `.minisig` signature beside
your download. On Linux, replace `VERSION` with the release number and run both
commands. Check that the signature is valid and your file shows `OK`.

```sh
minisign -V -p release-key.pub -m Coldplate-Collect-VERSION-SHA256SUMS
sha256sum --check --ignore-missing Coldplate-Collect-VERSION-SHA256SUMS
```
