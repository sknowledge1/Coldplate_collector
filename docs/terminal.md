# Run the collector from a terminal

Run one command. For downloads, use the folder containing the file.

| System | Command |
|---|---|
| Installed Coldplate | `coldplatectl collect` |
| Coldplate AppImage | `./Coldplate-x86_64.AppImage coldplatectl collect` (use your filename) |
| Coldplate Flatpak | `flatpak run --command=coldplatectl io.github.sknowledge1.Coldplate collect` |
| Standalone Linux | `./Coldplate-Collect.AppImage --cli` |
| Windows PowerShell | `.\coldplate-collect.exe --cli` |

Before Coldplate 0.8.0, `coldplatectl collect` makes only a text report. Use
the standalone download to make a copy there.

On Linux, the terminal goes through the same steps as the window. With its
input or output in a file or pipe, it prints the text report and changes
nothing. On Windows, it always prints the text report. Open the window there
to make a copy.

Add `--demo` to try the whole run with made-up devices and a made-up GitHub
account. It touches no device and sends nothing. Keep reports marked
**example only** and copies of made-up devices for practice.
