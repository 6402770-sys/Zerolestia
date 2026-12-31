//! The dashboard: the day, the music and how busy the computer is, each on a page of its own.
use super::bar::{degrees, load_color, music_color, percent, sky_glyph};
use super::{home, widgets};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::config::Island;
use smooth_core::date::{countdown, minutes};
use smooth_core::i18n::{capital, span, tr, weekday_short};
use smooth_core::{rect, Rect};
use std::rc::Rc;

const PAD: f32 = 18.0;
const GAP: f32 = 12.0;
/// The names of the pages.
const HEAD: f32 = 58.0;
/// The weather and who is here; the calendar below.
const TOP: f32 = 120.0;
const MONTH: f32 = 262.0;
/// The user's own picture beside the music.
pub const MASCOT: f32 = 170.0;
/// The music beside them.
const SIDE: f32 = 194.0;
/// What is planned, where there is room for it.
const NEXT: f32 = 214.0;
const DAY: f32 = 884.0;
/// The three dials; under them a drive takes so much.
const DIALS: f32 = 236.0;
const DRIVE: f32 = 58.0;
/// The words of a song, and one line of them.
/// The page of a song with its words: the record and its buttons on the left, the words next to them.
const SONG: (f32, f32) = (900.0, 436.0);
const RECORD: f32 = 268.0;
const SUNG: f32 = 25.0;
/// The rows of the weather page.
const NOW: f32 = 126.0;
const HOURS: f32 = 162.0;
const DAYS: f32 = 112.0;

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let (w, h) = match st.board {
        Board::Day => (DAY + if ctx.w > DAY + NEXT + 60.0 { NEXT + GAP } else { 0.0 }, TOP + GAP + MONTH),
        Board::Music => {
            let (w, h) = if has_words(st) { SONG } else { (656.0, 252.0 + if st.song().is_some() { 26.0 } else { 0.0 }) };
            (w + if st.cfg.look.mascot.is_empty() { 0.0 } else { MASCOT + 24.0 }, h)
        }
        Board::Load => (760.0, DIALS + GAP + below(st)),
        Board::Sky => (760.0, if st.weather.is_some() { NOW + HOURS + DAYS + 2.0 * GAP } else { 170.0 }),
    };
    (w, PAD + HEAD + GAP + h + PAD)
}

pub fn draw(ui: &mut Ui) {
    let mut a = ui.p.area().inset(PAD, 0.0);
    a.cut_top(PAD - 8.0);
    pages(ui, a.cut_top(HEAD));
    a.cut_top(GAP + 8.0);
    a.cut_bottom(PAD);
    match ui.st.board {
        Board::Day => day(ui, a),
        Board::Music => music(ui, a),
        Board::Load => load(ui, a),
        Board::Sky => weather(ui, a),
    }
}

fn pages(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    ui.p.fill(rect(r.x, r.bottom() - 1.0, r.w, 1.0), 0.0, c.line);
    let pages = [(Board::Day, g::HOME, tr("Overview")), (Board::Music, g::HEADPHONES, tr("Music")), (Board::Load, g::SPEED, tr("Performance")), (Board::Sky, g::SUN, tr("Weather"))];
    for ((page, glyph, name), q) in pages.into_iter().zip(r.columns(4, 8.0)) {
        let on = ui.st.board == page;
        let col = if on { c.accent } else { c.dim };
        ui.spot(rect(q.x, q.y, q.w, q.h - 5.0), name, 14.0, Act::Board(page)).role = Role::Radio(on);
        ui.p.icon(glyph, rect(q.x, q.y + 7.0, q.w, 20.0), 17.0, col);
        ui.center(name, rect(q.x, q.y + 29.0, q.w, 18.0), 12.5, 600, col);
        if on {
            // The line under it slides from page to page.
            let w = ui.p.measure(name, 12.5, 600).max(28.0) + 16.0;
            ui.out.ring = Some((rect((q.cx() - w / 2.0).round(), r.bottom() - 3.0, w.round(), 3.0), 1.5));
            ui.out.marker = Some(c.accent);
        }
    }
}

// ---- The day ----

