//! Where the islands go: side by side in the middle of the screen, and at both ends of the bar.

use crate::config::Zone;
use crate::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// A row at each end and one in the middle, which gives way to them. Without room for that they are a single row.
pub fn zones<K: Copy>(items: &[Item<K>], zone: impl Fn(K) -> Zone, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let of = |z: Zone| items.iter().copied().filter(|i| zone(i.kind) == z).collect::<Vec<_>>();
    let (left, mid, right) = (of(Zone::Left), of(Zone::Centre), of(Zone::Right));
    let long = |v: &[Item<K>]| v.iter().map(|i| i.w + gap).sum::<f32>();
    let all: Vec<_> = left.iter().chain(&mid).chain(&right).copied().collect();
    let end = (width - margin + gap - long(&right)).floor();
    // Each of them brings the gap behind it; the last one ends at the margin.
    let (least, most) = (margin + long(&left), end - long(&mid));
    if (left.is_empty() && right.is_empty()) || least > most {
        return row(&all, width, gap);
    }
    let centred = ((width - (long(&mid) - gap)) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for (list, mut x) in [(left, margin), (mid, centred.clamp(least, most)), (right, end)] {
        for i in list {
            out.push(Placed { kind: i.kind, x, w: i.w });
            x += i.w + gap;
        }
    }
    out
}

/// Which zone something belongs to that is held at `x`. `long`: how long the rows are without it.
pub fn zone_at(long: [f32; 3], width: f32, margin: f32, x: f32) -> Zone {
    let (from, to) = ((width - long[1]) / 2.0, (width + long[1]) / 2.0);
    if x < (margin + long[0] + from) / 2.0 {
        Zone::Left
    } else if x > (width - margin - long[2] + to) / 2.0 {
        Zone::Right
    } else {
        Zone::Centre
    }
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Those further off, in another zone, only
/// move when they have to. Who no longer fits is left out.
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let next_to = |a: usize| (row[a + 1].x - row[a].x - row[a].w - gap).abs() < 0.5;
    let mut out = vec![new];
    let mut x = new.x;
    for (i, p) in row[..at].iter().enumerate().rev() {
        let close = x - gap - p.w;
        x = if next_to(i) { close } else { close.min(p.x) };
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for (i, p) in row.iter().enumerate().skip(at + 1) {
        x = if next_to(i - 1) { x } else { x.max(p.x) };
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

/// Tight bounding box `(x, y, w, h)` covering `boxes`, clamped to `0..w` and `0..h`.
/// Empty input yields `(0, 0, 1, 1)` so an input window stays tiny and never spans the screen.
pub fn input_bounds(boxes: &[(i32, i32, i32, i32, i32)], w: i32, h: i32) -> (i32, i32, i32, i32) {
    let (mw, mh) = (w.max(0), h.max(0));
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(l, t, r, b, _) in boxes {
        let (l, t, r, b) = (l.clamp(0, mw), t.clamp(0, mh), r.clamp(0, mw), b.clamp(0, mh));
        if r > l && b > t {
            min_x = min_x.min(l);
            min_y = min_y.min(t);
            max_x = max_x.max(r);
            max_y = max_y.max(b);
        }
    }
    if min_x < max_x && min_y < max_y {
        (min_x, min_y, max_x - min_x, max_y - min_y)
    } else {
        (0, 0, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn three_rows_keep_to_their_places_while_there_is_room() {
        let zone = |k: char| match k { 'l' | 'm' => Zone::Left, 'r' | 's' => Zone::Right, _ => Zone::Centre };
        let items = [it('l', 100.0), it('m', 50.0), it('p', 300.0), it('a', 200.0), it('r', 80.0), it('s', 40.0)];
        let at = |v: &[Placed<char>], k: char| v.iter().find(|p| p.kind == k).map(|p| (p.x, p.x + p.w)).unwrap();
        let v = zones(&items, zone, 1920.0, 8.0, 16.0);
        assert_eq!((at(&v, 'l').0, at(&v, 'm').0, at(&v, 's').1, at(&v, 'r').1), (16.0, 124.0, 1904.0, 1856.0));
        assert_eq!(at(&v, 'p').0 + at(&v, 'a').1, 1920.0, "the middle stays in the middle");
        // The middle gives way to a long row, and at last all is one row.
        for (w, one) in [(860.0, false), (842.0, false), (830.0, true)] {
            let v = zones(&items, zone, w, 8.0, 16.0);
            assert!(v.windows(2).all(|p| p[1].x >= p[0].x + p[0].w + 8.0), "{w}: {v:?}");
            assert_eq!(v[0].x != 16.0, one, "{w}: {v:?}");
        }
        assert_eq!(zones(&items[2..4], zone, 1920.0, 8.0, 16.0), row(&items[2..4], 1920.0, 8.0));
    }
    #[test]
    fn a_panel_in_the_middle_leaves_the_ends_alone() {
        let v = [('l', 16.0, 100.0), ('p', 800.0, 300.0), ('a', 1108.0, 100.0), ('r', 1804.0, 100.0)].map(|(kind, x, w)| Placed { kind, x, w });
        let g = grow(&v, 'p', 500.0, 0.5, 1920.0, 8.0, 16.0);
        assert_eq!(g.iter().map(|p| p.x).collect::<Vec<_>>(), [16.0, 700.0, 1208.0, 1804.0]);
        // Unless it reaches them.
        let g = grow(&v, 'p', 1500.0, 0.5, 1920.0, 8.0, 16.0);
        assert_eq!(g.iter().map(|p| p.kind).collect::<String>(), "lpa");
    }
    #[test]
    fn what_is_held_belongs_to_the_nearest_row() {
        let z = |x: f32| zone_at([100.0, 800.0, 0.0], 2000.0, 10.0, x);
        assert_eq!([10.0, 354.0, 356.0, 1000.0, 1694.0, 1696.0, 1990.0].map(z), [Zone::Left, Zone::Left, Zone::Centre, Zone::Centre, Zone::Centre, Zone::Right, Zone::Right]);
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
    #[test]
    fn input_bounds_tightly_wraps_active_regions() {
        assert_eq!(input_bounds(&[], 1920, 1080), (0, 0, 1, 1));
        assert_eq!(input_bounds(&[(500, 500, 500, 520, 0), (-50, -50, -10, -10, 0)], 1920, 1080), (0, 0, 1, 1));
        let bar_and_panel = [(400, 1020, 1520, 1080, 20), (760, 420, 1160, 1020, 24)];
        let b = input_bounds(&bar_and_panel, 1920, 1080);
        assert_eq!(b, (400, 420, 1120, 660));
        assert!(b.2 < 1920 && b.3 < 1080);
        assert_eq!(input_bounds(&[(-40, 1030, 2000, 1120, 18)], 1920, 1080), (0, 1030, 1920, 50));
    }
}
