//! Work done away from the interface: files, network, pictures. Each job sends its result back.
use smooth_core::agents::Agent;
use smooth_core::color::Color;
use smooth_core::class::Class;
use smooth_core::date::{self, Date};
use smooth_core::feeds::{self, Town, Weather};
use smooth_core::i18n::tr;
use smooth_core::ics::{self, Event};
use smooth_core::removal::Remove;
use smooth_core::stash::{is_shot, Picture, StashKind};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use smooth_platform::util::{data_dir, hwnd, thread, to_local};
use smooth_platform::Post;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

/// Everything that arrives from other threads.
pub enum Msg {
    Key(os::keys::Key),
    Track(Option<os::media::Track>),
    Players(Vec<os::media::Player>),
    Levels(os::audio::Levels),
    Sound(os::audio::Sound),
    Net(os::net::Net),
    Screens(Vec<os::power::Screen>),
    Schemes((Option<os::power::Mode>, Vec<os::power::Plan>)),
    InUse(os::privacy::InUse),
    Notes(os::notify::Event),
    Tray(os::tray::Event),
    Windows(os::wins::Change),
    Stats(os::stats::Stats),
    Top(Vec<os::stats::Process>),
    Release(crate::update::Answer),
    /// The new version is here and works, or what went wrong.
    Fetched(Result<smooth_core::release::Version, String>),
    /// It has taken the place of this one, which can end.
    Swapped(Result<(), String>),
    /// Permanent mode was switched, or not.
    Permanent(crate::permanent::Outcome),
    /// How much memory the cleaning gave.
    Freed(u64),
    Copied(Copied),
    /// The pointer moves with something dragged out of the stash.
    Dragged,
    /// It has been let go; `true` when somebody took it.
    Taken(bool),
    Icon(String, Option<Pixels>),
    /// The id and the name of an app that is gone, or what went wrong.
    Uninstalled(String, String, Result<(), String>),
    Apps(Vec<os::apps::App>),
    /// Installed apps changed on this computer.
    AppsChanged,
    /// What is pinned to the Windows taskbar.
    Pins(Vec<smooth_core::tasks::Shortcut>),
    Name(String, String),
    Recent(Vec<(String, String)>),
    Files(String, Class, Vec<os::files::Hit>),
    Facts(String, Option<os::files::Facts>),
    Bin(Option<(u64, u64)>),
    Programs(Option<Vec<smooth_core::updates::Update>>),
    /// The song, and its words. `None`: nobody could be asked.
    Lyrics(String, Option<smooth_core::lyrics::Lines>),
    Weather(Option<Weather>),
    Towns(Vec<Town>),
    Events(Vec<Event>),
    Github(Vec<(Date, u8, u32)>),
    /// The threads of T3 Code, if they could be read.
    Agents(Option<Vec<Agent>>),
    /// A small picture of the desktop, its colour, and blurred ones for glass, by screen.
    Wallpaper(Pixels, Option<Color>, Vec<(isize, Pixels)>),
    Wallpapers(Vec<os::wallpaper::Choice>),
    /// Windows shows another picture than before.
    OtherWallpaper,
    ChosenFolder(String),
    Mascot(Vec<(os::image::Pixels, u32)>),
    ChosenMascot(String),
    /// What would come of a picture as the wallpaper.
    ColourOf(String, Option<smooth_core::color::Color>),
    ChosenIcon(String, String),
    /// Colour under the pointer while picking; `true` when it was clicked.
    Picked(Option<(Color, i32, i32, bool)>),
}

