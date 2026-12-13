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
        FindWindowExW, FindWindowW, GWL_EXSTYLE, GetWindowLongPtrW, HWND_NOTOPMOST, IsIconic,
        IsWindowVisible, SC_MINIMIZE, SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
        ShowWindow, WINDOWPOS, WM_SYSCOMMAND, WM_WINDOWPOSCHANGING, WS_EX_APPWINDOW,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };

    /// Title of the main window; used to find a running copy.
    const WINDOW_TITLE: &str = "AgentStudio";
    const MUTEX_NAME: &str = "Local\\io.github.cambrith.agent-studio";
    const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const RUN_VALUE: &str = "AgentStudio";
    /// Task Scheduler task that starts the widget at sign-in.
    const TASK_NAME: &str = "AgentStudio";
    const SUBCLASS_ID: usize = 0xA6E4;

    /// Whether the subclass should keep the window at the bottom of the z-order.
    static PINNED: AtomicBool = AtomicBool::new(false);
    /// The pinned main window, as an integer HWND.
    static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
    static HOOKED: AtomicBool = AtomicBool::new(false);
    /// Remaining timer ticks during which the widget follows the desktop.
    static RETRIES: AtomicUsize = AtomicUsize::new(0);
    const TIMER_ID: usize = 0xA6E5;
    /// Periodic check that the widget is still visible on the desktop.
    const HEARTBEAT_ID: usize = 0xA6E6;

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

    /// Adds or removes AgentStudio from the programs started at sign-in.
    ///
    /// The main mechanism is a per-user Task Scheduler task with a logon
    /// trigger. Entries in the `Run` registry key are started by Explorer one
    /// after another, each waiting up to about 30 s, so on a machine with a few
    /// startup apps the widget showed up minutes after sign-in. The task starts
    /// it a few seconds after sign-in instead. The `Run` entry stays only as a
    /// fallback for systems where the task cannot be created. No administrator
    /// rights are needed for either.
    pub fn set_autostart(enabled: bool) -> Result<(), String> {
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            match create_logon_task(&exe) {
                Ok(()) => set_run_entry(None),
                Err(task_err) => {
                    set_run_entry(Some(&exe)).map_err(|run_err| format!("{task_err}; {run_err}"))
                }
            }
        } else {
            // A missing task is not an error.
            let _ = schtasks(&["/Delete", "/TN", TASK_NAME, "/F"]);
            set_run_entry(None)
        }
    }

    /// Runs `schtasks.exe` without flashing a console window.
    fn schtasks(args: &[&str]) -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let out = std::process::Command::new("schtasks.exe")
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("schtasks: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!("schtasks exited with {}", out.status))
        }
    }

    fn xml_escape(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }

    /// Task definition: start at this user's sign-in, 3 s later, at normal
    /// priority, on battery too, never stopped after a time limit.
    pub(crate) fn logon_task_xml(exe: &str, dir: &str, user: &str) -> String {
        let (exe, dir, user) = (xml_escape(exe), xml_escape(dir), xml_escape(user));
        format!(
            r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>AgentStudio</Author>
    <Description>Shows the AgentStudio widget on the desktop when you sign in. Turn it off in AgentStudio settings.</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
      <Delay>PT3S</Delay>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>false</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>"{exe}"</Command>
      <WorkingDirectory>{dir}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
"#
        )
    }

    fn create_logon_task(exe: &std::path::Path) -> Result<(), String> {
        let user = match (std::env::var("USERDOMAIN"), std::env::var("USERNAME")) {
            (Ok(d), Ok(u)) if !d.is_empty() => format!("{d}\\{u}"),
            (_, Ok(u)) => u,
            _ => return Err("unknown user name".into()),
        };
        let dir = exe
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let xml = logon_task_xml(&exe.display().to_string(), &dir, &user);
        // schtasks reads the definition from a UTF-16 file with a BOM.
        let mut bytes = vec![0xFF, 0xFE];
        for u in xml.encode_utf16() {
            bytes.extend_from_slice(&u.to_le_bytes());
        }
        let path =
            std::env::temp_dir().join(format!("agent-studio-task-{}.xml", std::process::id()));
        std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
        let path_str = path.display().to_string();
        let result = schtasks(&["/Create", "/TN", TASK_NAME, "/XML", &path_str, "/F"]);
        let _ = std::fs::remove_file(&path);
        result
    }

    /// Writes (`Some(exe)`) or removes (`None`) the `Run` registry fallback.
    fn set_run_entry(exe: Option<&std::path::Path>) -> Result<(), String> {
        let key = wide(RUN_KEY);
        let value = wide(RUN_VALUE);
        if let Some(exe) = exe {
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
                    if pos.flags & SWP_NOZORDER == 0 {
                        // Whatever asked to move us in the z-order, the widget
                        // goes right above the desktop: behind every app
                        // window, never behind the desktop itself.
                        match insert_target(hwnd) {
                            Some(after) => pos.hwndInsertAfter = after,
                            None => pos.flags |= SWP_NOZORDER,
                        }
                    }
                }
                // "Show desktop" (Win+D) and the taskbar must not minimize a
                // widget that already lives on the desktop.
                WM_SYSCOMMAND if (wparam & 0xFFF0) as u32 == SC_MINIMIZE => return 0,
                WM_TIMER if wparam == TIMER_ID => {
                    let left = RETRIES.load(Ordering::Relaxed);
                    if left == 0 {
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
                WM_TIMER if wparam == HEARTBEAT_ID => {
                    ensure_on_desktop(hwnd);
                    return 0;
                }
                _ => {}
            }
        }
        // SAFETY: forwarding the original message to the next window procedure.
        unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
    }

    fn class_of(hwnd: HWND) -> String {
        let mut buf = [0u16; 64];
        // SAFETY: the buffer is valid for `buf.len()` UTF-16 units.
        let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if n <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..n as usize])
    }

    /// The window that shows the desktop icons (it hosts `SHELLDLL_DefView`).
    /// On Windows 11 that is `Progman`; on Windows 10, and with animated
    /// wallpaper apps such as Lively or Wallpaper Engine, it can be one of the
    /// `WorkerW` windows instead. The widget must sit directly above it.
    fn desktop_anchor() -> HWND {
        let progman = wide("Progman");
        let worker = wide("WorkerW");
        let defview = wide("SHELLDLL_DefView");
        // SAFETY: valid NUL-terminated class names; null handles are checked.
        unsafe {
            let pm = FindWindowW(progman.as_ptr(), std::ptr::null());
            if !pm.is_null()
                && !FindWindowExW(pm, std::ptr::null_mut(), defview.as_ptr(), std::ptr::null())
                    .is_null()
            {
                return pm;
            }
            let mut w = FindWindowExW(
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                worker.as_ptr(),
                std::ptr::null(),
            );
            while !w.is_null() {
                if !FindWindowExW(w, std::ptr::null_mut(), defview.as_ptr(), std::ptr::null())
                    .is_null()
                {
                    return w;
                }
                w = FindWindowExW(std::ptr::null_mut(), w, worker.as_ptr(), std::ptr::null());
            }
            pm
        }
    }

    /// Where `SetWindowPos` should insert the widget so it ends up directly
    /// above the desktop, or `None` when it is already there.
    fn insert_target(main: HWND) -> Option<HWND> {
        let desk = desktop_anchor();
        if desk.is_null() {
            return None;
        }
        // SAFETY: plain Win32 calls on window handles; stale handles only
        // make the calls fail.
        unsafe {
            let above = GetWindow(desk, GW_HWNDPREV);
            if above == main {
                return None;
            }
            // Right after "Show desktop" the desktop sits just under the
            // topmost windows. Inserting after a topmost window would make the
            // widget topmost too, so go to the top of the normal windows.
            if above.is_null()
                || (GetWindowLongPtrW(above, GWL_EXSTYLE) & WS_EX_TOPMOST as isize) != 0
            {
                return Some(HWND_TOP);
            }
            Some(above)
        }
    }

    /// Puts the widget directly above the desktop window in the z-order.
    fn place_above_desktop(main: HWND) {
        if let Some(after) = insert_target(main) {
            // SAFETY: plain Win32 call on our live window.
            unsafe {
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
    }

    /// Periodic safety net: brings the widget back if anything hid it,
    /// minimized it or pushed it behind the desktop (an Explorer restart, a
    /// wallpaper app reordering its windows, a display change).
    fn ensure_on_desktop(main: HWND) {
        // SAFETY: plain Win32 calls on window handles.
        unsafe {
            if IsWindowVisible(main) == 0 || IsIconic(main) != 0 {
                ShowWindow(main, SW_SHOWNOACTIVATE);
            }
            let desk = desktop_anchor();
            if desk.is_null() {
                return;
            }
            // Walk up from the desktop: the widget must come before any other
            // visible window, otherwise something is between them (or the
            // widget is below the desktop).
            let mut w = GetWindow(desk, GW_HWNDPREV);
            while !w.is_null() && w != main {
                if IsWindowVisible(w) != 0 {
                    place_above_desktop(main);
                    return;
                }
                w = GetWindow(w, GW_HWNDPREV);
            }
            if w.is_null() {
                place_above_desktop(main);
            }
        }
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
        place_above_desktop(main);
        let class = class_of(fg);
        if class == "Progman" || class == "WorkerW" {
            // Explorer raises the desktop a moment after it takes the
            // foreground ("Show desktop" animates), so follow it for ~1 s.
            RETRIES.store(8, Ordering::Relaxed);
            // SAFETY: timer on our own live window; handled in the subclass.
            unsafe {
                SetTimer(main, TIMER_ID, 120, None);
            }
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
            if desktop {
                // Check every 2 s that the widget is still on the desktop.
                SetTimer(hwnd, HEARTBEAT_ID, 2000, None);
            } else {
                KillTimer(hwnd, HEARTBEAT_ID);
            }
            let after = if desktop {
                insert_target(hwnd).unwrap_or(HWND_TOP)
            } else {
                HWND_NOTOPMOST
            };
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

#[cfg(all(test, windows))]
mod tests {
    use super::windows_impl::logon_task_xml;

    #[test]
    fn logon_task_starts_the_exe_at_sign_in() {
        let xml = logon_task_xml(
            r"C:\Users\A&B\AppData\Local\AgentStudio\agent-studio.exe",
            r"C:\Users\A&B\AppData\Local\AgentStudio",
            r"PC\A&B",
        );
        assert!(xml.contains("<LogonTrigger>"));
        assert!(xml.contains("<UserId>PC\\A&amp;B</UserId>"));
        assert!(xml.contains(
            "<Command>\"C:\\Users\\A&amp;B\\AppData\\Local\\AgentStudio\\agent-studio.exe\"</Command>"
        ));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(!xml.contains("A&B"));
    }
}
