//! Settings. Each page is a list of rows; every change applies at once.
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const CTL_PAD: f32 = 8.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Snippets => (g::TEXT, tr("Snippets")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(6.0);
    for x in Page::ALL {
        let r = nav.cut_top(40.0).inset(0.0, 2.0);
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    ui.text(page(p).1, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    a.cut_bottom(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true, viewport: None, clipped: false };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    body_in_view(ui, p, None);
}

pub(super) fn body_in_view(ui: &mut Ui, p: Page, viewport: Option<(f32, f32)>) {
    let a = ui.p.area();
    let mut list = List { ui, a, dry: false, viewport, clipped: false };
    rows(&mut list, p);
    list.finish_row();
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
    viewport: Option<(f32, f32)>,
    clipped: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn finish_row(&mut self) {
        if std::mem::take(&mut self.clipped) { self.ui.p.unclip(); }
    }
    fn section(&mut self, s: &str) {
        self.finish_row();
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area, flush-aligned near the right edge of the card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| rect(r.x + ROW_PAD, r.y, (r.w - ROW_PAD - CTL_PAD).max(0.0), r.h))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.finish_row();
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        // Preserve the row's controls for keyboard navigation while omitting
        // clipped fragments of buttons at the bottom of the viewport.
        if self.viewport.is_some_and(|(top, bottom)| r.y < top || r.bottom() > bottom) {
            self.ui.p.clip(rect(0.0, 0.0, 0.0, 0.0));
            self.clipped = true;
        }
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = rect(r.x + ROW_PAD, r.y, (r.w - ROW_PAD - CTL_PAD).max(0.0), r.h);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, CTL_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer. As wide as what is chosen.
    fn select(&mut self, title: &str, sub: &str, label: &str, menu: Menu) {
        let text = self.ui.p.measure(label, 13.0, 600).ceil() + 1.0;
        let w = (text + 46.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.fill(r, 14.0, self.ui.c.track);
        self.ui.text(label, rect(r.x + 14.0, r.y, w - 46.0, r.h), 13.0, 600, self.ui.c.text);
        self.ui.p.icon(g::DOWN, rect(r.right() - 26.0, r.y, 12.0, r.h), 12.0, self.ui.c.dim);
        self.ui.spot(r, label, 14.0, Act::Open(What::Menu(menu))).detail = title.into();
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn gap_slider(&mut self, title: &str, gap: u8, action: Slide) {
        self.pixels(title, gap, (0, Bar::GAP_MAX), action);
    }
    fn pixels(&mut self, title: &str, gap: u8, (least, most): (u8, u8), action: Slide) {
        let Some(mut q) = self.row(title, "", 224.0) else { return; };
        let value = q.cut_right(52.0);
        q.cut_right(12.0);
        let slider = rect(q.right() - 152.0, q.cy() - 14.0, 152.0, 28.0);
        self.ui.slider(slider, f32::from(gap - least) / f32::from(most - least), None, title, action);
        let pixels = (f32::from(gap) * self.ui.p.scale).round() as u32;
        self.ui.right(&format!("{pixels} px"), value, 12.5, 400, self.ui.c.text);
    }

    fn note(&mut self, s: &str) {
        self.finish_row();
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::ShowDesktop => tr("Show desktop"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            let p = st.permanent;
            if p.asks() {
                l.section(tr("One more step"));
                l.note(if p.on {
                    tr("Zerolestia takes over at your next sign-in.")
                } else {
                    tr("Permanent mode is off. Windows Explorer comes back with the next sign-in.")
                });
                l.button(tr("Restart"), tr("Save your work first"), tr("Restart now"), Act::Session(Session::Restart));
                l.button(tr("Sign out"), tr("Save your work first"), tr("Sign out now"), Act::Session(Session::SignOut));
                l.button(tr("Keep working"), "", tr("Later"), Act::PermanentLater);
            }
            l.section(tr("Basics"));
            let label = smooth_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
            l.select(tr("Language"), "", label, Menu::Language);
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            if !p.fixed() {
                l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            }
            l.switch(tr("Permanent mode"), if p.busy { tr("Windows asks for permission") } else { tr("Stops Explorer at sign-in to save RAM and CPU") }, p.on, Act::Permanent(!p.on));
            if p.fixed() {
                l.note(tr("To recover Explorer, hold left Shift + left Ctrl at sign-in, or run rollback.bat from the Zerolestia folder in Program Files."));
            }
            if !p.fixed() {
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Replace Start"), "", cfg.general.win_key, |c| c.general.win_key ^= true);
            if !cfg.general.replace_taskbar {
                l.note(tr("The bar is off. To get back here, start Zerolestia once more."));
            }
            l.toggle(tr("Replace File Explorer"), tr("Folders and Win+E open the built-in file manager"), cfg.general.own_files, |c| c.general.own_files ^= true);
            }
            let snip = cfg.general.smooth_snip.unwrap_or(st.permanent.active);
            l.toggle(tr("Zerolestia screenshots"), tr("Win+Shift+S without the Windows notification"), snip,
                if snip { |c| c.general.smooth_snip = Some(false) } else { |c| c.general.smooth_snip = Some(true) });
            let hold = crate::parts::hold_preview().exists();
            l.switch(tr("Hold Space for preview"), tr("Off: press Space again to close"), hold, Act::HoldPreview(!hold));
            l.switch(tr("Open archives here"), tr("Browse ZIP files as folders"), st.own_zip, Act::OwnZip(!st.own_zip));
            if !p.fixed() {
            l.toggle(tr("Replace Task Manager"), tr("Ctrl+Shift+Esc and Ctrl+Alt+Del open the built-in one"), cfg.general.own_tasks, |c| c.general.own_tasks ^= true);
            l.toggle(tr("Our menu on the desktop"), tr("A right click and Ctrl+V on the desktop work as in the built-in file manager"), cfg.general.own_desktop, |c| c.general.own_desktop ^= true);
            }
            l.toggle(tr("Step aside for games"), tr("Hide the bar in full-screen games"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Look => {
            l.section(tr("Glass"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                "",
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if let Some(q) = l.row(tr("Tint"), "", 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            accent(l);
            colours(l);
            l.toggle(tr("Colour everything"), tr("Surfaces and letters too, not only what stands out"), cfg.look.whole, |c| c.look.whole ^= true);
            let at = if cfg.look.pictures.is_empty() { tr("Those of Windows") } else { &cfg.look.pictures };
            l.button(tr("Folder with wallpapers"), at, tr("Choose…"), Act::Pictures);
            if !cfg.look.pictures.is_empty() {
                l.button(tr("Without a folder of your own"), "", tr("Remove"), Act::Set(Rc::new(|c| c.look.pictures.clear())));
            }
            l.field(tr("Typeface"), "", Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Genie effect"), tr("Animate active windows closed or minimised from Zerolestia"), cfg.look.genie, |c| c.look.genie ^= true);
            let own = &cfg.look.mascot;
            l.button(tr("Your picture beside the music"), if own.is_empty() { tr("It may be a GIF; it is in the dashboard") } else { own }, tr("Choose…"), Act::Mascot);
            if !own.is_empty() {
                l.button(tr("Without a picture"), "", tr("Remove"), Act::Set(Rc::new(|c| c.look.mascot.clear())));
            }
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            l.section(tr("Shape"));
            l.pick(
                tr("Bar"),
                "",
                picks!(cfg.bar.shape, bar.shape; tr("United") => Shape::United, tr("Pills") => Shape::Pills, tr("Islands") => Shape::Islands),
            );
            l.toggle(tr("Frame around the screen"), tr("Windows stay inside it"), cfg.frame.on, |c| c.frame.on ^= true);
            if cfg.frame.on {
                let (least, most) = Frame::WIDTH;
                l.pixels(tr("Width"), cfg.frame.width, (least, most), Slide::FrameWidth);
                l.pixels(tr("Rounding"), cfg.frame.radius, (0, Frame::RADIUS_MAX), Slide::FrameRadius);
                l.note(tr("The dashboard comes out across from the bar; notifications and quick settings, from the right side."));
                l.toggle(tr("Open panels by pointing at the edge"), "", cfg.frame.hover, |c| c.frame.hover ^= true);
                l.toggle(tr("Open panels by clicking or pulling the edge"), "", cfg.frame.drag, |c| c.frame.drag ^= true);
                l.toggle(tr("Small panels at its side"), tr("Notifications, the volume and the power buttons"), cfg.frame.small, |c| c.frame.small ^= true);
            }
            l.section(tr("Position"));
            l.pick(tr("Start"), "", picks!(cfg.bar.start_on_left, bar.start_on_left; tr("Left") => true, tr("Right") => false));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            l.pick(
                tr("Hide by itself"),
                tr("Touch the screen edge to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            let edge_label = if cfg.bar.edge == Edge::Bottom { tr("Gap below the bar") } else { tr("Gap above the bar") };
            if !crate::layout::united(st) {
                l.gap_slider(edge_label, cfg.bar.edge_gap, Slide::EdgeGap);
            }
            if !crate::layout::united(st) && cfg.bar.hide == Hide::Never && cfg.bar.reserve_space {
                l.gap_slider(tr("Gap between the bar and windows"), cfg.bar.work_area_gap, Slide::WorkAreaGap);
            }
            if !crate::layout::united(st) {
                l.button(tr("Bar gaps"), "", tr("Reset"), Act::Set(Rc::new(|c| {
                let defaults = Bar::default();
                c.bar.edge_gap = defaults.edge_gap;
                c.bar.work_area_gap = defaults.work_area_gap;
                })));
            }
            l.section(tr("Islands"));
            l.note(tr("Drag islands along the bar to arrange them, or to either end to keep them there."));
            l.note(tr("Hold a file over empty bar space to show the desktop."));
            l.toggle(tr("Show all app tray icons"), tr("Extra icons stay in the tray overflow"), cfg.bar.all_tray_icons, |c| {
                c.bar.all_tray_icons ^= true;
                if c.bar.all_tray_icons {
                    c.bar.add_tray();
                }
            });
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && *i != Island::Tray) {
                let on = cfg.bar.order.contains(&i);
                l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) })));
            }
            l.section(tr("Island order"));
            for &island in &cfg.bar.order {
                let zone = match cfg.bar.zone(island) {
                    Zone::Left => tr("Left"),
                    Zone::Centre => tr("Centre"),
                    Zone::Right => tr("Right"),
                };
                let Some(row) = l.row(island_name(island), zone, 82.0) else { continue; };
                for (offset, glyph, label, right) in [(70.0, g::UP, tr("Move left"), false), (32.0, g::DOWN, tr("Move right"), true)] {
                    if !cfg.bar.clone().shift(island, right) {
                        continue;
                    }
                    let r = rect(row.right() - offset, row.cy() - 15.0, 32.0, 30.0);
                    let act = Act::Set(Rc::new(move |c| {
                        c.bar.shift(island, right);
                    }));
                    l.ui.button(r, Some(glyph), "", Kind::Normal, act).detail = format!("{} · {}", island_name(island), label);
                }
            }
            if cfg.bar.order.contains(&Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            l.section(tr("Apps"));
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            if let Some(q) = l.row(tr("App icon size"), "", 250.0) {
                let size = cfg.bar.icon_size;
                let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
                let range = Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN;
                l.ui.slider(slider, (size - Bar::ICON_SIZE_MIN) / range, None, tr("App icon size"), Slide::IconSize);
                let color = l.ui.c.text;
                l.ui.right(&format!("{} px", size as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
            }
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notes"), "", cfg.home.jots, |c| c.home.jots ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
            l.pick(tr("Sessions"), tr("With a break in between"), picks!(cfg.home.focus_rounds, home.focus_rounds; "1" => 1, "2" => 2, "3" => 3, "4" => 4, "6" => 6, "8" => 8));
            if cfg.home.focus_rounds > 1 {
                l.pick(tr("Break"), tr("Every fourth one is three times as long"), picks!(cfg.home.focus_break, home.focus_break; "3" => 3, "5" => 5, "10" => 10, "15" => 15));
            }
        }
        Page::Search => {
            l.section(tr("Search"));
            l.toggle(&format!("{} (Alt+Space)", tr("Quick search")), "", cfg.general.find_key, |c| c.general.find_key ^= true);
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            let all = cfg.search.files && cfg.search.everywhere;
            l.toggle(tr("Find files"), if all { "" } else { tr("Uses the index Windows already keeps") }, cfg.search.files, |c| c.search.files ^= true);
            if cfg.search.files {
                l.toggle(tr("On the whole computer"), tr("With hidden folders such as AppData; your own files come first"), cfg.search.everywhere, |c| c.search.everywhere ^= true);
            }
            if all {
                for p in &cfg.search.skip {
                    let k = p.clone();
                    l.button(p, tr("Not searched"), tr("Search again"), Act::Set(Rc::new(move |c| c.search.skip.retain(|x| *x != k))));
                }
                l.note(tr("To leave a folder out, find it and choose “Do not search here”."));
            }
            l.section(tr("Start"));
            l.pick(tr("Style"), "", picks!(cfg.search.list, search.list; tr("List") => true, tr("Tiles") => false));
            if !cfg.search.list {
                l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            }
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
            l.note(tr("Type > for commands: another wallpaper, light or dark, lock, shut down."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.button(tr("Windows notifications"), tr("Manage banners for individual apps, including Snipping Tool"), tr("Open Windows settings"), Act::Url("ms-settings:notifications".into()));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.t3().is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.pick(tr("Settings"), "", picks!(cfg.general.settings_key, general.settings_key; tr("Off") => 0, "Win+I" => 1, "Win+Shift+I" => 2));
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.button(tr("Touchpad window switching"), tr("Advanced gestures: swipe Ctrl+Alt+Tab (Shift to reverse), tap Win+S"), tr("Open touchpad settings"), Act::Url("ms-settings:devices-touchpad".into()));
            l.toggle("Alt+Space", tr("Quick search in the middle of the screen, in any program"), cfg.general.find_key, |c| c.general.find_key ^= true);
            if cfg.frame.on {
                l.toggle("Win+W", tr("Dashboard"), cfg.frame.key, |c| c.frame.key ^= true);
            }
            l.toggle("Win+Alt+← → ↑ ↓", tr("Puts the window in front in a half, a third or on another screen"), cfg.general.arrange_keys, |c| c.general.arrange_keys ^= true);
            if cfg.general.arrange_keys {
                l.note(&crate::search::spots().iter().map(|(name, _, _, key)| format!("Win+Alt+{key}  {}", tr(name))).collect::<Vec<_>>().join("  ·  "));
            }
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Alt + Space", tr("Quick search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + N", tr("Notifications")),
                ("Win + W", if cfg.frame.on && cfg.frame.key { tr("Dashboard") } else { "" }),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Win + Ctrl + V", tr("Sound")),
                ("Alt + Tab", tr("Switch windows")),
                ("Win + Alt + …", if cfg.general.arrange_keys { tr("Arrange the window in front") } else { "" }),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Ctrl + K", tr("All that can be done with a result")),
                ("Esc", tr("Close")),
            ].into_iter().filter(|s| !s.1.is_empty()) {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Snippets => {
            l.toggle(tr("Write them while typing"), tr("In any program. What you type is not kept, and passwords are left alone"), cfg.snippets.expand, |c| c.snippets.expand ^= true);
            if !cfg.snippets.list.is_empty() {
                l.section(tr("Yours"));
            }
            for (i, s) in cfg.snippets.list.iter().enumerate().filter(|(i, _)| st.snippet != Some(*i)) {
                l.button(&s.key, &s.text, tr("Change"), Act::Snippet(Some(i)));
            }
            l.section(if st.snippet.is_some() { tr("Change") } else { tr("A new one") });
            l.field(tr("Short word"), tr("Better with a sign in front, so that it is not typed by accident"), Field::Word, ";mail");
            l.field(tr("What it becomes"), "{date} {time} {clipboard} {enter}", Field::Words, tr("Text"));
            l.button(if st.snippet.is_some() { tr("Save the changes") } else { tr("Add a snippet") }, "", if st.snippet.is_some() { tr("Save") } else { tr("Add") }, Act::SnippetSave);
            if st.snippet.is_some() {
                l.button(tr("Leave it as it was"), "", tr("Cancel"), Act::Snippet(None));
                l.button(tr("Remove it"), "", tr("Remove"), Act::SnippetGone);
            }
            l.note(tr("{date} and {time} are today’s, {clipboard} is what you copied last, {enter} begins a new line. In Start, ! lists them all."));
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Music"));
            l.toggle(tr("Synced lyrics"), tr("Title and artist of what you play are sent to lrclib.net"), cfg.feeds.lyrics, |c| c.feeds.lyrics ^= true);
            l.section(tr("Programs"));
            l.toggle(tr("Look for updates of programs"), tr("Asks winget and Scoop, at most every six hours"), cfg.feeds.programs, |c| c.feeds.programs ^= true);
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.note(tr("Login codes are forgotten when Zerolestia closes, unless you pin one. Notifications are only read while the home panel, the pill or login codes need them."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("Only what you switch on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
            l.note(tr("Synced lyrics, if you switch them on: title and artist of what you play go to lrclib.net."));
            l.note(tr("Auto-update asks GitHub for new versions. Nothing about you is sent. It can be switched off under About."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(smooth_core::APP);
            let ready = matches!(st.update, crate::update::Stage::Ready(_));
            let version = format!("{} {}", tr("Version"), env!("CARGO_PKG_VERSION"));
            l.button(&version, &st.update.text(cfg.general.updates), if ready { tr("Install now") } else { tr("Check now") }, Act::Update);
            if st.install.is_some() {
                l.button(tr("Install on this computer"), tr("A place among your programs, and a way to remove it"), tr("Install"), Act::Install);
            }
            l.toggle(tr("Auto-update"), tr("New versions install themselves while you are away"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            if !st.permanent.fixed() {
                l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
            }
        }
    }
}

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}
/// Colours that are not among those above: the ones that were added, and a way to add another one.
fn colours(l: &mut List) {
    let st = l.ui.st;
    let own = &st.cfg.look.colours;
    let sub = if own.is_empty() { tr("Add any colour you like") } else { tr("A right click removes one") };
    if let Some(q) = l.row(tr("Your own colours"), sub, (own.len() + 1) as f32 * 31.0) {
        let c = l.ui.c;
        let mut x = q.right();
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        l.ui.p.circle(r.cx(), r.cy(), 10.5, if st.mix.is_some() { c.accent } else { c.track });
        l.ui.p.icon(g::ADD, r, 11.0, if st.mix.is_some() { c.on_accent } else { c.text });
        l.ui.spot(r, tr("Add a colour"), 13.0, Act::Mix(st.mix.is_none())).tip = Some(tr("Add a colour").into());
        for hex in own.iter().rev() {
            x -= 31.0;
            let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
            let on = *hex == st.cfg.look.accent && st.mix.is_none();
            l.ui.p.circle(r.cx(), r.cy(), 10.0, smooth_core::color::Color::parse(hex).unwrap_or(st.accent));
            // One like the glass would not be seen.
            l.ui.p.ring(r.cx(), r.cy(), 10.0, 1.0, 1.0, c.line, c.line);
            if on {
                l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
            }
            let (take, drop) = (hex.clone(), hex.clone());
            let s = l.ui.spot(r, hex, 13.0, Act::Set(Rc::new(move |c| c.look.accent = take.clone())));
            s.role = Role::Radio(on);
            s.alt = Act::Set(Rc::new(move |c| c.look.drop_colour(&drop)));
            s.tip = Some(hex.clone());
        }
    }
    let Some((h, s, v)) = st.mix else { return };
    use smooth_core::color::Color;
    let now = Color::from_hsl(h, s, v);
    let add = tr("Add");
    let w = l.ui.p.measure(add, 13.0, 600) + 32.0;
    if let Some(mut q) = l.row(tr("New colour"), "", w + 236.0) {
        let c = l.ui.c;
        l.ui.button(q.cut_right(w).center(w, 32.0), None, add, Kind::Primary, Act::MixDone);
        q.cut_right(8.0);
        let label = tr("Take a colour from the screen");
        l.ui.icon_button(q.cut_right(32.0).center(32.0, 32.0), g::PICKER, label, Act::MixPick).tip = Some(label.into());
        q.cut_right(8.0);
        l.ui.field(q.cut_right(112.0).center(112.0, 34.0), Field::Colour, "#rrggbb", None, 13.0);
        q.cut_right(10.0);
        let r = q.cut_right(56.0).center(56.0, 34.0);
        l.ui.p.fill(r, 12.0, now);
        l.ui.p.stroke(r, 12.0, 1.0, c.line);
    }
    let hues: Vec<_> = (0..=12).map(|i| (i as f32 / 12.0, Color::from_hsl(i as f32 * 30.0, s.max(0.35), v.clamp(0.35, 0.75)))).collect();
    let pale = [(0.0, Color::from_hsl(h, 0.0, v)), (1.0, Color::from_hsl(h, 1.0, v))];
    let light = [(0.0, Color::BLACK), (0.5, Color::from_hsl(h, s, 0.5)), (1.0, Color::WHITE)];
    for (name, stops, at, slide) in [(tr("Hue"), &hues[..], h / 359.0, Slide::Hue), (tr("Saturation"), &pale[..], s, Slide::Saturation), (tr("Lightness"), &light[..], v, Slide::Lightness)] {
        let Some(q) = l.row(name, "", 320.0) else { continue };
        let r = rect(q.right() - 320.0, q.cy() - 12.0, 320.0, 24.0);
        l.ui.p.fill_gradient(r, 12.0, stops, true);
        l.ui.p.stroke(r, 12.0, 1.0, l.ui.c.line);
        let x = r.x + 12.0 + (r.w - 24.0) * at.clamp(0.0, 1.0);
        l.ui.p.circle(x, r.cy(), 10.5, Color::BLACK.alpha(0.35));
        l.ui.p.circle(x, r.cy(), 9.5, Color::WHITE);
        l.ui.p.circle(x, r.cy(), 6.5, now);
        let s = l.ui.spot(r, name, 12.0, Act::Slide(slide));
        s.role = Role::Slider;
        s.glow = None;
        s.value = at.clamp(0.0, 1.0);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
