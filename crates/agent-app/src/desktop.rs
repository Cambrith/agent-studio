//! Operating system integration for the desktop widget.
//!
//! Windows gets the full widget behaviour: the window can be pinned below
//! every application window (it stays on the desktop and does not jump to the
//! front when clicked), only one copy runs at a time, and AgentStudio can start
//! when the user signs in. Other systems get no-op fallbacks.

#[cfg(windows)]
pub use windows_impl::*;

#[cfg(not(windows))]
pub use fallback::*;

#[cfg(windows)]
mod windows_impl {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering};

    use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EVENT_SYSTEM_FOREGROUND, GW_HWNDPREV, GetClassNameW, GetWindow, HWND_TOP, KillTimer,
        SetTimer, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_TIMER, WS_EX_TOPMOST,
    };

    use windows_sys::Win32::Foundation::{
        ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, GetLastError, HWND, LPARAM, LRESULT, POINT,
        WPARAM,
    };
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITORINFO,
        MonitorFromPoint,
    };
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyValueW, RegSetKeyValueW,
    };
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GWL_EXSTYLE, GetWindowLongPtrW, HWND_BOTTOM, HWND_NOTOPMOST, SC_MINIMIZE,
        SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow, WINDOWPOS, WM_SYSCOMMAND,
        WM_WINDOWPOSCHANGING, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };

    /// Title of the main window; used to find a running copy.
    const WINDOW_TITLE: &str = "AgentStudio";
    const MUTEX_NAME: &str = "Local\\io.github.cambrith.agent-studio";
    const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const RUN_VALUE: &str = "AgentStudio";
    const SUBCLASS_ID: usize = 0xA6E4;

    /// Whether the subclass should keep the window at the bottom of the z-order.
    static PINNED: AtomicBool = AtomicBool::new(false);
    /// The desktop itself is the foreground window ("Show desktop", Win+D, or a
    /// click on the wallpaper). The widget then sits just above it instead of
    /// at the very bottom, where the raised desktop would cover it.
    static DESKTOP_IN_FRONT: AtomicBool = AtomicBool::new(false);
    /// The pinned main window, as an integer HWND.
    static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
    static HOOKED: AtomicBool = AtomicBool::new(false);
    /// The desktop window that last took the foreground.
    static DESKTOP_HWND: AtomicIsize = AtomicIsize::new(0);
    /// Remaining timer ticks during which the widget follows the desktop.
    static RETRIES: AtomicUsize = AtomicUsize::new(0);
    const TIMER_ID: usize = 0xA6E5;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Lets `--snapshot-demo` and the other command line flags print to the
    /// terminal they were started from: the GUI subsystem has no console.
    pub fn attach_parent_console() {
        // SAFETY: plain Win32 call; failure (no parent console) is harmless.
        unsafe {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }

    /// Returns `true` when another AgentStudio window is already running in
    /// this session. The first caller keeps the named mutex for its lifetime.
    pub fn already_running() -> bool {
        let name = wide(MUTEX_NAME);
        // SAFETY: `name` is a valid NUL-terminated UTF-16 string. The handle is
        // intentionally leaked so the mutex lives as long as the process.
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS
        }
    }

    /// Makes the window of the running copy visible again (used when the user
    /// opens AgentStudio a second time from the Start menu or a shortcut).
    pub fn show_existing_instance() {
        let title = wide(WINDOW_TITLE);
        // SAFETY: valid NUL-terminated string; a null HWND is checked.
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if !hwnd.is_null() {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                if !PINNED.load(Ordering::Relaxed) {
                    SetForegroundWindow(hwnd);
                }
            }
        }
    }

    /// Adds or removes AgentStudio from the programs started at sign-in
    /// (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`). Per user, no
    /// administrator rights needed, visible in Task Manager > Startup apps.
    pub fn set_autostart(enabled: bool) -> Result<(), String> {
        let key = wide(RUN_KEY);
        let value = wide(RUN_VALUE);
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let data = wide(&format!("\"{}\"", exe.display()));
            // SAFETY: all pointers are valid NUL-terminated buffers; the size
            // is in bytes and includes the terminating NUL.
            let rc = unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    key.as_ptr(),
                    value.as_ptr(),
                    REG_SZ,
                    data.as_ptr() as *const c_void,
                    (data.len() * 2) as u32,
                )
            };
            if rc != 0 {
                return Err(format!("RegSetKeyValueW failed: {rc}"));
            }
        } else {
            // SAFETY: valid NUL-terminated buffers.
            let rc = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr()) };
            if rc != 0 && rc != ERROR_FILE_NOT_FOUND {
                return Err(format!("RegDeleteKeyValueW failed: {rc}"));
            }
        }
        Ok(())
    }

    /// Whether a point in logical pixels lies on a connected monitor. Used to
    /// avoid restoring the window onto a monitor that was unplugged.
    /// Returns a position (logical pixels) that keeps a `width` x `height`
    /// window fully inside the work area (screen minus taskbar) of a monitor,
    /// or `None` when the saved spot is on no connected monitor at all.
    pub fn fit_on_screen(x: f32, y: f32, width: f32, height: f32) -> Option<(f32, f32)> {
        // SAFETY: plain Win32 calls; `info` is a properly sized MONITORINFO.
        unsafe {
            let scale = GetDpiForSystem().max(96) as f32 / 96.0;
            let pt = POINT {
                x: ((x + 40.0) * scale) as i32,
                y: ((y + 20.0) * scale) as i32,
            };
            let mut monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONULL);
            if monitor.is_null() {
                // Partly off every screen: use the closest monitor.
                monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
                if monitor.is_null() {
                    return None;
                }
            }
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(monitor, &mut info) == 0 {
                return None;
            }
            let w = info.rcWork;
            let (left, top) = (w.left as f32 / scale, w.top as f32 / scale);
            let (right, bottom) = (w.right as f32 / scale, w.bottom as f32 / scale);
            let fx = x.min(right - width).max(left);
            let fy = y.min(bottom - height).max(top);
            Some((fx, fy))
        }
    }

    unsafe extern "system" fn keep_on_desktop(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        if PINNED.load(Ordering::Relaxed) {
            match msg {
                WM_WINDOWPOSCHANGING => {
                    // SAFETY: for this message lparam points to a WINDOWPOS.
                    let pos = unsafe { &mut *(lparam as *mut WINDOWPOS) };
                    if DESKTOP_IN_FRONT.load(Ordering::Relaxed) {
                        // Stay where the foreground hook put us (above the desktop).
                        if pos.hwndInsertAfter == HWND_BOTTOM {
                            pos.flags |= SWP_NOZORDER;
                        }
                    } else {
                        pos.hwndInsertAfter = HWND_BOTTOM;
                        pos.flags &= !SWP_NOZORDER;
                    }
                }
                // "Show desktop" (Win+D) and the taskbar must not minimize a
                // widget that already lives on the desktop.
                WM_SYSCOMMAND if (wparam & 0xFFF0) as u32 == SC_MINIMIZE => return 0,
                WM_TIMER if wparam == TIMER_ID => {
                    let left = RETRIES.load(Ordering::Relaxed);
                    if left == 0 || !DESKTOP_IN_FRONT.load(Ordering::Relaxed) {
                        // SAFETY: stopping our own timer.
                        unsafe {
                            KillTimer(hwnd, TIMER_ID);
                        }
                    } else {
                        RETRIES.store(left - 1, Ordering::Relaxed);
                        place_above_desktop(hwnd);
                    }
                    return 0;
                }
                _ => {}
            }
        }
        // SAFETY: forwarding the original message to the next window procedure.
        unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
    }

    fn is_desktop_window(hwnd: HWND) -> bool {
        let mut buf = [0u16; 32];
        // SAFETY: the buffer is valid for `buf.len()` UTF-16 units.
        let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if n <= 0 {
            return false;
        }
        let class = String::from_utf16_lossy(&buf[..n as usize]);
        class == "Progman" || class == "WorkerW"
    }

    /// Called by Windows on the UI thread whenever the foreground window changes.
    unsafe extern "system" fn on_foreground(
        _hook: HWINEVENTHOOK,
        _event: u32,
        fg: HWND,
        _id_object: i32,
        _id_child: i32,
        _thread: u32,
        _time: u32,
    ) {
        let main = MAIN_HWND.load(Ordering::Relaxed) as HWND;
        if main.is_null() || !PINNED.load(Ordering::Relaxed) || fg == main {
            return;
        }
        if is_desktop_window(fg) {
            DESKTOP_IN_FRONT.store(true, Ordering::Relaxed);
            DESKTOP_HWND.store(fg as isize, Ordering::Relaxed);
            place_above_desktop(main);
            // Explorer raises the desktop a moment after it takes the
            // foreground ("Show desktop" animates), so follow it for ~1 s.
            RETRIES.store(8, Ordering::Relaxed);
            // SAFETY: timer on our own live window; handled in the subclass.
            unsafe {
                SetTimer(main, TIMER_ID, 120, None);
            }
        } else {
            DESKTOP_IN_FRONT.store(false, Ordering::Relaxed);
            // SAFETY: plain Win32 call on a live window handle.
            unsafe {
                SetWindowPos(
                    main,
                    HWND_BOTTOM,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }

    /// Puts the widget directly above the desktop window in the z-order.
    fn place_above_desktop(main: HWND) {
        let desk = DESKTOP_HWND.load(Ordering::Relaxed) as HWND;
        if desk.is_null() {
            return;
        }
        // SAFETY: plain Win32 calls on window handles; stale handles only
        // make the calls fail.
        unsafe {
            let above = GetWindow(desk, GW_HWNDPREV);
            if above == main {
                return;
            }
            // Inserting below a topmost window could make the widget topmost.
            let after = if above.is_null()
                || (GetWindowLongPtrW(above, GWL_EXSTYLE) & WS_EX_TOPMOST as isize) != 0
            {
                HWND_TOP
            } else {
                above
            };
            SetWindowPos(
                main,
                after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    /// Pins the window to the desktop (`desktop = true`) or turns it back into
    /// a regular window. `raw` is the Win32 `HWND` as an integer.
    pub fn apply_layer(raw: isize, desktop: bool) {
        let hwnd = raw as HWND;
        if hwnd.is_null() {
            return;
        }
        PINNED.store(desktop, Ordering::Relaxed);
        MAIN_HWND.store(raw, Ordering::Relaxed);
        DESKTOP_IN_FRONT.store(false, Ordering::Relaxed);
        // SAFETY: `hwnd` is the live main window, owned by this (UI) thread.
        // The WinEvent hook is out-of-context and delivered through this
        // thread's message loop, so it never runs concurrently with the UI.
        unsafe {
            if !HOOKED.swap(true, Ordering::Relaxed) {
                SetWinEventHook(
                    EVENT_SYSTEM_FOREGROUND,
                    EVENT_SYSTEM_FOREGROUND,
                    std::ptr::null_mut(),
                    Some(on_foreground),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );
            }
            SetWindowSubclass(hwnd, Some(keep_on_desktop), SUBCLASS_ID, 0);
            let mut ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            if desktop {
                // No taskbar button, no Alt+Tab entry, never steals focus.
                ex |= (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize;
                ex &= !(WS_EX_APPWINDOW as isize);
            } else {
                ex &= !((WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) as isize);
                ex |= WS_EX_APPWINDOW as isize;
            }
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
            let after = if desktop { HWND_BOTTOM } else { HWND_NOTOPMOST };
            SetWindowPos(
                hwnd,
                after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

#[cfg(not(windows))]
mod fallback {
    pub fn attach_parent_console() {}

    pub fn already_running() -> bool {
        false
    }

    pub fn show_existing_instance() {}

    pub fn set_autostart(_enabled: bool) -> Result<(), String> {
        Ok(())
    }

    pub fn fit_on_screen(x: f32, y: f32, _width: f32, _height: f32) -> Option<(f32, f32)> {
        Some((x, y))
    }

    pub fn apply_layer(_raw: isize, _desktop: bool) {}
}
