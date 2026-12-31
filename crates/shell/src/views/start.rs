//! Start and search are one panel: typing turns the first into the second.
use crate::icons::BIG;
use crate::state::*;
use crate::ui::*;
use smooth_compose::{Align, TextStyle};
use smooth_core::class::Class;
use smooth_core::color::Color;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 202.0;
const LINE: f32 = 36.0;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
// Keep persisted pins flat so ungrouping restores their original order.
pub fn ungroup(bar: &mut smooth_core::config::Bar, name: &str) {
    bar.start_folders.retain(|_, group| group != name);
}

fn tiles(st: &State) -> Vec<Result<String, String>> {
    let mut seen = std::collections::BTreeSet::new();
    pinned(st).into_iter().filter_map(|id| {
        let folder = st.cfg.bar.start_folders.get(&id);
        match &st.folder_view {
            Some(name) => (folder == Some(name)).then_some(Ok(id)),
            None => match folder {
                Some(name) => seen.insert(name.clone()).then(|| Err(name.clone())),
                None => Some(Ok(id)),
            },
        }
    }).collect()
}
#[cfg(test)]
#[test]
fn start_folders_preserve_order_and_do_not_change_bar_pins() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Default::default(), look);
    let original = st.pins().to_vec();
    st.cfg.bar.start_pins = Some(vec!["a".into(), "b".into(), "c".into()]);
    for id in ["a", "c"] { st.cfg.bar.start_folders.insert(id.into(), "Work".into()); }
    assert_eq!(tiles(&st), vec![Err("Work".into()), Ok("b".into())]);
    st.folder_view = Some("Work".into());
    assert_eq!(tiles(&st), vec![Ok("a".into()), Ok("c".into())]);
    st.folder_view = None;
    let group = st.cfg.bar.start_folders.values().next().unwrap().clone();
    ungroup(&mut st.cfg.bar, &group);
    assert_eq!(tiles(&st), vec![Ok("a".into()), Ok("b".into()), Ok("c".into())]);
    assert_eq!(st.pins(), original);
}

/// The apps listed below the pins.
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

// ---- As a list ----

/// The same as the list of what was copied: a line below every name, and a closer look at one of them.
const LINE_H: f32 = 56.0;
const HEAD: f32 = 28.0;
const TOP: f32 = 44.0;
const CHIPS: f32 = 36.0;
const CELL: f32 = 138.0;
const EDGE: f32 = 14.0;
const BOX: f32 = 46.0;
/// The picture in the middle of the strip, and how much smaller those beside it are.
const PHOTO: (f32, f32) = (232.0, 130.0);
const PART: f32 = 0.7;
const BESIDE: usize = 2;
const NAMES: f32 = 30.0;