fn day(ui: &mut Ui, mut a: Rect) {
    let wide = a.w > DAY;
    song(ui, a.cut_right(SIDE.min(a.w * 0.3)));
    a.cut_right(GAP);
    if wide {
        next(ui, a.cut_right(NEXT));
        a.cut_right(GAP);
    }
    let mut top = a.cut_top(TOP);
    a.cut_top(GAP);
    sky(ui, top.cut_left((top.w * 0.4).round()));
    top.cut_left(GAP);
    me(ui, top);
    clock(ui, a.cut_left(108.0));
    a.cut_left(GAP);
    bars(ui, a.cut_right(112.0));
    a.cut_right(GAP);
    ui.card(a);
    home::month(ui, &mut a.inset(12.0, 4.0));
}

/// What is planned, and a place to write down more.
fn next(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(12.0, 12.0);
    ui.text(tr("Coming up"), a.cut_top(22.0).inset(4.0, 0.0), 13.5, 600, c.text);
    a.cut_top(6.0);
    let today = st.today();
    ui.field(a.cut_bottom(38.0), Field::Agenda, tr("Lunch 13:00"), Some(g::ADD), 12.5);
    a.cut_bottom(8.0);
    const ROW: f32 = 50.0;
    let list = st.coming((a.h / ROW) as usize);
    if list.is_empty() {
        return ui.empty(a, g::CALENDAR, tr("Nothing planned"), "");
    }
    for e in list {
        let mut r = a.cut_top(ROW).inset(0.0, 3.0);
        ui.p.fill(r, 11.0, c.card);
        ui.p.fill(rect(r.x + 7.0, r.y + 9.0, 3.0, r.h - 18.0), 1.5, if e.day == today { c.accent } else { c.faint });
        r.cut_left(17.0);
        r.cut_right(6.0);
        if let Some(k) = e.own {
            ui.icon_button(r.cut_right(26.0).center(24.0, 24.0), g::CLOSE, tr("Delete"), Act::EventDelete(k));
        }
        let day = if e.day == today { tr("Today").to_string() } else if e.day == today.add(1) { tr("Tomorrow").to_string() } else { capital(&format!("{} {}", weekday_short(e.day.weekday()), e.day.d)) };
        let mut when = e.start.map_or(day.clone(), |s| format!("{day}, {}", st.clock(minutes(s))));
        if !e.place.is_empty() {
            when = format!("{when} · {}", e.place);
        }
        ui.text(&e.title, rect(r.x, r.y + 5.0, r.w, 19.0), 13.0, 600, c.text);
        ui.text(&when, rect(r.x, r.y + 23.0, r.w, 16.0), 11.5, 400, c.dim);
    }
}

fn sky(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let Some(w) = &st.weather else {
        ui.empty(r, g::SUN, tr("Weather"), tr("Choose a town in Settings"));
        ui.spot(r, tr("Weather"), 16.0, Act::Open(What::Settings(Page::Feeds)));
        return;
    };
    ui.spot(r, tr("Weather"), 16.0, Act::Board(Board::Sky));
    let (big, small) = (degrees(st, w.temp), widgets::sky_name(w.sky));
    let town = st.cfg.weather.town.as_ref().map_or("", |t| t.name.as_str());
    let side = [ui.p.measure(&big, 32.0, 600), ui.p.measure(small, 13.0, 600), ui.p.measure(town, 12.0, 400)].into_iter().fold(0.0, f32::max);
    let all = (60.0 + 12.0 + side).min(r.w - 24.0);
    let mut a = rect(r.cx() - all / 2.0, r.cy() - 42.0, all, 84.0);
    ui.p.text(sky_glyph(w.sky, w.day), a.cut_left(60.0), Ui::style(42.0, 400, c.text, Align::Left));
    a.cut_left(12.0);
    ui.text(&big, a.cut_top(46.0), 32.0, 600, c.accent);
    ui.text(small, a.cut_top(19.0), 13.0, 600, c.text);
    ui.text(town, a.cut_top(17.0), 12.0, 400, c.dim);
}

/// A round picture of whoever is here, or the first letter.
pub fn face(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    match st.me.face.as_ref().and_then(|f| st.icon(f)) {
        Some(b) => ui.p.image(&b, r, r.h / 2.0, 1.0),
        None => {
            ui.p.fill(r, r.h / 2.0, c.accent);
            let first: String = st.name().chars().next().unwrap_or('Z').to_uppercase().collect();
            ui.center(&first, r, r.h * 0.44, 600, c.on_accent);
        }
    }
}

