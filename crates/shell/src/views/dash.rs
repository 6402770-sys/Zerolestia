//! The dashboard: the day, the weather, the music and how busy the computer is, at a glance.
use super::bar::{degrees, greeting, load_color, percent, sky_glyph};
use super::{home, widgets};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::config::Island;
use smooth_core::date::minutes;
use smooth_core::i18n::{capital, long_date, tr};
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const GAP: f32 = 12.0;
const MEDIA: f32 = 116.0;
const HEIGHT: f32 = 304.0;

pub fn size() -> (f32, f32) {
    (924.0, PAD * 2.0 + HEIGHT)
}

pub fn draw(ui: &mut Ui) {
    let mut a = ui.p.area().inset(PAD, PAD);
    // On a narrow screen all of them give way.
    let w = a.w - 2.0 * GAP;
    let mut left = a.cut_left((w * 0.28).round());
    a.cut_left(GAP);
    let mut right = a.cut_right((w * 0.36).round());
    a.cut_right(GAP);

    now(ui, left.cut_top(MEDIA));
    left.cut_top(GAP);
    sky(ui, left);

    ui.card(a);
    home::month(ui, &mut a.inset(12.0, 6.0));

    let player = right.cut_top(MEDIA);
    if ui.st.track.is_some() {
        home::media(ui, player);
    } else {
        ui.card(player);
        ui.empty(player, g::HEADPHONES, tr("Nothing is playing"), "");
    }
    right.cut_top(GAP);
    load(ui, right);
}

fn now(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let a = r.inset(16.0, 0.0);
    let time = st.clock(minutes(st.now));
    let mut size = 50.0;
    while size > 24.0 && ui.p.measure(&time, size, 600) > a.w {
        size -= 2.0;
    }
    ui.text(&time, rect(a.x, r.y + 10.0, a.w, 58.0), size, 600, c.text);
    ui.text(&greeting(st), rect(a.x, r.y + 68.0, a.w, 18.0), 13.0, 600, c.text);
    ui.text(&capital(&long_date(st.today())), rect(a.x, r.y + 87.0, a.w, 17.0), 12.0, 400, c.dim);
}

fn sky(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let Some(w) = &st.weather else {
        ui.empty(rect(r.x, r.y, r.w, r.h - 34.0), g::SUN, tr("Weather"), "");
        let wide = ui.p.measure(tr("Settings"), 13.0, 600) + 32.0;
        ui.button(rect(r.cx() - wide / 2.0, r.bottom() - 48.0, wide, 32.0), None, tr("Settings"), Kind::Normal, Act::Open(What::Settings(Page::Feeds)));
        return;
    };
    ui.spot(r, tr("Weather"), 16.0, Act::Open(What::Weather)).glow = None;
    let mut a = r.inset(16.0, 14.0);
    let mut top = a.cut_top(46.0);
    ui.p.text(sky_glyph(w.sky, w.day), top.cut_left(48.0), Ui::style(34.0, 400, c.text, Align::Left));
    ui.text(&degrees(st, w.temp), top, 30.0, 600, c.text);
    a.cut_top(4.0);
    ui.text(widgets::sky_name(w.sky), a.cut_top(18.0), 13.0, 600, c.text);
    let town = st.cfg.weather.town.as_ref().map_or("", |t| t.name.as_str());
    ui.text(town, a.cut_top(17.0), 12.0, 400, c.dim);
    // What is coming, along the lower edge.
    for (r, (h, t, s, _)) in a.cut_bottom(58.0).columns(4, 0.0).into_iter().zip(w.hours.iter().step_by(3)) {
        ui.center(&st.clock(*h as i64 * 60), rect(r.x, r.y, r.w, 14.0), 10.5, 400, c.faint);
        ui.p.text(sky_glyph(*s, (6..21).contains(h)), rect(r.x, r.y + 15.0, r.w, 22.0), Ui::style(15.0, 400, c.text, Align::Center));
        ui.center(&degrees(st, *t), rect(r.x, r.y + 38.0, r.w, 17.0), 12.0, 600, c.text);
    }
}

fn load(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let s = &st.stats;
    let part = |a: u64, b: u64| a as f32 / b.max(1) as f32;
    let disk = s.disks.first();
    let rings = [
        (Island::Cpu, tr("Processor"), s.cpu, String::new()),
        (Island::Memory, tr("Memory"), part(s.mem_used, s.mem_total), bytes(s.mem_used)),
        (Island::Disk, tr("Disk"), disk.map_or(0.0, |d| 1.0 - part(d.free, d.total)), disk.map_or(String::new(), |d| tr("{} free").replace("{}", &bytes(d.free)))),
    ];
    for (q, (i, name, v, more)) in r.inset(8.0, 0.0).columns(3, 0.0).into_iter().zip(rings) {
        let (x, y) = (q.cx(), r.y + 60.0);
        ui.p.ring(x, y, 33.0, 6.5, v, load_color(&c, v), c.track);
        ui.center(&percent(v), rect(x - 30.0, y - 12.0, 60.0, 24.0), 16.0, 600, c.text);
        ui.center(name, rect(q.x, y + 46.0, q.w, 18.0), 12.5, 600, c.text);
        ui.center(&more, rect(q.x, y + 64.0, q.w, 16.0), 11.5, 400, c.dim);
        ui.spot(rect(q.x + 2.0, r.y + 10.0, q.w - 4.0, r.h - 20.0), name, 14.0, Act::Open(What::Widget(i)));
    }
}
