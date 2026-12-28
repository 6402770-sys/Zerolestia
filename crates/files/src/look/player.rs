//! Sound and video of a preview, played by Windows. Its library is loaded only when something is played.
use super::*;
use windows::{core::{GUID, Interface}, Win32::{Media::MediaFoundation::{IMFPMediaPlayer, MFP_MEDIAPLAYER_STATE_PLAYING, MFP_MEDIAPLAYER_STATE_STOPPED, MFP_POSITIONTYPE_100NS}, System::Com::StructuredStorage::PROPVARIANT}};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};

type Create = unsafe extern "system" fn(*const u16, i32, i32, *mut std::ffi::c_void, HWND, *mut *mut std::ffi::c_void) -> i32;
const UNIT: GUID = MFP_POSITIONTYPE_100NS;

pub struct Player(IMFPMediaPlayer);
impl Drop for Player { fn drop(&mut self) { unsafe { let _ = self.0.Shutdown(); } } }
impl Player {
    /// Starts to play. `on`: the window for the picture.
    pub fn new(p: &Path, on: HWND) -> Option<Self> {
        unsafe {
            let lib = LoadLibraryExW(w("mfplay.dll").as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            if lib.is_null() { return None; } // Windows N without its media parts
            let create: Create = std::mem::transmute(GetProcAddress(lib, c"MFPCreateMediaPlayer".as_ptr().cast())?);
            let mut out = ptr::null_mut();
            if create(w(&p.to_string_lossy()).as_ptr(), 1, 0, ptr::null_mut(), on, &mut out) < 0 || out.is_null() { return None; }
            Some(Self(IMFPMediaPlayer::from_raw(out)))
        }
    }
    pub fn playing(&self) -> bool { unsafe { self.0.GetState() }.is_ok_and(|s| s == MFP_MEDIAPLAYER_STATE_PLAYING) }
    pub fn toggle(&self) {
        unsafe {
            if self.playing() { let _ = self.0.Pause(); return; }
            if self.0.GetState().is_ok_and(|s| s == MFP_MEDIAPLAYER_STATE_STOPPED) { self.seek(0.0); }
            let _ = self.0.Play();
        }
    }
    /// In seconds.
    pub fn at(&self) -> f64 { unsafe { self.0.GetPosition(&UNIT) }.map_or(0.0, |v| seconds(&v)) }
    pub fn long(&self) -> f64 { unsafe { self.0.GetDuration(&UNIT) }.map_or(0.0, |v| seconds(&v)) }
    pub fn seek(&self, s: f64) { unsafe { let _ = self.0.SetPosition(&UNIT, &PROPVARIANT::from((s.max(0.0) * 1e7) as i64)); } }
}
fn seconds(v: &PROPVARIANT) -> f64 { u64::try_from(v).unwrap_or(0) as f64 / 1e7 }