fn me(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(16.0, 0.0);
    let pic = a.cut_left(84.0).center(84.0, 84.0);
    face(ui, pic);
    ui.spot(pic, tr("Account settings"), 42.0, Act::Url("ms-settings:yourinfo".into())).glow = None;
    a.cut_left(16.0);
    let mut a = rect(a.x, r.cy() - 45.0, a.w, 90.0);
    ui.text(st.name(), a.cut_top(24.0), 15.0, 600, c.text);
    let up = tr("On for {}").replace("{}", &span((st.now - st.me.since).max(0)));
    for (glyph, what, col) in [(g::APPS, st.me.system.as_str(), c.accent), (g::SYSTEM, st.me.computer.as_str(), c.dim), (g::TIMER, up.as_str(), c.accent)] {
        let mut l = a.cut_top(22.0);
        ui.p.icon(glyph, l.cut_left(18.0), 13.0, col);
        l.cut_left(8.0);
        ui.text(what, l, 12.5, 400, c.dim);
    }
}

fn clock(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let time = st.clock(minutes(st.now));
    let (hour, rest) = time.split_once([':', '.']).unwrap_or((&time, ""));
    let (minute, half) = rest.split_once(' ').unwrap_or((rest, ""));
    let top = r.cy() - if half.is_empty() { 82.0 } else { 92.0 };
    let line = |y: f32, h: f32| rect(r.x, top + y, r.w, h);
    ui.center(&format!("{hour:0>2}"), line(0.0, 52.0), 42.0, 600, c.text);
    for i in [-1.0, 0.0, 1.0] {
        ui.p.circle(r.cx() + i * 13.0, top + 63.0, 3.5, c.accent);
    }
    ui.center(minute, line(74.0, 52.0), 42.0, 600, c.text);
    let mut y = 134.0;
    if !half.is_empty() {
        ui.center(half, line(y - 6.0, 18.0), 13.0, 600, c.accent);
        y += 16.0;
    }
    let d = st.today();
    ui.center(&capital(&format!("{}, {}", weekday_short(d.weekday()), d.d)), line(y, 20.0), 13.0, 600, c.dim);
}

fn part(a: u64, b: u64) -> f32 {
    a as f32 / b.max(1) as f32
}

fn bars(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let s = &st.stats;
    let disk = s.disks.first().map_or(0.0, |d| 1.0 - part(d.free, d.total));
    for (q, (i, glyph, name, v)) in r.inset(8.0, 14.0).columns(3, 0.0).into_iter().zip([
        (Island::Cpu, g::CPU, tr("Processor"), s.cpu),
        (Island::Memory, g::MEMORY, tr("Memory"), part(s.mem_used, s.mem_total)),
        (Island::Disk, g::DISK, tr("Disk"), disk),
    ]) {
        let line = rect(q.cx() - 4.0, q.y, 8.0, q.h - 30.0);
        ui.p.fill(line, 4.0, c.track);
        let tall = (line.h * v.clamp(0.0, 1.0)).max(8.0);
        ui.p.fill(rect(line.x, line.bottom() - tall, line.w, tall), 4.0, load_color(&c, v));
        ui.p.icon(glyph, rect(q.x, q.bottom() - 20.0, q.w, 20.0), 15.0, c.dim);
        ui.spot(rect(q.x + 2.0, q.y - 8.0, q.w - 4.0, q.h + 16.0), name, 12.0, Act::Open(What::Widget(i))).tip = Some(format!("{name}: {}", percent(v)));
    }
}

/// The cover as a record, with how far the song is around it.
fn record(ui: &mut Ui, x: f32, y: f32, radius: f32) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let pic = rect(x - radius, y - radius, radius * 2.0, radius * 2.0);
    match &st.cover {
        Some(k) => ui.p.image(&k.1, pic, radius, 1.0),
        None => {
            ui.p.circle(x, y, radius, c.track);
            ui.picture(&IconRef::App(t.app.clone()), pic.center(radius * 0.8, radius * 0.8));
        }
    }
    ui.spot(pic, tr("Open the player"), radius, Act::OpenPlayer).glow = None;
}

fn song(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let Some(t) = &st.track else {
        return ui.empty(r, g::HEADPHONES, tr("Nothing is playing"), "");
    };
    let tint = music_color(st);
    let (x, y) = (r.cx(), r.y + 102.0);
    record(ui, x, y, 66.0);
    if t.duration > 0.0 {
        ui.p.ring(x, y, 77.0, 5.0, (t.now() / t.duration) as f32, tint, c.track);
    }
    let mut a = rect(r.x + 14.0, y + 98.0, r.w - 28.0, r.bottom() - y - 98.0);
    ui.center(&t.title, a.cut_top(22.0), 14.5, 600, tint);
    ui.center(if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist }, a.cut_top(20.0), 12.5, 400, c.dim);
    a.cut_top(16.0);
    use smooth_platform::media::Cmd;
    home::transport_keys(ui, a.cut_top(34.0), t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
}

