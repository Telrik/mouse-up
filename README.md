# MouseUp

A free, open-source YoloMouse alternative for Windows, written in Rust. Choose a cursor shape, color and size for all apps or save a different cursor for each game or application.

**[Download MouseUp for Windows](https://github.com/Telrik/mouse-up/releases/latest)** · [Build from source](docs/build.md)

Ubuntu X11 support is available separately as an **experimental beta**: [Ubuntu beta release](https://github.com/Telrik/mouse-up/releases/tag/ubuntu-x11-v0.2.0-beta.1) · [Linux build instructions](linux/README.md).

An early macOS overlay beta is available separately: [macOS beta release](https://github.com/Telrik/mouse-up/releases/tag/macos-v0.2.0-beta.1) · [macOS notes](macos/README.md).

<img src="docs/screenshots/cursor.png" alt="MouseUp cursor picker" width="49%"> <img src="docs/screenshots/settings.png" alt="MouseUp settings" width="49%">

- 16 cursor shapes, 12 colors and adjustable size.
- Per-app choices, global cursor, and an option to restore the original.
- Windows keeps its directional resize arrows on window borders, corners and standard splitters.
- **Settings → Start with Windows** is on by default. The first launch of this version registers MouseUp in the tray at sign-in for your Windows account. If you turn it off or remove the entry, MouseUp leaves it off. Turn it off before moving the EXE, then enable it from the new location.
- Click the tray icon to open MouseUp. Right-click it and select **Exit MouseUp** to quit.
- **Windows hotkeys** — `Ctrl+Alt+1/2` change shape, `Ctrl+Alt+0` restores the active app's original cursor, and `Ctrl+Alt+Y` pauses or resumes MouseUp.

[Build instructions](docs/build.md) · [Compatibility and investigation](docs/investigation.md) · [MIT license](LICENSE)

**Cursor artwork:** the included cursor files originate from YoloMouse and are not covered by the MIT license. Their redistribution rights have not been established. MouseUp is independent and not affiliated with YoloMouse.
