//! Asks winget and Scoop which programs have a newer version. Nothing is changed.
use smooth_core::updates::{self, Update};
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};

/// The answer of a program nobody sees, unless it takes too long.
fn answer(program: &str, args: &[&str], most: Duration) -> Option<String> {
    let mut p = Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0).spawn().ok()?;
    let mut out = p.stdout.take()?;
    // Read next to it: a full pipe would hold it up for ever.
    let text = std::thread::spawn(move || {
        let mut b = vec![];
        let _ = out.read_to_end(&mut b);
        b
    });
    let end = Instant::now() + most;
    loop {
        match p.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(100)),
            _ => {
                let _ = p.kill();
                let _ = p.wait();
                return None;
            }
        }
    }
    Some(String::from_utf8_lossy(&text.join().ok()?).into_owned())
}

/// `None`: there is nobody to ask.
pub fn pending() -> Option<Vec<Update>> {
    // It asks nothing back: whoever never agreed to its terms is not asked to here.
    let winget = answer("winget", &["upgrade", "--disable-interactivity"], Duration::from_secs(90)).map(|t| updates::winget(&t));
    let scoop = scoop_folder().map(|d| scoop(&d));
    if winget.is_none() && scoop.is_none() {
        return None;
    }
    let mut all: Vec<Update> = winget.into_iter().chain(scoop).flatten().collect();
    all.sort_by_key(|u| u.name.to_lowercase());
    Some(all)
}
fn scoop_folder() -> Option<PathBuf> {
    let d = std::env::var_os("SCOOP").map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("USERPROFILE")?).join("scoop")))?;
    d.join("apps").is_dir().then_some(d)
}
/// Compares what is installed with the buckets as they were when Scoop last fetched them.
fn scoop(dir: &Path) -> Vec<Update> {
    let Ok(apps) = std::fs::read_dir(dir.join("apps")) else { return vec![] };
    let look = |app: &str| {
        let current = dir.join("apps").join(app).join("current");
        let info: String = std::fs::read_to_string(current.join("install.json")).ok()?;
        let bucket = updates::bucket(&info)?;
        let here = dir.join("buckets").join(bucket);
        let offered = [here.join("bucket"), here].into_iter().find_map(|d| std::fs::read_to_string(d.join(format!("{app}.json"))).ok())?;
        updates::scoop(app, &std::fs::read_to_string(current.join("manifest.json")).ok()?, &offered)
    };
    apps.flatten().filter_map(|e| look(&e.file_name().to_string_lossy())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scoop_is_read_from_its_folders() {
        let d = std::env::temp_dir().join(format!("zl-scoop-{}", std::process::id()));
        let put = |p: &str, t: &str| {
            let f = d.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, t).unwrap();
        };
        for (app, now, next) in [("git", "2.1", "2.2"), ("jq", "1.7", "1.7")] {
            put(&format!("apps/{app}/current/manifest.json"), &format!(r#"{{"version":"{now}"}}"#));
            put(&format!("apps/{app}/current/install.json"), r#"{"bucket":"main","architecture":"64bit"}"#);
            put(&format!("buckets/main/bucket/{app}.json"), &format!(r#"{{"version":"{next}"}}"#));
        }
        put("apps/own/current/manifest.json", r#"{"version":"1"}"#);
        let v = scoop(&d);
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(v.iter().map(|u| (u.id.as_str(), u.next.as_str())).collect::<Vec<_>>(), [("git", "2.2")]);
    }
    #[test]
    fn a_program_that_hangs_is_not_waited_for() {
        let t = Instant::now();
        assert_eq!(answer("ping", &["-n", "20", "127.0.0.1"], Duration::from_millis(400)), None);
        assert!(t.elapsed() < Duration::from_secs(5));
        assert!(answer("cmd", &["/c", "echo hello"], Duration::from_secs(20)).unwrap().contains("hello"));
        assert_eq!(answer("there-is-no-such-program", &[], Duration::from_secs(1)), None);
    }
    /// Takes seconds and goes online: `cargo test -p smooth-platform updates -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn what_is_pending_here() {
        let t = Instant::now();
        println!("{:#?} {:?}", pending(), t.elapsed());
    }
}
