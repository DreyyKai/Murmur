// focus.rs — locate the active window's screen so the overlay pill appears
// where the user is typing. On Linux (Wayland/X11), returning None cleanly
// causes the caller to fall back to the cursor's monitor.

/// Center of the focused window in global top-left screen points, or None
/// to fall back to the cursor's monitor.
pub fn focused_window_center() -> Option<(f64, f64)> {
    None
}