// ---- The music ----

fn has_words(st: &State) -> bool {
    st.singing().is_some_and(|s| !s.0.is_empty())
}
/// The words, in a window onto them that goes along.
fn words(ui: &mut Ui, r: Rect) {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let (st, c) = (ui.st, ui.c);
    let (Some((lines, at)), Some(t), Some(song)) = (st.singing(), &st.track, st.song()) else { return };
    let key = format!("{song}\n{}\n{}", st.cfg.look.font, Rc::as_ptr(lines) as usize);
    let old = st.sheet.borrow().as_ref().filter(|s| s.0 == key).map(|s| s.1.clone());
    let sheet = old.unwrap_or_else(|| {
        let s = Rc::new(crate::sheet::lay_out(ui.p.shared(), lines, SUNG, (r.w, r.h)));
        *st.sheet.borrow_mut() = Some((key.clone(), s.clone()));
        s
    });
    ui.out.body = Some((r, sheet.total));
    ui.out.follow = Some(crate::sheet::place(&sheet, at));
    let mut h = DefaultHasher::new();
    (key, t.can_seek).hash(&mut h);
    ui.out.still = Some(h.finish());
    ui.out.song = Some(crate::ui::Song { sheet, at, now: t.now(), rate: if t.playing { t.rate } else { 0.0 }, color: c.text });
}
/// Every line can be clicked, to go there. They are not painted here.
pub fn body(ui: &mut Ui) {
    let st = ui.st;
    let Some(s) = st.sheet.borrow().as_ref().map(|s| s.1.clone()) else { return };
    if !st.track.as_ref().is_some_and(|t| t.can_seek) {
        return;
    }
    for v in s.verses.iter().filter(|v| !v.rest) {
        let text: String = v.pieces.iter().map(|p| p.text.as_str()).collect();
        let (l, r) = v.pieces.iter().fold((f32::MAX, 0.0f32), |(l, r), p| (l.min(p.r.x), r.max(p.r.right())));
        ui.spot(rect(l - 12.0, v.r.y - 5.0, (r - l + 24.0).min(v.r.w - l + 12.0), v.r.h + 10.0), text.trim(), 12.0, Act::Media(smooth_platform::media::Cmd::Seek(v.start)));
    }
}
/// The colours of the cover behind everything that belongs to the song.
fn haze(ui: &mut Ui, r: Rect) {
    let st = ui.st;
    let Some(cover) = &st.cover else { return ui.card(r) };
    let id = std::sync::Arc::as_ptr(&cover.0) as usize;
    if st.haze.borrow().as_ref().is_none_or(|h| h.0 != id) {
        *st.haze.borrow_mut() = cover.1.haze().map(|h| (id, h));
    }
    // Whatever the colours are, the words have to be read.
    let veil = ui.c.solid.alpha(if ui.c.dark { 0.5 } else { 0.62 });
    // Not painted here: the page is painted again every second, and this alone takes the processor 28 ms.
    match &*st.haze.borrow() {
        Some((_, h)) => ui.out.back = Some(crate::ui::Back { r, radius: 20.0, picture: h.clone(), opacity: 0.75, veil }),
        None => ui.p.fill(r, 20.0, veil),
    }
}

