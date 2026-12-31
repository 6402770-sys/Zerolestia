//! The desktop picture: which it is, what it looks like, and changing it.
use crate::engine;
use crate::image::{self, Pixels};
use crate::util::{self, take};
use crate::Post;
use std::time::Duration;
use windows::core::*;
use windows::Win32::Foundation::{CloseHandle, RECT, WAIT_OBJECT_0};
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::*;

fn desktop() -> Result<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
}

/// One to choose: what sets it, what it is called, and a picture of it. For most of them the first is the last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub path: String,
    pub name: String,
    pub picture: String,
}
impl From<String> for Choice {
    fn from(path: String) -> Choice {
        Choice { name: util::file_stem(&path), picture: path.clone(), path }
    }
}
/// The one that is there now, if it is more than a colour.
pub fn now(x: i32, y: i32) -> Option<String> {
    engine::current(x, y).or_else(|| if let Picture::File(f) = under(x, y) { Some(f) } else { None })
}
/// What one of them looks like.
pub fn picture(path: &str) -> String {
    let own = if engine::is_one(path) { engine::read(std::path::Path::new(path)) } else { None };
    own.map_or_else(|| path.into(), |c| c.picture)
}

/// The picture shown at a point of the desktop, or a plain colour if there is none.
pub enum Picture {
    File(String),
    Colour(u8, u8, u8),
}
pub fn current(x: i32, y: i32) -> Picture {
    // Wallpaper Engine lies above what Windows has.
    engine::current(x, y).map_or_else(|| under(x, y), |p| Picture::File(picture(&p)))
}
/// The one that Windows itself has.
fn under(x: i32, y: i32) -> Picture {
    let read = || -> Result<Picture> {
        unsafe {
            let d = desktop()?;
            let mut path = String::new();
            for i in 0..d.GetMonitorDevicePathCount()? {
                let m = d.GetMonitorDevicePathAt(i)?;
                let r: RECT = d.GetMonitorRECT(PCWSTR(m.0)).unwrap_or_default();
                let here = x >= r.left && x < r.right && y >= r.top && y < r.bottom;
                let p = if here { d.GetWallpaper(PCWSTR(m.0)).map(take).unwrap_or_default() } else { String::new() };
                CoTaskMemFree(Some(m.0 as _));
                if here {
                    path = p;
                    break;
                }
            }
            if path.is_empty() {
                path = d.GetWallpaper(PCWSTR::null()).map(take).unwrap_or_default();
            }
            if !path.is_empty() && std::path::Path::new(&path).is_file() {
                return Ok(Picture::File(path));
            }
            // Live wallpapers leave a copy of a frame here, and so does Windows itself.
            if let Some(a) = std::env::var_os("APPDATA") {
                let p = std::path::Path::new(&a).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
                if !path.is_empty() && p.is_file() {
                    return Ok(Picture::File(p.to_string_lossy().into_owned()));
                }
            }
            let c = d.GetBackgroundColor()?.0;
            Ok(Picture::Colour(c as u8, (c >> 8) as u8, (c >> 16) as u8))
        }
    };
    read().unwrap_or_else(|_| {
        // DesktopWallpaper COM can be unavailable before Explorer starts or under a replacement shell.
        let path = crate::util::reg_text(windows::Win32::System::Registry::HKEY_CURRENT_USER, r"Control Panel\Desktop", "WallPaper")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_file())
            .or_else(|| std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join(r"Microsoft\Windows\Themes\TranscodedWallpaper")).filter(|p| p.is_file()));
        path.map_or(Picture::Colour(20, 22, 30), |p| Picture::File(p.to_string_lossy().into_owned()))
    })
}

/// The desktop at `w`×`h`, cropped the way Windows fills the screen.
pub fn pixels(p: &Picture, w: u32, h: u32) -> Pixels {
    let plain = |r: u8, g: u8, b: u8| Pixels { w, h, bgra: [b, g, r, 255].repeat((w * h) as usize) };
    match p {
        Picture::Colour(r, g, b) => plain(*r, *g, *b),
        Picture::File(f) => match image::still(f, w.max(h) * 2) {
            Ok(i) => crop(&i, w, h),
            Err(_) => plain(20, 22, 30),
        },
    }
}
fn crop(i: &Pixels, w: u32, h: u32) -> Pixels {
    let k = (w as f32 / i.w as f32).max(h as f32 / i.h as f32);
    let (sw, sh) = ((w as f32 / k) as u32, (h as f32 / k) as u32);
    let (x, y) = ((i.w - sw.min(i.w)) / 2, (i.h - sh.min(i.h)) / 2);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for r in 0..h {
        let sy = (y + (r as f32 / k) as u32).min(i.h - 1);
        for c in 0..w {
            let sx = (x + (c as f32 / k) as u32).min(i.w - 1);
            let at = ((sy * i.w + sx) * 4) as usize;
            out.extend_from_slice(&i.bgra[at..at + 4]);
        }
    }
    Pixels { w, h, bgra: out }
}

