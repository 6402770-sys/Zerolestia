//! The small panels at the right side of the frame: who writes, how loud it is, and turning the computer off.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::{Align, Shared, TextStyle};
use smooth_core::i18n::{percent, tr};
use smooth_core::{rect, Rect};

const PAD: f32 = 16.0;

/// Where the power buttons are: at the side of the frame, or in a menu if there is none.
pub fn power(st: &State) -> Act {
    Act::Open(if st.cfg.frame.on && st.cfg.frame.small { What::Power } else { What::Menu(Menu::Power) })
}

// ---- A notification ----

const NOTE_W: f32 = 380.0;
const FACE: f32 = 42.0;

pub fn note_size(st: &State, sh: &Shared) -> (f32, f32) {
    let Some(t) = &st.toast else { return (NOTE_W, 80.0) };
    let w = NOTE_W - 2.0 * PAD - FACE - 14.0;
    let body = if t.note.body.is_empty() { 0.0 } else { sh.measure(&t.note.body, 12.5, 400, Some(w)).1.min(54.0) + 4.0 };
    (NOTE_W, (PAD + 18.0 + 20.0 + body + PAD).max(FACE + 2.0 * PAD).ceil())
}
pub fn note(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(Toast { note: n, to, .. }) = &st.toast else { return };
    let all = ui.p.area();
    let act = match to {
        To::Sender => Act::NoteOpen(n.id),
        To::Thread(id) => Act::Agent(id.clone()),
    };
    ui.spot(all.inset(6.0, 6.0), &format!("{}: {}. {}", n.app, n.title, n.body), 20.0, act);
    let mut a = all.inset(PAD, PAD);
    let pic = a.cut_left(FACE);
    let pic = rect(pic.x, pic.y, FACE, FACE);
    match smooth_core::color::Color::parse(&n.body) {
        _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, pic),
        Some(picked) => ui.p.fill(pic, 12.0, picked),
        None if n.app == smooth_core::APP => super::welcome::mark(ui, pic.center(34.0, 34.0)),
        None => {
            ui.p.fill(pic, FACE / 2.0, c.track);
            ui.p.icon(g::BELL, pic, 18.0, c.accent);
        }
    }
    a.cut_left(14.0);
    let mut top = a.cut_top(18.0);
    ui.icon_button(rect(top.right() - 22.0, top.y - 5.0, 26.0, 26.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
    top.cut_right(30.0);
    ui.text(&n.app, top, 11.5, 600, c.accent);
    let title = if n.title.is_empty() { &n.app } else { &n.title };
    ui.text(title, a.cut_top(20.0), 14.0, 600, c.text);
    if !n.body.is_empty() {
        a.cut_top(2.0);
        ui.p.clip(a);
        ui.para(&n.body, a, 12.5, c.dim);
        ui.p.unclip();
    }
}

// ---- How loud, how bright ----

pub const GAUGE: (f32, f32) = (62.0, 236.0);

pub fn gauge(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let light = st.brightness_hint;
    let v = light.unwrap_or(if st.sound.muted { 0.0 } else { st.sound.volume }).clamp(0.0, 1.0);
    let mut a = ui.p.area().inset(13.0, 14.0);
    ui.center(&percent((v * 100.0).round() as i32), a.cut_bottom(18.0), 11.5, 600, c.dim);
    a.cut_bottom(8.0);
    ui.p.fill(a, a.w / 2.0, c.track);
    let tall = a.w + (a.h - a.w) * v;
    ui.p.fill(rect(a.x, a.bottom() - tall, a.w, tall), a.w / 2.0, c.accent);
    // It rides on the end of the bar.
    let glyph = if light.is_some() { g::SUN } else { super::bar::volume_glyph(st) };
    ui.p.icon(glyph, rect(a.x, a.bottom() - tall, a.w, a.w), 17.0, c.on_accent);
}

// ---- Turning it off ----

const KEY: (f32, f32) = (96.0, 74.0);
const BETWEEN: f32 = 10.0;

fn ways() -> [(char, &'static str, Session); 5] {
    [
        (g::LOCK, tr("Lock"), Session::Lock),
        (g::MOON, tr("Sleep"), Session::Sleep),
        (g::SIGN_OUT, tr("Sign out"), Session::SignOut),
        (g::RESTART, tr("Restart"), Session::Restart),
        (g::POWER, tr("Shut down"), Session::ShutDown),
    ]
}
pub fn off_size() -> (f32, f32) {
    let n = ways().len() as f32;
    (KEY.0 + 2.0 * PAD, n * KEY.1 + (n - 1.0) * BETWEEN + 2.0 * PAD)
}
pub fn off(ui: &mut Ui) {
    let c = ui.c;
    let mut a: Rect = ui.p.area().inset(PAD, PAD);
    for (glyph, name, session) in ways() {
        let r = a.cut_top(KEY.1);
        a.cut_top(BETWEEN);
        let last = session == Session::ShutDown;
        ui.p.fill(r, 22.0, if last { c.accent } else { c.card });
        let col = if last { c.on_accent } else { c.text };
        ui.spot(r, name, 22.0, Act::Session(session));
        // Some languages need two lines for it.
        let long = ui.p.measure(name, 11.5, 600) > r.w - 8.0;
        ui.p.icon(glyph, rect(r.x, r.y + if long { 8.0 } else { 14.0 }, r.w, 26.0), 22.0, col);
        let line = rect(r.x + 4.0, r.bottom() - if long { 38.0 } else { 27.0 }, r.w - 8.0, if long { 32.0 } else { 18.0 });
        ui.p.text(name, line, TextStyle { wrap: long, ..Ui::style(11.5, 600, col, Align::Center) });
    }
}
