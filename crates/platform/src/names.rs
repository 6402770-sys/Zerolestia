//! The names of everything on the disks, kept in a file and not in memory. All folders are read once; after that the
//! journal Windows keeps of every change says which of them to read again. Neither needs an administrator.
//!
//! `files.idx` holds it all, `files.new` the folders that have changed since, whole. Both are text:
//!
//! ```text
//! !names 1 a 13380000000            version, all of the PC or only the user's folder, when it was made
//! !disk C 1dd2dae93c95ed3 24409547  how far its journal has been read
//! >1C:\Users\me\AppData             a folder, after a digit: whose it is, see `Rules::enter`
//! d1Bc_xLocal                       what is in it: file or folder, when it was written, name
//! ```
use crate::files::Hit;
use smooth_core::class::Class;
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Mutex, RwLock};
use std::time::Duration;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Ioctl::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::IO::DeviceIoControl;

/// Where to look.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scope {
    /// Every disk, with all that is hidden. Otherwise only what can be seen in the user's own folder.
    pub all: bool,
    /// Folders that are left out.
    pub skip: Vec<String>,
}
static SCOPE: Mutex<Scope> = Mutex::new(Scope { all: false, skip: vec![] });
/// Held while a file is replaced: one that is being read cannot be.
static FILES: RwLock<()> = RwLock::new(());
static READING: AtomicBool = AtomicBool::new(false);

pub fn set_scope(mut s: Scope) {
    s.skip.iter_mut().for_each(|p| *p = p.trim().replace('/', "\\").trim_end_matches('\\').into());
    s.skip.retain(|p| !p.is_empty() && !p.contains(['\n', '\r']));
    *SCOPE.lock().unwrap() = s;
}
pub fn everywhere() -> bool {
    SCOPE.lock().unwrap().all
}
fn index() -> Option<Index> {
    Some(Index { dir: crate::util::data_dir(), rules: Rules::new(SCOPE.lock().unwrap().clone())?, large: LARGE })
}

/// Catch up with the disks, in the background.
pub fn warm() {
    if READING.swap(true, SeqCst) {
        return;
    }
    crate::util::thread("file names", || {
        // What is asked for may change while it is being read.
        while let Some(i) = index() {
            let _ = i.renew();
            if *SCOPE.lock().unwrap() == i.rules.scope {
                break;
            }
        }
        READING.store(false, SeqCst);
    });
}
/// The files and folders whose names contain every word, the best first: up to `max` of every class, or of one of them.
/// Of one class also without a word: the latest that are the user's own. `None` until the names have been read.
pub fn find(query: &str, max: usize, class: Class) -> Option<Vec<Hit>> {
    index()?.find(query, max, class)
}

// ---- Which folders, and whose they are ----

/// Hidden and system.
const HIDDEN: u32 = 0x2 | 0x4;
const FOLDER: u32 = 0x10;
/// Full of what nobody has made by hand.
const OWN: [&str; 4] = ["AppData", "node_modules", "Start Menu", "__pycache__"];

struct Rules {
    scope: Scope,
    roots: Vec<String>,
    home: String,
    /// Windows and the programs.
    system: Vec<String>,
}
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.eq_ignore_ascii_case(b) || !(a.is_ascii() && b.is_ascii()) && a.to_lowercase() == b.to_lowercase()
}
fn within(path: &str, dir: &str) -> bool {
    path.len() == dir.len() && same(path, dir) || path.as_bytes().get(dir.len()) == Some(&b'\\') && path.get(..dir.len()).is_some_and(|p| same(p, dir))
}
fn up(path: &str) -> Option<(&str, &str)> {
    path.rsplit_once('\\')
}
/// The root of a disk is written `C:`, which in the calls of Windows means something else.
fn real(dir: &str) -> PathBuf {
    PathBuf::from(if dir.ends_with(':') { format!("{dir}\\") } else { dir.into() })
}
impl Rules {
    fn new(scope: Scope) -> Option<Rules> {
        let home = std::env::var("USERPROFILE").ok().filter(|h| !h.is_empty())?;
        let roots = if scope.all { crate::stats::fixed().into_iter().map(|d| format!("{d}:")).collect() } else { vec![home.clone()] };
        let system = ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"].iter().filter_map(|v| std::env::var(v).ok()).collect();
        Some(Rules { scope, roots, home, system })
    }
    fn own(&self, name: &str, attributes: u32) -> bool {
        attributes & HIDDEN != 0 || name.starts_with('.') || OWN.iter().any(|o| name.eq_ignore_ascii_case(o))
    }
    /// Whose things are in a folder: 0 the user's, 1 what programs keep in the user's folder, 2 those of Windows and of
    /// the programs. 3 what Windows keeps twice. Never less than in the folder around it. `None`: it is left out.
    fn enter(&self, around: u8, path: &str, name: &str, attributes: u32) -> Option<u8> {
        if name.eq_ignore_ascii_case("$Recycle.Bin") || self.scope.skip.iter().any(|s| same(s, path)) {
            return None;
        }
        let own = self.own(name, attributes);
        if !self.scope.all {
            return (!own).then_some(0);
        }
        let others = || up(&self.home).is_some_and(|h| up(path).is_some_and(|p| same(p.0, h.0))) && !same(path, &self.home) && !name.eq_ignore_ascii_case("Public");
        Some(around.max(match own {
            _ if name.eq_ignore_ascii_case("WinSxS") => 3,
            true => self.programs(path),
            false if self.system.iter().any(|s| same(s, path)) || others() => 2,
            false => 0,
        }))
    }
    fn programs(&self, path: &str) -> u8 {
        if within(path, &self.home) { 1 } else { 2 }
    }
    /// The same for a folder anywhere.
    fn place(&self, path: &str, known: &mut HashMap<String, Option<u8>>) -> Option<u8> {
        if let Some(t) = known.get(path) {
            return *t;
        }
        let t = if self.roots.iter().any(|r| same(r, path)) {
            Some(0)
        } else {
            up(path).and_then(|(dir, name)| {
                let around = self.place(dir, known)?;
                let m = std::fs::symlink_metadata(path).ok().filter(|m| m.is_dir())?;
                let t = self.enter(around, path, name, m.file_attributes())?;
                match Path::new(path).join(TAG).is_file() {
                    true => self.scope.all.then(|| t.max(self.programs(path))),
                    false => Some(t),
                }
            })
        };
        known.insert(path.into(), t);
        t
    }
    /// Write down what is in one folder, and which folders to go on with. False if it cannot be read.
    fn list(&self, dir: &str, whose: u8, out: &mut String, under: &mut Vec<(String, u8)>) -> bool {
        let Ok(entries) = std::fs::read_dir(real(dir)) else { return false };
        let (head, first) = (out.len(), under.len());
        out.push('>');
        out.push((b'0' + whose) as char);
        out.push_str(dir);
        out.push('\n');
        let mut tagged = false;
        for e in entries.flatten() {
            let Ok(m) = e.metadata() else { continue };
            let (name, a) = (e.file_name().to_string_lossy().into_owned(), m.file_attributes());
            // Windows allows neither in a name, but does not check.
            if name.bytes().any(|b| b < 32 || b == b'>') {
                continue;
            }
            let folder = a & FOLDER != 0;
            let own = self.own(&name, a) || !folder && crate::files::junk(&name);
            if own && !self.scope.all {
                continue;
            }
            // Links are not followed, they can go round in circles.
            if m.is_dir() {
                let path = format!("{dir}\\{name}");
                let Some(t) = self.enter(whose, &path, &name, a) else { continue };
                under.push((path, t));
            }
            tagged |= name == TAG;
            out.push(match (folder, own) { (true, true) => 'D', (true, false) => 'd', (false, true) => 'F', (false, false) => 'f' });
            for d in stamp(m.last_write_time()) {
                out.push(d as char);
            }
            out.push_str(&name);
            out.push('\n');
        }
        if tagged && self.scope.all {
            let t = whose.max(self.programs(dir));
            out.replace_range(head + 1..head + 2, &t.to_string());
            under[first..].iter_mut().for_each(|u| u.1 = u.1.max(t));
        } else if tagged {
            out.truncate(head);
            under.truncate(first);
        }
        true
    }
}
/// In folders that say they only hold what can be made again, such as `target` of Rust.
const TAG: &str = "CACHEDIR.TAG";

