param([switch]$SystemCursorOnly)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$previousBundle = $env:MOUSEUP_BUNDLE
$previousTestBundle = $env:MOUSEUP_TEST_BUNDLE
$previousPackage = $env:MOUSEUP_TEST_PACKAGE
$previousHookDir = $env:MOUSEUP_HOOK_DIR
Push-Location $root
try {
    $env:MOUSEUP_BUNDLE = $null
    $env:MOUSEUP_HOOK_DIR = $null
    & "$PSScriptRoot\build.ps1" -HelpersOnly
    if ($SystemCursorOnly) {
        if (Get-Process -Name mouseup -ErrorAction SilentlyContinue) {
            throw 'Exit MouseUp before testing restoration of the desktop cursor.'
        }
        Get-Command python -CommandType Application -ErrorAction Stop | Out-Null
        $package = Join-Path $root 'target\system-cursor-test'
        New-Item -ItemType Directory -Force -Path "$package\Cursors\Arrow" | Out-Null
        Copy-Item -LiteralPath 'assets\yolomouse\Cursors\Arrow\Blue.cur' -Destination "$package\Cursors\Arrow\Blue.cur"
        Copy-Item -LiteralPath 'target\x86_64-pc-windows-msvc\release\mouseup-hook-host.exe' -Destination "$package\mouseup-hook-host64.exe"
        $env:MOUSEUP_TEST_PACKAGE = $package
        cargo test --locked --workspace system_cursor_restores -- --ignored --test-threads=1
    } else {
        cargo build --locked --release --target i686-pc-windows-msvc --example hook_probe
        if ($LASTEXITCODE) { throw 'Could not build the x86 probe.' }
        $env:MOUSEUP_BUNDLE = '1'
        cargo build --locked --release --example hook_probe
        if ($LASTEXITCODE) { throw 'Could not build the x64 probe.' }
        $env:MOUSEUP_TEST_BUNDLE = '1'
        cargo test --locked --workspace -- --include-ignored --skip system_cursor_restores --test-threads=1
    }
    if ($LASTEXITCODE) { throw 'MouseUp tests failed.' }
} finally {
    $env:MOUSEUP_BUNDLE = $previousBundle
    $env:MOUSEUP_TEST_BUNDLE = $previousTestBundle
    $env:MOUSEUP_TEST_PACKAGE = $previousPackage
    $env:MOUSEUP_HOOK_DIR = $previousHookDir
    Pop-Location
}