/// Is the strip of wallpapers what there is to see?
pub fn walls(st: &State) -> bool {
    st.cfg.search.list && crate::search::walls(st.draft(Field::Search)).is_some()
}
/// Pictures stand next to each other.
pub fn grid(st: &State) -> bool {
    st.class.seen() && !crate::search::command(st.draft(Field::Search).trim_start())
}
/// The parts there are to choose from.
pub fn classes(st: &State) -> &'static [Class] {
    if st.cfg.search.files { &Class::ALL } else { &Class::ALL[..2] }
}
fn list_size(st: &State, ctx: Ctx) -> (f32, f32) {
    if walls(st) && !st.results.is_empty() {
        let w = PHOTO.0 + 2.0 * BESIDE as f32 * (PHOTO.0 * PART + 12.0) + 2.0 * EDGE;
        return (w.min(ctx.w - 24.0), PHOTO.1 + NAMES + 10.0 + BOX + 2.0 * EDGE);
    }
    super::clips::size(ctx)
}
/// The line at the top: the way out, and what is typed.
fn typed(ui: &mut Ui, mut line: Rect) {
    let (st, c) = (ui.st, ui.c);
    let off = line.cut_left(line.h);
    ui.p.fill(off, 14.0, c.well);
    ui.p.icon(g::POWER, off, 17.0, c.accent);
    ui.spot(off, tr("Power"), 14.0, super::edge::power(st)).tip = Some(tr("Power").into());
    line.cut_left(10.0);
    ui.field(line, Field::Search, tr("Search, or type > for commands"), Some(g::SEARCH), 15.0);
    if !st.draft(Field::Search).is_empty() {
        let b = rect(line.right() - 38.0, line.cy() - 15.0, 30.0, 30.0);
        ui.icon_button(b, g::CLOSE, tr("Clear the search"), Act::Type(String::new()));
    }
}
fn list(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let q = st.draft(Field::Search).trim();
    if walls(st) {
        let mut a = ui.p.area().inset(EDGE, EDGE);
        typed(ui, a.cut_top(BOX));
        a.cut_top(10.0);
        return if st.results.is_empty() { ui.empty(a, g::SEARCH, tr("Nothing found"), q) } else { strip(ui, a) };
    }
    let mut a = ui.p.area().inset(PAD, PAD);
    typed(ui, a.cut_top(TOP));
    a.cut_top(10.0);
    let commands = crate::search::command(q);
    if !commands {
        let parts: Vec<_> = classes(st).iter().map(|k| (crate::search::class_name(*k).to_string(), *k == st.class, Act::Class(*k))).collect();
        ui.segments(a.cut_top(CHIPS), &parts);
        a.cut_top(12.0);
    }

    let mut foot = a.cut_bottom(20.0);
    a.cut_bottom(12.0);
    let on = st.results.get(st.selected);
    if !st.results.is_empty() {
        let n = smooth_core::i18n::plural(st.results.len() as u64, "item", "items");
        let w = ui.p.measure(&n, 11.5, 400) + 4.0;
        ui.right(&n, foot.cut_right(w), 11.5, 400, c.faint);
        foot.cut_right(16.0);
    }
    let more = on.and_then(|h| h.more.iter().find_map(|m| match m.2 {
        Act::Admin(_) | Act::Run(_, true) => Some(tr("As administrator")),
        Act::Reveal(_) => Some(tr("Show in folder")),
        _ => None,
    }));
    let folder = on.is_some_and(|h| h.class == Class::Folders);
    let keys = [
        ("Enter", Some(on.map_or(tr("Open"), verb))),
        ("Tab", folder.then(|| tr("Go into"))),
        ("Ctrl + K", on.map(|_| tr("Actions"))),
        ("Esc", Some(tr("Close"))),
        ("Ctrl + Tab", (!commands).then(|| tr("Category"))),
        ("Ctrl + Enter", more),
    ];
    for (key, what) in keys {
        let Some(what) = what else { continue };
        // Only as many as there is room for.
        if ui.p.measure(key, 11.0, 600) + 19.0 + ui.p.measure(what, 11.5, 400) > foot.w {
            break;
        }
        let k = foot.cut_left(ui.p.measure(key, 11.0, 600) + 12.0);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    if st.results.is_empty() {
        return match () {
            // It takes a moment, and nobody should read in the meantime that there is nothing.
            _ if st.looking => {}
            _ if q.is_empty() => ui.empty(a, g::SEARCH, tr("Nothing here yet"), ""),
            _ => ui.empty(a, g::SEARCH, tr("Nothing found"), q),
        };
    }
    if grid(st) {
        ui.out.body = Some((a, st.results.len().div_ceil(super::clips::COLS) as f32 * CELL));
        return;
    }
    let side = a.cut_right(a.w * 0.42);
    a.cut_right(14.0);
    let heads = (0..st.results.len()).filter(|n| heading(st, *n).is_some()).count();
    ui.out.body = Some((a, st.results.len() as f32 * LINE_H + heads as f32 * HEAD));
    if let Some(h) = on {
        closer(ui, h, side);
    }
}
/// What stands above the `n`th of them, if something does.
fn heading(st: &State, n: usize) -> Option<&'static str> {
    let own = st.results[n].group;
    (!own.is_empty() && (n == 0 || st.results[n - 1].group != own)).then_some(own)
}
/// Makes a place in the list behave: choose, open, menu.
fn choice(ui: &mut Ui, h: &Hit, q: Rect, radius: f32, n: usize) {
    let on = n == ui.st.selected;
    if on {
        ui.out.ring = Some((q, radius));
    }
    let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), radius, Act::Result(n));
    s.role = Role::Radio(on);
    s.alt = more(h);
}
/// Room for what can be done with the chosen one without going to the other side for it.
const ACTIONS: usize = 2;
fn lines(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if grid(st) {
        for (n, row) in st.results.chunks(super::clips::COLS).enumerate() {
            for (k, (h, r)) in row.iter().zip(a.cut_top(CELL).columns(super::clips::COLS, 10.0)).enumerate() {
                cell(ui, h, r, n * super::clips::COLS + k);
            }
        }
        return;
    }
    let mut chosen = None;
    let mut heads = vec![];
    for (n, h) in st.results.iter().enumerate() {
        if let Some(t) = heading(st, n) {
            let r = a.cut_top(HEAD).inset(6.0, 0.0);
            ui.text(t, r, 12.0, 600, c.faint);
            heads.push((r, n));
        }
        let q = a.cut_top(LINE_H).inset(2.0, 2.0);
        choice(ui, h, q, 14.0, n);
        if n == st.selected {
            chosen = Some((h, q));
        }
        if !ui.p.sees(q) {
            continue;
        }
        let mut r = q.inset(5.0, 0.0);
        tile(ui, h, r.cut_left(44.0).center(43.0, 43.0));
        r.cut_left(12.0);
        r.cut_right(5.0);
        if n == st.selected {
            r.cut_right(h.more.len().min(ACTIONS) as f32 * 32.0 + 6.0);
        }
        let sub = if h.sub.is_empty() { h.kind.to_string() } else if h.class.file() { end_of(&h.sub, |t| ui.p.measure(t, 11.5, 400) <= r.w) } else { h.sub.clone() };
        ui.text(&h.title, rect(r.x, r.y + 8.0, r.w, 20.0), 13.0, 600, c.text);
        ui.text(&sub, rect(r.x, r.y + 28.0, r.w, 17.0), 11.5, 400, c.dim);
    }
    // After all lines, so that none of them changes its place among the others when another one is chosen.
    let typed = !st.draft(Field::Search).trim().is_empty();
    for (r, n) in heads {
        let of = &st.results[n];
        let many = st.results[n..].iter().take_while(|h| h.group == of.group).count() >= crate::search::EACH;
        if typed && many && of.class != Class::All {
            let label = tr("See all");
            let w = ui.p.measure(label, 11.5, 600) + 20.0;
            let b = rect(r.right() - w, r.y + 3.0, w, r.h - 6.0);
            ui.center(label, b, 11.5, 600, c.accent);
            ui.spot(b, &format!("{label}: {}", of.group), 9.0, Act::Class(of.class));
        }
    }
    if let Some((h, q)) = chosen {
        let mut r = q.inset(10.0, 0.0);
        for (glyph, label, act) in h.more.iter().take(ACTIONS).rev() {
            ui.icon_button(r.cut_right(32.0).center(28.0, 28.0), *glyph, label, act.clone()).tip = Some((*label).into());
        }
    }
}
/// Of a path that is too long, the end says more than the beginning.
fn end_of(path: &str, fits: impl Fn(&str) -> bool) -> String {
    let mut rest = path;
    let mut out = path.to_string();
    while !fits(&out) {
        let Some((_, r)) = rest.split_once('\\').filter(|r| !r.1.is_empty()) else { break };
        rest = r;
        out = format!("…\\{rest}");
    }
    out
}
#[cfg(test)]
#[test]
fn a_long_path_keeps_its_end() {
    let of = |n: usize| end_of(r"C:\Users\me\work\final", |t| t.chars().count() <= n);
    assert_eq!((of(30), of(16), of(8), of(2)), (r"C:\Users\me\work\final".into(), r"…\me\work\final".into(), r"…\final".to_string(), r"…\final".into()));
}
/// The small picture of it: itself, or its icon.
fn tile(ui: &Ui, h: &Hit, r: Rect) {
    let c = ui.c;
    match &h.icon {
        IconRef::File(p) if h.class.seen() => {
            if let Some(b) = ui.st.icon(&format!("preview:{p}")) {
                ui.p.image(&b, r, 10.0, 1.0);
                return ui.p.stroke(r, 10.0, 1.0, c.line);
            }
            ui.p.fill(r, 10.0, c.track);
            ui.p.icon(if h.class == Class::Videos { g::PLAY } else { g::PICTURE }, r, 17.0, c.dim);
        }
        IconRef::Glyph(gl) => {
            ui.p.fill(r, 10.0, c.track);
            ui.p.icon(*gl, r, 18.0, c.accent);
        }
        i => ui.picture(i, r.center(34.0, 34.0)),
    }
}
fn cell(ui: &mut Ui, h: &Hit, r: Rect, n: usize) {
    let q = rect(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 6.0);
    choice(ui, h, q, 15.0, n);
    if !ui.p.sees(q) {
        return;
    }
    let mut a = q.inset(5.0, 5.0);
    let line = a.cut_bottom(20.0);
    tile(ui, h, a);
    if h.class == Class::Videos {
        let b = a.center(30.0, 30.0);
        ui.p.fill(b, 15.0, Color::BLACK.alpha(0.55));
        ui.p.icon(g::PLAY, b, 12.0, Color::WHITE);
    }
    ui.center(&h.title, line.inset(4.0, 0.0), 11.5, 400, ui.c.dim);
}
/// A closer look at what is selected, and all that can be done with it.
fn closer(ui: &mut Ui, h: &Hit, a: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(a);
    let mut a = a.inset(12.0, 12.0);
    let mut row = a.cut_bottom(36.0);
    for (glyph, label, act) in h.more.iter().take(6).rev() {
        ui.icon_button(row.cut_right(36.0).center(32.0, 32.0), *glyph, label, act.clone()).tip = Some((*label).into());
    }
    row.cut_right(6.0);
    ui.button(row, None, verb(h), Kind::Primary, Act::Result(st.selected));
    a.cut_bottom(10.0);

    let path = if let IconRef::File(p) = &h.icon { Some(p) } else { None };
    let facts = st.facts.as_ref().filter(|f| Some(&f.0) == path).map(|f| &f.1);
    let about = match facts {
        Some(f) => {
            let size = f.bytes.map(|n| if n < 1000 { format!("{n} B") } else { bytes(n) }).or(f.inside.map(|n| smooth_core::i18n::plural(n as u64, "item", "items")));
            [Some(f.what.clone()), size, Some(super::home::ago(st, f.changed))].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
        }
        None => h.kind.to_string(),
    };
    ui.center(&about, a.cut_bottom(18.0), 11.5, 400, c.dim);
    if !h.sub.is_empty() {
        let sub = if h.class.file() { end_of(&h.sub, |t| ui.p.measure(t, 11.5, 400) <= a.w) } else { h.sub.clone() };
        ui.center(&sub, a.cut_bottom(18.0), 11.5, 400, c.faint);
    }
    ui.center(&h.title, a.cut_bottom(22.0), 14.0, 600, c.text);
    a.cut_bottom(8.0);

    match &h.icon {
        IconRef::Glyph(gl) => {
            let b = a.center(92.0, 92.0);
            ui.p.fill(b, 24.0, c.track);
            ui.p.icon(*gl, b, 38.0, c.accent);
        }
        IconRef::File(p) => {
            if let Some(t) = facts.and_then(|f| f.text.as_ref()) {
                let r = a.inset(3.0, 2.0);
                let t: String = t.trim_matches(['\r', '\n']).replace('\t', "    ").chars().take(1600).collect();
                ui.p.clip(r);
                ui.p.text(&t, r, TextStyle { size: 12.0, weight: 400, align: Align::Left, color: c.dim, wrap: true });
                return ui.p.unclip();
            }
            // The large one only once somebody stays with it, and never from the cloud.
            let large = facts.filter(|f| f.here && h.class == Class::Pictures).and_then(|_| st.icon(&format!("{BIG}{p}")));
            match large.or_else(|| st.icon(&format!("preview:{p}"))) {
                Some(b) if h.class.seen() => super::clips::framed(ui, &b, a),
                Some(b) => ui.p.image_fit(&b, a.center(128.0, 128.0), 1.0),
                None => ui.picture(&h.icon, a.center(96.0, 96.0)),
            }
        }
        i => ui.picture(i, a.center(96.0, 96.0)),
    }
}
/// How far one is from the chosen one. After the last picture comes the first one again, if there are enough of them.
fn around(i: usize, selected: usize, n: usize) -> isize {
    let (far, n) = (i as isize - selected as isize, n as isize);
    if n > 2 * BESIDE as isize + 1 { (far + n / 2).rem_euclid(n) - n / 2 } else { far }
}
#[cfg(test)]
#[test]
fn the_strip_goes_round() {
    assert_eq!((around(9, 0, 10), around(0, 9, 10), around(4, 3, 10), around(3, 0, 4)), (-1, 1, 1, 3));
}
/// The pictures side by side, the chosen one in the middle and larger.
fn strip(ui: &mut Ui, a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let step = PHOTO.0 * PART + 12.0;
    for (i, h) in st.results.iter().enumerate() {
        let far = around(i, st.selected, st.results.len());
        // Two more are on their way, so that nobody waits for them.
        if far.unsigned_abs() > BESIDE + 2 {
            continue;
        }
        let IconRef::File(key) = &h.icon else { continue };
        let photo = st.icon(key);
        if far.unsigned_abs() > BESIDE {
            continue;
        }
        let part = if far == 0 { 1.0 } else { PART };
        let x = a.cx() + far as f32 * step + far.signum() as f32 * PHOTO.0 * (1.0 - PART) / 2.0;
        let y = a.y + PHOTO.1 / 2.0;
        let seen = rect(x - PHOTO.0 * part / 2.0, y - PHOTO.1 * part / 2.0, PHOTO.0 * part, PHOTO.1 * part);
        if seen.x < a.x - 1.0 || seen.right() > a.right() + 1.0 {
            continue;
        }
        match photo {
            Some(b) => ui.out.sprites.push(Sprite { key: key.clone(), r: rect(x - PHOTO.0 / 2.0, a.y, PHOTO.0, PHOTO.1), draw: Drawn::Photo(b, 16.0, part), magnify: false }),
            None => ui.p.fill(seen, 16.0 * part, c.card),
        }
        ui.spot(seen, &h.title, 16.0 * part, Act::Result(i)).role = Role::Radio(far == 0);
        if far == 0 {
            let mut line = rect(seen.x, a.y + PHOTO.1 + 4.0, seen.w, 26.0);
            if let Act::Wallpaper(p) = &h.act {
                let on = st.cfg.search.liked.contains(p);
                let star = line.cut_right(26.0);
                line.cut_left(26.0);
                ui.icon_button(star, if on { g::STARRED } else { g::STAR }, if on { tr("No longer a favourite") } else { tr("Add to favourites") }, Act::Like(p.clone()));
            }
            ui.center(&h.title, line, 13.0, 600, c.text);
        }
    }
    let mut foot = rect(a.x, a.y + PHOTO.1 + 4.0, a.w, 26.0);
    if st.cfg.search.liked.iter().any(|p| st.wallpapers.iter().any(|w| w.path == *p)) {
        ui.button(foot.cut_left(110.0), Some(if st.only_liked { g::STARRED } else { g::STAR }), tr("Favourites"), if st.only_liked { Kind::Primary } else { Kind::Quiet }, Act::OnlyLiked);
    }
    if st.results.len() > 1 {
        ui.button(foot.cut_right(110.0), Some(g::SHUFFLE), tr("Random"), Kind::Quiet, Act::Shuffle);
    }
}
/// What the right button offers for a result.
/// What Enter does with it.
pub fn verb(h: &Hit) -> &'static str {
    match h.act {
        Act::Copy(_) => tr("Copy"),
        Act::Write(..) => tr("Paste"),
        Act::Arrange(_) => tr("Choose"),
        _ => tr("Open"),
    }
}
pub fn more(h: &Hit) -> Act {
    match (&h.act, &h.icon) {
        (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
        (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
        _ => Act::None,
    }
}

// ---- As tiles ----

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if st.cfg.search.list {
        return list_size(st, ctx);
    }
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    let pins = tiles(st).len().div_ceil(COLS).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + 2.4 * TILE };
    let list = 30.0 + pins * TILE + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (640.0, (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    if ui.st.cfg.search.list {
        return list(ui);
    }
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let top = a.cut_top(48.0);
    if st.folder_edit.is_some() {
        ui.field(top, Field::Folder, &format!("{}  ·  Enter", tr("Folder")), Some(g::FOLDER), 15.0);
    } else {
        ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    }
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let list = 30.0
        + tiles(st).len().div_ceil(COLS).max(1) as f32 * TILE
        + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
        + if listed(st).is_empty() { 0.0 } else { 34.0 + listed(st).len().div_ceil(COLS) as f32 * TILE };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = st.name();
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    let named = (30.0 + 10.0 + ui.p.measure(name, 13.0, 600) + 14.0).min(me.w);
    ui.spot(rect(me.x - 4.0, me.y + 1.0, named + 4.0, me.h - 2.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0).center(36.0, 36.0);
        ui.sign(gl, b, 16.0, c.dim);
        ui.spot(b, l, 18.0, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn app_tile(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    ui.spot(q, &name, 16.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

pub fn body(ui: &mut Ui) {
    if ui.st.cfg.search.list {
        return lines(ui);
    }
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    let header = a.cut_top(30.0).inset(6.0, 0.0);
    if let Some(name) = &st.folder_view {
        let label = format!("‹  {}  /  {name}", tr("Pinned"));
        let width = (ui.p.measure(&label, 13., 600).ceil() + 24.).min((header.w - 36.).max(0.));
        let back = rect(header.x, header.y + 1., width, header.h - 2.);
        ui.spot(back, &label, 10., Act::ViewFolder(None)).alt = Act::Open(What::Menu(Menu::StartFolder(name.clone())));
        let del = rect(header.right()-28., header.y+1., 28., 28.);
        ui.sign(g::DELETE, del, 14., c.dim);
        ui.spot(del, tr("Delete"), 9., Act::RemoveFolder(name.clone())).tip = Some(format!("{}: {name}", tr("Delete")));
        ui.text(&label, back.inset(12., 0.), 13., 600, c.text);
    } else {
        ui.text(tr("Pinned"), header, 13.0, 600, c.dim);
    }
    let pins = tiles(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(COLS) {
        for (id, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            match id {
                Ok(app) => app_tile(ui, r, app),
                Err(name) => {
                    let q = r.inset(4., 3.);
                    ui.spot(q, name, 16., Act::ViewFolder(Some(name.clone()))).alt = Act::Open(What::Menu(Menu::StartFolder(name.clone())));
                    ui.sign(g::FOLDER, rect(q.cx()-20., q.y+12., 40., 40.), 34., c.accent);
                    ui.center(name, rect(q.x+5., q.bottom()-28., q.w-10., 20.), 12., 400, c.text);
                }
            }
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            let line = a.cut_top(48.0);
            for (i, (name, path)) in row.iter().enumerate() {
                // The pictures begin where those of the apps above do.
                let x = line.x + line.w * (i as f32 / 2.0 + 0.5 / COLS as f32) - 20.0;
                let mut r = rect(x - 8.0, line.y + 2.0, line.x + line.w * (i + 1) as f32 / 2.0 - 6.0 - x + 8.0, line.h - 4.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(26.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(COLS) {
        for (app, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            app_tile(ui, r, &app.id);
        }
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 2.0);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = more(h);
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    // The button is always lit: more room below it than between the lines.
    side.cut_top(4.0);
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(4.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}
