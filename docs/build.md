# Building MouseUp

Windows x64, Git, Rust stable, the Microsoft C++ build tools and the Windows SDK are required. The selected cursor files are included in the repository; no YoloMouse installer is needed.

Open **x64 Native Tools Command Prompt for Visual Studio**, run `powershell`, and then run:

```powershell
git clone https://github.com/Telrik/mouse-up.git
cd mouse-up
rustup target add x86_64-pc-windows-msvc i686-pc-windows-msvc
cargo test --locked --workspace
powershell -ExecutionPolicy Bypass -File scripts\build.ps1
```

The result is `dist-single\mouseup.exe`. Windows loads architecture-specific hook components from files, so the EXE extracts its embedded components and cursor assets into `%APPDATA%\MouseUp\bundles` at launch. Cursor settings are stored in `%APPDATA%\MouseUp`.

**Settings → Start with Windows** registers the current EXE with the `--tray` argument in the current user's [Windows Run key](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys). MouseUp hides its window only after the tray icon is ready. A regular launch opens the window, including when MouseUp is already running. The startup tests use a temporary registry key outside the startup list.

The optional extraction script can verify or extract the selected 16 shapes and their colors from a compatible YoloMouse MSI into `assets/yolomouse/Cursors`. The installer is excluded from version control. The included third-party cursor files and resulting EXE contain artwork whose redistribution rights have not been established.

MouseUp replaces the normal Windows cursor and intercepts cursor calls in supported applications. It can also show an overlay when the Windows cursor is hidden. A game that draws its own cursor may still draw it underneath; exclusive fullscreen, anti-cheat, different privileges, and some applications may prevent replacement. MouseUp does not bypass anti-cheat. See [investigation notes](investigation.md) for tested behavior and current limitations.

MouseUp source is licensed under [MIT](../LICENSE); the original YoloMouse cursor artwork is not covered by this license. Dependencies have their own licenses; [third-party notices](../THIRD_PARTY_NOTICES.txt) include MinHook's license.

## Windows tests

Run these checks from the repository root on a Windows desktop. The first command builds both 32-bit and 64-bit test applications and checks the packaged helpers, resize cursors, cursor previews, hotkeys and startup settings. It leaves the installed EXE and the Windows startup list alone.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\test.ps1
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
```

For the two desktop recovery tests, exit MouseUp from the tray first. These tests temporarily replace the normal Windows pointer and check that it returns after a helper or controller exits unexpectedly. The controller test needs Python 3 available as `python`.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\test.ps1 -SystemCursorOnly
```
