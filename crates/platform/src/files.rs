//! Finding files by their path, and through the index Windows already keeps. Our own list of names is in `names`.
use std::os::windows::fs::MetadataExt;
use std::path::Path;
use windows::core::*;
use windows::Storage::Search::*;
use windows::Storage::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub name: String,
    pub path: String,
    pub folder: bool,
}

/// How many things are in the recycle bin, and how large they are together.
pub fn in_bin() -> Option<(u64, u64)> {
    use windows::Win32::UI::Shell::*;
    let mut i = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    unsafe { SHQueryRecycleBinW(None, &mut i).ok()? };
    Some((i.i64NumItems.max(0) as u64, i.i64Size.max(0) as u64))
}
/// Delete all of it for good. Whoever calls this has asked before.
pub fn empty_bin() -> Result<()> {
    use windows::Win32::UI::Shell::*;
    unsafe { SHEmptyRecycleBinW(None, None, SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND) }
}

/// Files and folders under the user's profile whose name contains every word of `query`.
pub fn search(query: &str, max: usize) -> Result<Vec<Hit>> {
    let Some((home, names)) = home().zip(names(query)) else { return Ok(vec![]) };
    find(&home, &names, max)
}

/// The path that was typed or pasted, also with the quotation marks of "Copy as path" and with `%APPDATA%`.
/// Whether it is there is not asked.
pub fn typed_path(query: &str) -> Option<String> {
    let q = query.trim().trim_matches('"').trim();
    let q = if q.starts_with('%') { crate::util::expand(q) } else { q.replace('/', "\\") };
    // `~\` is the folder of the user.
    let q = match q.strip_prefix(r"~\") { Some(rest) => crate::util::expand(r"%USERPROFILE%\") + rest, None => q };
    let b = q.as_bytes();
    let there = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\' || q.strip_prefix(r"\\").is_some_and(|r| r.split('\\').filter(|p| !p.is_empty()).count() >= 2);
    there.then_some(q)
}
/// The folder around the one whose path was typed to its end, `C:\a\b\` → `C:\a\`.
pub fn above(query: &str) -> Option<String> {
    let path = typed_path(query)?;
    let up = path.strip_suffix('\\')?.rsplit_once('\\')?.0;
    let up = format!("{up}\\");
    // Of a network path there have to be a computer and a folder.
    typed_path(&up)
}
/// What is at such a path, then what is in that folder. Of a path that is not complete: what it can become.
pub fn at(path: &str, max: usize) -> Vec<Hit> {
    let p = Path::new(path);
    let hit = |p: &Path, folder| Hit { name: p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned(), path: p.to_string_lossy().into_owned(), folder };
    let here = std::fs::metadata(p).ok();
    let mut out: Vec<Hit> = here.iter().map(|m| hit(p, m.is_dir())).collect();
    let (dir, start) = match (&here, p.parent()) {
        (Some(m), _) if m.is_dir() => (p, String::new()),
        (None, Some(dir)) => (dir, p.file_name().unwrap_or_default().to_string_lossy().to_lowercase()),
        _ => return out,
    };
    let mut inside: Vec<Hit> = std::fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| e.file_name().to_string_lossy().to_lowercase().starts_with(&start) && e.metadata().is_ok_and(|m| m.file_attributes() & 2 == 0))
        .map(|e| hit(&e.path(), e.path().is_dir()))
        .collect();
    inside.sort_by_key(|h| (!h.folder, h.name.to_lowercase()));
    out.extend(inside);
    out.truncate(max);
    out
}

/// What programs make for themselves and nobody looks for by name.
pub(crate) fn junk(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| ["o", "obj", "rmeta", "rlib", "pdb", "ilk", "pyc", "tmp"].iter().any(|j| e.eq_ignore_ascii_case(j)))
}

/// The same question as `search`, answered from our own list of names, see `names`. `None` until there is one.
pub fn quick(query: &str, max: usize, class: smooth_core::class::Class) -> Option<Vec<Hit>> {
    crate::names::find(query, max, class)
}

