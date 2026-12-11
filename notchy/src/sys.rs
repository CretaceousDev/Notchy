//! Tiny Win32 helpers: global cursor position and primary screen width (physical pixels).

#[cfg(windows)]
pub fn cursor_pos() -> (f32, f32) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x as f32, p.y as f32)
}

#[cfg(windows)]
pub fn screen_width() -> f32 {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN};
    unsafe { GetSystemMetrics(SM_CXSCREEN) as f32 }
}

// Stubs so the project still type-checks on other platforms.
#[cfg(not(windows))]
pub fn cursor_pos() -> (f32, f32) {
    (-1.0, -1.0)
}
#[cfg(not(windows))]
pub fn screen_width() -> f32 {
    1920.0
}
