//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(
    /// The form of the bar: a part of the frame, islands of glass around a pill, or straight groups without one.
    Shape { United, Pills, Islands }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub frame: Frame,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub snippets: crate::snippets::Snippets,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    /// Folders and Win+E open the file manager in here.
    #[serde(alias = "own_apps")]
    pub own_files: bool,
    /// Ctrl+Shift+Esc and Ctrl+Alt+Del open the task manager in here.
    pub smooth_snip: Option<bool>,
    pub own_tasks: bool,
    /// A right click on the desktop opens the menu in here, and Ctrl+V there copies with us.
    pub own_desktop: bool,
    /// Alt+Space opens the quick search.
    pub find_key: bool,
    /// Win+Alt with an arrow or a number puts the window in front somewhere.
    pub arrange_keys: bool,
    pub settings_key: u8,
    pub clock: Clock,
    pub week_starts_monday: bool,
    /// New versions are fetched and put in place without a question.
    pub updates: bool,
    pub welcomed: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    /// Colours of the user's own to choose from, the same way.
    pub colours: Vec<String>,
    /// Surfaces and letters take that colour too, not only what stands out.
    pub whole: bool,
    /// The folder with the wallpapers to choose from; without one those of Windows, and what is beside the one in use.
    pub pictures: String,
    /// A picture of the user's own beside the music; it may be a GIF that moves.
    pub mascot: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub genie: bool,
    pub marquee: bool,
    pub album_colour: bool,
}

impl Look {
    /// How many colours of their own somebody can have.
    pub const COLOURS: usize = 10;
    /// Wear this one, and keep it to choose it again. Of too many the oldest one goes.
    pub fn take(&mut self, hex: &str) {
        self.colours.retain(|c| c != hex);
        self.colours.push(hex.into());
        self.colours.drain(..self.colours.len().saturating_sub(Self::COLOURS));
        self.accent = hex.into();
    }
    pub fn drop_colour(&mut self, hex: &str) {
        self.colours.retain(|c| c != hex);
        if self.accent == hex {
            self.accent.clear();
        }
    }
}

/// Where along the bar an island lies. Each of them is a row of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Zone {
    Left,
    Centre,
    Right,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub shape: Shape,
    /// From left to right, through all three zones.
    pub order: Vec<Island>,
    /// Those at the ends of the bar, also while they are switched off. The rest is in the middle.
    pub left: Vec<Island>,
    pub right: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    pub work_area_gap: u8,
    pub edge_gap: u8,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_on_left: bool,
    pub start_folders: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    pub all_tray_icons: bool,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            self.add_tray();
        }
    }
    /// Next to the status, wherever that is.
    pub fn add_tray(&mut self) {
        if !self.order.contains(&Island::Tray) {
            self.put(Island::Tray, self.zone(Island::Status), Some(Island::Status));
        }
    }
    pub fn zone(&self, i: Island) -> Zone {
        if self.left.contains(&i) {
            Zone::Left
        } else if self.right.contains(&i) || i == Island::ShowDesktop && self.order.last() == Some(&i) {
            // At the end of the row the button for the desktop goes to the corner, where Windows has its own.
            Zone::Right
        } else {
            Zone::Centre
        }
    }
    /// Move an island in front of another one of that zone, or to its end.
    pub fn put(&mut self, i: Island, zone: Zone, before: Option<Island>) {
        for list in [&mut self.order, &mut self.left, &mut self.right] {
            list.retain(|o| *o != i);
        }
        match zone {
            Zone::Left => self.left.push(i),
            Zone::Centre => {}
            Zone::Right => self.right.push(i),
        }
        let at = before.and_then(|b| self.order.iter().position(|o| *o == b)).unwrap_or(self.order.len());
        self.order.insert(at, i);
        self.arrange();
    }
    /// One step along the bar: past its neighbour, or into the next zone. `false` if it is at the end already.
    pub fn shift(&mut self, i: Island, right: bool) -> bool {
        let Some(at) = self.order.iter().position(|o| *o == i) else { return false };
        let zone = self.zone(i);
        let next = if right { Some(at + 1) } else { at.checked_sub(1) };
        if let Some(k) = next.filter(|k| self.order.get(*k).is_some_and(|o| self.zone(*o) == zone)) {
            self.order.swap(at, k);
            return true;
        }
        let to = match (zone, right) {
            (Zone::Left, true) | (Zone::Right, false) => Zone::Centre,
            (Zone::Centre, true) => Zone::Right,
            (Zone::Centre, false) => Zone::Left,
            _ => return false,
        };
        let mut there = self.order.iter().copied().filter(|o| *o != i && self.zone(*o) == to);
        // The button for the desktop would go back to its corner from the end of the row.
        let before = if right { there.next() } else { there.last().filter(|_| i == Island::ShowDesktop) };
        self.put(i, to, before);
        true
    }
    fn arrange(&mut self) {
        let mut all: Vec<_> = self.order.iter().map(|i| (self.zone(*i), *i)).collect();
        all.sort_by_key(|z| z.0);
        self.order = all.into_iter().map(|z| z.1).collect();
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
    pub const GAP_MAX: u8 = 32;
}

