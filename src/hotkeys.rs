use crate::{
    backend::{self, Shared},
    model,
};
use std::{
    path::PathBuf,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::WAIT_FAILED,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const RESTORE_ORIGINAL: u8 = b'0';
const KEYS: [u8; 4] = [b'1', b'2', RESTORE_ORIGINAL, b'Y'];

pub fn warning(missing: &[u8]) -> String {
    let names = missing
        .iter()
        .map(|&key| format!("Ctrl+Alt+{}", char::from(key)))
        .collect::<Vec<_>>()
        .join(", ");
    format!("Unavailable — {names}. MouseUp will retry automatically.")
}

fn register_missing(missing: &mut Vec<u8>, mut register: impl FnMut(u8) -> bool) {
    missing.retain(|&key| !register(key));
}

fn handle(key: u8, shared: &Mutex<Shared>, path: &std::path::Path) {
    let active_app = if key == b'Y' {
        None
    } else {
        backend::foreground_path()
    };
    let mut state = shared.lock().unwrap();
    if apply(&mut state.config, key, active_app.as_deref()) {
        if let Err(e) = model::save(path, &state.config) {
            state.status = format!("Could not save settings. {e}");
        }
    }
}

fn apply(config: &mut model::Config, key: u8, active_app: Option<&str>) -> bool {
    match key {
        b'Y' => {
            config.enabled = !config.enabled;
            true
        }
        b'1' | b'2' => match active_app {
            Some(app) => config.cycle_app_cursor(app, key == b'1'),
            None => config.cycle_cursor(key == b'1'),
        },
        RESTORE_ORIGINAL => {
            if let Some(app) = active_app {
                config.set_app_cursor(app, "@original");
            } else {
                config.enabled = false;
            }
            true
        }
        _ => false,
    }
}

fn drain_messages(mut on_hotkey: impl FnMut(u8)) -> bool {
    // This thread owns the queue. Always consume WM_QUIT, even if Windows
    // delivers it before any of the registered hotkeys.
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            match msg.message {
                WM_QUIT => return false,
                WM_HOTKEY => {
                    if let Some(&key) = KEYS.iter().find(|&&key| usize::from(key) == msg.wParam) {
                        on_hotkey(key);
                    }
                }
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    }
    true
}

pub fn start(shared: Arc<Mutex<Shared>>, alive: Arc<AtomicBool>, path: PathBuf) {
    thread::spawn(move || unsafe {
        let mut missing = KEYS.to_vec();
        let mut next_retry = Instant::now();
        while alive.load(Ordering::Relaxed) {
            if !missing.is_empty() && Instant::now() >= next_retry {
                register_missing(&mut missing, |key| {
                    RegisterHotKey(
                        null_mut(),
                        key as i32,
                        MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                        key as u32,
                    ) != 0
                });
                shared
                    .lock()
                    .unwrap()
                    .unavailable_hotkeys
                    .clone_from(&missing);
                next_retry = Instant::now() + Duration::from_secs(5);
            }
            if !drain_messages(|key| handle(key, &shared, &path)) {
                break;
            }
            // Wake immediately on a hotkey. The timeout also lets us check for shutdown.
            if MsgWaitForMultipleObjects(0, null(), 0, 500, QS_ALLINPUT) == WAIT_FAILED {
                thread::sleep(Duration::from_millis(50));
            }
        }
        for key in KEYS {
            if !missing.contains(&key) {
                UnregisterHotKey(null_mut(), key as i32);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cursors() -> model::Config {
        model::Config {
            library: ["Arrow", "Circle", "Cross"]
                .map(|shape| format!(r"@yolo\{shape}\Blue.cur"))
                .to_vec(),
            preferred_cursor: r"@yolo\Arrow\Blue.cur".into(),
            ..Default::default()
        }
    }

    #[test]
    fn shape_keys_cycle_in_both_directions_after_restoring_original() {
        let mut cfg = cursors();
        let app = Some("game.exe");
        assert!(apply(&mut cfg, b'0', app));
        for (key, shape) in [(b'1', "Circle"), (b'2', "Arrow"), (b'2', "Cross")] {
            assert!(apply(&mut cfg, key, app));
            assert_eq!(
                cfg.app_profile("GAME.EXE").unwrap().cursor,
                format!(r"@yolo\{shape}\Blue.cur")
            );
        }
        assert_eq!(cfg.profiles.len(), 1);
        assert_eq!(cfg.preferred_cursor, r"@yolo\Arrow\Blue.cur");
    }

    #[test]
    fn shortcuts_without_a_foreground_app_change_global_state_only() {
        let mut cfg = cursors();
        assert!(apply(&mut cfg, b'1', None));
        assert_eq!(cfg.preferred_cursor, r"@yolo\Circle\Blue.cur");
        assert!(apply(&mut cfg, b'0', None));
        assert!(!cfg.enabled);
        assert!(apply(&mut cfg, b'2', None));
        assert!(cfg.enabled);
        assert_eq!(cfg.preferred_cursor, r"@yolo\Arrow\Blue.cur");
        assert!(cfg.profiles.is_empty());
    }

    #[test]
    fn pause_and_resume_persist_without_losing_original_cursor_override() {
        let path = std::env::temp_dir().join(format!("mouseup-pause-{}.json", std::process::id()));
        let mut config = cursors();
        assert!(apply(&mut config, b'0', Some("game.exe")));
        let shared = Mutex::new(Shared {
            config,
            ..Default::default()
        });
        for enabled in [false, true] {
            handle(b'Y', &shared, &path);
            let saved = model::load(&path).unwrap();
            assert_eq!(saved.enabled, enabled);
            assert!(saved.app_profile("game.exe").is_none());
            assert_eq!(saved.app_profile("other.exe").is_some(), enabled);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn message_queue_accepts_only_known_ids_and_stops_on_quit() {
        use windows_sys::Win32::System::Threading::GetCurrentThreadId;
        // Use a private queue so this test never registers or presses global keys.
        thread::spawn(|| unsafe {
            assert!(drain_messages(|_| unreachable!()));
            let tid = GetCurrentThreadId();
            assert_ne!(PostThreadMessageW(tid, WM_APP, 0, 0), 0);
            for id in [b'0' as usize, b'D' as usize, 0x100 + b'Y' as usize] {
                assert_ne!(PostThreadMessageW(tid, WM_HOTKEY, id, 0), 0);
            }
            let mut seen = Vec::new();
            assert!(drain_messages(|key| seen.push(key)));
            assert_eq!(seen, b"0");
            PostQuitMessage(0);
            assert!(!drain_messages(|_| unreachable!()));
        })
        .join()
        .unwrap();
    }

    #[test]
    fn zero_restores_only_the_active_app_and_d_is_unbound() {
        let mut cfg = model::Config {
            library: vec!["blue.cur".into()],
            preferred_cursor: "blue.cur".into(),
            ..Default::default()
        };
        assert!(KEYS.contains(&b'0'));
        assert!(!KEYS.contains(&b'D'));
        assert!(!apply(&mut cfg, b'D', Some("game.exe")));
        assert!(cfg.app_profile("game.exe").is_some());
        assert!(apply(&mut cfg, b'0', Some("game.exe")));
        assert!(cfg.app_profile("game.exe").is_none());
        assert_eq!(cfg.app_profile("other.exe").unwrap().cursor, "blue.cur");
    }

    #[test]
    fn retry_only_shortcuts_that_failed() {
        let mut missing = KEYS.to_vec();
        register_missing(&mut missing, |k| k != b'2' && k != b'0');
        assert_eq!(missing, b"20");
        assert!(warning(&missing).contains("Ctrl+Alt+2, Ctrl+Alt+0"));
        register_missing(&mut missing, |key| {
            assert!(matches!(key, b'2' | b'0'));
            key == b'0'
        });
        assert_eq!(missing, b"2");
        register_missing(&mut missing, |_| true);
        assert!(missing.is_empty());
    }
}
