use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::LPARAM, UI::WindowsAndMessaging::*};

pub fn is_resize_hit(lparam: LPARAM) -> bool {
    matches!(lparam as u16 as u32, HTGROWBOX | HTSIZEFIRST..=HTSIZELAST)
}

pub fn is_resize_cursor(handle: HCURSOR) -> bool {
    // Standard cursors are shared. Cache them off the hot SetCursor path.
    thread_local! {
        static RESIZE: [HCURSOR; 4] = [IDC_SIZEWE, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZENESW]
            .map(|id| unsafe { LoadCursorW(null_mut(), id) });
    }
    !handle.is_null()
        && RESIZE
            .try_with(|sizes| sizes.contains(&handle))
            .unwrap_or(false)
}