fn music(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let wide = has_words(st);
    if !wide && st.song().is_some() {
        let found = st.song().is_some_and(|s| st.words.get(&s).is_some_and(Option::is_some));
        ui.center(if found { tr("No synced lyrics for this song") } else { tr("Looking for lyrics") }, a.cut_bottom(26.0), 12.0, 400, c.faint);
    }
    if !st.cfg.look.mascot.is_empty() {
        let r = a.cut_right(MASCOT);
        a.cut_right(24.0);
        if let Some(all) = st.mascot.as_ref().filter(|m| !m.is_empty()) {
            // As large as it can be without being cut.
            let (w, h) = (all[0].0.w as f32, all[0].0.h as f32);
            let k = MASCOT / w.max(h);
            ui.out.flip = Some((r.center((w * k).round(), (h * k).round()), all.clone()));
        }
    }
    let Some(t) = &st.track else {
        return ui.empty(a, g::HEADPHONES, tr("Nothing is playing"), tr("What you play shows up here"));
    };
    let tint = music_color(st);
    let mut a = if wide {
        haze(ui, a);
        let mut a = a.inset(18.0, 0.0);
        let mut left = a.cut_left(RECORD);
        a.cut_left(18.0);
        words(ui, a);
        let r = left.cut_top(222.0);
        let round = rect(r.cx() - 104.0, r.y + 10.0, 208.0, 208.0);
        ui.out.halo = Some((round, 78.0, tint));
        record(ui, round.cx(), round.cy(), 70.0);
        left
    } else {
        let left = a.cut_left(a.h);
        // Longer rays would touch the edge.
        ui.out.halo = Some((left, 80.0, tint));
        record(ui, left.cx(), left.cy(), 72.0);
        a.cut_left(30.0);
        a.cut_right(14.0);
        rect(a.x, a.cy() - 104.0, a.w, 208.0)
    };
    let mut top = a.cut_top(24.0);
    if t.sources > 1 {
        let b = top.cut_right(32.0);
        ui.icon_button(rect(b.x, b.y - 2.0, 28.0, 28.0), g::CAST, tr("Another player"), Act::Media(smooth_platform::media::Cmd::Other));
    }
    if !st.cfg.feeds.lyrics {
        // Where they come from is told there, before anything is asked.
        let b = top.cut_right(32.0);
        ui.icon_button(rect(b.x, b.y - 2.0, 28.0, 28.0), g::WORDS, tr("Synced lyrics"), Act::Open(What::Settings(Page::Feeds)));
    }
    ui.text(&t.title, top, 18.0, 600, tint);
    ui.text(if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist }, a.cut_top(22.0), 13.5, 400, c.dim);
    a.cut_top(16.0);
    use smooth_platform::media::Cmd;
    home::transport_keys(ui, a.cut_top(34.0), t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
    a.cut_top(14.0);
    if t.duration > 0.0 {
        let (now, line) = (t.now(), a.cut_top(16.0));
        home::seek(ui, line, now, t, tint);
        let mut times = a.cut_top(18.0);
        ui.text(&countdown(now as i64), times.cut_left(60.0), 11.5, 400, c.dim);
        ui.right(&countdown(t.duration as i64), times.cut_right(60.0), 11.5, 400, c.dim);
    }
    a.cut_top(12.0);
    let glyph = if st.sound.muted { g::MUTE } else { g::SPEAKER };
    ui.slider(a.cut_top(32.0), if st.sound.muted { 0.0 } else { st.sound.volume }, Some(glyph), tr("Volume"), Slide::Volume);
}

// ---- The load ----

/// Two measures of one thing: the wide arc, and the thin one inside it.
struct Dial<'a> {
    name: &'a str,
    /// What it is called by whoever made it.
    model: String,
    big: String,
    value: f32,
    inner: Option<f32>,
    small: String,
    act: Act,
}

