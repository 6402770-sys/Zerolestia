//! Watches for the words that become longer texts, in every program but ours, and writes those texts.
//!
//! The hook only passes each key on; everything else happens on a thread that sleeps until there is one. What was
//! typed never leaves the memory of this thread, see `smooth_core::snippets::Typed`. Without any such word there is
//! neither a thread nor anything to pass on.
use crate::{clipboard, wins};
use smooth_core::snippets::{fill, Snippet, Typed};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Globalization::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Whoever stops for this long has moved on, perhaps with the mouse.
const PAUSE: u32 = 5000;
/// Programs that keep secrets.
const SECRETIVE: [&str; 5] = ["keepassxc.exe", "keepass.exe", "1password.exe", "bitwarden.exe", "credentialuibroker.exe"];

#[derive(Clone, Copy)]
struct Stroke {
    vk: u16,
    scan: u16,
    time: u32,
    shift: bool,
    alt_gr: bool,
    caps: bool,
    /// With Ctrl, Alt or Win it is a command.
    command: bool,
    /// The mouse was used since the last one: the caret may be elsewhere.
    clicked: bool,
}
enum In {
    Key(Stroke),
    Words(Vec<Snippet>),
}
static ON: AtomicBool = AtomicBool::new(false);
static TO: OnceLock<SyncSender<In>> = OnceLock::new();

/// Watch for these from now on. With none of them, stop.
pub fn watch(words: Vec<Snippet>) {
    if words.is_empty() && TO.get().is_none() {
        return;
    }
    let to = TO.get_or_init(|| {
        let (to, from) = sync_channel(1024);
        crate::util::thread("typing", move || run(from));
        to
    });
    let on = !words.is_empty();
    // A letter that is still waiting has to find the new words, or none.
    let _ = to.send(In::Words(words));
    ON.store(on, Relaxed);
}
/// From the hook: must not wait for anything.
pub(crate) fn note(k: &KBDLLHOOKSTRUCT, down: bool) {
    let v = VIRTUAL_KEY(k.vkCode as u16);
    if !ON.load(Relaxed) || !down || matches!(v, VK_SHIFT | VK_LSHIFT | VK_RSHIFT | VK_CONTROL | VK_LCONTROL | VK_RCONTROL | VK_MENU | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN | VK_CAPITAL | VK_NUMLOCK) {
        return;
    }
    let Some(to) = TO.get() else { return };
    let state = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) };
    let held = |k: VIRTUAL_KEY| state(k) < 0;
    let (ctrl, alt) = (held(VK_CONTROL), held(VK_MENU));
    // AltGr comes as Ctrl and the right Alt.
    let alt_gr = ctrl && held(VK_RMENU) && !held(VK_LMENU);
    let _ = to.try_send(In::Key(Stroke {
        vk: v.0,
        scan: k.scanCode as u16,
        time: k.time,
        shift: held(VK_SHIFT),
        alt_gr,
        caps: unsafe { GetKeyState(VK_CAPITAL.0 as i32) } & 1 != 0,
        command: held(VK_LWIN) || held(VK_RWIN) || !alt_gr && (ctrl || alt),
        clicked: [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].into_iter().fold(false, |c, b| c | (state(b) != 0)),
    }));
}

#[derive(Default)]
struct Watcher {
    words: Vec<Snippet>,
    typed: Typed,
    /// The next letter gets an accent.
    dead: bool,
    front: isize,
    /// Nothing is watched in this window.
    private: bool,
    time: u32,
}
#[derive(Debug, PartialEq)]
enum Means {
    Nothing,
    Dead,
    Letter(char),
    /// Something that ends a word.
    Other,
}