/// Minutes, in digits that sort like the time they stand for.
fn stamp(filetime: u64) -> [u8; 5] {
    const DIGITS: &[u8; 64] = b"-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz";
    let m = filetime / 600_000_000;
    [24, 18, 12, 6, 0].map(|s| DIGITS[(m >> s & 63) as usize])
}

// ---- The journal of a disk ----

struct Disk(HANDLE);
impl Drop for Disk {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
const SHARE: FILE_SHARE_MODE = FILE_SHARE_MODE(FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0);
#[derive(Default)]
struct Changes {
    /// Folders in which something was written, made, renamed or deleted, by their number on the disk.
    list: HashSet<u64>,
    /// Folders that came from somewhere else, with all that is in them.
    walk: HashSet<u64>,
    next: i64,
}
impl Disk {
    fn open(root: &str) -> Option<Disk> {
        let root = HSTRING::from(real(root).as_os_str());
        unsafe { CreateFileW(&root, FILE_READ_ATTRIBUTES.0, SHARE, None, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, None).ok().map(Disk) }
    }
    /// Its number, the oldest entry it still has, and where the next one will be.
    fn journal(&self) -> Option<(u64, i64, i64)> {
        let (mut j, mut n) = (USN_JOURNAL_DATA_V0::default(), 0);
        unsafe { DeviceIoControl(self.0, FSCTL_QUERY_USN_JOURNAL, None, 0, Some(&mut j as *mut _ as _), size_of_val(&j) as u32, Some(&mut n), None).ok()? };
        Some((j.UsnJournalID, j.FirstUsn, j.NextUsn))
    }
    /// What has happened since. `None` if the journal does not go back that far.
    fn changes(&self, id: u64, since: i64) -> Option<Changes> {
        let (now, first, _) = self.journal()?;
        if now != id || since < first {
            return None;
        }
        const WHAT: u32 = USN_REASON_DATA_OVERWRITE | USN_REASON_DATA_EXTEND | USN_REASON_DATA_TRUNCATION | USN_REASON_FILE_CREATE | USN_REASON_FILE_DELETE | USN_REASON_RENAME_OLD_NAME | USN_REASON_RENAME_NEW_NAME;
        let mut ask = READ_USN_JOURNAL_DATA_V0 { StartUsn: since, ReasonMask: WHAT, UsnJournalID: id, ..Default::default() };
        let (mut buf, mut n) = (vec![0u64; 8 << 10], 0u32);
        let mut out = Changes::default();
        loop {
            // The names are left out, since they may be of files the user must not know about.
            unsafe {
                DeviceIoControl(self.0, FSCTL_READ_UNPRIVILEGED_USN_JOURNAL, Some(&ask as *const _ as _), size_of_val(&ask) as u32, Some(buf.as_mut_ptr() as _), size_of_val(&buf[..]) as u32, Some(&mut n), None).ok()?;
            }
            let b = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, (n as usize).min(size_of_val(&buf[..]))) };
            ask.StartUsn = buf[0] as i64;
            out.next = ask.StartUsn;
            let mut rest = b.get(8..).unwrap_or_default();
            if rest.is_empty() {
                return Some(out);
            }
            const HEAD: usize = std::mem::offset_of!(USN_RECORD_V2, FileName);
            while rest.len() >= HEAD {
                let r = unsafe { (rest.as_ptr() as *const USN_RECORD_V2).read_unaligned() };
                if r.MajorVersion == 2 {
                    out.list.insert(r.ParentFileReferenceNumber);
                    if r.FileAttributes & FOLDER != 0 && r.Reason & USN_REASON_RENAME_NEW_NAME != 0 {
                        out.walk.insert(r.FileReferenceNumber);
                    } else if r.FileAttributes & FOLDER != 0 && r.Reason & USN_REASON_FILE_CREATE != 0 {
                        out.list.insert(r.FileReferenceNumber);
                    }
                }
                rest = rest.get((r.RecordLength as usize).max(HEAD)..).unwrap_or_default();
            }
        }
    }
    /// Where the folder with this number is now, if it still is.
    fn path(&self, number: u64) -> Option<String> {
        let id = FILE_ID_DESCRIPTOR { dwSize: size_of::<FILE_ID_DESCRIPTOR>() as u32, Type: FileIdType, Anonymous: FILE_ID_DESCRIPTOR_0 { FileId: number as i64 } };
        let mut w = [0u16; 1024];
        let n = unsafe {
            let f = Disk(OpenFileById(self.0, &id, FILE_READ_ATTRIBUTES.0, SHARE, None, FILE_FLAG_BACKUP_SEMANTICS).ok()?);
            GetFinalPathNameByHandleW(f.0, &mut w, FILE_NAME_NORMALIZED) as usize
        };
        let p = String::from_utf16(w.get(..n).filter(|p| !p.is_empty())?).ok()?;
        Some(p.strip_prefix(r"\\?\")?.trim_end_matches('\\').into())
    }
}

// ---- The files ----

/// A file as if it were in memory. Windows reads what is looked at, and may forget it again.
struct Map(MEMORY_MAPPED_VIEW_ADDRESS, usize);
unsafe impl Sync for Map {}
impl Map {
    fn open(p: &Path) -> Option<Map> {
        use std::os::windows::io::AsRawHandle;
        let f = std::fs::File::open(p).ok()?;
        let len = f.metadata().ok()?.len() as usize;
        unsafe {
            let m = Disk(CreateFileMappingW(HANDLE(f.as_raw_handle()), None, PAGE_READONLY, 0, 0, None).ok()?);
            let at = MapViewOfFile(m.0, FILE_MAP_READ, 0, 0, 0);
            (!at.Value.is_null()).then_some(Map(at, len))
        }
    }
}
impl std::ops::Deref for Map {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.0.Value as *const u8, self.1) }
    }
}
impl Drop for Map {
    fn drop(&mut self) {
        unsafe {
            let _ = UnmapViewOfFile(self.0);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Head {
    scope: Scope,
    /// When the large file was made; the small one belongs to the large one with the same time.
    made: u64,
    /// Letter, number of the journal, how far it was read. No number: this disk has none.
    disks: Vec<(String, u64, i64)>,
}
impl Head {
    fn read(p: &Path) -> Option<Head> {
        let mut h = Head::default();
        let mut known = false;
        for l in BufReader::new(std::fs::File::open(p).ok()?).lines() {
            let l = l.ok()?;
            let Some(l) = l.strip_prefix('!') else { break };
            let (what, rest) = l.split_once(' ')?;
            let mut parts = rest.split(' ');
            match what {
                "names" if parts.next() == Some("1") => {
                    known = true;
                    h.scope.all = parts.next()? == "a";
                    h.made = parts.next()?.parse().ok()?;
                }
                "skip" => h.scope.skip.push(rest.into()),
                "disk" => h.disks.push((parts.next()?.into(), u64::from_str_radix(parts.next()?, 16).ok()?, parts.next()?.parse().ok()?)),
                _ => return None,
            }
        }
        known.then_some(h)
    }
    fn write(&self, out: &mut impl Write) -> std::io::Result<()> {
        writeln!(out, "!names 1 {} {}", if self.scope.all { 'a' } else { 'h' }, self.made)?;
        for s in &self.scope.skip {
            writeln!(out, "!skip {s}")?;
        }
        for (d, id, next) in &self.disks {
            writeln!(out, "!disk {d} {id:x} {next}")?;
        }
        Ok(())
    }
}
/// The folders of a file, each with its line and all that is in it.
fn blocks(text: &[u8]) -> impl Iterator<Item = (&str, &str)> {
    let mut at = text.iter().position(|b| *b == b'>').unwrap_or(text.len());
    std::iter::from_fn(move || {
        while at < text.len() {
            let end = text[at + 1..].iter().position(|b| *b == b'>').map_or(text.len(), |n| at + 1 + n);
            let block = std::str::from_utf8(&text[at..end]);
            at = end;
            if let Some((b, path)) = block.ok().and_then(|b| Some((b, b.lines().next()?.get(2..)?))) {
                return Some((path, b));
            }
        }
        None
    })
}
/// The folders named in a block.
fn folders(block: &str) -> HashSet<&str> {
    block.lines().filter(|l| l.starts_with(['d', 'D'])).filter_map(|l| l.get(6..)).collect()
}

struct Index {
    dir: PathBuf,
    rules: Rules,
    /// With more than this in the small file it goes into the large one.
    large: usize,
}
const LARGE: usize = 4 << 20;

impl Index {
    fn all(&self) -> PathBuf {
        self.dir.join("files.idx")
    }
    fn new(&self) -> PathBuf {
        self.dir.join("files.new")
    }
    /// Write a file and put it where the old one was.
    fn put(&self, to: &Path, write: impl FnOnce(&mut BufWriter<std::fs::File>) -> std::io::Result<()>) -> std::io::Result<()> {
        let part = to.with_extension("part");
        let mut w = BufWriter::with_capacity(256 << 10, std::fs::File::create(&part)?);
        write(&mut w)?;
        w.flush()?;
        drop(w);
        let _alone = FILES.write();
        std::fs::rename(&part, to)
    }
    fn renew(&self) -> std::io::Result<()> {
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
        }
        if self.catch_up().is_some() {
            return Ok(());
        }
        // Not again and again, if the journal is too short for all that goes on.
        let age = std::fs::metadata(self.all()).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        let usable = Head::read(&self.all()).is_some_and(|h| h.scope == self.rules.scope);
        if usable && age.is_some_and(|a| a < Duration::from_secs(600)) {
            return Ok(());
        }
        // The disk is for everybody else first.
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN);
        }
        let done = self.start_over();
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_END);
        }
        done
    }
    fn start_over(&self) -> std::io::Result<()> {
        // From before the first folder is read, so that nothing falls in between.
        let disks = self.disks().into_iter().map(|d| {
            let (id, _, next) = Disk::open(&d).and_then(|d| d.journal()).unwrap_or_default();
            (d, id, next)
        });
        let head = Head { scope: self.rules.scope.clone(), made: crate::util::now() as u64, disks: disks.collect() };
        self.put(&self.all(), |w| {
            head.write(w)?;
            let mut left: Vec<_> = self.rules.roots.iter().rev().map(|r| (r.clone(), 0)).collect();
            let mut text = String::new();
            while let Some((dir, whose)) = left.pop() {
                text.clear();
                self.rules.list(&dir, whose, &mut text, &mut left);
                w.write_all(text.as_bytes())?;
            }
            Ok(())
        })?;
        let _ = std::fs::remove_file(self.new());
        Ok(())
    }
    /// `C:` for each disk there is something to read on.
    fn disks(&self) -> Vec<String> {
        let mut d: Vec<String> = self.rules.roots.iter().filter_map(|r| r.get(..2)).map(str::to_uppercase).collect();
        d.dedup();
        d
    }
    /// Read again what has changed. `None` if everything has to be.
    fn catch_up(&self) -> Option<()> {
        let old = Head::read(&self.all()).filter(|h| h.scope == self.rules.scope)?;
        let mut head = Head::read(&self.new()).filter(|h| h.scope == old.scope && h.made == old.made).unwrap_or(old);
        let mut news: Vec<(Disk, Changes)> = vec![];
        for d in self.disks() {
            let (_, id, next) = head.disks.iter_mut().find(|x| x.0 == d)?;
            if *id == 0 {
                // A disk without a journal is read again once a day.
                if crate::util::now() as u64 > head.made + 86400 {
                    return None;
                }
                continue;
            }
            let disk = Disk::open(&d)?;
            let c = disk.changes(*id, *next)?;
            *next = c.next;
            news.push((disk, c));
        }
        if news.iter().all(|n| n.1.list.is_empty() && n.1.walk.is_empty()) {
            return Some(());
        }
        // In the order of their paths, a folder comes before those in it.
        let mut now: BTreeMap<String, String> = BTreeMap::new();
        if Head::read(&self.new()).is_some_and(|h| h.made == head.made) {
            now.extend(blocks(&Map::open(&self.new())?).map(|(p, b)| (p.to_string(), b.to_string())));
        }
        let mut known = HashMap::new();
        for (disk, c) in &news {
            for n in c.list.iter().chain(&c.walk) {
                let Some(path) = disk.path(*n) else { continue };
                let Some(whose) = self.rules.place(&path, &mut known) else {
                    now.remove(&path);
                    continue;
                };
                let mut left = vec![(path, whose)];
                while let Some((dir, whose)) = left.pop() {
                    let (mut text, mut under) = (String::new(), vec![]);
                    self.rules.list(&dir, whose, &mut text, &mut under);
                    if c.walk.contains(n) {
                        left.append(&mut under);
                    }
                    if text.is_empty() { now.remove(&dir) } else { now.insert(dir, text) };
                }
            }
        }
        let inside: HashMap<&str, HashSet<&str>> = now.iter().map(|(p, b)| (p.as_str(), folders(b))).collect();
        // Its folder has been read again, and it is not there any more.
        let left = |p: &str| up(p).is_some_and(|(d, n)| inside.get(d).is_some_and(|f| !f.contains(n)));
        let mut gone: HashSet<&str> = HashSet::new();
        for p in now.keys() {
            if left(p) || up(p).is_some_and(|u| gone.contains(u.0)) {
                gone.insert(p);
            }
        }
        let fresh = || now.iter().filter(|(p, _)| !gone.contains(p.as_str()));
        if fresh().map(|b| b.1.len()).sum::<usize>() < self.large {
            return self.put(&self.new(), |w| {
                head.write(w)?;
                fresh().try_for_each(|(_, b)| w.write_all(b.as_bytes()))
            }).ok();
        }
        head.made = (crate::util::now() as u64).max(head.made + 1);
        let map = Map::open(&self.all())?;
        let written = self.put_after(&self.all(), map, |w, all| {
            head.write(w)?;
            let (mut away, mut done): (HashSet<&str>, HashSet<&str>) = Default::default();
            for (p, b) in blocks(all) {
                if left(p) || up(p).is_some_and(|u| away.contains(u.0)) {
                    away.insert(p);
                } else if let Some(b) = now.get(p) {
                    done.insert(p);
                    w.write_all(b.as_bytes())?;
                } else {
                    w.write_all(b.as_bytes())?;
                }
            }
            fresh().filter(|(p, _)| !done.contains(p.as_str())).try_for_each(|(_, b)| w.write_all(b.as_bytes()))
        });
        written.ok()?;
        let _ = std::fs::remove_file(self.new());
        Some(())
    }
    /// The same as `put`, made from the file it replaces.
    fn put_after(&self, to: &Path, from: Map, write: impl FnOnce(&mut BufWriter<std::fs::File>, &[u8]) -> std::io::Result<()>) -> std::io::Result<()> {
        self.put(to, move |w| write(w, &from))
    }

    fn find(&self, query: &str, max: usize, class: Class) -> Option<Vec<Hit>> {
        let _reading = FILES.read();
        let all = Head::read(&self.all()).filter(|h| h.scope.all == self.rules.scope.all)?;
        let q = Query::new(query, class);
        if q.words.is_empty() && !class.file() {
            return Some(vec![]);
        }
        let new = Head::read(&self.new()).filter(|h| h.made == all.made).and_then(|_| Map::open(&self.new()));
        let texts: Vec<Map> = new.into_iter().chain(Map::open(&self.all())).collect();
        // Some of them may be gone, and then more are needed.
        for many in [max * 8, max * 512] {
            let mut found: Vec<Found> = texts.iter().flat_map(|t| q.look(t, many)).collect();
            found.sort_by(|a, b| a.key.cmp(&b.key));
            let (mut hits, mut seen): (Vec<Hit>, HashSet<String>) = Default::default();
            // How many of each class there were, and how many of them are still there.
            let (mut had, mut have) = ([0; CLASSES], [0; CLASSES]);
            for f in found {
                let n = f.class as usize;
                had[n] += 1;
                if have[n] == max {
                    continue;
                }
                let path = format!("{}\\{}", f.dir, f.name);
                if self.rules.scope.skip.iter().any(|s| within(&path, s)) || !seen.insert(path.clone()) || std::fs::symlink_metadata(&path).is_err() {
                    continue;
                }
                hits.push(Hit { name: f.name.into(), path, folder: f.folder });
                have[n] += 1;
            }
            if many > max * 8 || had.iter().zip(have).all(|(had, have)| have == max || *had < many) {
                return Some(hits);
            }
        }
        None
    }
}

