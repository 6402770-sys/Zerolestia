//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, AppsOn, Config, Island};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::class::Class;
use smooth_core::lyrics::Lines;
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{Jot, OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    Start,
    /// The quick search in the upper part of the screen.
    Find,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Switcher,
    /// The panel across from the bar.
    Dash,
    /// Notifications and quick settings, on the right.
    Aside,
    /// The power buttons.
    Power,
    /// A notification that has just come, and how loud it is, at the side of the frame.
    Note,
    Gauge,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Sound,
    Power,
    /// Programs that have a newer version.
    Updates,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    /// Empty the recycle bin?
    Bin,
    App(String),
    StartApp(String),
    StartFolder(String),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    /// The result with this number and name, if it still is that one.
    Found(usize, String),
    Bar,
    /// The languages to choose from.
    Language,
    Power,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Snippets,
    Feeds,
    Privacy,
    About,
}
impl Page {
    pub const ALL: [Page; 11] = [Page::General, Page::Look, Page::Bar, Page::Home, Page::Search, Page::Alerts, Page::Keys, Page::Snippets, Page::Feeds, Page::Privacy, Page::About];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Jots,
    /// The notifications.
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Folder,
    Search,
    Todo,
    Jot,
    Agenda,
    WifiPassword,
    Town,
    Github,
    Calendar,
    Name,
    Font,
    Filter,
    /// The search in what was copied.
    Clips,
    /// A colour as it is written.
    Colour,
    /// What is typed of a snippet, and what that becomes.
    Word,
    Words,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Tint,
    Hue,
    Saturation,
    Lightness,
    IconSize,
    WorkAreaGap,
    EdgeGap,
    FrameWidth,
    FrameRadius,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// What happens when something is clicked.
/// Who is here, and at what.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Me {
    /// Where the picture of the account is.
    pub face: Option<String>,
    pub system: String,
    pub computer: String,
    pub threads: usize,
    /// When the computer was turned on, in local time.
    pub since: i64,
}
impl Me {
    pub fn look() -> Me {
        Me { face: crate::permanent::user().and_then(|sid| os::util::account_picture(&sid)), system: os::util::system_name(), computer: std::env::var("COMPUTERNAME").unwrap_or_default(), threads: std::thread::available_parallelism().map_or(1, |n| n.get()), since: os::util::local_now() - os::util::up_seconds() }
    }
}
/// A line lights up a little before it is sung, in seconds.
pub const LEAD: f64 = 0.15;

/// Newer versions of the programs that are installed.
#[derive(Clone, Debug, PartialEq)]
pub enum Programs {
    Unknown,
    Looking,
    /// There is nobody to ask.
    Silent,
    Found(Vec<smooth_core::updates::Update>),
}

/// Something planned that is still to come.
#[derive(Clone, Debug, PartialEq)]
pub struct Next {
    pub day: Date,
    /// `None`: all day.
    pub start: Option<i64>,
    pub title: String,
    pub place: String,
    /// Which of the own ones it is.
    pub own: Option<usize>,
}
/// The pages of the dashboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Board {
    #[default]
    Day,
    Music,
    Load,
    Sky,
}

