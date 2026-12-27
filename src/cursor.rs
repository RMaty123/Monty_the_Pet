//! Nízkonákladové čtení globální pozice kurzoru bez těžkých závislostí.

#[cfg(target_os = "windows")]
pub fn global_cursor_pos(fallback: (f32, f32)) -> (f32, f32) {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut pt = POINT { x: 0, y: 0 };
    // Bezpečné volání Win32 API: zapisuje výhradně do lokální struktury POINT.
    let ok = unsafe { GetCursorPos(&mut pt) };
    if ok != 0 {
        (pt.x as f32, pt.y as f32)
    } else {
        fallback
    }
}

#[cfg(not(target_os = "windows"))]
pub fn global_cursor_pos(fallback: (f32, f32)) -> (f32, f32) {
    fallback
}