// ---- Looking ----

/// Smaller is better: the whole name first, wherever it is, then what is the user's, then how well it answers, then the latest.
type Key = (u8, u8, bool, usize, Reverse<[u8; 5]>);
struct Found<'a> {
    key: Key,
    dir: &'a str,
    name: &'a str,
    folder: bool,
    class: Class,
}
const CLASSES: usize = Class::ALL.len();
/// The first `many` of each class.
fn thin(found: &mut Vec<Found>, many: usize) {
    let mut n = [0; CLASSES];
    found.retain(|f| {
        n[f.class as usize] += 1;
        n[f.class as usize] <= many
    });
}
struct Query {
    class: Class,
    whole: String,
    words: Vec<String>,
    /// The longest part without an accent, and how far to go on after each byte that is not its last.
    needle: Vec<u8>,
    skip: [u8; 256],
}
fn lower_into(s: &str, to: &mut String) {
    to.clear();
    if s.is_ascii() {
        to.push_str(s);
        to.make_ascii_lowercase();
    } else {
        to.extend(s.chars().flat_map(char::to_lowercase));
    }
}
/// How well a name answers: the whole of it but for its ending, its beginning, the beginnings of its words, or somewhere inside.
fn rank(name: &str, query: &str, words: &[String]) -> u8 {
    if name.rsplit_once('.').is_some_and(|n| n.0 == query) {
        0
    } else if name.starts_with(query) {
        1
    } else if words.iter().all(|w| name.match_indices(w.as_str()).any(|(i, _)| name[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric()))) {
        2
    } else {
        3
    }
}
impl Query {
    fn new(q: &str, class: Class) -> Query {
        let words: Vec<String> = q.split_whitespace().map(str::to_lowercase).collect();
        let needle: Vec<u8> = words.iter().flat_map(|w| w.split(|c: char| !c.is_ascii())).max_by_key(|p| p.len()).unwrap_or_default().bytes().take(255).collect();
        let mut skip = [needle.len() as u8; 256];
        for (i, b) in needle.iter().enumerate().take(needle.len().saturating_sub(1)) {
            let far = (needle.len() - 1 - i) as u8;
            skip[*b as usize] = far;
            skip[b.to_ascii_uppercase() as usize] = far;
        }
        Query { class, whole: words.join(" "), words, needle, skip }
    }
    /// The next line that may answer: a place in it.
    fn next(&self, text: &[u8], from: usize) -> Option<usize> {
        let n = self.needle.len();
        if n == 0 {
            return (from < text.len()).then_some(from);
        }
        let mut at = from;
        while let Some(part) = text.get(at..at + n) {
            if part[n - 1].to_ascii_lowercase() == self.needle[n - 1] && part.eq_ignore_ascii_case(&self.needle) {
                return Some(at);
            }
            at += self.skip[part[n - 1] as usize] as usize;
        }
        None
    }
    /// The best of a file, on several processors if it is long.
    fn look<'a>(&self, text: &'a [u8], many: usize) -> Vec<Found<'a>> {
        let n = std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 8).min(text.len() / (1 << 20) + 1);
        let mut ends = vec![0];
        for i in 1..n {
            let at = text.len() / n * i;
            ends.push(text[at..].iter().position(|b| *b == b'>').map_or(text.len(), |p| at + p));
        }
        ends.push(text.len());
        let parts: Vec<&[u8]> = ends.windows(2).map(|w| &text[w[0].min(w[1])..w[1]]).collect();
        let Some((first, rest)) = parts.split_first() else { return vec![] };
        std::thread::scope(|s| {
            let others: Vec<_> = rest.iter().map(|p| s.spawn(|| self.look_in(p, many))).collect();
            let mut all = self.look_in(first, many);
            all.extend(others.into_iter().flat_map(|t| t.join().unwrap_or_default()));
            all.sort_by(|a, b| a.key.cmp(&b.key));
            thin(&mut all, many);
            all
        })
    }
    fn look_in<'a>(&self, text: &'a [u8], many: usize) -> Vec<Found<'a>> {
        let mut found: [Vec<Found>; CLASSES] = Default::default();
        let (mut at, mut looked, mut lower) = (0, 0, String::new());
        let (mut dir, mut whose) = ("", 0);
        while let Some(i) = self.next(text, at) {
            let start = text[..i].iter().rposition(|b| *b == b'\n').map_or(0, |p| p + 1);
            let end = text[i..].iter().position(|b| *b == b'\n').map_or(text.len(), |p| i + p);
            at = end + 1;
            let Ok(line) = std::str::from_utf8(&text[start..end]) else { continue };
            let (kind, Some(name)) = (line.as_bytes().first().copied().unwrap_or(b'!'), line.get(6..)) else { continue };
            if matches!(kind, b'>' | b'!') {
                continue;
            }
            let folder = matches!(kind, b'd' | b'D');
            // Without a word it is about what is new, and that is asked of every name there is.
            let class = Class::of(name, folder);
            if !self.class.has(class) || self.words.is_empty() && matches!(kind, b'D' | b'F') {
                continue;
            }
            if !self.words.is_empty() {
                lower_into(name, &mut lower);
                if !self.words.iter().all(|w| lower.contains(w.as_str())) {
                    continue;
                }
            }
            // Its folder is the last one named before it.
            if let Some(p) = text[looked..start].iter().rposition(|b| *b == b'>') {
                let l = &text[looked + p + 1..start];
                let l = &l[..l.iter().position(|b| *b == b'\n').unwrap_or(l.len())];
                (whose, dir) = std::str::from_utf8(l).ok().and_then(|l| Some((l.as_bytes().first()? - b'0', l.get(1..)?))).unwrap_or((3, ""));
            }
            looked = start;
            if self.words.is_empty() && whose != 0 {
                continue;
            }
            let whose = if matches!(kind, b'D' | b'F') { whose.max(1) } else { whose };
            let time = Reverse(line.as_bytes()[1..6].try_into().unwrap_or_default());
            // Of one or two letters there are too many to call it a find.
            let key = if self.words.is_empty() {
                (0, 0, false, 0, time)
            } else if lower == self.whole && (whose == 0 || self.whole.chars().count() > 2) {
                (0, whose, !folder, dir.matches('\\').count(), time)
            } else {
                (1 + whose, rank(&lower, &self.whole, &self.words), false, 0, time)
            };
            let found = &mut found[class as usize];
            if found.len() < many || found.last().is_some_and(|f| key < f.key) {
                let to = found.partition_point(|f| f.key <= key);
                found.insert(to, Found { key, dir, name, folder, class });
                found.truncate(many);
            }
        }
        found.into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn paths(text: &str, query: &str) -> Vec<String> {
        of(text, query, Class::All)
    }
    fn of(text: &str, query: &str, class: Class) -> Vec<String> {
        Query::new(query, class).look(text.as_bytes(), 8).iter().map(|f| format!("{}\\{}", f.dir, f.name)).collect()
    }
    #[test]
    fn the_name_itself_comes_first() {
        let list = "!names 1 a 4\n>0C:\\a\nf000307fri4oz.bin\nf00020my 4oz take.wav\nf000104oz.wav\n>0C:\\b\nf00040notes.txt\n";
        assert_eq!(paths(list, "4OZ"), ["C:\\a\\4oz.wav", "C:\\a\\my 4oz take.wav", "C:\\a\\7fri4oz.bin"]);
        // Neither the time nor the folder is part of a name.
        assert!(paths(list, "0004").is_empty() && paths(list, "c:").is_empty() && paths(list, "names").is_empty());
        assert_eq!(paths(list, "take my"), ["C:\\a\\my 4oz take.wav"]);
    }
    #[test]
    fn what_is_the_users_comes_before_what_is_not_but_after_the_whole_name() {
        let list = ">0C:\\me\nD00001AppData\nd00001work\n>1C:\\me\\AppData\nf00009data.db\n>0C:\\me\\work\nf00001my appdata notes.txt\nf00001appdata.json\nf00003data old.txt\nF00009data.tmp\n>2C:\\Windows\nd00009AppData\nf00009data.dll\n";
        assert_eq!(paths(list, "appdata"), ["C:\\me\\AppData", "C:\\Windows\\AppData", "C:\\me\\work\\appdata.json", "C:\\me\\work\\my appdata notes.txt"]);
        assert_eq!(paths(list, "data")[..3], ["C:\\me\\work\\data old.txt", "C:\\me\\work\\my appdata notes.txt", "C:\\me\\work\\appdata.json"]);
        assert_eq!(paths(list, "data")[3..6], ["C:\\me\\AppData\\data.db", "C:\\me\\work\\data.tmp", "C:\\me\\AppData"]);
    }
    #[test]
    fn every_class_has_its_own_best_ones() {
        let mut list = String::from(">0C:\\me\nf00001trip.mp4\nf00002trip plan.docx\nF00009trip hidden.mp4\nd00003trip\n>1C:\\me\\AppData\nf00009trip.png\n>0C:\\me\\pics\n");
        (0..20).for_each(|i| list += &format!("f000{:02}trip {i}.jpg\n", i + 10));
        let all = paths(&list, "trip");
        assert_eq!(all[..2], ["C:\\me\\trip", "C:\\me\\trip.mp4"]);
        assert_eq!((all.len(), all.iter().filter(|p| p.contains("pics")).count()), (12, 8));
        assert_eq!(of(&list, "trip", Class::Documents), ["C:\\me\\trip plan.docx"]);
        assert_eq!(of(&list, "trip", Class::Videos), ["C:\\me\\trip.mp4", "C:\\me\\trip hidden.mp4"]);
        // Without a word: what is new, of the user's own.
        assert_eq!(of(&list, "", Class::Pictures)[..2], ["C:\\me\\pics\\trip 19.jpg", "C:\\me\\pics\\trip 18.jpg"]);
        assert_eq!(of(&list, "", Class::Videos), ["C:\\me\\trip.mp4"]);
    }
    #[test]
    fn letters_of_any_script_are_found_in_either_case() {
        let list = ">0C:\\m\nf00001Música ÑANDÚ.mp3\nf00002Отчёт за май.docx\nf00003日本語ノート.txt\n";
        assert_eq!(paths(list, "música"), ["C:\\m\\Música ÑANDÚ.mp3"]);
        assert_eq!(paths(list, "ñandú"), ["C:\\m\\Música ÑANDÚ.mp3"]);
        assert_eq!(paths(list, "ОТЧЁТ"), ["C:\\m\\Отчёт за май.docx"]);
        assert_eq!(paths(list, "ノート"), ["C:\\m\\日本語ノート.txt"]);
    }
    #[test]
    fn a_long_list_is_searched_whole_in_parts() {
        let mut list = String::from("!names 1 a 4\n");
        for d in 0..4000 {
            list += &format!(">0C:\\d{d}\n");
            for f in 0..40 {
                list += &format!("f00001file number {d} {f}.txt\n");
            }
        }
        assert!(list.len() > 3 << 20);
        for d in [0, 1, 999, 1000, 1001, 2000, 3999] {
            assert_eq!(paths(&list, &format!("number {d} 39.txt"))[0], format!("C:\\d{d}\\file number {d} 39.txt"));
        }
    }
    #[test]
    fn times_sort_like_their_digits() {
        let t: Vec<_> = [0u64, 1, 63, 64, 5000, 200_000_000, 900_000_000].iter().map(|m| stamp(m * 600_000_000)).collect();
        assert!(t.windows(2).all(|w| w[0] < w[1]) && t[0].len() == 5);
        assert!(!t.iter().flatten().any(|b| matches!(b, b'>' | b'\n' | b'!')));
    }
    fn rules(all: bool) -> Rules {
        let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        Rules { scope: Scope { all, skip: s(&[r"D:\Secret"]) }, roots: s(&["C:", "D:"]), home: r"C:\Users\Me".into(), system: s(&[r"C:\Windows", r"C:\Program Files"]) }
    }
    #[test]
    fn every_folder_belongs_to_somebody() {
        let r = rules(true);
        let of = |around, path: &str, hidden: bool| r.enter(around, path, up(path).unwrap().1, if hidden { 2 } else { 0 });
        for (path, hidden, whose) in [
            (r"C:\WINDOWS", false, 2), (r"C:\Program Files", false, 2), (r"C:\Users", false, 0), (r"C:\Users\me", false, 0), (r"C:\Users\Other", false, 2),
            (r"C:\Users\Public", false, 0), (r"C:\Users\Me\AppData", true, 1), (r"C:\Users\Me\web\node_modules", false, 1), (r"C:\Users\Me\.cargo", false, 1),
            (r"C:\Games", false, 0), (r"D:\Films", false, 0), (r"D:\hidden", true, 2),
        ] {
            assert_eq!(of(0, path, hidden), Some(whose), "{path}");
        }
        assert_eq!(of(2, r"C:\Windows\Fonts", false), Some(2));
        assert_eq!(of(2, r"C:\Windows\WinSxS", false), Some(3));
        assert_eq!(of(0, r"D:\secret", false), None);
        assert_eq!(of(0, r"D:\$RECYCLE.BIN", true), None);
        assert_eq!(rules(false).enter(0, r"C:\Users\Me\AppData", "AppData", 2), None);
        assert!(within(r"C:\a\B", r"c:\A") && within(r"C:\a", r"c:\A") && !within(r"C:\ab", r"C:\a"));
    }
    /// With real folders and the real journal of the disk they are on.
    #[test]
    fn changes_are_found_without_reading_everything_again() {
        let dir = std::fs::canonicalize(std::env::temp_dir()).unwrap().join(format!("zerolestia names {}", std::process::id()));
        let root = dir.to_string_lossy().strip_prefix(r"\\?\").unwrap().to_string();
        let tree = dir.join("tree");
        let (t, data) = (|p: &str| tree.join(p), dir.join("data"));
        std::fs::create_dir_all(&data).unwrap();
        for d in ["old/deep/deeper", "gone/inside", ".hidden", "cache"] {
            std::fs::create_dir_all(t(d)).unwrap();
        }
        for f in ["old/deep/deeper/pearl one.txt", "gone/inside/pearl two.txt", ".hidden/pearl three.txt", "cache/CACHEDIR.TAG", "cache/pearl four.txt", "x.tmp"] {
            std::fs::write(t(f), "").unwrap();
        }
        let home = format!("{root}\\tree");
        let index = |all: bool, skip: Vec<String>| Index { dir: data.clone(), rules: Rules { scope: Scope { all, skip }, roots: vec![home.clone()], home: home.clone(), system: vec![] }, large: LARGE };
        let names = |i: &Index, q: &str| i.find(q, 8, Class::All).map(|v| v.into_iter().map(|h| h.path.strip_prefix(&home).unwrap().trim_start_matches('\\').replace('\\', "/")).collect::<Vec<_>>());
        let sorted = |i: &Index, q: &str| { let mut n = names(i, q).unwrap(); n.sort(); n };

        let i = index(true, vec![]);
        assert_eq!(names(&i, "pearl"), None);
        i.start_over().unwrap();
        assert_eq!(sorted(&i, "pearl"), [".hidden/pearl three.txt", "cache/pearl four.txt", "gone/inside/pearl two.txt", "old/deep/deeper/pearl one.txt"]);
        assert_eq!(names(&i, "pearl").unwrap()[2..].iter().filter(|p| p.starts_with(['.', 'c'])).count(), 2);
        assert_eq!(names(&i, "x.tmp").unwrap(), ["x.tmp"]);

        std::fs::rename(t("old"), t("moved")).unwrap();
        std::fs::remove_dir_all(t("gone")).unwrap();
        std::fs::create_dir_all(t("fresh/a/b")).unwrap();
        std::fs::write(t("fresh/a/b/pearl five.txt"), "").unwrap();
        std::fs::remove_file(t("x.tmp")).unwrap();
        let after = [".hidden/pearl three.txt", "cache/pearl four.txt", "fresh/a/b/pearl five.txt", "moved/deep/deeper/pearl one.txt"];
        if i.catch_up().is_none() {
            // This disk has no journal, or no end of changes.
            i.start_over().unwrap();
        }
        assert_eq!(sorted(&i, "pearl"), after);
        assert!(names(&i, "x.tmp").unwrap().is_empty());
        assert_eq!(names(&i, "deeper").unwrap(), ["moved/deep/deeper"]);

        // With too many changes both files become one, also where a folder has taken the name of another.
        std::fs::rename(t("moved/deep"), t("aside")).unwrap();
        std::fs::rename(t("fresh/a"), t("moved/deep")).unwrap();
        std::fs::write(t("cache/pearl six.txt"), "").unwrap();
        let one = Index { large: 0, ..index(true, vec![]) };
        if one.catch_up().is_none() {
            one.start_over().unwrap();
        }
        assert!(!one.new().exists());
        let after = [".hidden/pearl three.txt", "aside/deeper/pearl one.txt", "cache/pearl four.txt", "cache/pearl six.txt", "moved/deep/b/pearl five.txt"];
        assert_eq!(sorted(&one, "pearl"), after);
        assert!(!std::fs::read_to_string(one.all()).unwrap().contains(r"moved\deep\deeper"));

        // What is left out is not shown, already before the names are read again.
        let less = index(true, vec![format!("{home}\\MOVED")]);
        assert_eq!(sorted(&less, "pearl"), after.iter().filter(|p| !p.starts_with("moved")).copied().collect::<Vec<_>>());
        assert!(less.catch_up().is_none());

        let plain = index(false, vec![]);
        assert_eq!(names(&plain, "pearl"), None);
        plain.start_over().unwrap();
        assert_eq!(sorted(&plain, "pearl"), ["aside/deeper/pearl one.txt", "moved/deep/b/pearl five.txt"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
    /// How long it takes with all that is on this computer: `cargo test --release -p smooth-platform --lib names -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn all_of_this_computer() {
        use std::time::Instant;
        let dir = std::env::temp_dir().join("zerolestia all names");
        std::fs::create_dir_all(&dir).unwrap();
        let i = Index { dir: dir.clone(), rules: Rules::new(Scope { all: true, skip: vec![] }).unwrap(), large: LARGE };
        let t = Instant::now();
        if !i.all().exists() || std::env::var("AGAIN").is_ok() {
            i.start_over().unwrap();
        }
        println!("read everything: {:.1?}, {} MB", t.elapsed(), std::fs::metadata(i.all()).unwrap().len() >> 20);
        for _ in 0..2 {
            let t = Instant::now();
            let done = i.catch_up().is_some();
            println!("caught up ({done}): {:.1?}, {} KB of changes", t.elapsed(), std::fs::metadata(i.new()).map_or(0, |m| m.len() >> 10));
        }
        for q in ["AppData", "ap", "a", "config", "system32", "roblox", "hosts", "win ini", "ñandú", "no such name", "отчёт"] {
            let t = Instant::now();
            let found = i.find(q, 8, Class::All).unwrap();
            println!("{q}: {:.1?}", t.elapsed());
            for h in &found {
                println!("    {}", h.path);
            }
        }
        for (q, class) in [("", Class::Pictures), ("", Class::Folders), ("", Class::Others), ("a", Class::Documents), ("config", Class::Others), ("no such name", Class::Audio)] {
            let t = Instant::now();
            let n = i.find(q, 60, class).unwrap().len();
            println!("{class:?} \"{q}\": {:.1?}, {n}", t.elapsed());
        }
        // What has been kept up with is what is there, but for what changes in these seconds.
        let t = Instant::now();
        let one = Index { large: 0, ..i };
        assert!(one.catch_up().is_some());
        println!("made one of both: {:.1?}", t.elapsed());
        let names = |i: &Index| -> HashMap<String, Vec<String>> {
            let sorted = |b: &str| { let mut v: Vec<_> = b.lines().map(|l| l[..1].to_string() + l.get(if l.starts_with('>') { 1.. } else { 6.. }).unwrap_or("")).collect(); v.sort(); v };
            blocks(&Map::open(&i.all()).unwrap()).map(|(p, b)| (p.to_string(), sorted(b))).collect()
        };
        let new = Index { dir: dir.join("new"), rules: Rules::new(one.rules.scope.clone()).unwrap(), large: LARGE };
        std::fs::create_dir_all(&new.dir).unwrap();
        new.start_over().unwrap();
        let (a, b) = (names(&one), names(&new));
        let other: Vec<_> = a.keys().chain(b.keys()).filter(|k| a.get(*k) != b.get(*k)).collect::<HashSet<_>>().into_iter().collect();
        println!("{} folders kept up, {} read, {} different", a.len(), b.len(), other.len());
        for k in other.iter().take(40) {
            let (x, y) = (a.get(*k), b.get(*k));
            let only = |x: Option<&Vec<String>>, y: Option<&Vec<String>>| x.map(|x| x.iter().filter(|n| y.is_none_or(|y| !y.contains(n))).take(3).cloned().collect::<Vec<_>>());
            println!("    {k}: {:?} {:?}", only(x, y), only(y, x));
        }
    }
}
