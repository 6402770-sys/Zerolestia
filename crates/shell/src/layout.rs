//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_compose::{frame, Border, Side};
use smooth_core::config::{Edge, Hide, Island, Shape, Zone};
use smooth_core::layout::{fit_apps, grow, zones, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// How thick the side of the frame is that is the bar.
pub const BAND: f32 = 46.0;

/// Is the bar a part of the frame?
pub fn united(st: &State) -> bool {
    st.cfg.bar.shape == Shape::United
}
/// Do panels open beside the bar? A bar that is one piece cannot make room for them.
pub fn floats(st: &State) -> bool {
    st.cfg.bar.floating_panels || united(st)
}
/// Do panels grow out of the bar, as a part of it?
pub fn flows(st: &State) -> bool {
    united(st) && !st.cfg.bar.floating_panels
}
/// How round a panel is that is a part of the frame, and the arcs that join it to that.
pub fn curve(st: &State) -> f32 {
    if st.cfg.frame.on { f32::from(st.cfg.frame.radius).clamp(6.0, 28.0) } else { 20.0 }
}
/// How thick the frame is where there is no bar.
pub fn rim(st: &State) -> f32 {
    if st.cfg.frame.on { f32::from(st.cfg.frame.width) } else { 0.0 }
}
/// What stays free at both ends of the bar, and beside panels.
pub fn margin(st: &State) -> f32 {
    MARGIN + rim(st)
}
/// From the edge of the screen to the middle of the bar.
fn line(st: &State) -> f32 {
    if united(st) { BAND / 2.0 } else { rim(st) + f32::from(st.cfg.bar.edge_gap) + bar::pill_rest(st) / 2.0 }
}
pub fn bar_depth(st: &State) -> f32 {
    if united(st) { BAND } else { line(st) + bar::pill_rest(st) / 2.0 }
}
/// The frame of a screen of so many pixels, if there is one.
pub fn border(st: &State, size: (f32, f32), scale: f32) -> Option<Border> {
    let f = &st.cfg.frame;
    if !f.on && !united(st) {
        return None;
    }
    let mut thick = [if f.on { (rim(st) * scale).round().max(1.0) } else { frame::NONE }; 4];
    if united(st) {
        thick[side(st)] = (BAND * scale).round();
    }
    Some(Border { size, thick, radius: if f.on { f32::from(f.radius) * scale } else { 0.0 } })
}
/// The side with the bar, where sides are counted from the top, clockwise.
pub fn side(st: &State) -> usize {
    if st.cfg.bar.edge == Edge::Top { 0 } else { 2 }
}
/// What windows keep off at each side. A bar that hides leaves only the frame there.
pub fn depths(st: &State) -> [f32; 4] {
    let mut all = [rim(st); 4];
    if st.cfg.bar.hide == Hide::Never {
        all[side(st)] = reserved_depth(st);
    }
    all
}
/// Is there anything that windows are to keep off?
pub fn reserves(st: &State) -> bool {
    match st.cfg.bar.hide {
        Hide::Never => st.cfg.bar.reserve_space,
        _ => st.cfg.frame.on,
    }
}

/// The full strip that maximised windows leave clear.
pub fn reserved_depth(st: &State) -> f32 {
    if united(st) { BAND } else { bar_depth(st) + f32::from(st.cfg.bar.work_area_gap) }
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let margin = margin(st);
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let (least, room) = (10.0 + bar::SLOT, ctx.w - margin * 2.0 - others);
        ctx.apps = fit_apps(n, bar::SLOT, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    let mut placed = zones(&items, |i| st.cfg.bar.zone(i), ctx.w, GAP, margin);
    if let Some((i, s)) = grown {
        // A panel stays over its island, and one from the side opens away from the pill. From an end of the bar it opens inwards.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match (st.cfg.bar.zone(i), at.cmp(&mid)) {
            (Zone::Left, _) | (Zone::Centre, Ordering::Greater) => 0.0,
            (Zone::Right, _) | (Zone::Centre, Ordering::Less) => 1.0,
            (Zone::Centre, Ordering::Equal) => 0.5,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, GAP, margin);
    }
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - line(st) } else { line(st) };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { bar::pill_rest(st) } else { bar::H };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::pill_height(st),
            _ => bar::H,
        };
        // A taller pill, with a notification, keeps to the edge of its neighbours.
        let rest = if p.kind == Island::Pill && h > rest && grown.is_none_or(|g| g.0 != p.kind) { bar::H } else { rest };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let gap = if st.cfg.bar.magnify { 16.0 } else { 10.0 };
    let inset = bar_depth(st).max(line(st) - bar::pill_rest(st) / 2.0 + bar::pill_height(st)) + gap;
    let margin = margin(st);
    let w = size.0.min((ctx.w - 2.0 * margin).max(1.0));
    let h = size.1.min((ctx.h - inset - margin).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(margin, (ctx.w - w - margin).max(margin));
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    rect(x, y, w, h)
}

