//! What typing in Start finds.
use crate::state::*;
use crate::ui::g;
use smooth_core::class::Class;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::{calc, quickadd, search};

/// Pages of Windows settings people look for, with words they might type.
const PAGES: &[(&str, &str, char)] = &[
    ("Display", "ms-settings:display", g::SCREEN),
    ("Sound", "ms-settings:sound", g::SPEAKER),
    ("Bluetooth and devices", "ms-settings:bluetooth", g::BLUETOOTH),
    ("Wi-Fi", "ms-settings:network-wifi", g::WIFI[4]),
    ("Network and internet", "ms-settings:network", g::NETWORK),
    ("Wallpaper", "ms-settings:personalization-background", g::PICTURE),
    ("Colours", "ms-settings:personalization-colors", g::BRUSH),
    ("Installed apps", "ms-settings:appsfeatures", g::APPS),
    ("Default apps", "ms-settings:defaultapps", g::APPS),
    ("Startup apps", "ms-settings:startupapps", g::APPS),
    ("Windows Update", "ms-settings:windowsupdate", g::RESTART),
    ("Power and sleep", "ms-settings:powersleep", g::POWER),
    ("Storage", "ms-settings:storagesense", g::DISK),
    ("Mouse", "ms-settings:mousetouchpad", g::SETTINGS),
    ("Keyboard", "ms-settings:easeofaccess-keyboard", g::KEYBOARD),
    ("Language and region", "ms-settings:regionlanguage", g::GLOBE),
    ("Date and time", "ms-settings:dateandtime", g::CLOCK),
    ("Printers and scanners", "ms-settings:printers", g::FILE),
    ("Accounts", "ms-settings:yourinfo", g::PERSON),
    ("Privacy and security", "ms-settings:privacy", g::SHIELD),
    ("Windows Security", "windowsdefender:", g::SHIELD),
    ("Night light", "ms-settings:nightlight", g::NIGHT),
    ("Taskbar", "ms-settings:taskbar", g::APPS),
    ("About this PC", "ms-settings:about", g::INFO),
];

pub fn hit(title: &str, sub: &str, icon: IconRef, kind: &'static str, act: Act, score: i32) -> Hit {
    Hit { title: title.into(), sub: sub.into(), icon, act, kind, class: Class::All, group: "", more: vec![], score }
}