impl Watcher {
    fn new(words: Vec<Snippet>) -> Watcher {
        Watcher { typed: Typed::new(words.iter().map(|s| s.key.clone())), words, ..Default::default() }
    }
    /// The number of the word that was completed by this, typed into that window.
    fn key(&mut self, k: Stroke, front: isize) -> Option<usize> {
        if k.time.wrapping_sub(std::mem::replace(&mut self.time, k.time)) > PAUSE || k.clicked {
            self.typed.forget();
            self.dead = false;
        }
        if front != self.front {
            self.front = front;
            self.private = front == 0 || private(front);
            self.typed.forget();
            self.dead = false;
        }
        if self.private {
            return None;
        }
        if k.command {
            self.typed.forget();
            return None;
        }
        if VIRTUAL_KEY(k.vk) == VK_BACK {
            self.typed.back();
            return None;
        }
        let was_dead = std::mem::take(&mut self.dead);
        match means(k, layout(front)) {
            Means::Nothing => {
                self.dead = was_dead;
                None
            }
            Means::Dead => {
                self.dead = true;
                self.typed.forget();
                None
            }
            // What Windows makes of the two of them is not known here.
            Means::Letter(_) if was_dead => {
                self.typed.forget();
                None
            }
            Means::Letter(c) => self.typed.letter(c),
            Means::Other => {
                self.typed.forget();
                None
            }
        }
    }
}
fn layout(window: isize) -> HKL {
    unsafe { GetKeyboardLayout(GetWindowThreadProcessId(crate::util::hwnd(window), None)) }
}
fn means(k: Stroke, layout: HKL) -> Means {
    let v = VIRTUAL_KEY(k.vk);
    if matches!(v, VK_RETURN | VK_TAB | VK_ESCAPE | VK_INSERT | VK_DELETE | VK_PACKET | VK_PROCESSKEY) || (VK_PRIOR.0..=VK_DOWN.0).contains(&k.vk) || (VK_F1.0..=VK_F24.0).contains(&k.vk) {
        return Means::Other;
    }
    let mut state = [0u8; 256];
    let mut hold = |k: VIRTUAL_KEY| state[k.0 as usize] = 0x80;
    if k.shift {
        [VK_SHIFT, VK_LSHIFT].into_iter().for_each(&mut hold);
    }
    if k.alt_gr {
        [VK_CONTROL, VK_LCONTROL, VK_MENU, VK_RMENU].into_iter().for_each(&mut hold);
    }
    state[VK_CAPITAL.0 as usize] = k.caps as u8;
    let mut out = [0u16; 8];
    // 4: leave alone what Windows remembers of an accent, or it would be gone from what the user writes.
    match unsafe { ToUnicodeEx(k.vk as u32, k.scan as u32, &state, &mut out, 4, Some(layout)) } {
        0 => Means::Nothing,
        1 => char::from_u32(out[0] as u32).filter(|c| !c.is_control()).map_or(Means::Other, Means::Letter),
        n if n < 0 => Means::Dead,
        _ => Means::Other,
    }
}
/// Ours, and those that keep secrets.
fn private(window: isize) -> bool {
    let pid = wins::pid(crate::util::hwnd(window));
    if pid == std::process::id() || wins::elevated(pid) && !wins::elevated(std::process::id()) {
        return true;
    }
    crate::util::process_path(pid).is_none_or(|p| p.rsplit('\\').next().is_some_and(|f| SECRETIVE.iter().any(|s| f.eq_ignore_ascii_case(s))))
}
/// Is what is typed there hidden from view? Asked only once a word is complete.
fn hidden(ask: Option<&IUIAutomation2>) -> bool {
    unsafe {
        let mut i = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        if GetGUIThreadInfo(0, &mut i).is_ok() && !i.hwndFocus.is_invalid() && GetWindowLongW(i.hwndFocus, GWL_STYLE) & ES_PASSWORD != 0 {
            let mut name = [0u16; 64];
            let n = GetClassNameW(i.hwndFocus, &mut name);
            if String::from_utf16_lossy(&name[..n.max(0) as usize]).to_lowercase().contains("edit") {
                return true;
            }
        }
        // A browser has no such window for each of its fields. It begins to look at them only once it is asked, and until
        // then it answers for all of its window: that says nothing about the field. Without a real answer it could be one.
        let Some(ask) = ask else { return true };
        let end = Instant::now() + Duration::from_millis(1000);
        loop {
            if let Some(secret) = ask.GetFocusedElement().ok().and_then(|e| secret(&e)) {
                return secret;
            }
            if Instant::now() > end {
                return true;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
    }
}
unsafe fn secret(e: &IUIAutomationElement) -> Option<bool> {
    unsafe {
        let web = ["Chrome", "Gecko"].iter().any(|f| e.CurrentFrameworkId().is_ok_and(|b| b == *f));
        let writable = || e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId).and_then(|v| v.CurrentIsReadOnly()).is_ok_and(|r| !r.as_bool());
        meant(e.CurrentControlType().ok()?, e.CurrentIsPassword().ok()?.as_bool(), web, writable)
    }
}
/// Whether that is a field for a password. `None`: this is not about a field.
fn meant(kind: UIA_CONTROLTYPE_ID, password: bool, web: bool, writable: impl FnOnce() -> bool) -> Option<bool> {
    if password {
        return Some(true);
    }
    match kind {
        UIA_EditControlTypeId | UIA_ComboBoxControlTypeId => Some(false),
        UIA_PaneControlTypeId | UIA_WindowControlTypeId => None,
        // The page around the field, while the browser is still finding its way.
        _ if web && !writable() => None,
        _ => Some(false),
    }
}

fn asker() -> Option<IUIAutomation2> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let a: IUIAutomation2 = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).ok()?;
        // A program that hangs does not answer, and then it is too late anyway.
        let _ = a.SetConnectionTimeout(400).and_then(|_| a.SetTransactionTimeout(400));
        Some(a)
    }
}
fn run(from: Receiver<In>) {
    // Only once it is needed: most of the time it is not.
    let ask = std::cell::LazyCell::new(asker);
    let mut w = Watcher::default();
    while let Ok(m) = from.recv() {
        match m {
            In::Words(words) => w = Watcher::new(words),
            In::Key(k) => {
                let Some(n) = w.key(k, wins::foreground()) else { continue };
                if hidden(ask.as_ref()) || !settled(&from, &mut w) {
                    w.typed.forget();
                    continue;
                }
                let Some(s) = w.words.get(n) else { continue };
                send(&strokes(s.key.chars().count(), &ready(&s.text)));
            }
        }
    }
}
/// Until Shift and the like are released: held down they would turn the text into something else. False if the user
/// went on typing, or has gone elsewhere.
fn settled(from: &Receiver<In>, w: &mut Watcher) -> bool {
    let end = Instant::now() + Duration::from_millis(600);
    while Instant::now() < end {
        // This also leaves the last letter the time to arrive before it is taken back.
        match from.recv_timeout(Duration::from_millis(15)) {
            Err(RecvTimeoutError::Timeout) if !crate::keys::busy() => return wins::foreground() == w.front,
            Err(RecvTimeoutError::Timeout) => {}
            Ok(In::Words(words)) => {
                *w = Watcher::new(words);
                return false;
            }
            Ok(In::Key(_)) | Err(RecvTimeoutError::Disconnected) => return false,
        }
    }
    false
}