/// Two drives fit beside the network; more make the panel taller.
fn below(st: &State) -> f32 {
    46.0 + DRIVE * st.stats.inside.as_ref().map_or(0, |i| i.drives.len()).clamp(2, 5) as f32
}
fn load(ui: &mut Ui, mut a: Rect) {
    let r = a.cut_top(DIALS);
    a.cut_top(GAP);
    network(ui, a.cut_left((a.w * 0.44).round()));
    a.cut_left(GAP);
    drives(ui, a);
    let st = ui.st;
    let inside = st.stats.inside.as_ref();
    let s = &st.stats;
    let of = |a: u64, b: u64| tr("{} of {}").replacen("{}", &bytes(a), 1).replacen("{}", &bytes(b), 1);
    let threads = tr("{} threads").replace("{}", &st.me.threads.to_string());
    let point = |s: String| if smooth_core::i18n::decimal_comma() { s.replace('.', ",") } else { s };
    let clock_speed = inside.and_then(|i| i.clock).map(|c| point(format!("{:.1} GHz", c / 1000.0)));
    let mut dials = vec![
        Dial { name: tr("Processor"), model: inside.map_or(String::new(), |i| i.cpu.clone()), big: percent(s.cpu), value: s.cpu, inner: None, small: clock_speed.map_or(threads.clone(), |c| format!("{c} · {threads}")), act: Act::Open(What::Widget(Island::Cpu)) },
        Dial {
            name: tr("Memory"),
            model: String::new(),
            big: percent(part(s.mem_used, s.mem_total)),
            value: part(s.mem_used, s.mem_total),
            inner: None,
            small: of(s.mem_used, s.mem_total),
            act: Act::Open(What::Widget(Island::Memory)),
        },
    ];
    if let Some(v) = s.gpu {
        let heat = v.heat.map(|h| degrees(st, h));
        let memory = inside.and_then(|i| i.gpu_memory);
        // Its warmth is told in words, its memory in the thin arc.
        let heat = [heat, memory.map(|m| of(m.0, m.1))].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        dials.insert(0, Dial { name: tr("Graphics card"), model: inside.map_or(String::new(), |i| i.gpu.clone()), big: percent(v.load), value: v.load, inner: memory.map(|m| part(m.0, m.1)).or(v.heat.map(|h| h / 100.0)), small: heat, act: Act::Tasks });
    }
    let n = dials.len();
    for (i, (q, d)) in r.columns(n, GAP).into_iter().zip(dials).enumerate() {
        // The one in the middle is a little larger.
        let k = if n == 3 && i != 1 { 0.9 } else { 1.0 };
        dial(ui, q, k, d);
    }
}
fn dial(ui: &mut Ui, r: Rect, k: f32, d: Dial) {
    let c = ui.c;
    let (x, y, radius) = (r.cx(), r.y + 104.0, 92.0 * k);
    // Open at the bottom, where the second measure is written.
    const FROM: f32 = 0.625;
    const LONG: f32 = 0.75;
    let arc = |radius: f32, wide: f32, v: f32, col| {
        ui.p.arc(x, y, radius, wide, FROM, FROM + LONG, c.track);
        ui.p.arc(x, y, radius, wide, FROM, FROM + LONG * v.clamp(0.012, 1.0), col);
    };
    arc(radius, 10.0 * k, d.value, load_color(&c, d.value));
    if let Some(v) = d.inner {
        arc(radius - 14.0 * k, 4.0 * k, v, load_color(&c, v).alpha(0.75));
    }
    ui.spot(rect(x - radius, y - radius, radius * 2.0, radius * 2.0), d.name, radius, d.act).glow = None;
    let line = |dy: f32, h: f32| rect(x - radius + 18.0, y + dy * k, radius * 2.0 - 36.0, h);
    ui.center(&d.big, line(-34.0, 40.0 * k), 32.0 * k, 600, c.text);
    ui.center(d.name, line(10.0, 18.0), 12.5, 600, c.dim);
    // On one line all along, whatever the size of the dial.
    let y = r.y + 104.0 + 92.0 * 0.76;
    ui.center(&d.small, rect(r.x, y + 12.0, r.w, 18.0), 12.5, 600, c.accent);
    ui.center(&d.model, rect(r.x, y + 31.0, r.w, 17.0), 11.5, 400, c.dim);
}
fn network(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    ui.spot(r, tr("Network"), 16.0, Act::Open(What::Widget(Island::Network)));
    let mut a = r.inset(16.0, 12.0);
    ui.text(tr("Network"), a.cut_top(20.0), 13.0, 600, c.text);
    a.cut_top(4.0);
    let line = a.cut_top(20.0);
    for (q, (arrow, v, col)) in line.columns(2, 8.0).into_iter().zip([("↓", st.stats.down, c.accent), ("↑", st.stats.up, c.warn)]) {
        ui.text(arrow, rect(q.x, q.y, 16.0, q.h), 13.0, 600, col);
        ui.text(&super::bar::speed(v), rect(q.x + 17.0, q.y, q.w - 17.0, q.h), 13.0, 600, c.dim);
    }
    a.cut_top(8.0);
    let most = st.traffic.iter().flat_map(|t| [t.0, t.1]).fold(64.0 * 1024.0, f32::max);
    for (k, col) in [(0, c.accent), (1, c.warn)] {
        let mut h: Vec<f32> = st.traffic.iter().map(|t| if k == 0 { t.0 } else { t.1 } / most).collect();
        // It comes in from the right.
        h.splice(0..0, std::iter::repeat_n(0.0, 60usize.saturating_sub(h.len())));
        ui.p.chart(a, &h, 1.8, col, k == 0);
    }
}
fn drives(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(16.0, 12.0);
    ui.text(tr("Disks"), a.cut_top(20.0), 13.0, 600, c.text);
    a.cut_top(2.0);
    let Some(inside) = &st.stats.inside else { return };
    for d in inside.drives.iter().take(5) {
        let mut q = a.cut_top(DRIVE).inset(0.0, 4.0);
        let used = 1.0 - part(d.free, d.total);
        let letters = d.letters.chars().map(|l| format!("{l}:")).collect::<Vec<_>>().join(" ");
        let mut top = q.cut_top(18.0);
        let state: Vec<String> = [d.heat.map(|h| degrees(st, h)), d.health.map(|h| tr("{} health").replace("{}", &percent(h)))].into_iter().flatten().collect();
        let state = state.join(" · ");
        ui.right(&state, top.cut_right(ui.p.measure(&state, 12.0, 600) + 2.0), 12.0, 600, if d.health.is_some_and(|h| h < 0.2) || d.heat.is_some_and(|h| h >= 70.0) { c.warn } else { c.accent });
        top.cut_right(8.0);
        ui.text(&if d.name.is_empty() { letters.clone() } else { format!("{letters} {}", d.name) }, top, 12.5, 600, c.dim);
        q.cut_top(4.0);
        let bar = q.cut_top(5.0);
        ui.p.fill(bar, 2.5, c.track);
        ui.p.fill(rect(bar.x, bar.y, (bar.w * used).max(5.0), 5.0), 2.5, load_color(&c, used));
        q.cut_top(3.0);
        let mut low = q.cut_top(16.0);
        ui.right(&format!("↓ {}   ↑ {}", super::bar::speed(d.read), super::bar::speed(d.write)), low.cut_right(low.w * 0.55), 11.5, 400, c.dim);
        ui.text(&tr("{} of {}").replacen("{}", &bytes(d.total - d.free), 1).replacen("{}", &bytes(d.total), 1), low, 11.5, 400, c.dim);
    }
}

