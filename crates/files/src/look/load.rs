//! What a preview shows of a file, read away from the window.
use super::*;
use windows::{core::PCWSTR, Win32::{Foundation::SIZE as Size, System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize}, UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF, SIIGBF_ICONONLY, SIIGBF_RESIZETOFIT, SIIGBF_THUMBNAILONLY}}};

/// Pixels from the top, premultiplied.
pub struct Pic { pub w: i32, pub h: i32, pub bits: Vec<u32> }

fn ext(p: &Path) -> String { p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default() }
fn is_psd(p: &Path) -> bool { matches!(ext(p).as_str(), "psd" | "psb") }
/// Pictures that Windows shows only with a program for them, or not at all.
pub fn is_drawing(p: &Path) -> bool {
    is_psd(p) || matches!(ext(p).as_str(), "ico" | "svg" | "ai" | "eps" | "tga" | "dds" | "jxl" | "dng" | "cr2" | "cr3" | "nef" | "arw" | "orf" | "rw2" | "raf" | "xcf" | "kra" | "clip" | "afphoto" | "afdesign" | "af")
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Media { Audio, Video }
pub fn media(p: &Path) -> Option<Media> {
    match ext(p).as_str() {
        "mp3" | "wav" | "flac" | "m4a" | "aac" | "wma" | "ogg" | "opus" | "aif" | "aiff" => Some(Media::Audio),
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "m4v" | "mpg" | "mpeg" => Some(Media::Video),
        _ => None,
    }
}

/// Icons come with colours as they are, not yet weakened by how see-through a pixel is: their edges would shine.
fn premultiply(bits: &mut [u32]) {
    if !bits.iter().any(|b| { let a = b >> 24; (b >> 16 & 255) > a || (b >> 8 & 255) > a || (b & 255) > a }) { return; }
    for b in bits {
        let a = *b >> 24;
        let c = |s: u32| ((*b >> s & 255) * a + 127) / 255 << s;
        *b = a << 24 | c(16) | c(8) | c(0);
    }
}
impl Pic {
    /// Takes the bitmap.
    unsafe fn from(bmp: HBITMAP) -> Option<Self> {
        let mut bm: BITMAP = std::mem::zeroed();
        GetObjectW(bmp as _, size_of::<BITMAP>() as i32, &mut bm as *mut _ as _);
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        let mut bits = vec![0u32; (w * h).max(0) as usize];
        let mut bi = header(w, h);
        let dc = CreateCompatibleDC(ptr::null_mut());
        let got = GetDIBits(dc, bmp, 0, h as u32, bits.as_mut_ptr().cast(), &mut bi, DIB_RGB_COLORS);
        DeleteDC(dc);
        DeleteObject(bmp as _);
        if got == 0 || bits.is_empty() { return None; }
        if bits.iter().all(|b| b >> 24 == 0) { bits.iter_mut().for_each(|b| *b |= 0xFF00_0000); }
        premultiply(&mut bits);
        Some(Self { w, h, bits })
    }
    /// The caller deletes it.
    pub fn bitmap(&self) -> HBITMAP {
        unsafe {
            let mut to = ptr::null_mut();
            let b = CreateDIBSection(ptr::null_mut(), &header(self.w, self.h), DIB_RGB_COLORS, &mut to, ptr::null_mut(), 0);
            if !b.is_null() { ptr::copy_nonoverlapping(self.bits.as_ptr(), to.cast(), self.bits.len()); }
            b
        }
    }
}
fn header(w: i32, h: i32) -> BITMAPINFO {
    BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..unsafe { std::mem::zeroed() } }, ..unsafe { std::mem::zeroed() } }
}

unsafe fn shell(p: &Path, most: i32, how: SIIGBF) -> Option<Pic> {
    let f: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(w(&p.to_string_lossy()).as_ptr()), None).ok()?;
    Pic::from(f.GetImage(Size { cx: most, cy: most }, how).ok()?.0 as _)
}
/// The picture of what is in a file, not its icon.
fn inside(p: &Path, most: i32, go: &dyn Fn() -> bool) -> Option<Pic> {
    (if is_psd(p) { psd::read(p, most as usize, go) } else { None }).or_else(|| unsafe { shell(p, most, SIIGBF_RESIZETOFIT | SIIGBF_THUMBNAILONLY) })
}
struct Com;
impl Com { fn new() -> Self { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } Self } }
impl Drop for Com { fn drop(&mut self) { unsafe { CoUninitialize() } } }

/// For the picture next to the pointer.
pub fn picture(p: &Path, most: i32, go: &dyn Fn() -> bool) -> Option<Pic> {
    let _com = Com::new();
    inside(p, most, go)
}

pub struct Loaded { pub path: PathBuf, pub name: String, pub lines: Vec<String>, pub pic: Option<Pic>, pub own: bool, pub app: Option<String>, pub media: Option<Media> }

fn app(p: &Path) -> Option<String> {
    let e = w(&format!(".{}", p.extension()?.to_string_lossy()));
    let (mut buf, mut n) = ([0u16; 200], 200);
    unsafe { AssocQueryStringW(ASSOCF_VERIFY, ASSOCSTR_FRIENDLYAPPNAME, e.as_ptr(), ptr::null(), buf.as_mut_ptr(), &mut n) == 0 }
        .then(|| String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1).min(200)])).filter(|s| !s.is_empty())
}

pub fn load(path: PathBuf, most: i32, icon: i32, go: &dyn Fn() -> bool) -> Loaded {
    let _com = Com::new();
    let meta = fs::metadata(&path).ok();
    let dir = meta.as_ref().is_some_and(|m| m.is_dir());
    let here = preview::local_file(&path); // or it would be downloaded
    let media = media(&path).filter(|_| here);
    let name = path.file_name().map_or_else(|| path.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned());
    let mut lines = vec![type_text(&name, dir)];
    if let Some(m) = meta.as_ref().filter(|_| !dir) { lines.push(size_text(m.len())); }
    let mut pic = if here { inside(&path, most, go) } else { None };
    let own = pic.is_some();
    if own && media.is_none() {
        let dims = if is_psd(&path) { psd::dims(&path) } else { details::picture_dims(&path) };
        if let Some((w, h)) = dims { lines.push(format!("{w} × {h}")); }
    }
    if let Some(m) = &meta { lines.push(date_text(m.last_write_time())); }
    lines.retain(|l| !l.is_empty());
    if pic.is_none() { pic = unsafe { shell(&path, icon, SIIGBF_RESIZETOFIT | SIIGBF_ICONONLY) }; }
    let app = if dir { None } else { app(&path) };
    Loaded { path, name, lines, pic, own, app, media }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn see_through_edges_do_not_shine() {
        let mut p = [0x80FF_FFFF, 0xFF10_2030, 0];
        premultiply(&mut p);
        assert_eq!(p, [0x8080_8080, 0xFF10_2030, 0]);
        let was = p;
        premultiply(&mut p);
        assert_eq!(p, was);
    }
    #[test]
    fn kinds() {
        assert_eq!((media(Path::new("a.MP3")), media(Path::new("a.mkv")), media(Path::new("a.txt"))), (Some(Media::Audio), Some(Media::Video), None));
        assert!(is_drawing(Path::new("a.PSD")) && !is_drawing(Path::new("a.txt")));
    }
}