#[derive(Clone)]
pub enum Act {
    None,
    Open(What),
    Toggle(What),
    Close,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    GroupPin(String, Option<String>),
    ViewFolder(Option<String>),
    RemoveFolder(String),
    Uninstall(String),
    HideApp(String),
    ChooseIcon(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    ShowDesktop,
    CloseWindow(isize),
    OpenPlayer,
    Media(os::media::Cmd),
    Timer(i64),
    /// So many seconds more or less on the timer about to be started.
    TimerPick(i64),
    /// Show or hide the hours, minutes and seconds of that timer.
    TimerExact,
    /// Set how long focus lasts, or be done with it.
    FocusLength,
    /// A column of those, in steps of so many seconds: the wheel turns it.
    TimerUnit(i64),
    Focus,
    TimerPause,
    TimerStop,
    Tab(Tab),
    Board(Board),
    /// Choose the picture beside the music.
    Mascot,
    /// Mark a wallpaper, or no longer.
    Like(String),
    OnlyLiked,
    /// Any other wallpaper: to look at while the strip is open, and to use at once without it.
    Shuffle,
    /// Choose where the wallpapers are.
    Pictures,
    /// Put this in the search.
    Type(String),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Show only this part in Start.
    Class(Class),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    JotEdit(usize),
    JotDelete(usize),
    /// Keep the computer awake, or no longer.
    Awake,
    Mic,
    EmptyBin,
    /// Look for newer versions of programs.
    Programs,
    /// Bring one of them up to date, or all.
    Upgrade(Option<usize>),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Session(Session),
    Wifi(bool),
    RefreshWifi,
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    /// A line as for the Run window, and whether as administrator.
    Run(String, bool),
    /// Our file manager and task manager, or those of Windows.
    Files,
    Tasks,
    Reveal(String),
    Copy(String),
    Town(Town),
    Set(Change),
    Autostart(bool),
    /// Install at the end of the welcome, or not.
    WillInstall(bool),
    Install,
    /// Be the shell of Windows from the next sign-in on, or not any more.
    Permanent(bool),
    PermanentLater,
    /// Archives open in the built-in file manager, or in the program Windows has for them.
    HoldPreview(bool),
    OwnZip(bool),
    /// Ends what runs in the background for nothing.
    Clean,
    ColorPicker,
    /// Write this snippet where the user was writing, or only copy it.
    Write(String, bool),
    /// Change this snippet, or none any more.
    Snippet(Option<usize>),
    SnippetSave,
    SnippetGone,
    /// Put the window that was in front before somewhere.
    Arrange(os::wins::Spot),
    /// The file itself, to be pasted elsewhere.
    CopyFile(String),
    /// Mix a colour of one's own, beginning with the one that is there; or stop it.
    Mix(bool),
    /// Take one from the screen for that.
    MixPick,
    /// It is the one: keep it.
    MixDone,
    /// Look for a new version, or put the one that is ready in place.
    Update,
    Quit,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    pub class: Class,
    /// The heading it stands under in Start, if there are any.
    pub group: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
    /// The break between two sessions.
    pub rest: bool,
    /// Which session this is or comes after, and of how many.
    pub round: (i64, i64),
}
/// Which session of how many.
pub fn session(round: (i64, i64)) -> String {
    smooth_core::i18n::tr("Session {} of {}").replacen("{}", &round.0.to_string(), 1).replacen("{}", &round.1.to_string(), 1)
}
impl Timer {
    pub fn new(secs: i64) -> Timer {
        Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus: false, rest: false, round: (1, 1) }
    }
    /// What follows by itself: a break after a session, a session after a break, nothing after the last one.
    pub fn next(&self, home: &smooth_core::config::Home) -> Option<Timer> {
        let (n, of) = self.round;
        if self.rest {
            Some(Timer { focus: true, round: (n + 1, of), ..Timer::new(home.focus_minutes * 60) })
        } else if self.focus && n < of {
            // Every fourth break is a long one.
            Some(Timer { rest: true, round: (n, of), ..Timer::new(home.focus_break * 60 * if n % 4 == 0 { 3 } else { 1 }) })
        } else {
            None
        }
    }
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    /// When it starts, and its title.
    Next(i64, String),
    Idle,
}

