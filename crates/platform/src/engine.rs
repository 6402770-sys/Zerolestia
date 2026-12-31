//! Wallpaper Engine, for those who have it: it covers the picture of Windows with one of its own.
use crate::util;
use crate::wallpaper::Choice;
use crate::Post;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::Win32::UI::WindowsAndMessaging::*;

/// It lays windows over the desktop: `WPELiveWallpaper` for a page, `WPEVideoWallpaper` for a film, and so on.
fn live(title: &str) -> bool {
    title.starts_with("WPE") && title.ends_with("Wallpaper")
}
const PROJECT: &str = "project.json";
const NO_WINDOW: u32 = 0x0800_0000;

fn program() -> Option<PathBuf> {
    util::reg_text(HKEY_CURRENT_USER, r"Software\WallpaperEngine", "installPath").map(PathBuf::from).filter(|p| p.is_file())
}
pub fn running() -> bool {
    unsafe { FindWindowW(w!("WPETrayWindow"), None).is_ok() }
}
/// Does one of its wallpapers cover this point of the desktop?
fn covers(x: i32, y: i32) -> bool {
    struct Look(i32, i32, bool);
    unsafe extern "system" fn child(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            let look = &mut *(l.0 as *mut Look);
            if IsWindowVisible(h).as_bool() && live(&crate::wins::title(h.0 as isize)) {
                let mut r = RECT::default();
                let _ = GetWindowRect(h, &mut r);
                look.2 |= look.0 >= r.left && look.0 < r.right && look.1 >= r.top && look.1 < r.bottom;
            }
            (!look.2).into()
        }
    }
    unsafe extern "system" fn top(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            if matches!(crate::wins::class_of(h.0 as isize).as_str(), "Progman" | "WorkerW") {
                let _ = EnumChildWindows(Some(h), Some(child), l);
            }
            (!(*(l.0 as *const Look)).2).into()
        }
    }
    let mut look = Look(x, y, false);
    unsafe {
        let _ = EnumWindows(Some(top), LPARAM(&mut look as *mut _ as isize));
    }
    look.2
}

/// The `project.json` of the wallpaper at a point of the desktop, if it is one of these.
pub fn current(x: i32, y: i32) -> Option<String> {
    if !running() || !covers(x, y) {
        return None;
    }
    let config = std::fs::read_to_string(program()?.with_file_name("config.json")).ok()?;
    let screen = util::monitors().iter().position(|m| x >= m.x && x < m.x + m.w && y >= m.y && y < m.y + m.h).unwrap_or(0);
    let file = smooth_core::engine::chosen(&config, &std::env::var("USERNAME").unwrap_or_default(), screen)?;
    let project = Path::new(&file).with_file_name(PROJECT);
    // A film from anywhere on the disk can be one as well, without all this.
    project.is_file().then(|| project.to_string_lossy().into_owned())
}
pub fn is_one(path: &str) -> bool {
    Path::new(path).file_name().is_some_and(|n| n.eq_ignore_ascii_case(PROJECT))
}
pub fn read(project: &Path) -> Option<Choice> {
    let p = smooth_core::engine::project(&std::fs::read_to_string(project).ok()?)?;
    let picture = project.with_file_name(p.preview);
    let name = if p.title.is_empty() { project.parent()?.file_name()?.to_string_lossy().into_owned() } else { p.title };
    picture.is_file().then(|| Choice { path: project.to_string_lossy().into_owned(), name, picture: picture.to_string_lossy().into_owned() })
}
/// Those that were subscribed to and those the user made, by name. None while it is not running: nobody else can show them.
pub fn all() -> Vec<Choice> {
    let Some(home) = program().filter(|_| running()).and_then(|p| Some(p.parent()?.to_path_buf())) else { return vec![] };
    let steam = home.parent().and_then(Path::parent).map(|p| p.join(r"workshop\content\431960"));
    let mut v: Vec<Choice> = steam
        .into_iter()
        .chain([home.join(r"projects\myprojects")])
        .flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten())
        .filter_map(|d| read(&d.path().join(PROJECT)))
        .collect();
    v.sort_by_cached_key(|c| c.name.to_lowercase());
    v
}

fn tell(args: &[&str]) -> bool {
    program().is_some_and(|p| std::process::Command::new(p).args(args).creation_flags(NO_WINDOW).spawn().is_ok())
}
/// Show it on every screen.
pub fn open(project: &str) -> bool {
    (0..util::monitors().len().max(1)).all(|n| tell(&["-control", "openWallpaper", "-file", project, "-monitor", &n.to_string()]))
}
/// Let the picture of Windows be seen again.
pub fn close() -> bool {
    tell(&["-control", "closeWallpaper"])
}

/// Tells of another wallpaper, and of it starting and leaving. Nothing at all for those who do not have it.
pub fn watch(post: Post<()>) {
    let Some(config) = program().map(|p| p.with_file_name("config.json")) else { return };
    util::thread("wallpaper engine", move || {
        let look = || {
            let (x, y) = util::monitors().first().map_or((0, 0), |m| (m.x + m.w / 2, m.y + m.h / 2));
            let time = std::fs::metadata(&config).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
            (time, running() && covers(x, y))
        };
        let Some(dir) = config.parent() else { return };
        let Ok(changes) = (unsafe { FindFirstChangeNotificationW(&HSTRING::from(dir), false, FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME) }) else { return };
        let mut was = look();
        // It starts with Windows as we do; later that it comes or goes is rare.
        let mut wait = Duration::from_secs(3);
        loop {
            let r = unsafe { WaitForSingleObject(changes, wait.as_millis() as u32) };
            if r == WAIT_OBJECT_0 {
                // It writes the file anew, which takes more than one step.
                std::thread::sleep(Duration::from_millis(400));
                if unsafe { FindNextChangeNotification(changes) }.is_err() {
                    break;
                }
            } else if r != WAIT_TIMEOUT {
                break;
            }
            let now = look();
            // A window may come a little later than the file.
            wait = if now != was { Duration::from_secs(3) } else { (wait * 3 / 2).min(Duration::from_secs(30)) };
            if now != was {
                was = now;
                post(());
            }
        }
        let _ = unsafe { FindCloseChangeNotification(changes) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_windows_have_one_kind_of_name() {
        assert!(live("WPELiveWallpaper") && live("WPEVideoWallpaper"));
        assert!(!live("WPETrayWindow") && !live("") && !live("My Wallpaper"));
    }
    #[test]
    fn a_folder_of_the_workshop_is_a_wallpaper() {
        let dir = std::env::temp_dir().join(format!("zerolestia engine {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let at = dir.join(PROJECT);
        std::fs::write(&at, r#"{"title":"Rain","preview":"preview.jpg"}"#).unwrap();
        assert_eq!(read(&at), None, "without its picture there is nothing to show");
        std::fs::write(dir.join("preview.jpg"), "x").unwrap();
        let c = read(&at).unwrap();
        assert_eq!((c.name.as_str(), c.path.as_str()), ("Rain", at.to_str().unwrap()));
        assert!(is_one(&c.path) && !is_one(&c.picture));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