/// What there is to say about a file or a folder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// What Windows calls such a file.
    pub what: String,
    pub bytes: Option<u64>,
    /// Seconds in UTC.
    pub changed: i64,
    /// How many things are in the folder.
    pub inside: Option<usize>,
    /// It is on this computer, and not only in the cloud.
    pub here: bool,
    /// How it begins, if it can be read.
    pub text: Option<String>,
}
/// These are read; of what is in others nothing is shown.
const READ: &str = " txt md log csv tsv srt lrc vtt ini cfg conf toml json yaml yml xml html htm css scss js mjs jsx tsx py rs go c h cc cpp hpp cs java kt swift rb php lua sql sh ps1 psm1 bat cmd ahk tex rtf bib diff patch ";
pub fn facts(path: &str) -> Option<Facts> {
    use windows::Win32::Storage::FileSystem::*;
    use windows::Win32::UI::Shell::*;
    let m = std::fs::metadata(path).ok()?;
    let mut out = Facts { changed: m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64), ..Default::default() };
    let mut i = SHFILEINFOW::default();
    let kind = if m.is_dir() { FILE_ATTRIBUTE_DIRECTORY } else { FILE_ATTRIBUTE_NORMAL };
    if unsafe { SHGetFileInfoW(&HSTRING::from(path), kind, Some(&mut i), size_of::<SHFILEINFOW>() as u32, SHGFI_TYPENAME | SHGFI_USEFILEATTRIBUTES) } != 0 {
        out.what = String::from_utf16_lossy(&i.szTypeName).trim_end_matches('\0').into();
    }
    // To look into it would fetch it.
    out.here = m.file_attributes() & (FILE_ATTRIBUTE_OFFLINE.0 | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0) == 0;
    if m.is_dir() {
        out.inside = std::fs::read_dir(path).ok().map(|d| d.flatten().filter(|e| e.metadata().is_ok_and(|m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN.0 == 0)).count());
        return Some(out);
    }
    out.bytes = Some(m.len());
    let end = Path::new(path).extension().map(|e| format!(" {} ", e.to_string_lossy().to_lowercase())).unwrap_or_default();
    if out.here && !end.is_empty() && READ.contains(&end) {
        use std::io::Read;
        let mut b = vec![];
        std::fs::File::open(path).ok()?.take(6000).read_to_end(&mut b).ok()?;
        out.text = beginning(&b);
    }
    Some(out)
}
/// Text in the usual writings; nothing if it is something else.
fn beginning(b: &[u8]) -> Option<String> {
    let t = match b {
        [0xff, 0xfe, r @ ..] => String::from_utf16_lossy(&r.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        _ => String::from_utf8_lossy(b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(b)).into_owned(),
    };
    // The last letter may have been cut in half.
    let t = t.trim_end_matches('\u{fffd}');
    (!t.trim().is_empty() && !t.contains('\0')).then(|| t.into())
}

/// The same everywhere else, for those who let Windows index more than their own folders. A disk it does not index has
/// nothing to say, and says so at once.
pub fn elsewhere(query: &str, max: usize) -> Vec<Hit> {
    let Some((home, names)) = home().zip(names(query)) else { return vec![] };
    let filter = format!("{names} AND NOT System.ItemPathDisplay:~<\"{home}\\\"");
    let mut out = vec![];
    for disk in crate::stats::fixed() {
        if out.len() < max {
            out.extend(find(&format!("{disk}:\\"), &filter, max - out.len()).unwrap_or_default());
        }
    }
    out
}

/// What programs keep for themselves, and shortcuts to apps, which are found as apps.
const OF_NO_USE: [&str; 2] = [r"\AppData\", r"\Start Menu\"];

fn home() -> Option<String> {
    std::env::var("USERPROFILE").ok().filter(|h| !h.is_empty())
}
/// The question to the index: every word somewhere in the name.
fn names(query: &str) -> Option<String> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.replace(['"', '*', '(', ')', ':'], "")).filter(|w| !w.is_empty()).collect();
    (!words.is_empty()).then(|| words.iter().map(|w| format!("System.FileName:~=\"{w}\"")).collect::<Vec<_>>().join(" AND "))
}
fn find(dir: &str, filter: &str, max: usize) -> Result<Vec<Hit>> {
    let o = QueryOptions::new()?;
    o.SetFolderDepth(FolderDepth::Deep)?;
    o.SetIndexerOption(IndexerOption::OnlyUseIndexer)?;
    o.SetUserSearchFilter(&HSTRING::from(filter))?;
    let sort = o.SortOrder()?;
    sort.Clear()?;
    sort.Append(&SortEntry { PropertyName: h!("System.DateModified").clone(), AscendingOrder: false })?;
    let dir = StorageFolder::GetFolderFromPathAsync(&HSTRING::from(dir))?.join()?;
    let items = dir.CreateItemQueryWithOptions(&o)?.GetItemsAsync(0, max as u32)?.join()?;
    Ok(items
        .into_iter()
        .filter_map(|i| Some(Hit { name: i.Name().ok()?.to_string(), path: i.Path().ok()?.to_string(), folder: i.IsOfType(StorageItemTypes::Folder).unwrap_or(false) }))
        .filter(|h| !junk(&h.name) && !h.path.contains(r"\target\") && !h.path.is_empty() && !OF_NO_USE.iter().any(|p| h.path.contains(p)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    #[test]
    fn a_file_is_described() {
        let dir = std::env::temp_dir().join(format!("zl-facts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = |n: &str| dir.join(n).to_string_lossy().into_owned();
        std::fs::write(p("a.md"), "\u{feff}one\ntwo ñ").unwrap();
        std::fs::write(p("b.zip"), "text, but not to be shown").unwrap();
        let (a, b, d) = (facts(&p("a.md")).unwrap(), facts(&p("b.zip")).unwrap(), facts(&dir.to_string_lossy()).unwrap());
        assert_eq!((a.text.as_deref(), a.bytes, a.here), (Some("one\ntwo ñ"), Some(13), true));
        assert_eq!((b.text, d.inside, d.bytes), (None, Some(2), None));
        assert!(!a.what.is_empty() && !d.what.is_empty() && a.changed > 1_700_000_000 && facts(&p("none")).is_none());
        assert_eq!((beginning(&[0xff, 0xfe, b'h', 0, b'i', 0]).as_deref(), beginning(b"a\0b"), beginning(b" ")), (Some("hi"), None, None));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_path_is_a_path() {
        let t = |q: &str| typed_path(q);
        assert_eq!(above(r"C:\a\b\").as_deref(), Some(r"C:\a\"));
        assert_eq!(above(r"C:\a\").as_deref(), Some(r"C:\"));
        assert_eq!((above(r"C:\"), above(r"C:\a"), above(r"\\pc\share\"), above("ab")), (None, None, None, None));
        assert_eq!(t(r"~\x"), Some(std::env::var("USERPROFILE").unwrap() + r"\x"));
        assert_eq!(t("~"), None);
        assert_eq!(t(r#" "C:\My files\a - b.mp4" "#).as_deref(), Some(r"C:\My files\a - b.mp4"));
        assert_eq!(t("d:/x y").as_deref(), Some(r"d:\x y"));
        assert_eq!(t(r"\\nas\films new").as_deref(), Some(r"\\nas\films new"));
        assert!(t(r"%windir%\system32").is_some_and(|p| p.to_lowercase().ends_with(r":\windows\system32")));
        for no in ["c:", "note: this", "https://a.b/c d", r"\\nas", "50% off", "a/b c"] {
            assert_eq!(t(no), None, "{no}");
        }
    }
    #[test]
    fn a_path_with_spaces_leads_to_its_file() {
        let dir = std::env::temp_dir().join(format!("smooth path {}", std::process::id()));
        std::fs::create_dir_all(dir.join("Sub folder")).unwrap();
        std::fs::write(dir.join("Green Meadow - promo.mp4"), "").unwrap();
        let names = |p: PathBuf| at(&p.to_string_lossy(), 8).into_iter().map(|h| h.name).collect::<Vec<_>>();
        assert_eq!(names(dir.join("Green Meadow - promo.mp4")), ["Green Meadow - promo.mp4"]);
        assert_eq!(names(dir.join("green mead")), ["Green Meadow - promo.mp4"]);
        assert_eq!(names(dir.clone())[1..], ["Sub folder", "Green Meadow - promo.mp4"]);
        assert!(names(dir.join("nothing here")).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