pub fn app_hit(st: &State, id: &str, score: i32) -> Hit {
    let key = st.cfg.bar.icons.get(id).cloned().unwrap_or(id.into());
    let game = id.starts_with("steam:");
    let mut h = hit(&st.app_name(id), "", IconRef::App(key), if game { tr("Game") } else { tr("App") }, Act::Launch(id.into()), score);
    h.more = with_app(st, id).concat();
    h.class = Class::Apps;
    h
}
/// Where the program of an app is.
pub fn place(st: &State, id: &str) -> Option<(char, &'static str, Act)> {
    let a = st.app(id);
    let act = match a {
        // A pinned program goes by its path.
        None if id.contains(":\\") => Act::Reveal(id.into()),
        Some(a) if a.target.contains(":\\") => Act::Reveal(a.target.clone()),
        Some(a) if !a.place.is_empty() => Act::Url(a.place.clone()),
        _ => return None,
    };
    Some((g::FOLDER, tr("Open file location"), act))
}
/// What else can be done with an app: to run it, to have it at hand, to be rid of it.
pub fn with_app(st: &State, id: &str) -> [Vec<(char, &'static str, Act)>; 3] {
    let mut run = vec![];
    if !id.starts_with("steam:") {
        run.push((g::SHIELD, tr("Run as administrator"), Act::Admin(id.into())));
    }
    run.extend(place(st, id));
    if let Some((family, _)) = id.split_once('!') {
        run.push((g::SETTINGS, tr("App settings"), Act::Url(format!("ms-settings:appsfeatures-app?{family}"))));
    }
    let mut v = vec![];
    let start = crate::views::start::pinned(st).iter().any(|p| p == id);
    v.push(if start { (g::UNPIN, tr("Unpin from Start"), Act::StartPin(id.into(), false)) } else { (g::PIN, tr("Pin to Start"), Act::StartPin(id.into(), true)) });
    let bar = st.pins().iter().any(|p| p == id);
    v.push(if bar { (g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.into())) } else { (g::PIN, tr("Pin to the bar"), Act::Pin(id.into())) });
    let gone = match st.app(id).map_or(&Remove::No, |a| &a.remove) {
        Remove::No => vec![],
        // Steam asks by itself, and the list of Windows has a button of its own.
        Remove::Steam(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Uninstall(id.into()))],
        Remove::List => vec![(g::DELETE, tr("Uninstall…"), Act::Url("ms-settings:appsfeatures".into()))],
        Remove::Package(_) | Remove::Entry(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Open(What::Menu(Menu::Uninstall(id.into()))))],
    };
    [run, v, gone]
}
/// After something was pinned or unpinned, with the results still on the screen.
pub fn pins_changed(st: &mut State) {
    let more: Vec<_> = st.results.iter().map(|h| if let Act::Launch(id) = &h.act { Some(with_app(st, id).concat()) } else { None }).collect();
    for (h, more) in st.results.iter_mut().zip(more) {
        h.more = more.unwrap_or(std::mem::take(&mut h.more));
    }
}
pub fn file_hit(f: &smooth_platform::files::Hit) -> Hit {
    let dir = std::path::Path::new(&f.path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let class = Class::of(&f.name, f.folder);
    let kind = match class {
        Class::Folders => tr("Folder"),
        Class::Documents => tr("Document"),
        Class::Pictures => tr("Picture"),
        Class::Videos => tr("Video"),
        Class::Audio => tr("Audio"),
        _ => tr("File"),
    };
    let mut h = hit(&f.name, &dir, IconRef::File(f.path.clone()), kind, Act::Url(f.path.clone()), 59);
    h.class = class;
    h.more = vec![(g::FOLDER, tr("Show in folder"), Act::Reveal(f.path.clone())), (g::COPY, tr("Copy the path"), Act::Copy(f.path.clone()))];
    if f.folder && smooth_platform::names::everywhere() {
        let path = f.path.clone();
        let skip = move |c: &mut smooth_core::config::Config| if !c.search.skip.contains(&path) { c.search.skip.push(path.clone()) };
        h.more.push((g::HIDE, tr("Do not search here"), Act::Set(std::rc::Rc::new(skip))));
    }
    h
}

/// What a command is called when it is typed: one word.
fn word(name: &'static str) -> String {
    tr(name).split_whitespace().next().unwrap_or(name).to_lowercase()
}
/// What follows the name of the command that shows the wallpapers, once it is complete.
pub fn walls(query: &str) -> Option<&str> {
    walls_as(tr("Wallpaper"), query)
}
fn walls_as<'a>(name: &str, query: &'a str) -> Option<&'a str> {
    let (first, rest) = query.trim_start().strip_prefix('>')?.trim_start().split_once(char::is_whitespace)?;
    let first = first.to_lowercase();
    let rest = rest.trim();
    // Where the name has several words, the others are no part of what is looked for.
    let (own, more) = name.split_once(char::is_whitespace).unwrap_or((name, ""));
    let cut = rest.get(..more.len()).filter(|r| !more.is_empty() && r.to_lowercase() == more.to_lowercase()).map_or(rest, |_| rest[more.len()..].trim());
    (first == own.to_lowercase() || first == "wallpaper").then_some(cut)
}
/// What Start has to show before anything is typed: what is pinned, what was opened last, then everything else.
fn idle(st: &State) -> Vec<Hit> {
    let pins = crate::views::start::pinned(st);
    let under = |h: Hit, group| Hit { group, ..h };
    let mut v: Vec<Hit> = pins.iter().map(|id| under(app_hit(st, id, 0), tr("Pinned"))).collect();
    if st.cfg.search.recent && st.class == Class::All {
        v.extend(st.recent.iter().map(|(name, path)| under(file_hit(&smooth_platform::files::Hit { name: name.clone(), path: path.clone(), folder: false }), tr("Recent"))));
    }
    let rest = st.apps.iter().filter(|a| st.cfg.search.all_apps && !pins.contains(&a.id));
    v.extend(rest.map(|a| under(app_hit(st, &a.id, 0), tr("All apps"))));
    v
}
pub fn class_name(c: Class) -> &'static str {
    match c {
        Class::All => tr("All"),
        Class::Apps => tr("Apps"),
        Class::Folders => tr("Folders"),
        Class::Documents => tr("Documents"),
        Class::Pictures => tr("Pictures"),
        Class::Videos => tr("Videos"),
        Class::Audio => tr("Audio"),
        Class::Others => tr("Others"),
    }
}
/// How many of each there are among everything. The others are under their own heading.
pub const EACH: usize = 4;
/// All that Start shows as a list, in that order: of everything the best one, then the others by what they are.
pub fn listed(st: &State, query: &str) -> Vec<Hit> {
    let q = query.trim();
    if command(q) {
        return results(st, query);
    }
    if smooth_platform::files::typed_path(q).is_some() && !st.found.is_empty() {
        return st.found.iter().filter(|h| st.class.has(h.class)).cloned().collect();
    }
    if q.is_empty() && !st.class.file() {
        return idle(st);
    }
    let mut v = if st.class.file() { vec![] } else { results(st, query) };
    v.extend(st.found.iter().cloned());
    v.retain(|h| st.class.has(h.class));
    sort(&mut v);
    if st.class != Class::All {
        return v;
    }
    let mut all = v.into_iter();
    let Some(best) = all.next() else { return vec![] };
    let mut groups: Vec<Vec<Hit>> = vec![];
    for h in all {
        let group = if h.class == Class::All { h.kind } else { class_name(h.class) };
        let at = groups.iter().position(|g| g[0].group == group).unwrap_or_else(|| {
            groups.push(vec![]);
            groups.len() - 1
        });
        if groups[at].len() < EACH {
            groups[at].push(Hit { group, ..h });
        }
    }
    std::iter::once(Hit { group: tr("Top hit"), ..best }).chain(groups.into_iter().flatten()).collect()
}
/// Those that still answer when something else is typed. The others are gone at once, and new ones come a moment later.
pub fn still(found: &mut Vec<Hit>, class: Class, query: &str) {
    let q = query.trim().to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    let path = smooth_platform::files::typed_path(&q).is_some();
    found.retain(|h| !path && !words.is_empty() && class.has(h.class) && { let t = h.title.to_lowercase(); words.iter().all(|w| t.contains(w)) });
}
/// After `>`: what this can do, and not what there is.
fn commands(st: &State, q: &str) -> Vec<Hit> {
    use smooth_core::config::{Config, Glass, Theme};
    let set = |f: fn(&mut Config)| Act::Set(std::rc::Rc::new(f));
    let solid = st.cfg.look.glass == Glass::Solid;
    let all: [(&'static str, &'static str, char, Act); 19] = [
        ("Wallpaper", tr("Choose another picture"), g::PICTURE, Act::Type(format!(">{} ", word("Wallpaper")))),
        ("Another wallpaper", tr("Any one, at once"), g::SHUFFLE, Act::Shuffle),
        ("Dark", tr("Theme"), g::MOON, set(|c| c.look.theme = Theme::Dark)),
        ("Light", tr("Theme"), g::SUN, set(|c| c.look.theme = Theme::Light)),
        ("Glass", if solid { tr("Let what is behind shine through") } else { tr("Nothing shines through") }, g::BRUSH, if solid { set(|c| c.look.glass = Glass::Live) } else { set(|c| c.look.glass = Glass::Solid) }),
        ("Colour picker", tr("Take a colour from the screen"), g::PICKER, Act::ColorPicker),
        ("Screenshot", tr("Take a picture of the screen"), g::PICTURE, Act::Url("ms-screenclip:".into())),
        ("Clipboard", tr("What was copied"), g::STASH, Act::Open(What::Clips)),
        ("Focus", tr("Silence and a timer"), g::FOCUS, Act::Focus),
        ("Keep awake", tr("The computer does not fall asleep"), g::CUP, Act::Awake),
        ("Updates", tr("Newer versions of programs"), g::PACKAGE, Act::Open(What::Quick(Quick::Updates))),
        ("Dashboard", tr("The day, music and performance"), g::HOME, Act::Open(What::Dash)),
        ("Settings", tr("Change how all of this looks and works"), g::SETTINGS, Act::Open(What::Settings(Page::General))),
        ("Task Manager", tr("What is running"), g::SPEED, Act::Tasks),
        ("Lock", tr("Power"), g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", tr("Power"), g::MOON, Act::Session(Session::Sleep)),
        ("Sign out", tr("Power"), g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Restart", tr("Power"), g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", tr("Power"), g::POWER, Act::Session(Session::ShutDown)),
    ];
    let mut v: Vec<Hit> = all
        .into_iter()
        .filter_map(|(name, sub, glyph, act)| {
            let score = if q.is_empty() { Some(0) } else { search::score(q, tr(name)).max(search::score(q, name)) }?;
            Some(hit(tr(name), sub, IconRef::Glyph(glyph), tr("Command"), act, score))
        })
        .collect();
    v.extend(arranging(st, q));
    v.sort_by_key(|h| -h.score);
    v
}

/// Does this ask for something other than a search: `>` for commands, `!` for snippets?
pub fn command(q: &str) -> bool {
    q.starts_with(['>', '!'])
}
/// The snippets this could mean, by what is typed for them or by what they say.
fn snippets(st: &State, q: &str) -> Vec<Hit> {
    let list = &st.cfg.snippets.list;
    if list.is_empty() {
        return vec![hit(tr("Add a snippet"), tr("A short word that becomes a longer text"), IconRef::Glyph(g::ADD), tr("Snippet"), Act::Open(What::Settings(crate::state::Page::Snippets)), 0)];
    }
    let mut v: Vec<Hit> = list.iter().filter_map(|s| {
        let score = if q.is_empty() { 0 } else { search::score(q, &s.key).max(search::score(q, s.key.trim_start_matches(|c: char| !c.is_alphanumeric()))).max(search::score(q, &s.text).map(|s| s - 200))? };
        let mut h = hit(&s.key, &s.text, IconRef::Glyph(g::TEXT), tr("Snippet"), Act::Write(s.text.clone(), true), score);
        h.more = vec![(g::COPY, tr("Copy"), Act::Write(s.text.clone(), false))];
        Some(h)
    }).collect();
    v.sort_by_key(|h| -h.score);
    v
}
/// Where a window can be put: what that is called, its picture, and the keys for it next to Win and Alt.
pub fn spots() -> [(&'static str, char, smooth_platform::wins::Spot, &'static str); 14] {
    use smooth_platform::wins::Spot;
    [
        ("Left half", g::DOCK_LEFT, Spot::Left, "←"),
        ("Right half", g::DOCK_RIGHT, Spot::Right, "→"),
        ("Top half", g::UP, Spot::Top, "↑"),
        ("Bottom half", g::DOCK_BOTTOM, Spot::Bottom, "↓"),
        ("Left third", g::DOCK_LEFT, Spot::FirstThird, "1"),
        ("Middle third", g::WINDOW, Spot::MiddleThird, "2"),
        ("Right third", g::DOCK_RIGHT, Spot::LastThird, "3"),
        ("Left two thirds", g::DOCK_LEFT, Spot::FirstTwoThirds, "4"),
        ("Right two thirds", g::DOCK_RIGHT, Spot::LastTwoThirds, "5"),
        ("Centre the window", g::WINDOW, Spot::Centre, "C"),
        ("Maximise the window", g::FULL, Spot::Full, "Enter"),
        ("Put the window back", g::BACK, Spot::Back, "Backspace"),
        ("To the next screen", g::SCREEN, Spot::NextScreen, "N"),
        ("Always on top", g::PIN, Spot::OnTop, "P"),
    ]
}
fn arranging(st: &State, q: &str) -> Vec<Hit> {
    let hits = spots().into_iter().filter_map(|(name, glyph, spot, keys)| {
        let score = if q.is_empty() { 0 } else { search::score(q, tr(name)).max(search::score(q, name))? };
        let sub = if st.cfg.general.arrange_keys { format!("Win + Alt + {keys}") } else { tr("The window in front").into() };
        Some(hit(tr(name), &sub, IconRef::Glyph(glyph), tr("Command"), Act::Arrange(spot), score))
    });
    hits.collect()
}

/// Everything that can be answered at once. Files arrive later, from `file_hit`.
pub fn results(st: &State, query: &str) -> Vec<Hit> {
    let q = query.trim();
    if q.is_empty() {
        return vec![];
    }
    if let Some(name) = walls(query) {
        let mut v: Vec<Hit> = st
            .wallpapers
            .iter()
            .filter(|w| !st.only_liked || st.cfg.search.liked.contains(&w.path))
            .filter_map(|w| {
                let score = if name.is_empty() { 0 } else { search::score(name, &w.name)? };
                Some(hit(&w.name, "", IconRef::File(format!("wall:{}", w.picture)), tr("Wallpaper"), Act::Wallpaper(w.path.clone()), score))
            })
            .collect();
        v.sort_by_key(|h| -h.score);
        return v;
    }
    if let Some(q) = q.strip_prefix('!') {
        return snippets(st, q.trim());
    }
    if let Some(q) = q.strip_prefix('>') {
        return commands(st, q.trim());
    }
    let mut v = vec![];
    if let Some(p) = smooth_platform::files::typed_path(q) {
        // Until the disk has answered, so that Enter opens it at once and does not ask the web.
        let at = std::path::Path::new(&p);
        let (name, dir) = (at.file_name().unwrap_or(at.as_os_str()).to_string_lossy(), at.parent().map(|d| d.to_string_lossy()).unwrap_or_default());
        return vec![hit(&name, &dir, IconRef::Glyph(g::FILE), tr("File"), Act::Url(p.clone()), 58)];
    }
    if let Some(x) = calc::eval(q, smooth_platform::util::decimal_comma()) {
        let s = calc::show(x);
        v.push(hit(&s, q, IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(s.replace(' ', "")), 1000));
    } else if let Some(a) = smooth_core::units::convert(q, smooth_platform::util::decimal_comma()) {
        v.push(hit(&a.text, q, IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(a.value), 1000));
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    if let Some(s) = quickadd::timer(q) {
        v.push(hit(&format!("{} {}", tr("Timer"), smooth_core::i18n::exact(s)), "", IconRef::Glyph(g::TIMER), tr("Command"), Act::Timer(s), 990));
    }
    if let Some((name, url)) = search::shortcut(q) {
        v.push(hit(&format!("{}: {}", name, words[1..].join(" ")), "", IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(url), 950));
    }
    for a in &st.apps {
        if let Some(s) = search::score(q, &a.name) {
            // Something already open or pinned is more likely to be meant.
            let known = st.tasks.iter().any(|t| t.id == a.id) as i32 * 25;
            v.push(app_hit(st, &a.id, s + known));
        }
    }
    let commands: [(&'static str, char, Act); 12] = [
        ("Settings", g::SETTINGS, Act::Open(What::Settings(Page::General))),
        ("Lock", g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", g::MOON, Act::Session(Session::Sleep)),
        ("Restart", g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", g::POWER, Act::Session(Session::ShutDown)),
        ("Sign out", g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Focus", g::FOCUS, Act::Focus),
        ("Quick settings", g::SETTINGS, Act::Open(What::Quick(Quick::Main))),
        ("Screenshot", g::PICTURE, Act::Url("ms-screenclip:".into())),
        ("Clipboard", g::STASH, Act::Open(What::Clips)),
        ("Colour picker", g::PICKER, Act::ColorPicker),
        ("Weather", g::SUN, Act::Open(What::Weather)),
    ];
    for (name, glyph, act) in commands {
        if name == "Weather" && st.weather.is_none() {
            continue;
        }
        if let Some(s) = search::score(q, tr(name)).max(search::score(q, name)) {
            v.push(hit(tr(name), smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, s - 30));
        }
    }
    v.extend(arranging(st, q).into_iter().map(|h| Hit { score: h.score - 30, ..h }));
    for (name, url, glyph) in PAGES {
        if let Some(s) = search::score(q, tr(name)).max(search::score(q, name)) {
            v.push(hit(tr(name), tr("Windows settings"), IconRef::Glyph(*glyph), tr("Settings"), Act::Url(url.to_string()), s - 45));
        }
    }
    v.extend(crate::tools::hits(st, q));
    for w in &st.wins {
        if q.chars().count() >= 3 {
            if let Some(s) = search::score(q, &w.title).filter(|s| *s > 100) {
                let id = st.owner.get(&w.hwnd).cloned().unwrap_or_default();
                v.push(hit(&w.title, &st.app_name(&id), IconRef::App(id), tr("Open window"), Act::Window(w.hwnd), s - 70));
            }
        }
    }
    if let Some(u) = search::as_url(q) {
        v.push(hit(q, tr("Open in the browser"), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(u), 940));
    }
    let e = st.cfg.search.engine;
    v.push(hit(q, &tr("Search with {}").replace("{}", e.name()), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(e.url(q)), 40));
    sort(&mut v);
    v
}
pub fn sort(v: &mut [Hit]) {
    // Files come in the order of how well they answer, which stays.
    let len = |h: &Hit| if matches!(h.icon, IconRef::File(_)) { 0 } else { h.title.len() };
    v.sort_by(|a, b| b.score.cmp(&a.score).then(len(a).cmp(&len(b))));
}
/// Recompute search results after the app list changed, keeping file hits that arrived earlier.
pub fn refresh(st: &State, query: &str, previous: &[Hit]) -> Vec<Hit> {
    let mut v = results(st, query);
    if !v.is_empty() && !command(query.trim_start()) {
        v.extend(previous.iter().filter(|h| matches!(h.icon, IconRef::File(_))).cloned());
        sort(&mut v);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = ["Notepad", "Notion", "Steam", "Calculator"].iter().map(|n| smooth_platform::apps::App { id: n.to_lowercase(), name: n.to_string(), ..Default::default() }).collect();
        st
    }
    #[test]
    fn the_obvious_answer_comes_first() {
        let st = state();
        let first = |q: &str| results(&st, q)[0].title.clone();
        assert_eq!(first("notep"), "Notepad");
        assert_eq!(first("2+2*3"), "8");
        assert_eq!(first("timer 10"), "Timer 10m");
        assert_eq!(first("таймер 10"), "Timer 10m");
        assert_eq!(first("таймер 1ч 30м"), "Timer 1h 30m");
        assert_eq!(first("yt lofi beats"), "YouTube: lofi beats");
        assert_eq!(first("rust-lang.org"), "rust-lang.org");
        assert_eq!(first("shut"), "Shut down");
        assert_eq!(first("how tall is the eiffel tower"), "how tall is the eiffel tower");
        assert!(results(&st, "  ").is_empty());
    }
    #[test]
    fn everything_stands_under_what_it_is() {
        let mut st = state();
        let file = |name: &str| file_hit(&smooth_platform::files::Hit { name: name.into(), path: format!("C:\\x\\{name}"), folder: !name.contains('.') });
        st.found = ["notes.txt", "note", "note 1.pdf", "note 2.pdf", "note 3.pdf", "note 4.pdf", "note 5.pdf", "note.png", "note.mp3", "note.zip"].map(file).to_vec();
        let v = listed(&st, "note");
        assert_eq!((v[0].title.as_str(), v[0].group), ("Notepad", "Top hit"));
        let of = |g: &str| v.iter().filter(|h| h.group == g).map(|h| h.title.as_str()).collect::<Vec<_>>();
        // The best ones of each, and not all of them.
        assert_eq!(of("Documents"), ["notes.txt", "note 1.pdf", "note 2.pdf", "note 3.pdf"]);
        assert_eq!((of("Folders"), of("Pictures"), of("Audio"), of("Others"), of("Videos").len()), (vec!["note"], vec!["note.png"], vec!["note.mp3"], vec!["note.zip"], 0));
        assert_eq!(of("Web"), ["note"]);
        // Each group is in one piece.
        let mut heads: Vec<_> = v.iter().map(|h| h.group).collect();
        heads.dedup();
        assert_eq!(heads.len(), heads.iter().collect::<std::collections::HashSet<_>>().len());
        // One of them alone has all of its own, without headings.
        st.class = Class::Documents;
        let v = listed(&st, "note");
        assert!(v.len() == 6 && v.iter().all(|h| h.class == Class::Documents && h.group.is_empty()));
        st.class = Class::Apps;
        assert!(listed(&st, "note").iter().all(|h| h.class == Class::Apps) && !listed(&st, "").is_empty());
        // Typing on keeps those that still fit.
        still(&mut st.found, Class::All, "NOTE 1");
        assert_eq!(st.found.iter().map(|h| h.title.as_str()).collect::<Vec<_>>(), ["note 1.pdf"]);
        still(&mut st.found, Class::Audio, "note");
        assert!(st.found.is_empty());
    }
    #[test]
    fn windows_snippets_and_units_answer() {
        let mut st = state();
        let v = results(&st, "10 km in m");
        assert!(matches!(&v[0].act, Act::Copy(t) if t.starts_with("10000")), "{:?}", v[0].title);
        assert_eq!(results(&st, ">").iter().filter(|h| matches!(h.act, Act::Arrange(_))).count(), 14);
        assert!(matches!(results(&st, ">left half")[0].act, Act::Arrange(smooth_platform::wins::Spot::Left)));
        // Without any there is a way to the first one.
        assert!(matches!(results(&st, "!")[0].act, Act::Open(_)));
        st.cfg.snippets.put(None, ";mail", "someone.com");
        st.cfg.snippets.put(None, ";bye", "See you");
        assert_eq!(listed(&st, "!").len(), 2);
        assert!(matches!(&listed(&st, "!mail")[..], [h] if matches!(&h.act, Act::Write(t, true) if t == "someone.com")));
        assert_eq!(listed(&st, "! see")[0].title, ";bye");
        assert!(listed(&st, "!nothing like it").is_empty());
    }
    #[test]
    fn before_anything_is_typed_there_are_pins_recent_files_and_apps() {
        let mut st = state();
        st.cfg.bar.start_pins = Some(vec!["steam".into()]);
        st.recent = vec![("a.txt".into(), r"C:\a.txt".into())];
        let v = |st: &State| listed(st, " ").iter().map(|h| (h.group, h.title.clone())).collect::<Vec<_>>();
        assert_eq!(v(&st)[..3], [("Pinned", "Steam".to_string()), ("Recent", "a.txt".into()), ("All apps", "Notepad".into())]);
        st.class = Class::Apps;
        assert!(v(&st).iter().all(|h| h.0 != "Recent"));
        st.class = Class::Folders;
        assert!(v(&st).is_empty());
    }
    #[test]
    fn pinning_from_the_results_can_be_taken_back() {
        let mut st = state();
        st.results = results(&st, "notep");
        let can = |st: &State, on: bool| st.results[0].more.iter().any(|m| matches!(&m.2, Act::StartPin(id, x) if id == "notepad" && *x == on));
        assert!(can(&st, true) && !can(&st, false));
        st.cfg.bar.start_pins = Some(vec!["notepad".into()]);
        pins_changed(&mut st);
        assert!(can(&st, false) && !can(&st, true));
        assert!(st.results.iter().filter(|h| !matches!(h.act, Act::Launch(_))).all(|h| h.more.is_empty()));
    }
    #[test]
    fn an_app_can_be_found_and_removed() {
        let mut st = state();
        let what = |st: &State, id: &str| with_app(st, id).concat().iter().map(|m| m.1).collect::<Vec<_>>();
        let (at, off) = ("Open file location", "Uninstall…");
        assert!(![at, off].iter().any(|t| what(&st, "notepad").contains(t)));
        (st.apps[0].target, st.apps[0].remove) = (r"C:\Notes\n.exe".into(), Remove::Entry(Default::default()));
        assert!([at, off].iter().all(|t| what(&st, "notepad").contains(t)));
        // Nothing goes without a question.
        assert!(with_app(&st, "notepad")[2].iter().all(|m| matches!(&m.2, Act::Open(What::Menu(Menu::Uninstall(id))) if id == "notepad")));
        (st.apps[1].id, st.apps[1].place) = ("Notion_x!App".into(), r"C:\Apps\Notion".into());
        assert!([at, "App settings"].iter().all(|t| what(&st, "Notion_x!App").contains(t)));
        assert!(what(&st, r"D:\tool.exe").contains(&at));
    }
    #[test]
    fn after_the_sign_there_are_only_commands() {
        let mut st = state();
        st.wallpapers = vec![r"C:\p\Sea.jpg".to_string().into(), r"C:\p\Hills.png".to_string().into()];
        let names = |q: &str| results(&st, q).iter().map(|h| h.title.clone()).collect::<Vec<_>>();
        assert!(names(">").contains(&"Wallpaper".into()) && names(">").contains(&"Shut down".into()) && !names(">").contains(&"Notepad".into()));
        assert_eq!(names(">lock")[0], "Lock");
        // Neither files nor the web answer to one that does not exist.
        assert!(names(">zzzz").is_empty() && refresh(&st, ">zzzz", &results(&st, "notep")).is_empty());
        assert!(walls(">wall").is_none() && walls(">wallpaper").is_none() && walls("wallpaper sea").is_none());
        assert_eq!((walls(">wallpaper "), walls("> Wallpaper  sea")), (Some(""), Some("sea")));
        // The whole name can be typed too, where it has several words.
        let es = |q| walls_as("Fondo de pantalla", q);
        assert_eq!((es(">fondo mar"), es(">Fondo de pantalla "), es(">fondo de Pantalla mar")), (Some("mar"), Some(""), Some("mar")));
        assert_eq!((es(">fondo de noche"), es(">fondo")), (Some("de noche"), None));
        assert_eq!(names(">wallpaper "), ["Sea", "Hills"]);
        assert_eq!(names(">wallpaper hil"), ["Hills"]);
        assert!(matches!(&results(&st, ">wallp")[0].act, Act::Type(t) if walls(t) == Some("")));
    }
    #[test]
    fn what_is_pinned_comes_first_and_only_once() {
        let mut st = state();
        st.cfg.bar.start_pins = Some(vec!["steam".into(), "notion".into()]);
        let names = |st: &State| idle(st).iter().map(|h| h.title.clone()).collect::<Vec<_>>();
        assert_eq!(names(&st), ["Steam", "Notion", "Notepad", "Calculator"]);
        st.cfg.search.all_apps = false;
        assert_eq!(names(&st), ["Steam", "Notion"]);
    }
    /// Reads the sources, so that no text of the interface is forgotten.
    #[test]
    fn everything_has_a_translation() {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for f in std::fs::read_dir(dir).unwrap().flatten() {
                if f.path().is_dir() {
                    walk(&f.path(), out);
                } else if f.path().extension().is_some_and(|e| e == "rs") {
                    let s = std::fs::read_to_string(f.path()).unwrap();
                    out.extend(s.split("tr(\"").skip(1).filter_map(|t| Some(t[..t.find("\")")?].to_string())));
                }
            }
        }
        let mut all: Vec<String> = PAGES.iter().map(|p| p.0.to_string()).collect();
        all.extend(crate::tools::TOOLS[..crate::tools::IN_MENU].iter().map(|t| t.name.to_string()));
        all.extend(spots().iter().map(|s| s.0.to_string()));
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all.retain(|t| !t.contains("\").skip"));
        assert!(all.len() > 300);
        let missing: Vec<_> = all.iter().filter(|t| !smooth_core::i18n::known(t)).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
    #[test]
    fn a_path_is_not_for_the_web() {
        let path = r"C:\Some where\Green Meadow - promo.mp4";
        let v = results(&state(), path);
        assert!(v.len() == 1 && v[0].title == "Green Meadow - promo.mp4" && matches!(&v[0].act, Act::Url(u) if u == path));
    }
    #[test]
    fn the_web_is_always_an_option() {
        assert!(results(&state(), "zzzz").iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("zzzz"))));
    }
    #[test]
    fn refresh_drops_uninstalled_apps_and_keeps_files() {
        let mut st = state();
        let mut prev = results(&st, "notep");
        prev.push(file_hit(&smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false }));
        st.apps.retain(|a| a.id != "notepad");
        let after = refresh(&st, "notep", &prev);
        assert!(!after.iter().any(|h| matches!(&h.act, Act::Launch(id) if id == "notepad")));
        assert!(after.iter().any(|h| matches!(&h.icon, IconRef::File(p) if p == r"C:\notes.txt")));
    }
}