/// The band around the whole screen, in units of the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Frame {
    pub on: bool,
    pub width: u8,
    /// Of the inner corners.
    pub radius: u8,
    /// How the panels at its sides are opened: by resting the pointer on them, by a click or a pull, by Win+W.
    pub hover: bool,
    pub drag: bool,
    pub key: bool,
    /// Notifications, the volume and the power buttons come out of it too, and not of the pill.
    pub small: bool,
}
impl Frame {
    pub const WIDTH: (u8, u8) = (2, 24);
    pub const RADIUS_MAX: u8 = 40;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
    /// So many times, with a break in between.
    pub focus_rounds: i64,
    pub focus_break: i64,
    pub jots: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    /// Files anywhere on this computer, also hidden ones, and not only what can be seen in the user's own folder.
    pub everywhere: bool,
    /// Folders that are never searched.
    pub skip: Vec<String>,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    /// Start is one narrow list that is as long as what it has to show, and not a page of tiles.
    pub list: bool,
    /// Wallpapers the user has marked.
    pub liked: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
    /// Ask lrclib.net for the words of what is playing.
    pub lyrics: bool,
    /// Ask winget and Scoop for newer versions of the programs that are installed.
    pub programs: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            own_files: true,
            smooth_snip: None,
            own_tasks: true,
            own_desktop: true,
            find_key: true,
            arrange_keys: false,
            settings_key: 0,
            clock: Clock::Auto,
            week_starts_monday: true,
            updates: false,
            welcomed: false,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            colours: vec![],
            whole: true, pictures: String::new(), mascot: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            genie: false,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            shape: Shape::United,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps],
            left: vec![],
            right: vec![],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            work_area_gap: 8,
            edge_gap: 8,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_on_left: false,
            start_folders: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            all_tray_icons: false,
        }
    }
}
impl Default for Frame {
    fn default() -> Self {
        Self { on: true, width: 8, radius: 22, hover: true, drag: true, key: true, small: true }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25, focus_rounds: 1, focus_break: 5, jots: true }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, everywhere: true, skip: vec![], recent: true, all_apps: true, list: true, liked: vec![] }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true, lyrics: false, programs: true }
    }
}

impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(mut t) = text.parse::<toml::Table>() else { return Config::default() };
        // An island that is no more must not cost the order of the others.
        if let Some(order) = t.get_mut("bar").and_then(|b| b.get_mut("order")).and_then(|o| o.as_array_mut()) {
            order.retain(|i| i.as_str() != Some("ai"));
        }
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            frame: section(&t, "frame"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            snippets: section(&t, "snippets"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.snippets.tidy();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.left.retain(|i| seen.insert(*i));
        self.bar.right.retain(|i| seen.insert(*i));
        self.bar.arrange();
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.work_area_gap = self.bar.work_area_gap.min(Bar::GAP_MAX);
        self.bar.edge_gap = self.bar.edge_gap.min(Bar::GAP_MAX);
        self.frame.width = self.frame.width.clamp(Frame::WIDTH.0, Frame::WIDTH.1);
        self.frame.radius = self.frame.radius.min(Frame::RADIUS_MAX);
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        let mut seen = std::collections::HashSet::new();
        self.look.colours.retain_mut(|c| match Color::parse(c) {
            Some(v) => { *c = v.hex(); seen.insert(c.clone()) }
            None => false,
        });
        self.look.colours.truncate(Look::COLOURS);
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        self.home.focus_rounds = self.home.focus_rounds.clamp(1, 12);
        self.home.focus_break = self.home.focus_break.clamp(1, 60);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn islands_go_to_the_ends_of_the_bar_and_back() {
        use Island::*;
        let mut b = Config::parse("[bar]\norder = [\"disk\", \"cpu\", \"status\", \"pill\", \"apps\"]").bar;
        b.put(Cpu, Zone::Right, None);
        assert_eq!((b.zone(Cpu), b.order.clone()), (Zone::Right, vec![Disk, Status, Pill, Apps, Cpu]));
        b.put(Disk, Zone::Right, Some(Cpu));
        b.put(Status, Zone::Left, None);
        assert_eq!(b.order, [Status, Pill, Apps, Disk, Cpu]);
        // Step by step it gets everywhere, and stops at both ends.
        let mut steps = vec![];
        while b.shift(Cpu, false) {
            steps.push((b.zone(Cpu), b.order.iter().position(|i| *i == Cpu).unwrap()));
        }
        assert_eq!(steps, [(Zone::Right, 3), (Zone::Centre, 3), (Zone::Centre, 2), (Zone::Centre, 1), (Zone::Left, 1), (Zone::Left, 0)]);
        let mut n = 0;
        while b.shift(Cpu, true) {
            n += 1;
        }
        assert_eq!((n, b.order.last(), b.zone(Cpu)), (6, Some(&Cpu), Zone::Right));
        // What is switched off comes back to its place.
        b.order.retain(|i| *i != Cpu);
        b.order.insert(0, Cpu);
        let c = Config { bar: b, ..Default::default() };
        let c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!((c.bar.zone(Cpu), c.bar.order[0]), (Zone::Right, Status));
    }
    #[test]
    fn an_island_named_twice_is_in_one_place() {
        let c = Config::parse("[bar]\nleft = [\"cpu\", \"cpu\", \"disk\"]\nright = [\"disk\", \"memory\"]");
        assert_eq!((c.bar.left, c.bar.right), (vec![Island::Cpu, Island::Disk], vec![Island::Memory]));
        assert_eq!(c.bar.order.len(), 6);
    }
    #[test]
    fn the_button_for_the_desktop_can_leave_its_corner() {
        let mut b = Bar::default();
        b.order.push(Island::ShowDesktop);
        assert_eq!(b.zone(Island::ShowDesktop), Zone::Right);
        assert!(b.shift(Island::ShowDesktop, false));
        assert_eq!((b.zone(Island::ShowDesktop), b.order.last()), (Zone::Centre, Some(&Island::Apps)));
    }
    #[test]
    fn a_frame_stays_within_its_limits_and_one_bad_value_costs_only_itself() {
        let c = Config::parse("[frame]\nwidth = 200\nradius = \"round\"\non = false\n[bar]\nshape = \"islands\"");
        assert_eq!((c.frame.on, c.frame.width, c.frame.radius), (false, Frame::WIDTH.1, Frame::default().radius));
        assert_eq!(c.bar.shape, Shape::Islands);
        assert!(c.frame.hover && c.frame.drag && c.frame.key);
        assert!(!Config::parse("[frame]\nhover = false").frame.hover);
        assert_eq!(Config::parse("[bar]\nshape = \"triangle\"").bar.shape, Shape::United);
    }
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn bar_gaps_are_independent_and_old_settings_keep_the_edge_default() {
        let old = Config::parse("[bar]\nwork_area_gap = 19");
        assert_eq!((old.bar.edge_gap, old.bar.work_area_gap), (8, 19));
        let changed = Config::parse("[bar]\nedge_gap = 24\nwork_area_gap = 0");
        assert_eq!((changed.bar.edge_gap, changed.bar.work_area_gap), (24, 0));
        assert_eq!(Config::parse("[bar]\nedge_gap = 240").bar.edge_gap, Bar::GAP_MAX);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
        assert_eq!(Config::parse("[bar]\norder = [\"apps\", \"ai\", \"cpu\", \"status\", \"pill\"]").bar.order, [Island::Apps, Island::Cpu, Island::Status, Island::Pill]);
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
        let mut l = Config::parse("[look]\ncolours = [\"#FF8800\", \"no\", \"ff8800\", \"#102030\"]\n").look;
        assert_eq!(l.colours, ["#ff8800", "#102030"]);
        l.take("#ff8800");
        assert_eq!((l.colours.join(" "), l.accent.as_str()), ("#102030 #ff8800".into(), "#ff8800"));
        (0..20).for_each(|i| l.take(&format!("#0000{i:02}")));
        assert_eq!((l.colours.len(), l.colours[0].as_str()), (Look::COLOURS, "#000010"));
        l.drop_colour("#000012");
        assert_eq!((l.colours.len(), l.accent.as_str()), (Look::COLOURS - 1, "#000019"));
        l.drop_colour("#000019");
        assert_eq!(l.accent, "");
    }
}