/// A way back to the interface's thread, which it wakes up.
#[derive(Clone)]
pub struct Link {
    tx: Sender<Msg>,
    host: isize,
    woken: Arc<AtomicBool>,
}
impl Link {
    pub fn new(host: isize) -> (Link, Receiver<Msg>) {
        let (tx, rx) = channel();
        (Link { tx, host, woken: Default::default() }, rx)
    }
    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        // One wake-up is enough for any number of messages.
        if !self.woken.swap(true, SeqCst) {
            unsafe {
                let _ = PostMessageW(Some(hwnd(self.host)), crate::win::WAKE, WPARAM(0), LPARAM(0));
            }
        }
    }
    /// Call before reading the messages.
    pub fn awake(&self) {
        self.woken.store(false, SeqCst);
    }
    pub fn post<T: 'static>(&self, wrap: fn(T) -> Msg) -> Post<T> {
        let me = Mutex::new(self.clone());
        Arc::new(move |v| me.lock().unwrap().send(wrap(v)))
    }
}

/// Loads pictures. Windows takes some 35 ms for one icon of a store app, hence several threads. What was asked
/// for last comes first: that is what is on the screen now.
pub struct Loader(Arc<(Mutex<Vec<(String, Option<isize>)>>, Condvar)>);
impl Loader {
    pub fn new(link: &Link) -> Loader {
        let all = Arc::new((Mutex::new(vec![]), Condvar::new()));
        for _ in 0..4 {
            let (all, link) = (all.clone(), link.clone());
            thread("pictures", move || loop {
                let mut list = all.1.wait_while(all.0.lock().unwrap(), |l: &mut Vec<(String, Option<isize>)>| l.is_empty()).unwrap();
                let Some((key, window)) = list.pop() else { continue };
                drop(list);
                let p = crate::icons::load(&key, window);
                link.send(Msg::Icon(key, p));
            });
        }
        Loader(all)
    }
    pub fn load(&self, key: String, window: Option<isize>) {
        self.0 .0.lock().unwrap().push((key, window));
        self.0 .1.notify_one();
    }
}

pub struct Copied {
    pub kind: StashKind,
    pub picture: Option<Picture>,
    /// A small version of a screenshot, to show at once.
    pub small: Option<Pixels>,
}

/// Reads what was copied, when told that something was. Programs may take their time to hand it over,
/// and a big picture takes a while to save.
pub fn clips(link: &Link) -> Sender<()> {
    let (tx, rx) = channel::<()>();
    let link = link.clone();
    thread("clipboard", move || {
        let mut sequence = 0;
        while rx.recv().is_ok() {
            // Of several in a row only the last is still there.
            while rx.try_recv().is_ok() {}
            // What we copied ourselves is already where it belongs.
            if os::clipboard::owner() == link.host {
                continue;
            }
            // Asked first: the program may be gone once its picture has been read.
            let from = os::clipboard::owner_program().unwrap_or_default();
            let plain = |kind| Some(Copied { kind, picture: None, small: None });
            let c = os::clipboard::read_changed(0, &mut sequence).and_then(|c| match c {
                os::clipboard::Clip::Text(t) => plain(StashKind::Text(t)),
                os::clipboard::Clip::Files(f) => plain(StashKind::Files(f)),
                os::clipboard::Clip::Image(p) => keep_picture(&p, None, &from),
                os::clipboard::Clip::Png(b) => keep_picture(&os::image::decode(&b, 0).ok()?, Some(&b), &from),
            });
            if let Some(c) = c {
                link.send(Msg::Copied(c));
            }
        }
    });
    tx
}
/// The longer side of a picture that is looked at closely.
pub const BIG: u32 = 720;
/// Save a picture that was copied. It gets a name that says something wherever it is dragged to, in a
/// folder of its own.
fn keep_picture(p: &Pixels, png: Option<&[u8]>, from: &str) -> Option<Copied> {
    let shot = is_shot(from, os::keys::since_snip());
    let dir = data_dir().join("stash");
    // The same picture gets the same name, so copying it twice keeps it once.
    let sum = p.bgra.as_chunks::<8>().0.iter().fold(p.w as u64 * 31 + p.h as u64, |h, c| (h.rotate_left(5) ^ u64::from_le_bytes(*c)).wrapping_mul(0x517c_c1b7_2722_0a95));
    let own = dir.join(format!("{sum:016x}"));
    // Versions before 0.4 had no folders.
    let old = own.with_extension("png");
    let there = || std::fs::read_dir(&own).ok()?.flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "png"));
    let path = match Some(old).filter(|o| o.exists()).or_else(there) {
        Some(p) => p,
        None => {
            std::fs::create_dir_all(&own).ok()?;
            let what = if shot { tr("Screenshot") } else { tr("Picture") };
            let path = own.join(format!("{what} {}.png", date::stamp(os::util::local_now())));
            match png {
                Some(b) => smooth_core::store::write_atomic(&path, b).ok()?,
                None => os::image::save_png(&path, p).ok()?,
            }
            path
        }
    };
    let k = (BIG as f32 / p.w.max(p.h) as f32).min(1.0);
    Some(Copied {
        picture: Some(Picture { w: p.w, h: p.h, bytes: path.metadata().map_or(0, |m| m.len()), shot }),
        small: shot.then(|| p.shrink((p.w as f32 * k) as u32, (p.h as f32 * k) as u32)),
        kind: StashKind::Image(path.to_string_lossy().into_owned()),
    })
}

