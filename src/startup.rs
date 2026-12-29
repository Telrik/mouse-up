//! Per-user startup. The Windows entry is the source of truth, including
//! when the user removes it outside MouseUp.
use std::{env, ffi::OsString, io, os::windows::ffi::OsStrExt, path::Path};
use winreg::{enums::*, RegKey};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "MouseUp";
pub const TRAY_ARG: &str = "--tray";

fn command(exe: &Path) -> io::Result<OsString> {
    let mut cmd = OsString::from("\"");
    cmd.push(exe);
    cmd.push("\" ");
    cmd.push(TRAY_ARG);
    if cmd.encode_wide().count() > 260 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Move MouseUp to a shorter path to start it with Windows.",
        ));
    }
    Ok(cmd)
}

fn registered(key: &RegKey, cmd: &OsString) -> io::Result<bool> {
    match key.get_value::<OsString, _>(NAME) {
        Ok(value) if value.eq_ignore_ascii_case(cmd) => Ok(true),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Another startup entry already uses the name MouseUp.",
        )),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn enabled() -> io::Result<bool> {
    let cmd = command(&env::current_exe()?)?;
    match RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN, KEY_QUERY_VALUE) {
        Ok(key) => registered(&key, &cmd),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

fn update(key: &RegKey, cmd: &OsString, enable: bool) -> io::Result<()> {
    // Recheck ownership in case another copy was registered while Settings was open.
    if registered(key, cmd)? == enable {
        return Ok(());
    }
    if enable {
        key.set_value(NAME, cmd)
    } else {
        key.delete_value(NAME)
    }
}

pub fn set_enabled(enable: bool) -> io::Result<()> {
    let cmd = command(&env::current_exe()?)?;
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let flags = KEY_QUERY_VALUE | KEY_SET_VALUE;
    let key = if enable {
        root.create_subkey_with_flags(RUN, flags)?.0
    } else {
        match root.open_subkey_with_flags(RUN, flags) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            other => other?,
        }
    };
    update(&key, &cmd, enable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_absolute_paths_and_rejects_overlong_commands() {
        let cmd = command(Path::new(r"C:\Мои программы\MouseUp\mouseup.exe")).unwrap();
        assert_eq!(cmd, r#""C:\Мои программы\MouseUp\mouseup.exe" --tray"#);
        assert!(command(Path::new(&"a".repeat(260))).is_err());
    }

    #[test]
    fn command_limit_includes_quotes_arguments_and_utf16_surrogate_pairs() {
        let base = r"C:\🖱\mouseup.exe";
        let padding = 260 - command(Path::new(base)).unwrap().encode_wide().count();
        let path = format!(r"C:\🖱\{}mouseup.exe", "x".repeat(padding));
        let cmd = command(Path::new(&path)).unwrap();
        assert_eq!(cmd.encode_wide().count(), 260);
        assert_eq!(
            command(Path::new(&format!("{path}x"))).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn switches_only_our_entry_in_an_isolated_key() -> io::Result<()> {
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let path = format!(r"Software\MouseUp-Test-{}", std::process::id());
        let (key, disposition) = root.create_subkey_with_options_flags(
            &path,
            REG_OPTION_VOLATILE,
            KEY_QUERY_VALUE | KEY_SET_VALUE,
        )?;
        assert_eq!(disposition, REG_CREATED_NEW_KEY);
        let cmd = command(Path::new(r"C:\Tools\MouseUp\mouseup.exe"))?;
        key.set_value("OtherApp", &"untouched")?;
        assert!(!registered(&key, &cmd)?);
        for enable in [true, true, false, false] {
            update(&key, &cmd, enable)?;
            assert_eq!(registered(&key, &cmd)?, enable);
        }
        assert_eq!(key.get_value::<String, _>("OtherApp")?, "untouched");
        key.set_value(NAME, &"someone-else.exe")?;
        assert!(update(&key, &cmd, true).is_err());
        assert!(update(&key, &cmd, false).is_err());
        assert_eq!(key.get_value::<String, _>(NAME)?, "someone-else.exe");
        drop(key);
        root.delete_subkey(path)
    }
}
