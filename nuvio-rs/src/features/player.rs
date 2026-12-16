//! Native video playback through libmpv (FFI).
//!
//! This replaces the Compose `NativePlayerBridge`. There is no browser
//! engine: libmpv renders video into its own child window (or an embedded
//! HWND on Windows) and is fully controlled through its command API.
//!
//! The binding is intentionally small: only the handful of client API
//! functions Nuvio needs. If `libmpv-2.dll` is not present the player reports
//! itself as unavailable and the UI falls back to opening external players.

use libloading::{Library, Symbol};
use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};

pub const MPV_FORMAT_FLAG: c_int = 3;
pub const MPV_FORMAT_INT64: c_int = 4;
pub const MPV_FORMAT_DOUBLE: c_int = 5;
pub const MPV_FORMAT_STRING: c_int = 1;

/// Values accepted by `mpv_set_property`.
pub enum PropValue {
    Flag(bool),
    Int(i64),
    Double(f64),
    Str(String),
}

#[allow(clippy::upper_case_acronyms)]
type MpvHandle = *mut c_void;

type FnCreate = unsafe extern "C" fn() -> MpvHandle;
type FnInitialize = unsafe extern "C" fn(MpvHandle) -> c_int;
type FnDestroy = unsafe extern "C" fn(MpvHandle);
type FnSetOptionString = unsafe extern "C" fn(MpvHandle, *const c_char, *const c_char) -> c_int;
type FnSetProperty = unsafe extern "C" fn(MpvHandle, *const c_char, c_int, *mut c_void) -> c_int;
type FnCommand = unsafe extern "C" fn(MpvHandle, *const *const c_char) -> c_int;
type FnGetProperty = unsafe extern "C" fn(MpvHandle, *const c_char, c_int, *mut c_void) -> c_int;

pub struct Mpv {
    _lib: Library,
    handle: MpvHandle,
    f_set_property: FnSetProperty,
    f_command: FnCommand,
    f_get_property: FnGetProperty,
    f_destroy: FnDestroy,
    f_set_option_string: FnSetOptionString,
}

// The mpv handle is only ever touched from the UI thread in this app; the
// raw pointer is wrapped so the struct can live inside the app state.
unsafe impl Send for Mpv {}