#[derive(Clone, Copy)]
pub struct StatsAsk {
    pub network: bool,
    pub disks: bool,
    pub disk_activity: bool,
    pub gpu: bool,
    /// Also list which programs take the most.
    pub top: bool,
}

/// Measures the computer when asked.
pub fn stats(link: &Link) -> Sender<StatsAsk> {
    let (tx, rx) = channel::<StatsAsk>();
    let link = link.clone();
    thread("stats", move || {
        let mut s = os::stats::Sampler::default();
        while let Ok(mut ask) = rx.recv() {
            while let Ok(next) = rx.try_recv() {
                ask = StatsAsk { top: ask.top || next.top, ..next };
            }
            // The list first: a disk that has to wake up can hold up the rest for seconds.
            if ask.top {
                link.send(Msg::Top(s.top(6)));
            }
            let gpu = if ask.gpu { s.gpu() } else { None };
            let inside = s.inside(ask.gpu);
            link.send(Msg::Stats(os::stats::Stats { gpu, inside, ..s.sample_requested(ask.disks, ask.disk_activity, ask.network) }));
        }
    });
    tx
}

static APPS: AtomicU64 = AtomicU64::new(0);
pub fn apps(link: &Link) {
    let link = link.clone();
    let turn = APPS.fetch_add(1, SeqCst) + 1;
    thread("apps", move || {
        // Quick to read, so the bar does not wait for the list of apps to have its pins.
        link.send(Msg::Pins(os::apps::taskbar_pins()));
        let mut v = os::apps::installed();
        for g in os::apps::steam() {
            // Keep the Start shortcut and let the manifest supply the game folder.
            if let Some(a) = v.iter_mut().find(|a| smooth_core::tasks::same_steam_game(&a.id, &a.name, &g.id, &g.name)) {
                if a.id == g.id && a.place.is_empty() {
                    a.place = g.place;
                }
            } else {
                v.push(g);
            }
        }
        v.sort_by_key(|a| a.name.chars().flat_map(|c| smooth_core::search::fold(c).to_lowercase()).collect::<String>());
        // A newer scan has started in the meantime.
        if APPS.load(SeqCst) == turn {
            link.send(Msg::Apps(v));
        }
    });
}
/// Have the icons of all apps on the disk, so that Start has them at once. Costs something only the first
/// time and after a while, and then takes it easy.
pub fn keep_icons(ids: Vec<String>) {
    static TURN: AtomicU64 = AtomicU64::new(0);
    let turn = TURN.fetch_add(1, SeqCst) + 1;
    thread("icons", move || {
        os::util::low_priority();
        std::thread::sleep(Duration::from_secs(4));
        for id in ids {
            if TURN.load(SeqCst) != turn {
                return;
            }
            if crate::icons::keep(&id) {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        crate::icons::sweep();
    });
}
/// Remove an app, and tell when it is gone. An uninstaller asks questions and starts others to do the
/// work, so what counts is the list of Windows. After ten minutes nobody waits any more.
pub fn uninstall(link: &Link, a: os::apps::App) {
    let link = link.clone();
    thread("uninstall", move || {
        let there = || match &a.remove {
            Remove::Entry(e) => os::apps::listed(e),
            Remove::Steam(_) => os::apps::steam().iter().any(|g| g.id == a.id),
            _ => false,
        };
        let done = match os::apps::uninstall(&a.remove) {
            Ok(false) => return,
            Ok(true) => {
                let mut turns = 0;
                while there() {
                    turns += 1;
                    if turns > 300 {
                        return;
                    }
                    std::thread::sleep(Duration::from_secs(2));
                }
                Ok(())
            }
            Err(e) => Err(e),
        };
        link.send(Msg::Uninstalled(a.id, a.name, done));
    });
}
pub fn describe(link: &Link, exe: String) {
    let link = link.clone();
    thread("name", move || {
        let name = os::wins::describe(&exe);
        link.send(Msg::Name(exe, name));
    });
}
pub fn recent(link: &Link) {
    let link = link.clone();
    thread("recent", move || link.send(Msg::Recent(os::apps::recent(6))));
}
pub fn wallpapers(link: &Link, folder: String) {
    let link = link.clone();
    thread("wallpapers", move || link.send(Msg::Wallpapers(os::wallpaper::choices(&folder, 200))));
}

static QUERY: AtomicU64 = AtomicU64::new(0);
/// `list`: as many as somebody may want to go through, and not only the best.
pub fn files(link: &Link, query: String, class: Class, list: bool) {
    let link = link.clone();
    let turn = QUERY.fetch_add(1, SeqCst) + 1;
    thread("files", move || {
        // Of everything there are some of every class.
        let max = if class == Class::All { 8 } else { 60 };
        let all = if list { max * Class::ALL.len() } else { max };
        // Something else may be typed in the meantime.
        let current = || QUERY.load(SeqCst) == turn;
        let send = |v: &[os::files::Hit]| {
            let v = v.iter().filter(|h| class.has(Class::of(&h.name, h.folder))).take(all).cloned().collect();
            if current() {
                link.send(Msg::Files(query.clone(), class, v));
            }
        };
        if let Some(path) = os::files::typed_path(&query) {
            return send(&os::files::at(&path, if list { 200 } else { max }));
        }
        // What is in memory first, then what only the index of Windows knows.
        let ours = os::files::quick(&query, max, class);
        // With every disk in our own list there is nothing left to ask.
        let done = ours.is_some() && os::names::everywhere();
        let mut hits = ours.unwrap_or_default();
        if done || !hits.is_empty() || query.is_empty() {
            send(&hits);
        }
        if done || query.is_empty() {
            return;
        }
        if hits.len() < max && current() {
            for h in os::files::search(&query, max).unwrap_or_default() {
                if hits.len() < max && !hits.iter().any(|x| x.path.eq_ignore_ascii_case(&h.path)) {
                    hits.push(h);
                }
            }
            send(&hits);
        }
        if hits.len() < max && current() {
            let more = os::files::elsewhere(&query, max - hits.len());
            if !more.is_empty() {
                hits.extend(more);
                send(&hits);
            }
        }
    });
}
pub fn facts(link: &Link, path: String) {
    let link = link.clone();
    thread("facts", move || {
        let f = os::files::facts(&path);
        link.send(Msg::Facts(path, f));
    });
}

pub fn weather(link: &Link, t: &Town) {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.3}&longitude={:.3}&current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day&hourly=temperature_2m,weather_code,precipitation_probability&daily=weather_code,temperature_2m_max,temperature_2m_min,uv_index_max,precipitation_probability_max,sunrise,sunset&timezone=auto&forecast_days=7",
        t.lat, t.lon
    );
    let link = link.clone();
    thread("weather", move || link.send(Msg::Weather(os::web::get(&url).ok().and_then(|j| feeds::weather(&j)))));
}
/// What is in the recycle bin. `empty`: nothing any more.
pub fn bin(link: &Link, empty: bool) {
    let link = link.clone();
    thread("bin", move || {
        if empty {
            let _ = os::files::empty_bin();
        }
        link.send(Msg::Bin(os::files::in_bin()));
    });
}
pub fn programs(link: &Link) {
    let link = link.clone();
    thread("programs", move || link.send(Msg::Programs(os::updates::pending())));
}
/// `song`: as `State::song` calls it. A test does not tell anyone what is playing: it reads `lyrics.json`.
pub fn lyrics(link: &Link, song: String, title: &str, artist: &str, duration: f64, test: bool) {
    let link = link.clone();
    let (title, artist) = smooth_core::lyrics::asked(title, artist);
    thread("lyrics", move || {
        let found = if test {
            let own = std::fs::read_to_string(data_dir().join("lyrics.json")).unwrap_or_default();
            Some(smooth_core::lyrics::choose(&own, &title, duration).map(|l| l.1))
        } else {
            words_of(&title, &artist, duration).ok()
        };
        link.send(Msg::Lyrics(song, found.map(Option::unwrap_or_default)));
    });
}
/// The words of a recording. An error only if nobody could be asked.
fn words_of(title: &str, artist: &str, duration: f64) -> windows::core::Result<Option<smooth_core::lyrics::Lines>> {
    use smooth_core::lyrics;
    let get = |u: String| match os::web::get(&u) {
        Ok(j) => Ok(Some(j)),
        Err(e) if os::web::missing(&e) => Ok(None),
        Err(e) => Err(e),
    };
    let this = if duration > 0.0 { get(lyrics::exact(title, artist, duration))?.and_then(|j| lyrics::one(&j)) } else { None };
    if this.as_ref().is_some_and(|l| l.0) {
        return Ok(this.map(|l| l.1));
    }
    // Someone else may have told the moment of every word.
    let other = get(lyrics::address(title, artist))?.and_then(|j| lyrics::choose(&j, title, duration));
    Ok(match (this, other) {
        (Some(t), Some(o)) => Some(if o.0 { o } else { t }),
        (t, o) => t.or(o),
    }
    .map(|l| l.1))
}
pub fn towns(link: &Link, name: &str) {
    // It knows `zh`, but not `zh-tw`.
    let lang = smooth_core::i18n::language_code().split('-').next().unwrap_or("en");
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?count=6&language={lang}&name={}", smooth_core::search::encode(name));
    let link = link.clone();
    thread("towns", move || link.send(Msg::Towns(os::web::get(&url).map(|j| feeds::towns(&j)).unwrap_or_default())));
}
/// Calendars from last year to next year; a calendar that cannot be fetched keeps its last copy.
pub fn calendars(link: &Link, urls: Vec<String>) {
    let link = link.clone();
    thread("calendars", move || {
        let today = Date::of(os::util::local_now());
        let dir = data_dir().join("calendars");
        let _ = std::fs::create_dir_all(&dir);
        let mut all = vec![];
        for u in &urls {
            let copy = dir.join(format!("{:016x}.ics", hash(u)));
            let text = match os::web::get(u) {
                Ok(t) if t.contains("BEGIN:VCALENDAR") => {
                    let _ = smooth_core::store::write_atomic(&copy, t.as_bytes());
                    t
                }
                _ => std::fs::read_to_string(&copy).unwrap_or_default(),
            };
            all.extend(ics::events(&text, today.add(-60), today.add(370), &to_local));
        }
        all.sort_by_key(|e| e.start);
        link.send(Msg::Events(all));
    });
}
fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
pub fn github(link: &Link, user: &str) {
    if user.is_empty() || !user.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return;
    }
    let url = format!("https://github.com/users/{user}/contributions");
    let link = link.clone();
    thread("github", move || {
        if let Ok(t) = os::web::get(&url) {
            link.send(Msg::Github(feeds::contributions(&t)));
        }
    });
}

