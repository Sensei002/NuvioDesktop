//! Embedded video output.
//!
//! Rather than letting libmpv spawn its own top-level window, we create a
//! child window inside the Nuvio window and hand its HWND to mpv via the
//! `wid` property. Each frame the host is moved/resized to match the player
//! rectangle, so the video is composited exactly inside the app like the
//! Compose build does.
//!
//! Outside Windows (or if creation fails) the host reports itself unavailable
//! and the player falls back to mpv's own window.

#[cfg(windows)]
mod platform {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetClientRect, MoveWindow, SW_HIDE, SW_SHOW,
        SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos, ShowWindow, WS_CHILD, WS_CLIPCHILDREN,
    };

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    /// A child window used as libmpv's video surface.
    pub struct EmbedHost {
        child: HWND,
        parent: HWND,
        visible: bool,
    }

    // The handles are only touched on the UI thread.
    unsafe impl Send for EmbedHost {}

    impl EmbedHost {
        /// Create a hidden child window inside `parent`.
        #[allow(clippy::not_unsafe_ptr_arg_deref)]
        pub fn new(parent: HWND) -> Option<Self> {
            if parent.is_null() {
                return None;
            }
            let class = wide("STATIC");
            let title = wide("");
            let child = unsafe {
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    title.as_ptr(),
                    WS_CHILD | WS_CLIPCHILDREN,
                    0,
                    0,
                    16,
                    16,
                    parent,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                )
            };
            if child.is_null() {
                return None;
            }
            Some(Self {
                child,
                parent,
                visible: false,
            })
        }

        /// The raw handle to pass to mpv's `wid` property.
        pub fn hwnd(&self) -> i64 {
            self.child as i64
        }

        /// Position and show the video surface at `(x, y, w, h)` in client
        /// coordinates of the app window.
        pub fn place(&mut self, x: i32, y: i32, width: i32, height: i32) {
            if self.child.is_null() {
                return;
            }
            unsafe {
                MoveWindow(self.child, x, y, width.max(1), height.max(1), 1);
                if !self.visible {
                    ShowWindow(self.child, SW_SHOW);
                    self.visible = true;
                }
                SetWindowPos(
                    self.child,
                    std::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
            }
        }

        /// Put the child window behind nothing (i.e. raise above siblings) so
        /// it composites over the egui background but under dialogs.
        pub fn raise(&self) {
            if self.child.is_null() {
                return;
            }
            unsafe {
                let _ = SetWindowPos(self.child, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOACTIVATE);
            }
        }

        pub fn hide(&mut self) {
            if self.child.is_null() {
                return;
            }
            unsafe {
                ShowWindow(self.child, SW_HIDE);
            }
            self.visible = false;
        }

        /// Client size of the parent window.
        pub fn parent_client_size(&self) -> Option<(i32, i32)> {
            if self.parent.is_null() {
                return None;
            }
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let ok = unsafe { GetClientRect(self.parent, &mut rect) };
            (ok != 0).then_some((rect.right - rect.left, rect.bottom - rect.top))
        }

        pub fn is_visible(&self) -> bool {
            self.visible
        }
    }

    impl Drop for EmbedHost {
        fn drop(&mut self) {
            if !self.child.is_null() {
                unsafe {
                    DestroyWindow(self.child);
                }
                self.child = std::ptr::null_mut();
            }
        }
    }
}

#[cfg(not(windows))]
mod platform {
    /// Placeholder on non-Windows targets.
    pub struct EmbedHost;

    impl EmbedHost {
        pub fn new(_parent: usize) -> Option<Self> {
            None
        }
        pub fn hwnd(&self) -> i64 {
            0
        }
        pub fn place(&mut self, _x: i32, _y: i32, _w: i32, _h: i32) {}
        pub fn raise(&self) {}
        pub fn hide(&mut self) {}
        pub fn parent_client_size(&self) -> Option<(i32, i32)> {
            None
        }
        pub fn is_visible(&self) -> bool {
            false
        }
    }
}

pub use platform::EmbedHost;

/// Extract the native HWND from an eframe window for embedding.
#[cfg(windows)]
pub fn window_handle(
    window: &impl raw_window_handle::HasWindowHandle,
) -> Option<windows_sys::Win32::Foundation::HWND> {
    use raw_window_handle::RawWindowHandle;
    if let Ok(handle) = window.window_handle() {
        if let RawWindowHandle::Win32(win32) = handle.as_raw() {
            return Some(win32.hwnd.get() as windows_sys::Win32::Foundation::HWND);
        }
    }
    None
}

#[cfg(not(windows))]
pub fn window_handle(_window: &impl raw_window_handle::HasWindowHandle) -> Option<usize> {
    None
}