// ---- The weather ----

fn weather(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(w) = &st.weather else {
        let chosen = st.cfg.weather.town.is_some();
        ui.empty(rect(a.x, a.y, a.w, a.h - 50.0), g::SUN, tr(if chosen { "Nothing to show yet" } else { "Weather" }), if chosen { "" } else { tr("Choose a town in Settings") });
        ui.button(a.cut_bottom(36.0).center(190.0, 36.0), None, tr("Open settings"), Kind::Normal, Act::Open(What::Settings(Page::Feeds)));
        return;
    };
    let mut top = a.cut_top(NOW);
    a.cut_top(GAP);
    let r = top.cut_left(300.0);
    top.cut_left(GAP);
    ui.card(r);
    let mut q = r.inset(18.0, 0.0);
    ui.p.text(sky_glyph(w.sky, w.day), q.cut_left(64.0), Ui::style(46.0, 400, c.text, Align::Left));
    q.cut_left(14.0);
    let mut q = rect(q.x, r.cy() - 49.0, q.w, 98.0);
    ui.text(&degrees(st, w.temp), q.cut_top(44.0), 34.0, 600, c.accent);
    ui.text(widgets::sky_name(w.sky), q.cut_top(20.0), 13.5, 600, c.text);
    let town = st.cfg.weather.town.as_ref().map_or("", |t| t.name.as_str());
    ui.text(town, q.cut_top(17.0), 12.0, 400, c.dim);
    if let Some(d) = w.days.first() {
        ui.text(&format!("↑ {}   ↓ {}", degrees(st, d.2), degrees(st, d.1)), q.cut_top(17.0), 12.0, 600, c.dim);
    }
    // Only what was told.
    let whole = |v: f32| smooth_core::i18n::percent(v.round());
    let facts: Vec<(&str, String)> = [
        (tr("Feels like"), Some(degrees(st, w.feels))),
        (tr("Humidity"), Some(whole(w.humidity))),
        (tr("Wind"), Some(format!("{:.0} {}", w.wind, tr("km/h")))),
        (tr("Rain"), w.today.rain.map(whole)),
        (tr("UV index"), w.today.uv.map(|v| format!("{v:.0}"))),
        (tr("Sunrise"), w.today.sunrise.map(|t| st.clock(t))),
        (tr("Sunset"), w.today.sunset.map(|t| st.clock(t))),
    ].into_iter().filter_map(|(n, v)| Some((n, v?))).collect();
    let rows = [rect(top.x, top.y, top.w, (NOW - GAP) / 2.0), rect(top.x, top.y + (NOW + GAP) / 2.0, top.w, (NOW - GAP) / 2.0)];
    let first = facts.len().div_ceil(2);
    for (row, facts) in rows.into_iter().zip([&facts[..first], &facts[first..]]) {
        for (q, (name, value)) in row.columns(facts.len().max(1), GAP).into_iter().zip(facts) {
            ui.card(q);
            ui.center(value, rect(q.x + 6.0, q.y + 9.0, q.w - 12.0, 21.0), 15.5, 600, c.text);
            ui.center(name, rect(q.x + 6.0, q.y + 31.0, q.w - 12.0, 16.0), 11.5, 400, c.dim);
        }
    }
    let r = a.cut_top(HOURS);
    a.cut_top(GAP);
    ui.card(r);
    let mut q = r.inset(14.0, 12.0);
    ui.text(tr("Next hours"), q.cut_top(18.0).inset(4.0, 0.0), 12.5, 600, c.dim);
    q.cut_top(26.0);
    let hours: Vec<_> = w.hours.iter().step_by(2).take(10).collect();
    let (lo, hi) = hours.iter().fold((f32::MAX, f32::MIN), |m, h| (m.0.min(h.1), m.1.max(h.1)));
    // A day that hardly changes is not a mountain.
    let tall = |t: f32| if hi > lo { (t - lo) / (hi - lo).max(4.0) } else { 0.5 };
    let cells = q.columns(hours.len().max(1), 0.0);
    let half = cells.first().map_or(0.0, |x| x.w / 2.0);
    let line = rect(q.x + half, q.y, q.w - 2.0 * half, 34.0);
    ui.p.chart(line, &hours.iter().map(|h| tall(h.1)).collect::<Vec<_>>(), 2.0, c.accent, true);
    for (n, (r, (h, t, s, rain))) in cells.into_iter().zip(hours).enumerate() {
        let y = line.bottom() - tall(*t).clamp(0.0, 1.0) * line.h;
        ui.p.circle(r.cx(), y, 3.0, c.accent);
        ui.center(&degrees(st, *t), rect(r.x, y - 20.0, r.w, 16.0), 12.5, 600, c.text);
        ui.p.text(sky_glyph(*s, (6..21).contains(h)), rect(r.x, line.bottom() + 8.0, r.w, 24.0), Ui::style(16.0, 400, c.text, Align::Center));
        ui.center(&if n == 0 { tr("Now").to_string() } else { st.clock(*h as i64 * 60) }, rect(r.x, line.bottom() + 33.0, r.w, 16.0), 11.0, 400, c.dim);
        ui.center(&if *rain >= 10.0 { whole(*rain) } else { String::new() }, rect(r.x, line.bottom() + 48.0, r.w, 14.0), 10.5, 600, c.accent);
    }
    let days = &w.days[..w.days.len().min(7)];
    let (lo, hi) = days.iter().fold((f32::MAX, f32::MIN), |m, d| (m.0.min(d.1), m.1.max(d.2)));
    for (n, (r, (d, l, h, s))) in a.columns(days.len().max(1), 8.0).into_iter().zip(days).enumerate() {
        ui.card(r);
        let name = if n == 0 { tr("Today").to_string() } else { capital(&format!("{} {}", weekday_short(d.weekday()), d.d)) };
        ui.center(&name, rect(r.x + 4.0, r.y + 9.0, r.w - 8.0, 17.0), 12.0, 600, if n == 0 { c.accent } else { c.dim });
        ui.p.text(sky_glyph(*s, true), rect(r.x, r.y + 30.0, r.w, 28.0), Ui::style(20.0, 400, c.text, Align::Center));
        ui.right(&degrees(st, *h), rect(r.x, r.y + 63.0, r.w / 2.0 - 3.0, 18.0), 13.0, 600, c.text);
        ui.text(&degrees(st, *l), rect(r.cx() + 3.0, r.y + 63.0, r.w / 2.0 - 3.0, 18.0), 13.0, 400, c.faint);
        let (b, k) = (rect(r.x + 14.0, r.bottom() - 19.0, r.w - 28.0, 5.0), (hi - lo).max(1.0));
        ui.p.fill(b, 2.5, c.track);
        ui.p.fill_gradient(rect(b.x + b.w * (l - lo) / k, b.y, (b.w * (h - l) / k).max(5.0), 5.0), 2.5, &[(0.0, c.accent), (1.0, c.warn)], true);
    }
}