pub fn agents(link: &Link) {
    let link = link.clone();
    thread("agents", move || {
        let rows = os::agents::root().and_then(|r| os::agents::read(&r));
        link.send(Msg::Agents(rows.map(|r| smooth_core::agents::agents(&r))));
    });
}

/// `screens`: the ones that need a blurred picture, as id, x, y, width, height.
pub fn wallpaper(link: &Link, main: (i32, i32), screens: Vec<(isize, i32, i32, i32, i32)>) {
    // A big picture takes longer than a small one. Only the last one asked for counts.
    static LAST: AtomicU32 = AtomicU32::new(0);
    let mine = LAST.fetch_add(1, SeqCst) + 1;
    let link = link.clone();
    thread("wallpaper", move || {
        let small = os::wallpaper::pixels(&os::wallpaper::current(main.0, main.1), 320, 180);
        let accent = smooth_core::color::accent(&small.rgba());
        let blurred = screens
            .into_iter()
            .map(|(id, x, y, w, h)| {
                let mut p = os::wallpaper::pixels(&os::wallpaper::current(x + w / 2, y + h / 2), (w / 8).max(1) as u32, (h / 8).max(1) as u32);
                p.blur(9);
                (id, p)
            })
            .collect();
        if LAST.load(SeqCst) == mine {
            link.send(Msg::Wallpaper(small, accent, blurred));
        }
    });
}