pub struct State {
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// The colour the palette is made of: that one, or the one that was chosen.
    pub accent_now: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,
    pub me: Me,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    /// The program behind a player, as long as we run: it can be started again after its window was closed.
    pub player_files: HashMap<String, String>,
    pub track: Option<os::media::Track>,
    /// The words of songs, by `song`. `None`: on their way.
    pub words: HashMap<String, Option<Rc<Lines>>>,
    /// The words as they were last laid out, and what for.
    pub sheet: RefCell<Option<(String, Rc<smooth_compose::verses::Sheet>)>>,
    /// The colours of the cover, without the picture.
    pub haze: RefCell<Option<(usize, Rc<Bitmap>)>>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    /// Seconds the timer of the home panel would run.
    pub timer_pick: i64,
    pub timer_exact: bool,
    /// The timer card sets the length of focus.
    pub focus_set: bool,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// Those come out of the frame, so the pill leaves them out.
    pub small: bool,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub brightness_hint: Option<f32>,
    pub volume_until: Option<Instant>,
    pub tray: Vec<os::tray::Icon>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub jots: Vec<Jot>,
    /// Which of them is being changed.
    pub jot: Option<usize>,
    /// The computer is kept from falling asleep.
    pub awake: bool,
    /// What the recycle bin holds: how many, how large.
    pub bin: Option<(u64, u64)>,
    pub programs: Programs,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub github: Vec<(Date, u8, u32)>,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<smooth_platform::wallpaper::Choice>,
    /// Only those the user has marked.
    pub only_liked: bool,
    pub recent: Vec<(String, String)>,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    pub board: Board,
    /// The user's own picture beside the music, while it is to be seen.
    pub mascot: Option<Rc<Vec<(Rc<Bitmap>, u32)>>>,
    pub day: Date,
    pub month: bool,
    pub folder_edit: Option<String>,
    pub folder_view: Option<String>,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    pub results: Vec<Hit>,
    /// The picture whose colours are being tried on, and the colours of those that were.
    pub trying: Option<String>,
    pub tried: HashMap<String, Color>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// The colour that is being mixed: hue, saturation, lightness.
    pub mix: Option<(f32, f32, f32)>,
    /// The snippet that is being changed.
    pub snippet: Option<usize>,
    /// The part of everything that Start shows.
    pub class: Class,
    /// The files that answer what is typed, as far as they are known.
    pub found: Vec<Hit>,
    /// Somebody is still looking for them.
    pub looking: bool,
    /// What there is to say about the file that is selected.
    pub facts: Option<(String, os::files::Facts)>,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub autostart: bool,
    /// Whether the end of the welcome installs this copy; none where there is nothing to install.
    pub install: Option<bool>,
    pub permanent: Permanent,
    pub own_zip: bool,
    /// Cleaning up (`None`), or the memory that gave.
    pub freed: Option<Option<u64>>,
    pub update: crate::update::Stage,
}

/// Zerolestia instead of Explorer, for good.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Permanent {
    /// Set up in Windows.
    pub on: bool,
    /// So it is in this session. That follows with the next sign-in.
    pub active: bool,
    /// Windows is asking for permission, or it is being done.
    pub busy: bool,
    /// The question to sign out has been put off.
    pub later: bool,
}
impl Permanent {
    /// What makes no sense without Explorer is not shown: to quit, to start with Windows, and to take its place in parts.
    pub fn fixed(self) -> bool {
        self.on || self.active
    }
    pub fn asks(self) -> bool {
        self.on != self.active && !self.busy && !self.later
    }
}

/// The colours that everything is drawn in.
pub fn palette(look: &smooth_core::config::Look, dark: bool, accent: Color) -> Palette {
    paint(look, dark, accent, !look.accent.is_empty())
}
/// `chosen`: somebody wants this very colour, and not only one like it.
pub fn paint(look: &smooth_core::config::Look, dark: bool, accent: Color, chosen: bool) -> Palette {
    let plain = Palette::new(dark, accent, look.tint);
    match (look.whole, chosen) {
        (false, _) => plain,
        (true, false) => Palette::whole(dark, accent, look.tint),
        (true, true) => Palette { accent: plain.accent, on_accent: plain.on_accent, ..Palette::whole(dark, accent, look.tint) },
    }
}
#[cfg(test)]
#[test]
fn a_chosen_colour_is_worn_as_it_is() {
    let mut look = smooth_core::config::Look { whole: true, ..Default::default() };
    let c = smooth_core::color::rgb(0xff7a45);
    assert_ne!(palette(&look, true, c).accent.hex(), c.hex());
    look.accent = c.hex();
    let p = palette(&look, true, c);
    assert_eq!((p.accent.hex(), p.on_accent.hex()), (c.hex(), "#101014".into()));
    // Everything around it still goes with it.
    assert_ne!(p.text, Palette::new(true, c, look.tint).text);
}

/// A colour that was chosen by hand may be as dark as anyone likes; what is written in it still has to be read.
pub fn worn(c: Color, dark: bool) -> Color {
    if dark { smooth_core::color::readable(c) } else { c }
}
/// `#rrggbb`, or `#rgb`, with or without its sign.
pub fn written(s: &str) -> Option<Color> {
    let h = s.trim().trim_start_matches('#');
    let long = if h.chars().count() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h.to_string() };
    Color::parse(&long)
}
#[cfg(test)]
#[test]
fn a_colour_can_be_written_short() {
    let hex = |s: &str| written(s).map(|c| c.hex());
    assert_eq!((hex("#f80"), hex(" 12AB34 "), hex("#ñññ"), hex("#12"), hex("")), (Some("#ff8800".into()), Some("#12ab34".into()), None, None, None));
    assert_eq!(worn(Color::BLACK, false), Color::BLACK);
    assert!(worn(Color::BLACK, true).luminance() > 0.1);
}