/// A panel that is a part of the frame at that side, as close to `from` as the corners of the frame allow.
pub fn flow(st: &State, ctx: Ctx, at: Side, from: Rect, s: (f32, f32)) -> Rect {
    let mut thick = [rim(st); 4];
    if united(st) {
        thick[side(st)] = BAND;
    }
    let [top, right, bottom, left] = thick;
    // Between it and the corner of the frame there has to be room for the arc.
    let clear = curve(st) + if st.cfg.frame.on { f32::from(st.cfg.frame.radius) } else { 0.0 };
    let (x0, y0, x1, y1) = (left, top, ctx.w - right, ctx.h - bottom);
    let along = |mid: f32, size: f32, a: f32, z: f32| {
        let size = size.min((z - a - 2.0 * clear).max(1.0));
        ((mid - size / 2.0).round().clamp(a + clear, (z - clear - size).max(a + clear)), size)
    };
    // Something of the screen stays to be seen, and to be clicked to close it.
    let deep = |size: f32, all: f32| size.min((all - 24.0).max(1.0));
    match at {
        Side::Top | Side::Bottom => {
            let ((x, w), h) = (along(from.cx(), s.0, x0, x1), deep(s.1, y1 - y0));
            rect(x, if at == Side::Top { y0 } else { y1 - h }, w, h)
        }
        Side::Left | Side::Right => {
            let ((y, h), w) = (along(from.cy(), s.1, y0, y1), deep(s.0, x1 - x0));
            rect(if at == Side::Left { x0 } else { x1 - w }, y, w, h)
        }
    }
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let margin = margin(st);
    let x = (from.cx() - s.0 / 2.0).clamp(margin, (ctx.w - s.0 - margin).max(margin));
    let depth = bar_depth(st);
    let bottom = ctx.h - depth;
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(depth - 3.0) + gap };
    rect(x, y.clamp(margin, (ctx.h - s.1 - margin).max(margin)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let depth = reserved_depth(st);
    if if bottom { y > ctx.h - depth } else { y < depth } {
        return above(st, ctx, rect(x, if bottom { ctx.h - depth } else { depth }, 0.0, 0.0), s, 4.0);
    }
    let margin = margin(st);
    let top = if y + s.1 > ctx.h - margin { y - s.1 } else { y };
    rect(x.clamp(margin, (ctx.w - s.0 - margin).max(margin)), top.clamp(margin, (ctx.h - s.1 - margin).max(margin)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

/// The quick search: its line stays where it is while the list under it grows.
pub fn upper(ctx: Ctx, s: (f32, f32)) -> Rect {
    let y = (ctx.h * 0.2).min(ctx.h - s.1 - MARGIN).max(MARGIN);
    rect(((ctx.w - s.0) / 2.0).round(), y.round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        // As the bar was before it could be anything else.
        (st.cfg.bar.shape, st.cfg.frame.on) = (Shape::Pills, false);
        (Ctx { apps: 0, monitor: 0, w, h }, st)
    }
    const FORMS: [(Shape, bool); 6] = [(Shape::United, true), (Shape::United, false), (Shape::Pills, true), (Shape::Pills, false), (Shape::Islands, true), (Shape::Islands, false)];
    #[test]
    fn every_form_of_the_bar_keeps_to_what_windows_leave_free() {
        let sh = shared();
        for (shape, on) in FORMS {
            for edge in [Edge::Bottom, Edge::Top] {
                for (w, h) in [(2560.0, 1440.0), (1366.0, 768.0)] {
                    let (mut ctx, mut st) = screen(w, h);
                    (st.cfg.bar.shape, st.cfg.frame.on, st.cfg.bar.edge) = (shape, on, edge);
                    let deep = reserved_depth(&st);
                    let row = islands(&st, &sh, &mut ctx, None);
                    let mids: Vec<f32> = row.iter().map(|r| r.1.cy()).collect();
                    assert!(mids.iter().all(|m| *m == mids[0]), "{shape:?}: not in one line, {mids:?}");
                    for (i, r) in row {
                        let (near, far) = if edge == Edge::Bottom { (h - r.bottom(), h - r.y) } else { (r.y, r.bottom()) };
                        assert!(near >= if shape == Shape::United { 0.0 } else { rim(&st) } && far <= deep, "{shape:?} {on} {edge:?} {i:?}: {near}..{far} of {deep}");
                        assert!(r.x >= margin(&st) && r.right() <= w - margin(&st), "{shape:?} {on} {i:?} {r:?}");
                    }
                    let d = depths(&st);
                    assert_eq!(d[side(&st)], deep);
                    assert!((0..4).filter(|s| *s != side(&st)).all(|s| d[s] == rim(&st)));
                }
            }
        }
    }
    #[test]
    fn a_notification_rises_over_the_bar_and_panels_keep_off_it() {
        let sh = shared();
        for (shape, on) in FORMS {
            let (mut ctx, mut st) = screen(1920.0, 1080.0);
            (st.cfg.bar.shape, st.cfg.frame.on) = (shape, on);
            let rest = islands(&st, &sh, &mut ctx, None).iter().find(|i| i.0 == Island::Pill).unwrap().1;
            let note = smooth_platform::notify::Note { id: 1, app: "Mail".into(), aumid: String::new(), title: "Ada".into(), body: "Hello".into(), at: 0, face: None, link: None };
            st.toast = Some(crate::state::Toast { note, until: std::time::Instant::now() + std::time::Duration::from_secs(60), to: crate::state::To::Sender });
            let r = islands(&st, &sh, &mut ctx, None).iter().find(|i| i.0 == Island::Pill).unwrap().1;
            assert!(r.h > rest.h && r.h > bar::H && r.y < rest.y && r.bottom() <= ctx.h, "{shape:?} {on}: {rest:?} {r:?}");
            let panel = popover(&st, ctx, r, (400.0, 500.0));
            assert!(panel.bottom() + 10.0 <= r.y, "{shape:?} {on}: {panel:?} on {r:?}");
        }
    }
    #[test]
    fn panels_grow_out_of_the_inner_edge() {
        for (shape, on) in FORMS {
            for edge in [Edge::Bottom, Edge::Top] {
                let (ctx, mut st) = screen(1366.0, 768.0);
                (st.cfg.bar.shape, st.cfg.frame.on, st.cfg.bar.edge) = (shape, on, edge);
                let band = |s: usize| if shape == Shape::United && s == side(&st) { BAND } else { rim(&st) };
                for from in [rect(0.0, 0.0, 10.0, 10.0), rect(600.0, 300.0, 40.0, 40.0), rect(1356.0, 758.0, 10.0, 10.0)] {
                    for s in [(400.0, 300.0), (3000.0, 3000.0)] {
                        let at = |p: Side| flow(&st, ctx, p, from, s);
                        assert_eq!((at(Side::Top).y, at(Side::Left).x), (band(0), rim(&st)));
                        assert_eq!((768.0 - at(Side::Bottom).bottom(), 1366.0 - at(Side::Right).right()), (band(2), rim(&st)));
                        for p in [Side::Top, Side::Bottom] {
                            assert!(at(p).x >= rim(&st) + curve(&st) && at(p).right() <= 1366.0 - rim(&st) - curve(&st) && at(p).h <= 768.0 - band(0) - band(2));
                        }
                        for p in [Side::Left, Side::Right] {
                            assert!(at(p).y >= band(0) + curve(&st) && at(p).bottom() <= 768.0 - band(2) - curve(&st), "{shape:?} {on} {:?}", at(p));
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn islands_stay_at_the_ends_of_the_bar() {
        let sh = shared();
        for (shape, on) in FORMS {
            let (mut ctx, mut st) = screen(2560.0, 1440.0);
            (st.cfg.bar.shape, st.cfg.frame.on) = (shape, on);
            st.cfg.bar.put(Island::Cpu, Zone::Right, None);
            st.cfg.bar.put(Island::Disk, Zone::Left, None);
            let m = margin(&st);
            let at = |v: &[(Island, Rect)], i: Island| v.iter().find(|x| x.0 == i).map(|x| x.1);
            let v = islands(&st, &sh, &mut ctx, None);
            let (disk, cpu) = (at(&v, Island::Disk).unwrap(), at(&v, Island::Cpu).unwrap());
            assert_eq!((disk.x, cpu.right()), (m, 2560.0 - m), "{shape:?} {on}");
            let mid = (at(&v, Island::Memory).unwrap().x + at(&v, Island::Apps).unwrap().right()) / 2.0;
            assert!((mid - 1280.0).abs() <= 1.0, "{shape:?} {on}: {mid}");
            // A panel in the middle does not move them, and one that grows at an end opens inwards.
            let v = islands(&st, &sh, &mut ctx, Some((Island::Pill, (640.0, 700.0))));
            assert_eq!((at(&v, Island::Disk), at(&v, Island::Cpu)), (Some(disk), Some(cpu)));
            st.cfg.bar.put(Island::Status, Zone::Right, Some(Island::Cpu));
            let v = islands(&st, &sh, &mut ctx, Some((Island::Status, (384.0, 500.0))));
            assert_eq!(at(&v, Island::Cpu), Some(cpu));
            assert_eq!(at(&v, Island::Status).unwrap().right() + GAP, cpu.x);
        }
    }
    #[test]
    fn a_bar_that_hides_leaves_only_the_frame() {
        let (_, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.hide = Hide::Always;
        assert!(!reserves(&st) && depths(&st) == [0.0; 4]);
        st.cfg.frame.on = true;
        assert!(reserves(&st) && depths(&st) == [8.0; 4]);
        (st.cfg.bar.hide, st.cfg.bar.reserve_space) = (Hide::Never, false);
        assert!(!reserves(&st));
    }
    #[test]
    fn the_frame_is_thick_where_the_bar_is_part_of_it() {
        let (_, mut st) = screen(1920.0, 1080.0);
        let thick = |st: &State| border(st, (2880.0, 1620.0), 1.5).map(|b| b.thick);
        assert_eq!(thick(&st), None);
        st.cfg.frame.on = true;
        assert_eq!(thick(&st), Some([12.0; 4]));
        st.cfg.bar.shape = Shape::United;
        assert_eq!(thick(&st), Some([12.0, 12.0, 69.0, 12.0]));
        (st.cfg.frame.on, st.cfg.bar.edge) = (false, Edge::Top);
        assert_eq!(thick(&st), Some([69.0, frame::NONE, frame::NONE, frame::NONE]));
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for (edge, (shape, on)) in [Edge::Bottom, Edge::Top].into_iter().flat_map(|e| FORMS.map(|f| (e, f))) {
                (st.cfg.bar.edge, st.cfg.bar.shape, st.cfg.frame.on) = (edge, shape, on);
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn the_button_for_the_desktop_goes_to_the_corner() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1536.4, 864.0);
        let before = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.order.push(Island::ShowDesktop);
        let mut after = islands(&st, &sh, &mut ctx, None);
        let (i, r) = after.pop().unwrap();
        assert_eq!((i, r.w, r.h), (Island::ShowDesktop, bar::H, bar::H));
        assert!((ctx.w - MARGIN - 1.0..=ctx.w - MARGIN).contains(&r.right()));
        assert_eq!(after, before, "the others do not make room for it");
        // It gives way to a panel that needs its place.
        for (w, stays) in [(300.0, true), (1500.0, false)] {
            let v = islands(&st, &sh, &mut ctx, Some((Island::Pill, (w, 500.0))));
            assert_eq!(v.iter().any(|(i, _)| *i == Island::ShowDesktop), stays);
        }
        // Anywhere else, and without room to stand apart, it is one of the row.
        st.cfg.bar.order.rotate_right(1);
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!((v[0].0, v[0].1.right() + GAP), (Island::ShowDesktop, v[1].1.x));
        st.cfg.bar.order.rotate_left(1);
        let w = before.last().unwrap().1.right() - before[0].1.x + 2.0 * MARGIN + GAP + bar::H;
        let v = islands(&st, &sh, &mut screen(w, 864.0).0, None);
        assert_eq!(v[v.len() - 2].1.right() + GAP, v[v.len() - 1].1.x);
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn the_quick_search_keeps_its_line_in_place() {
        let ctx = screen(1920.0, 1080.0).0;
        let (line, list) = (upper(ctx, (680.0, 60.0)), upper(ctx, (680.0, 520.0)));
        assert_eq!((line.x, line.y), (list.x, list.y));
        let r = upper(screen(1024.0, 560.0).0, (680.0, 520.0));
        assert!(r.y >= MARGIN && r.bottom() <= 560.0);
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