impl Mpv {
    /// Load the library from the executable directory, `bin/`, or PATH.
    pub fn load() -> anyhow::Result<Self> {
        let candidate = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("libmpv-2.dll")));
        let lib = match candidate {
            Some(path) if path.exists() => unsafe { Library::new(path) }?,
            _ => unsafe { Library::new("libmpv-2.dll") }
                .or_else(|_| unsafe { Library::new("mpv-2.dll") })?,
        };

        unsafe {
            let f_create: Symbol<FnCreate> = lib.get(b"mpv_create\0")?;
            let f_initialize: Symbol<FnInitialize> = lib.get(b"mpv_initialize\0")?;
            let f_destroy: Symbol<FnDestroy> = lib.get(b"mpv_terminate_destroy\0")?;
            let f_set_option_string: Symbol<FnSetOptionString> =
                lib.get(b"mpv_set_option_string\0")?;
            let f_set_property: Symbol<FnSetProperty> = lib.get(b"mpv_set_property\0")?;
            let f_command: Symbol<FnCommand> = lib.get(b"mpv_command\0")?;
            let f_get_property: Symbol<FnGetProperty> = lib.get(b"mpv_get_property\0")?;

            let handle = f_create();
            if handle.is_null() {
                anyhow::bail!("mpv_create returned null");
            }
            let rc = f_initialize(handle);
            if rc < 0 {
                anyhow::bail!("mpv_initialize failed: {rc}");
            }

            Ok(Self {
                f_set_property: *f_set_property,
                f_command: *f_command,
                f_get_property: *f_get_property,
                f_destroy: *f_destroy,
                f_set_option_string: *f_set_option_string,
                handle,
                _lib: lib,
            })
        }
    }

    fn cstr(s: &str) -> CString {
        CString::new(s.replace('\0', "")).unwrap_or_default()
    }

    pub fn set_option(&self, name: &str, value: &str) {
        let n = Self::cstr(name);
        let v = Self::cstr(value);
        unsafe { (self.f_set_option_string)(self.handle, n.as_ptr(), v.as_ptr()) };
    }

    pub fn set_property(&self, name: &str, value: PropValue) {
        let n = Self::cstr(name);
        let name_ptr = n.as_ptr();
        unsafe {
            match value {
                PropValue::Flag(b) => {
                    let mut v: c_int = b as c_int;
                    let fmt = MPV_FORMAT_FLAG;
                    // mpv expects pointer-to-value for mpv_set_property.
                    let mut data = v;
                    (self.f_set_property)(
                        self.handle,
                        name_ptr,
                        fmt,
                        &mut data as *mut c_int as *mut c_void,
                    );
                    v = 0;
                    let _ = v;
                }
                PropValue::Int(i) => {
                    let mut data: i64 = i;
                    (self.f_set_property)(
                        self.handle,
                        name_ptr,
                        MPV_FORMAT_INT64,
                        &mut data as *mut i64 as *mut c_void,
                    );
                }
                PropValue::Double(d) => {
                    let mut data: f64 = d;
                    (self.f_set_property)(
                        self.handle,
                        name_ptr,
                        MPV_FORMAT_DOUBLE,
                        &mut data as *mut f64 as *mut c_void,
                    );
                }
                PropValue::Str(s) => {
                    let c = Self::cstr(&s);
                    let mut ptr = c.as_ptr() as *mut c_char;
                    (self.f_set_property)(
                        self.handle,
                        name_ptr,
                        MPV_FORMAT_STRING,
                        &mut ptr as *mut *mut c_char as *mut c_void,
                    );
                }
            }
        }
    }

    pub fn command(&self, args: &[&str]) -> i32 {
        let cstrings: Vec<CString> = args.iter().map(|a| Self::cstr(a)).collect();
        let mut ptrs: Vec<*const c_char> = cstrings.iter().map(|c| c.as_ptr()).collect();
        ptrs.push(std::ptr::null());
        unsafe { (self.f_command)(self.handle, ptrs.as_ptr()) }
    }

    pub fn load_file(&self, url: &str) {
        self.command(&["loadfile", url, "replace"]);
    }

    pub fn play(&self) {
        self.set_property("pause", PropValue::Flag(false));
    }

    pub fn pause(&self) {
        self.set_property("pause", PropValue::Flag(true));
    }

    pub fn seek_absolute(&self, seconds: f64) {
        self.command(&["seek", &format!("{seconds:.3}"), "absolute"]);
    }

    pub fn set_volume(&self, percent: f64) {
        self.set_property("volume", PropValue::Double(percent));
    }

    pub fn set_mute(&self, mute: bool) {
        self.set_property("mute", PropValue::Flag(mute));
    }

    pub fn get_double(&self, name: &str) -> Option<f64> {
        let n = Self::cstr(name);
        let mut value: f64 = 0.0;
        let rc = unsafe {
            (self.f_get_property)(
                self.handle,
                n.as_ptr(),
                MPV_FORMAT_DOUBLE,
                &mut value as *mut f64 as *mut c_void,
            )
        };
        (rc >= 0).then_some(value)
    }

    pub fn get_flag(&self, name: &str) -> Option<bool> {
        let n = Self::cstr(name);
        let mut value: c_int = 0;
        let rc = unsafe {
            (self.f_get_property)(
                self.handle,
                n.as_ptr(),
                MPV_FORMAT_FLAG,
                &mut value as *mut c_int as *mut c_void,
            )
        };
        (rc >= 0).then_some(value != 0)
    }

    pub fn position_seconds(&self) -> f64 {
        self.get_double("time-pos").unwrap_or(0.0)
    }

    pub fn duration_seconds(&self) -> f64 {
        self.get_double("duration").unwrap_or(0.0)
    }

    pub fn is_paused(&self) -> bool {
        self.get_flag("pause").unwrap_or(false)
    }

    /// Attach video output to an existing window (Windows child HWND).
    pub fn attach_to_window(&self, wid: i64) {
        self.set_property("wid", PropValue::Int(wid));
    }
}

impl Drop for Mpv {
    fn drop(&mut self) {
        unsafe { (self.f_destroy)(self.handle) };
    }
}

/// Wrapper used by the app: either a live player or an "unavailable" state.
pub enum PlayerEngine {
    Ready(Mpv),
    Unavailable(String),
}

impl PlayerEngine {
    pub fn initialize() -> Self {
        match Mpv::load() {
            Ok(mpv) => {
                mpv.set_option("vo", "gpu-next");
                mpv.set_option("hwdec", "auto-safe");
                mpv.set_option("keep-open", "yes");
                mpv.set_option("idle", "yes");
                mpv.set_option("force-window", "yes");
                mpv.set_option("osc", "no");
                mpv.set_option("input-default-bindings", "no");
                mpv.set_option("input-vo-keyboard", "no");
                PlayerEngine::Ready(mpv)
            }
            Err(err) => PlayerEngine::Unavailable(err.to_string()),
        }
    }

    pub fn is_ready(&self) -> bool {
        matches!(self, PlayerEngine::Ready(_))
    }

    pub fn error(&self) -> Option<&str> {
        match self {
            PlayerEngine::Ready(_) => None,
            PlayerEngine::Unavailable(e) => Some(e),
        }
    }

    pub fn with<R>(&self, f: impl FnOnce(&Mpv) -> R) -> Option<R> {
        match self {
            PlayerEngine::Ready(mpv) => Some(f(mpv)),
            PlayerEngine::Unavailable(_) => None,
        }
    }
}