impl State {
    /// The settings as they count: without Explorer there is nobody else for its work.
    pub fn general(&self) -> smooth_core::config::General {
        let g = self.cfg.general.clone();
        if self.permanent.active { smooth_core::config::General { replace_taskbar: true, own_files: true, own_tasks: true, own_desktop: false, ..g } } else { g }
    }
    /// What to call the user: the name from the settings, else the one Windows knows.
    pub fn name(&self) -> &str {
        Some(self.cfg.general.name.trim()).filter(|n| !n.is_empty()).unwrap_or(&self.user)
    }
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            pal: palette(&cfg.look, true, accent),
            cfg,
            look,
            accent,
            accent_now: accent,
            now,
            user: String::new(),
            me: Me::default(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            track: None,
            words: HashMap::new(),
            sheet: RefCell::default(),
            haze: RefCell::default(),
            player_files: HashMap::new(),
            players: vec![],
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            timer_pick: 600,
            timer_exact: false,
            focus_set: false,
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            small: false,
            code: None,
            shot: None,
            brightness_hint: None,
            volume_until: None,
            tray: vec![],
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            jots: vec![],
            jot: None,
            awake: false,
            bin: None,
            programs: Programs::Unknown,
            stash: Default::default(),
            screen: Default::default(),
            github: vec![],
            wallpaper: None,
            wallpapers: vec![],
            only_liked: false,
            recent: vec![],
            timer: None,
            tab: Tab::Stash,
            board: Board::Day,
            mascot: None,
            day: Date::of(now),
            month: false,
            folder_edit: None,
            folder_view: None,
            drafts: Default::default(),
            field: None,
            results: vec![],
            trying: None,
            tried: HashMap::new(),
            clips: vec![],
            sort: Sort::All,
            mix: None,
            snippet: None,
            class: Class::All,
            found: vec![],
            looking: false,
            facts: None,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            autostart: false,
            install: None,
            permanent: Permanent::default(),
            own_zip: true,
            freed: None,
            update: Default::default(),
        }
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    /// The app that starts this file, given only by its name.
    pub fn program(&self, name: &str) -> Option<String> {
        let same = |p: &str| p.contains('\\') && p.rsplit('\\').next().is_some_and(|f| f.eq_ignore_ascii_case(name));
        self.apps.iter().find(|a| same(&a.target)).map(|a| a.id.clone())
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && (b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| w.monitor == monitor).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    pub fn pill(&self) -> Pill {
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now && !self.small);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if self.volume_until.is_some_and(|t| t > now) && !self.small {
            Pill::Volume
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if self.timer.is_some() {
            Pill::Timer
        } else if self.track.as_ref().is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some((start, title)) = self.next_event() {
            Pill::Next(start, title.into())
        } else if !self.busy_agents().is_empty() {
            Pill::Agents
        } else if self.track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// The first event starting within the hour, own ones included.
    fn next_event(&self) -> Option<(i64, &str)> {
        let events = self.events.iter().filter(|e| !e.all_day).map(|e| (e.start, e.title.as_str()));
        // Without a time they are kept at midnight.
        let own = self.own.iter().filter(|e| minutes(e.start) != 0).map(|e| (e.start, e.title.as_str()));
        events.chain(own).filter(|e| (self.now - 300..=self.now + 3600).contains(&e.0)).min_by_key(|e| e.0)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    /// What is playing, if its words are wanted and can be looked for.
    pub fn song(&self) -> Option<String> {
        let t = self.track.as_ref().filter(|t| self.cfg.feeds.lyrics && t.duration > 0.0 && !t.title.is_empty())?;
        Some(format!("{}\n{}\n{:.0}", t.title, t.artist, t.duration))
    }
    /// The words of what is playing, and the line that is being sung.
    pub fn singing(&self) -> Option<(&Rc<Lines>, Option<usize>)> {
        let lines = self.words.get(&self.song()?)?.as_ref()?;
        Some((lines, smooth_core::lyrics::at(lines, self.track.as_ref()?.now() + LEAD)))
    }
    /// What comes next, from now on, over two weeks.
    pub fn coming(&self, most: usize) -> Vec<Next> {
        let today = self.today();
        let (from, to) = (today.at(0), today.add(14).at(0));
        let events = self.events.iter().filter(|e| if e.all_day { e.end.max(e.start + 1) > from } else { e.end.max(e.start + 600) > self.now });
        let mut v: Vec<Next> = events.map(|e| Next { day: Date::of(e.start.max(from)), start: (!e.all_day).then_some(e.start), title: e.title.clone(), place: e.place.clone(), own: None }).collect();
        // Without a time they are kept at midnight.
        v.extend(self.own.iter().enumerate().map(|(i, e)| Next { day: Date::of(e.start), start: Some(e.start).filter(|s| minutes(*s) != 0), title: e.title.clone(), place: String::new(), own: Some(i) }).filter(|e| e.start.map_or(e.day >= today, |s| s + 600 > self.now)));
        v.retain(|e| e.day.at(0) < to);
        v.sort_by(|a, b| (a.day, a.start, &a.title).cmp(&(b.day, b.start, &b.title)));
        v.truncate(most);
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sessions_and_breaks_take_turns() {
        let home = smooth_core::config::Home { focus_minutes: 25, focus_break: 5, ..Default::default() };
        let mut t = Timer { focus: true, round: (1, 5), ..Timer::new(1500) };
        let mut seen = vec![];
        while let Some(n) = t.next(&home) {
            seen.push((n.focus, n.rest, n.total / 60, n.round.0));
            t = n;
        }
        assert_eq!(seen, [(false, true, 5, 1), (true, false, 25, 2), (false, true, 5, 2), (true, false, 25, 3), (false, true, 5, 3), (true, false, 25, 4), (false, true, 15, 4), (true, false, 25, 5)]);
        assert!(Timer::new(60).next(&home).is_none());
    }
    #[test]
    fn what_comes_next_is_not_over_yet() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let day = Date::new(2026, 12, 30);
        st.now = day.at(12 * 60);
        let e = |title: &str, start: i64, end: i64, all_day: bool| Event { title: title.into(), place: String::new(), start, end, all_day };
        st.events = vec![e("over", day.at(600), day.at(660), false), e("now", day.at(690), day.at(750), false), e("trip", day.add(-2).at(0), day.add(3).at(0), true), e("far", day.add(20).at(600), day.add(20).at(660), false), e("past", day.add(-1).at(0), day.at(0), true)];
        st.own = vec![OwnEvent { title: "call".into(), start: day.add(1).at(540) }, OwnEvent { title: "some time".into(), start: day.at(0) }, OwnEvent { title: "late".into(), start: day.at(540) }];
        let next = st.coming(9);
        assert_eq!(next.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["some time", "trip", "now", "call"]);
        assert_eq!((next[1].day, next[1].start, next[3].own), (day, None, Some(0)));
        assert_eq!(st.coming(2).len(), 2);
    }
    #[test]
    fn what_comes_out_of_the_frame_is_not_in_the_pill_too() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.volume_until = Some(Instant::now() + std::time::Duration::from_secs(60));
        assert_eq!(st.pill(), Pill::Volume);
        st.small = true;
        assert_eq!(st.pill(), Pill::Idle);
    }
    #[test]
    fn the_chosen_name_goes_before_that_of_windows() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.user = "Ada Nowak".into();
        assert_eq!(st.name(), "Ada Nowak");
        st.cfg.general.name = "Ola".into();
        assert_eq!(st.name(), "Ola");
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert_eq!(windows(&st, "b", 2), [12], "better the one elsewhere than a second one");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
    #[test]
    fn the_pill_shows_events_of_your_own() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        let own = |title: &str, start| OwnEvent { title: title.into(), start };
        st.now = d.at(14 * 60 + 30);
        st.own = vec![own("Later", d.at(16 * 60)), own("Dentist", d.at(15 * 60))];
        assert_eq!(st.pill(), Pill::Next(d.at(15 * 60), "Dentist".into()));
        st.events = vec![Event { title: "Call".into(), place: String::new(), start: d.at(14 * 60 + 45), end: d.at(15 * 60), all_day: false }];
        assert_eq!(st.pill(), Pill::Next(d.at(14 * 60 + 45), "Call".into()));
        // One without a time is kept at midnight, and does not start then.
        st.now = d.at(23 * 60 + 30);
        st.own = vec![own("Birthday", d.add(1).at(0))];
        assert_eq!(st.next_event(), None);
    }
}
