//! Writes `runs.txt` in the data folder (see `smooth_core::diary`). Sent nowhere.
use smooth_core::diary;
use smooth_platform::util;
use std::io::Write;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::*;

fn path() -> std::path::PathBuf {
    util::data_dir().join("runs.txt")
}
/// Added at the end, because the guard of one copy may write while the next one starts.
pub fn note(what: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(path()) {
        let _ = f.write_all(diary::line(util::local_now(), what).as_bytes());
    }
}
pub fn started() {
    if let Some(t) = std::fs::read_to_string(path()).ok().and_then(|t| diary::trimmed(&t)) {
        let _ = smooth_core::store::write_atomic(&path(), t.as_bytes());
    }
    note(&format!("started {}", env!("CARGO_PKG_VERSION")));
}
/// What this process has taken so far.
pub fn cost() -> String {
    let s = |t: FILETIME| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 1e7;
    let (mut from, mut end, mut kernel, mut user) = Default::default();
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    let now = unsafe {
        let p = GetCurrentProcess();
        let _ = GetProcessTimes(p, &mut from, &mut end, &mut kernel, &mut user);
        let _ = GetProcessMemoryInfo(p, &mut m as *mut _ as _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
        windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime()
    };
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    diary::cost(s(now) - s(from), s(kernel) + s(user), cores, m.PrivateUsage as u64, m.PeakPagefileUsage as u64)
}