pub fn set(path: &str) -> bool {
    if engine::is_one(path) {
        return engine::open(path);
    }
    let done = unsafe { desktop().and_then(|d| d.SetWallpaper(PCWSTR::null(), &HSTRING::from(path))).is_ok() };
    if done && engine::running() {
        engine::close();
    }
    done
}

/// Where Windows keeps which picture it shows, on each screen.
const KEPT: &str = r"Control Panel\Desktop";
const NAMES: [&str; 7] = ["WallPaper", "WallpaperStyle", "TranscodedImageCache", "TranscodedImageCache_000", "TranscodedImageCache_001", "TranscodedImageCache_002", "TranscodedImageCache_003"];
/// Several values are written for one change. This long without another one, and it is over.
const QUIET: Duration = Duration::from_millis(300);

/// Tells of every other picture. Windows sends a message as well, but with that alone a change can be missed.
pub fn watch(post: Post<()>) {
    engine::watch(post.clone());
    util::thread("wallpaper changes", move || {
        follow(KEPT, || {
            post(());
            true
        })
    });
}
/// Until `changed` says that it is enough.
fn follow(path: &str, mut changed: impl FnMut() -> bool) {
    let look = || NAMES.map(|n| util::reg_bytes(HKEY_CURRENT_USER, path, n));
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path), None, KEY_NOTIFY, &mut key).is_err() {
            return;
        }
        if let Ok(event) = CreateEventW(None, false, false, None) {
            // Asked before looking, so nothing in between is missed.
            let ask = || RegNotifyChangeKeyValue(key, false, REG_NOTIFY_CHANGE_LAST_SET, Some(event), true).is_ok();
            let mut on = ask();
            let mut was = look();
            while on && WaitForSingleObject(event, INFINITE) == WAIT_OBJECT_0 {
                on = ask();
                while on && WaitForSingleObject(event, QUIET.as_millis() as u32) == WAIT_OBJECT_0 {
                    on = ask();
                }
                // Other settings live here too.
                let now = look();
                if now != was {
                    was = now;
                    if !changed() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(event);
        }
        let _ = RegCloseKey(key);
    }
}

/// What there is to choose from: those of Wallpaper Engine while it runs, and then pictures.
pub fn choices(folder: &str, max: usize) -> Vec<Choice> {
    let mut v = engine::all();
    v.extend(pictures(folder, max).into_iter().map(Choice::from));
    v.truncate(max);
    v
}
/// Pictures to choose from: next to the current one, in Pictures\Wallpapers, and the ones that come with Windows.
fn pictures(folder: &str, max: usize) -> Vec<String> {
    let mut dirs = vec![];
    let mut out: Vec<String> = vec![];
    if !folder.is_empty() {
        dirs.push(std::path::PathBuf::from(folder));
    } else if let Picture::File(f) = under(0, 0) {
        // What lies beside a screenshot is other screenshots.
        let shots = crate::apps::screenshots();
        match std::path::Path::new(&f).parent().filter(|p| !p.ends_with("Themes")) {
            Some(p) if shots.as_deref() != Some(p) => dirs.push(p.to_path_buf()),
            Some(_) => out.push(f),
            None => {}
        }
    }
    if !folder.is_empty() {
    } else if let Some(h) = std::env::var_os("USERPROFILE") {
        dirs.push(std::path::Path::new(&h).join(r"Pictures\Wallpapers"));
    }
    if let Some(w) = std::env::var_os("WINDIR").filter(|_| folder.is_empty()) {
        let web = std::path::Path::new(&w).join(r"Web\Wallpaper");
        dirs.extend(std::fs::read_dir(web).into_iter().flatten().flatten().map(|d| d.path()));
    }
    for d in dirs {
        let mut v: Vec<_> = std::fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|e| ["jpg", "jpeg", "png", "bmp", "webp", "jxl"].contains(&e.to_string_lossy().to_lowercase().as_str())))
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        v.sort();
        for p in v {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out.truncate(max);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn another_picture_is_told_of_once_and_other_settings_are_not() {
        let key = format!(r"Software\Zerolestia.TestWallpaper{}", std::process::id());
        let set = |name: &str, v: &str| util::reg_set_text(HKEY_CURRENT_USER, &key, name, v).unwrap();
        set("WallPaper", "old.jpg");
        let (tx, rx) = channel();
        let path = key.clone();
        let t = std::thread::spawn(move || {
            let mut n = 0;
            follow(&path, || {
                n += 1;
                let _ = tx.send(n);
                n < 3
            })
        });
        std::thread::sleep(Duration::from_millis(300));
        set("CursorBlinkRate", "530");
        assert!(rx.recv_timeout(Duration::from_millis(900)).is_err(), "not a picture");
        for n in 1..=3 {
            set("WallPaper", &format!("new {n}.jpg"));
            set("TranscodedImageCache", &format!("copy {n}"));
            assert_eq!(rx.recv_timeout(Duration::from_secs(5)), Ok(n));
            if n < 3 {
                assert!(rx.recv_timeout(Duration::from_millis(600)).is_err(), "one change, one word");
            }
        }
        t.join().unwrap();
        util::reg_delete_tree(HKEY_CURRENT_USER, &key);
    }
}