/// With today's date, the time, and what was copied last.
pub fn ready(text: &str) -> String {
    let part = |f: &dyn Fn(Option<&mut [u16]>) -> i32| {
        let mut b = [0u16; 80];
        let n = f(Some(&mut b));
        String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
    };
    let date = part(&|b| unsafe { GetDateFormatEx(PCWSTR::null(), DATE_SHORTDATE, None, PCWSTR::null(), b, PCWSTR::null()) });
    let time = part(&|b| unsafe { GetTimeFormatEx(PCWSTR::null(), TIME_NOSECONDS, None, PCWSTR::null(), b) });
    fill(text, &date, &time, || match clipboard::read(0) {
        Some(clipboard::Clip::Text(t)) => t,
        _ => String::new(),
    })
}
/// Write it where the user is writing, without the clipboard.
pub fn write(text: &str) {
    send(&strokes(0, text));
}
/// So many letters back, then the text. A new line is Shift+Enter: Enter alone would send a message in a chat.
fn strokes(back: usize, text: &str) -> Vec<INPUT> {
    let key = |v: VIRTUAL_KEY, unit: u16, flags: KEYBD_EVENT_FLAGS| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: v, wScan: unit, dwFlags: flags, dwExtraInfo: crate::keys::OURS, time: 0 } } };
    let tap = |v: VIRTUAL_KEY| [key(v, 0, Default::default()), key(v, 0, KEYEVENTF_KEYUP)];
    let mut out: Vec<INPUT> = (0..back).flat_map(|_| tap(VK_BACK)).collect();
    for unit in text.encode_utf16() {
        if unit == '\n' as u16 {
            out.push(key(VK_SHIFT, 0, Default::default()));
            out.extend(tap(VK_RETURN));
            out.push(key(VK_SHIFT, 0, KEYEVENTF_KEYUP));
        } else if unit != '\r' as u16 {
            out.extend([key(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE), key(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]);
        }
    }
    out
}
/// All at once, so that nothing the user types meanwhile gets in between.
fn send(keys: &[INPUT]) {
    if !keys.is_empty() {
        unsafe { SendInput(keys, size_of::<INPUT>() as i32) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stroke(vk: u16) -> Stroke {
        Stroke { vk, scan: 0, time: 0, shift: false, alt_gr: false, caps: false, command: false, clicked: false }
    }
    #[test]
    fn keys_are_read_as_the_letters_they_write() {
        unsafe {
            let layout = GetKeyboardLayout(0);
            for c in "aZ5;,.".chars() {
                let v = VkKeyScanExW(c as u16, layout);
                if v == -1 {
                    continue;
                }
                let (vk, with) = ((v & 0xff) as u16, v >> 8);
                let k = Stroke { scan: MapVirtualKeyExW(vk as u32, MAPVK_VK_TO_VSC, Some(layout)) as u16, shift: with & 1 != 0, alt_gr: with & 6 == 6, ..stroke(vk) };
                assert_eq!(means(k, layout), Means::Letter(c), "{c}");
            }
            let k = |v: VIRTUAL_KEY| means(stroke(v.0), layout);
            assert_eq!([k(VK_RETURN), k(VK_LEFT), k(VK_F5), k(VK_TAB)], [Means::Other, Means::Other, Means::Other, Means::Other]);
        }
    }
    #[test]
    fn a_word_counts_only_where_it_was_typed_in_one_go() {
        let layout = unsafe { GetKeyboardLayout(0) };
        let key = |c: char| {
            let v = unsafe { VkKeyScanExW(c as u16, layout) };
            Stroke { shift: v >> 8 & 1 != 0, scan: unsafe { MapVirtualKeyExW((v & 0xff) as u32, MAPVK_VK_TO_VSC, Some(layout)) } as u16, time: 100, ..stroke((v & 0xff) as u16) }
        };
        // Neither of these is a window, so nothing is asked about them.
        let run = |change: &dyn Fn(usize, &mut Stroke, &mut Watcher)| {
            let mut w = Watcher { front: 1, time: 100, ..Watcher::new(vec![Snippet { key: "xmail".into(), text: "a".into() }]) };
            "xmail".chars().enumerate().filter_map(|(i, c)| {
                let mut k = key(c);
                change(i, &mut k, &mut w);
                w.key(k, 1)
            }).count()
        };
        assert_eq!(run(&|_, _, _| {}), 1);
        assert_eq!(run(&|i, k, _| k.clicked = i == 3), 0);
        assert_eq!(run(&|i, k, _| k.command = i == 3), 0);
        assert_eq!(run(&|i, k, _| k.time += if i > 2 { PAUSE + 1 } else { 0 }), 0);
        assert_eq!(run(&|i, _, w| w.front = if i == 3 { 2 } else { 1 }), 0);
        assert_eq!(run(&|_, _, w| w.private = true), 0);
        assert_eq!(run(&|i, _, w| w.dead = i == 3), 0);
    }
    #[test]
    #[ignore = "asks whatever has the keyboard whether it is a password field"]
    fn asking_about_passwords_is_quick() {
        let ask = asker();
        assert!(ask.is_some());
        for _ in 0..3 {
            let t = Instant::now();
            let h = hidden(ask.as_ref());
            println!("hidden: {h}, {:?}; private: {}", t.elapsed(), private(wins::foreground()));
            assert!(t.elapsed() < Duration::from_millis(900));
        }
    }
    /// A page of its own in a browser with an empty profile, once nobody has touched the computer for a while.
    fn page(name: &str, body: &str, look: impl FnOnce()) {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
        let idle = || unsafe {
            let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, ..Default::default() };
            let _ = GetLastInputInfo(&mut l);
            windows::Win32::System::SystemInformation::GetTickCount().wrapping_sub(l.dwTime)
        };
        let end = Instant::now() + Duration::from_secs(std::env::var("ZL_WAIT").ok().and_then(|s| s.parse().ok()).unwrap_or(60));
        while idle() < 8000 {
            assert!(Instant::now() < end, "somebody is using the computer");
            std::thread::sleep(Duration::from_millis(250));
        }
        let dir = std::env::temp_dir().join(format!("zl-page-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let html = dir.join("page.html");
        std::fs::write(&html, format!("<title>{name}</title><body>{body}")).unwrap();
        let chrome = std::env::var("ZL_BROWSER").expect("the path of a browser made from Chromium in ZL_BROWSER");
        let url = format!("--app=file:///{}", html.to_string_lossy().replace('\\', "/"));
        let mut child = std::process::Command::new(chrome).args([&url, "--no-first-run", "--no-default-browser-check", "--disable-sync", "--window-size=420,260"]).arg(format!("--user-data-dir={}", dir.join("profile").display())).spawn().unwrap();
        let end = Instant::now() + Duration::from_secs(10);
        let there = loop {
            let mut t = [0u16; 64];
            let n = unsafe { GetWindowTextW(crate::util::hwnd(wins::foreground()), &mut t) };
            if String::from_utf16_lossy(&t[..n.max(0) as usize]) == name {
                break true;
            }
            if Instant::now() > end {
                break false;
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        if there {
            std::thread::sleep(Duration::from_millis(700));
            look();
        }
        let _ = child.kill();
        let _ = child.wait();
        std::thread::sleep(Duration::from_millis(500));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(there, "the page did not come to the front");
    }
    #[test]
    #[ignore = "opens a browser for a moment"]
    fn a_browser_says_what_its_fields_are() {
        let framed = "<iframe srcdoc='<input type=password autofocus>'></iframe><script>onload = () => { let f = document.querySelector(\"iframe\"); f.focus(); f.contentDocument.querySelector(\"input\").focus() }</script>";
        let written = "<div id=a contenteditable role=textbox>x</div><script>onload = () => a.focus()</script>";
        for (name, body, secret) in [("zl-secret", "<input type=password autofocus>", true), ("zl-framed", framed, true), ("zl-plain", "<input autofocus>", false), ("zl-written", written, false)] {
            page(name, body, || {
                // The very first answer counts, as it does after a word was typed.
                let (ask, t) = (asker(), Instant::now());
                let first = hidden(ask.as_ref());
                println!("{name}: {first} after {:?}, then {}", t.elapsed(), hidden(ask.as_ref()));
                assert_eq!(first, secret, "{name}");
            });
        }
    }
    #[test]
    fn only_a_field_answers_for_itself() {
        let m = |kind, password, web, writable| meant(kind, password, web, || writable);
        // What a browser says at first, whatever has the keyboard.
        assert_eq!(m(UIA_PaneControlTypeId, false, false, false), None);
        assert_eq!(m(UIA_WindowControlTypeId, false, false, true), None);
        assert_eq!(m(UIA_DocumentControlTypeId, false, true, false), None);
        assert_eq!(m(UIA_EditControlTypeId, true, true, true), Some(true));
        assert_eq!(m(UIA_PaneControlTypeId, true, false, false), Some(true));
        for (kind, web) in [(UIA_EditControlTypeId, true), (UIA_EditControlTypeId, false), (UIA_DocumentControlTypeId, false), (UIA_TextControlTypeId, false)] {
            assert_eq!(m(kind, false, web, false), Some(false));
        }
        assert_eq!(m(UIA_DocumentControlTypeId, false, true, true), Some(false));
        // Nobody to ask.
        assert!(hidden(None));
    }
    #[test]
    fn a_text_is_written_over_its_word() {
        let v = strokes(2, "a\n€");
        let of = |i: &INPUT| unsafe { (i.Anonymous.ki.wVk.0, i.Anonymous.ki.wScan, i.Anonymous.ki.dwFlags.0) };
        let (up, unit) = (KEYEVENTF_KEYUP.0, KEYEVENTF_UNICODE.0);
        assert_eq!(
            v.iter().map(of).collect::<Vec<_>>(),
            [(8, 0, 0), (8, 0, up), (8, 0, 0), (8, 0, up), (0, 97, unit), (0, 97, unit | up), (16, 0, 0), (13, 0, 0), (13, 0, up), (16, 0, up), (0, 0x20ac, unit), (0, 0x20ac, unit | up)]
        );
        // So that the hook does not take it for typing.
        assert!(v.iter().all(|i| unsafe { i.Anonymous.ki.dwExtraInfo } == crate::keys::OURS));
        assert!(!ready("{date} {time}").contains('{') && ready("{date}").contains(|c: char| c.is_ascii_digit()));
    }
}