/// The colour that `wallpaper` would find if this were the one.
pub fn colour_of(link: &Link, path: String) {
    let link = link.clone();
    thread("colour", move || {
        let p = os::wallpaper::pixels(&os::wallpaper::Picture::File(os::wallpaper::picture(&path)), 320, 180);
        link.send(Msg::ColourOf(path, smooth_core::color::accent(&p.rgba())));
    });
}

/// Read the user's own picture, of which the longer side is that long.
pub fn mascot(link: &Link, path: String, max: u32) {
    let link = link.clone();
    thread("mascot", move || {
        if let Ok(v) = os::image::moving(&path, max) {
            link.send(Msg::Mascot(v));
        }
    });
}
pub fn choose_mascot(link: &Link) {
    let link = link.clone();
    thread("mascot", move || {
        if let Some(p) = crate::pick::file() {
            link.send(Msg::ChosenMascot(p));
        }
    });
}
/// Let the user choose the folder with the wallpapers.
pub fn choose_folder(link: &Link) {
    let link = link.clone();
    thread("folder", move || {
        if let Some(p) = crate::pick::folder() {
            link.send(Msg::ChosenFolder(p));
        }
    });
}

/// Let the user choose a picture for an app.
pub fn choose_icon(link: &Link, id: String) {
    let link = link.clone();
    thread("icon", move || {
        if let Some(p) = crate::pick::file() {
            link.send(Msg::ChosenIcon(id, p));
        }
    });
}

#[cfg(test)]
mod web {
    /// Asks a server, so it only runs when told to: `cargo test -p smooth-shell web:: -- --ignored`.
    #[test]
    #[ignore]
    fn a_known_song_has_a_moment_for_every_word() {
        let l = super::words_of("Never Gonna Give You Up", "Rick Astley", 213.0).unwrap().unwrap();
        assert!(l.len() > 40 && l.iter().filter(|l| l.words.len() > 1).count() > 30, "{}", l.len());
        assert!(super::words_of("Zerolestia has no such song", "Nobody at all", 100.0).unwrap().is_none());
    }
}
