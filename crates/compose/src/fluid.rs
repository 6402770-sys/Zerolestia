//! The frame around the screen, and what flows out of it.
//!
//! A panel does not lie on the edge but grows from it: where the two meet there is a round fillet, the same arc that
//! Caelestia's circular smooth minimum gives. There it is worked out for every pixel of every frame. Here it is a
//! path, and the way from one outline to the next is handed to the compositor as key frames, like every other
//! movement: this process paints nothing and is not even awake while something moves.
//!
//! A path costs the compositor work whenever anything on the screen changes, moving or not: one around the whole
//! screen took it from 1 to 3.4 % of a computer with 16 threads. So a path is only there while its panel moves, and
//! only as large as that panel. What rests is a small picture, stretched in its middle.
use crate::gfx::{Gfx, Layer};
use smooth_motion::{Animated, Spring};
use smooth_shapes::color::Color;
use smooth_shapes::{rect, Rect};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Graphics::{IGeometrySource2D, IGeometrySource2D_Impl};
use windows::Win32::Foundation::E_NOTIMPL;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::System::WinRT::Graphics::Direct2D::{IGeometrySource2DInterop, IGeometrySource2DInterop_Impl};
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

/// The frame at rest, in physical pixels: the screen, how thick it is at each side, and the rounding of the hole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Border {
    pub size: (f32, f32),
    /// Top, right, bottom, left.
    pub thick: [f32; 4],
    pub radius: f32,
}

/// What grows out of one side. `from` and `to` lie along that side, in the coordinates of the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bulge {
    pub side: Side,
    pub from: f32,
    pub to: f32,
    /// How far it reaches into the screen, from the inner edge of the frame.
    pub depth: f32,
    pub radius: f32,
    /// Of the arc that joins it to the frame.
    pub fillet: f32,
    /// Pixels a second. What moves fast is drawn out: its middle runs ahead, its waist gets narrower.
    pub speed: f32,
}

/// What it is made of. The fill has to be solid: frame and panel lie on each other where they meet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    pub fill: Color,
    pub rim: Color,
    /// The strength of the shadow, and how far it reaches.
    pub shadow: f32,
    pub reach: f32,
}
impl Skin {
    /// From below to above: how wide a line along the edge, and its colour. The fill hides the inner half of each.
    fn lines(&self) -> [(f32, Color); 4] {
        let dark = |a: f32| Color::BLACK.alpha(a * self.shadow);
        [(self.reach * 2.0, dark(0.05)), (self.reach * 1.1, dark(0.08)), (self.reach * 0.5, dark(0.14)), (2.0, self.rim)]
    }
}

type P = (f32, f32);
/// A closed line of Bézier curves. Two outlines made the same way have the same number of curves, which is what
/// lets the compositor go from one to the other.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    pub start: P,
    pub curves: Vec<[P; 3]>,
}

/// How far the handles of a curve reach that stands for a quarter of a circle.
const ROUND: f32 = 0.552_284_8;
/// The outer edge lies outside the picture, or its rim and shadow would show there.
const OUTSIDE: f32 = 64.0;

/// Draws in the coordinates of one side: `s` along it, clockwise, and `t` into the screen.
struct Pen {
    origin: P,
    along: P,
    into: P,
    at: P,
    out: Vec<[P; 3]>,
}
impl Pen {
    /// At the beginning of a side of the hole. Also how long that side is.
    fn on(b: &Border, side: Side) -> (Pen, f32) {
        let [top, right, bottom, left] = b.thick;
        let (x0, y0, x1, y1) = (left, top, b.size.0 - right, b.size.1 - bottom);
        let (origin, along, into, len) = match side {
            Side::Top => ((x0, y0), (1.0, 0.0), (0.0, 1.0), x1 - x0),
            Side::Right => ((x1, y0), (0.0, 1.0), (-1.0, 0.0), y1 - y0),
            Side::Bottom => ((x1, y1), (-1.0, 0.0), (0.0, -1.0), x1 - x0),
            Side::Left => ((x0, y1), (0.0, -1.0), (1.0, 0.0), y1 - y0),
        };
        (Pen { origin, along, into, at: (0.0, 0.0), out: vec![] }, len)
    }
    fn put(&self, (s, t): P) -> P {
        (self.origin.0 + self.along.0 * s + self.into.0 * t, self.origin.1 + self.along.1 * s + self.into.1 * t)
    }
    /// Where along the side something begins and ends, in its own direction.
    fn span(&self, g: &Bulge) -> (f32, f32) {
        let s = |v: f32| if self.along.0 != 0.0 { (v - self.origin.0) * self.along.0 } else { (v - self.origin.1) * self.along.1 };
        (s(g.from).min(s(g.to)), s(g.from).max(s(g.to)))
    }
    fn curve(&mut self, a: P, b: P, to: P) {
        let c = [self.put(a), self.put(b), self.put(to)];
        self.out.push(c);
        self.at = to;
    }
    fn line(&mut self, to: P) {
        let (a, b) = (self.at, to);
        self.curve((a.0 + (b.0 - a.0) / 3.0, a.1 + (b.1 - a.1) / 3.0), (a.0 + (b.0 - a.0) * 2.0 / 3.0, a.1 + (b.1 - a.1) * 2.0 / 3.0), to);
    }
    /// A quarter of a circle by way of `corner`.
    fn turn(&mut self, corner: P, to: P) {
        let near = |p: P| (p.0 + (corner.0 - p.0) * ROUND, p.1 + (corner.1 - p.1) * ROUND);
        let (a, b) = (near(self.at), near(to));
        self.curve(a, b, to);
    }
    /// A straight line whose middle is moved aside by `by`. It leaves and arrives in the direction of the line.
    fn bend(&mut self, to: P, by: P) {
        let a = self.at;
        let mid = ((a.0 + to.0) / 2.0 + by.0, (a.1 + to.1) / 2.0 + by.1);
        let q = ((to.0 - a.0) / 4.0, (to.1 - a.1) / 4.0);
        self.curve((a.0 + q.0, a.1 + q.1), (mid.0 - q.0, mid.1 - q.1), mid);
        self.curve((mid.0 + q.0, mid.1 + q.1), (to.0 - q.0, to.1 - q.1), to);
    }
}

/// The hole in the frame.
pub fn hole(b: &Border) -> Outline {
    let r = b.radius;
    let mut out = vec![];
    let start = Pen::on(b, Side::Top).0.put((r, 0.0));
    for side in [Side::Top, Side::Right, Side::Bottom, Side::Left] {
        let (mut pen, len) = Pen::on(b, side);
        pen.at = (r, 0.0);
        pen.line((len - r, 0.0));
        pen.turn((len, 0.0), (len, r));
        out.append(&mut pen.out);
    }
    Outline { start, curves: out }
}

/// A panel with the arcs that join it to the frame. Behind the edge it goes on for a while, so that its line is
/// only seen where it is one.
pub fn panel(b: &Border, g: &Bulge) -> Outline {
    let (mut pen, _) = Pen::on(b, g.side);
    let (a, z) = pen.span(g);
    let depth = g.depth.max(0.0);
    // While there is no room for both arcs they share what there is.
    let share = (depth / (g.radius + g.fillet).max(0.001)).min(1.0);
    let (round, fillet) = ((g.radius * share).min((z - a) / 2.0), g.fillet * share);
    // The first bit of a movement is not to look like a drop, so it is drawn out in proportion.
    let ahead = (g.speed * AHEAD).clamp(-BELLY * (z - a), BELLY * (z - a)) * share;
    let waist = (g.speed.abs() * 0.004).min(0.02 * (z - a)) * share;
    pen.at = (a - fillet, 0.0);
    let start = pen.put(pen.at);
    pen.turn((a, 0.0), (a, fillet));
    pen.bend((a, depth - round), (waist, 0.0));
    pen.turn((a, depth), (a + round, depth));
    pen.bend((z - round, depth), (0.0, ahead.max(-depth / 2.0)));
    pen.turn((z, depth), (z, depth - round));
    pen.bend((z, fillet), (-waist, 0.0));
    pen.turn((z, 0.0), (z + fillet, 0.0));
    pen.line((z + fillet, -OUTSIDE));
    pen.line((a - fillet, -OUTSIDE));
    pen.line((a - fillet, 0.0));
    Outline { start, curves: pen.out }
}
/// How far the middle runs ahead: seconds, and at most this share of the width.
const AHEAD: f32 = 0.012;
const BELLY: f32 = 0.05;

/// The part of the screen that a panel can touch, with `reach` around it, but nothing of the frame.
pub fn room(b: &Border, g: &Bulge, reach: f32) -> Rect {
    let (pen, _) = Pen::on(b, g.side);
    let (a, z) = pen.span(g);
    let (p, q) = (pen.put(((a - g.fillet - reach).floor(), 0.0)), pen.put(((z + g.fillet + reach).ceil(), (g.depth + reach).ceil())));
    rect(p.0.min(q.0), p.1.min(q.1), (p.0 - q.0).abs(), (p.1 - q.1).abs())
}

#[implement(IGeometrySource2D, IGeometrySource2DInterop)]
struct Source(ID2D1Geometry);
impl IGeometrySource2D_Impl for Source_Impl {}
impl IGeometrySource2DInterop_Impl for Source_Impl {
    fn GetGeometry(&self) -> Result<ID2D1Geometry> {
        Ok(self.0.clone())
    }
    fn TryGetGeometryUsingFactory(&self, _: Ref<ID2D1Factory>) -> Result<ID2D1Geometry> {
        Err(E_NOTIMPL.into())
    }
}

/// An outline as Direct2D knows it, seen from `at`. With `around`, everything between it and the edge of that size.
fn geometry(gfx: &Gfx, o: &Outline, at: P, around: Option<P>) -> Result<ID2D1Geometry> {
    let v = |(x, y): P| Vector2 { X: x - at.0, Y: y - at.1 };
    let curves: Vec<D2D1_BEZIER_SEGMENT> = o.curves.iter().map(|c| D2D1_BEZIER_SEGMENT { point1: v(c[0]), point2: v(c[1]), point3: v(c[2]) }).collect();
    unsafe {
        let g = gfx.factory.CreatePathGeometry()?;
        let sink = g.Open()?;
        sink.SetFillMode(D2D1_FILL_MODE_ALTERNATE);
        if let Some((w, h)) = around {
            let (w, h) = (w + OUTSIDE, h + OUTSIDE);
            sink.BeginFigure(v((-OUTSIDE, -OUTSIDE)), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLines(&[v((w, -OUTSIDE)), v((w, h)), v((-OUTSIDE, h))]);
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }
        sink.BeginFigure(v(o.start), D2D1_FIGURE_BEGIN_FILLED);
        sink.AddBeziers(&curves);
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close()?;
        g.cast()
    }
}
fn path(gfx: &Gfx, b: &Border, g: &Bulge, at: P) -> Result<CompositionPath> {
    let source: IGeometrySource2D = Source(geometry(gfx, &panel(b, g), at, None)?).into();
    CompositionPath::Create(&source)
}

/// How long to wait for the next picture of a movement, `t` seconds from `now`, so that the straight way
/// between the two is never further than `eps` pixels from the real one.
fn next(a: &Animated, now: Instant, t: f32, eps: f32) -> f32 {
    let at = |t: f32| a.value(now + Duration::from_secs_f32(t));
    let mut step = 0.05;
    while step > 0.004 {
        let (x, y) = (at(t), at(t + step));
        // Looking at several places: where the pull changes its sign, the middle alone may be right by chance.
        if [0.25, 0.5, 0.75].iter().all(|k| (at(t + step * k) - (x + (y - x) * k)).abs() <= eps) {
            break;
        }
        step *= 0.75;
    }
    step
}

/// The times, in seconds from `now`, at which a movement needs a key frame. The last one is its end.
pub fn beats(a: &Animated, now: Instant, eps: f32) -> Vec<f32> {
    let end = a.left(now, 0.05).as_secs_f32();
    let mut t = 0.0;
    let mut all = vec![0.0];
    while t < end {
        t = (t + next(a, now, t, eps)).min(end);
        all.push(t);
    }
    all
}

/// Insets of a picture whose middle is stretched: left, top, right, bottom.
type Insets = [f32; 4];
fn nine(gfx: &Rc<Gfx>, skin: &Skin, size: P, insets: Insets, hollow: bool, g: &ID2D1Geometry) -> Result<(CompositionNineGridBrush, Layer)> {
    let layer = gfx.layer()?;
    layer.paint(size.0, size.1, 1.0, |p| p.shape(g, &skin.lines(), skin.fill))?;
    layer.stretch()?;
    let b = gfx.compositor.CreateNineGridBrush()?;
    b.SetInsetsWithValues(insets[0], insets[1], insets[2], insets[3])?;
    b.SetIsCenterHollow(hollow)?;
    b.SetSource(layer.brush())?;
    Ok((b, layer))
}

struct Panel {
    bulge: Bulge,
    depth: Animated,
    /// While it rests.
    still: SpriteVisual,
    /// While it moves.
    moving: ShapeVisual,
    geometry: CompositionPathGeometry,
    until: Option<Instant>,
    _picture: Layer,
}

/// The frame of one screen and its panels, without what is in them.
pub struct Fluid {
    gfx: Rc<Gfx>,
    border: Border,
    reach: f32,
    pub root: ContainerVisual,
    panels: RefCell<Vec<Panel>>,
    _picture: Layer,
}

impl Fluid {
    /// `bulges` say where panels can be and how deep they are when open. All of them start closed.
    pub fn new(gfx: &Rc<Gfx>, border: Border, skin: &Skin, bulges: &[Bulge]) -> Result<Fluid> {
        let c = &gfx.compositor;
        let root = c.CreateContainerVisual()?;
        // A frame that is just large enough to have all four corners.
        let deep = border.radius.max(skin.reach).ceil() + 1.0;
        let [top, right, bottom, left] = border.thick.map(|t| t.ceil() + deep);
        let small = Border { size: (left + right + 2.0, top + bottom + 2.0), ..border };
        let (brush, picture) = nine(gfx, skin, small.size, [left, top, right, bottom], true, &geometry(gfx, &hole(&small), (0.0, 0.0), Some(small.size))?)?;
        let frame = c.CreateSpriteVisual()?;
        frame.SetSize(Vector2 { X: border.size.0, Y: border.size.1 })?;
        frame.SetBrush(&brush)?;
        root.Children()?.InsertAtTop(&frame)?;
        let panels = bulges.iter().map(|g| Panel::new(gfx, &border, skin, g, &root)).collect::<Result<_>>()?;
        Ok(Fluid { gfx: gfx.clone(), border, reach: skin.reach, root, panels: RefCell::new(panels), _picture: picture })
    }
    pub fn depth(&self, i: usize, now: Instant) -> f32 {
        self.panels.borrow()[i].depth.value(now)
    }
    /// Let one of them head for a depth, from wherever it is and however fast it moves. `None` jumps.
    /// Call `tick` when the time it returns has come. The number is that of the key frames it took.
    pub fn go(&self, i: usize, depth: f32, spring: Option<Spring>) -> Result<(Option<Instant>, usize)> {
        let now = Instant::now();
        let p = &mut self.panels.borrow_mut()[i];
        let from = p.depth.value(now);
        p.depth.go(now, depth, spring);
        let times = beats(&p.depth, now, 0.4);
        let end = *times.last().unwrap();
        if end <= 0.0 {
            p.rest(&self.border, self.reach)?;
            return Ok((None, 0));
        }
        let c = &self.gfx.compositor;
        // Room for how far it swings and how far its middle runs ahead.
        let most = times.iter().map(|t| p.depth.value(now + Duration::from_secs_f32(*t))).fold(from, f32::max);
        let room = room(&self.border, &Bulge { depth: most + BELLY * (p.bulge.to - p.bulge.from), ..p.bulge }, self.reach);
        p.moving.SetOffset(Vector3 { X: room.x, Y: room.y, Z: 0.0 })?;
        p.moving.SetSize(Vector2 { X: room.w, Y: room.h })?;
        let a = c.CreatePathKeyFrameAnimation()?;
        let even = c.CreateLinearEasingFunction()?;
        for t in &times {
            // The very end is exact, whatever is left of the spring.
            let (depth, speed) = if *t >= end { (p.depth.target(), 0.0) } else { p.depth.at(now + Duration::from_secs_f32(*t)) };
            a.InsertKeyFrameWithEasingFunction((t / end).min(1.0), &path(&self.gfx, &self.border, &Bulge { depth, speed, ..p.bulge }, (room.x, room.y))?, &even)?;
        }
        a.SetDuration(crate::glass::span(Duration::from_secs_f32(end)))?;
        p.geometry.StartAnimation(h!("Path"), &a)?;
        p.moving.SetIsVisible(true)?;
        p.still.SetIsVisible(false)?;
        // The compositor starts with its next frame, not with this line.
        p.until = Some(now + Duration::from_secs_f32(end) + Duration::from_millis(60));
        Ok((p.until, times.len()))
    }
    /// Put away the paths of what has arrived. When to call it again, if anything still moves.
    pub fn tick(&self, now: Instant) -> Result<Option<Instant>> {
        let mut again = None;
        for p in self.panels.borrow_mut().iter_mut() {
            match p.until {
                Some(t) if t <= now => p.rest(&self.border, self.reach)?,
                Some(t) => again = Some(again.map_or(t, |a: Instant| a.min(t))),
                None => {}
            }
        }
        Ok(again)
    }
}

impl Panel {
    fn new(gfx: &Rc<Gfx>, border: &Border, skin: &Skin, g: &Bulge, root: &ContainerVisual) -> Result<Panel> {
        let c = &gfx.compositor;
        // The same panel, only as large as its corners need it.
        let small = Bulge { to: g.from + (g.radius.ceil() * 2.0 + 2.0), depth: g.fillet.ceil() + g.radius.ceil() + 2.0, speed: 0.0, ..*g };
        let at = room(border, &small, skin.reach);
        let (joint, side, far) = (g.fillet.ceil(), (skin.reach + g.fillet).ceil() + g.radius.ceil(), g.radius.ceil() + skin.reach.ceil());
        let insets = match g.side {
            Side::Top => [side, joint, side, far],
            Side::Right => [far, side, joint, side],
            Side::Bottom => [side, far, side, joint],
            Side::Left => [joint, side, far, side],
        };
        let (brush, picture) = nine(gfx, skin, (at.w, at.h), insets, false, &geometry(gfx, &panel(border, &small), (at.x, at.y), None)?)?;
        let still = c.CreateSpriteVisual()?;
        still.SetBrush(&brush)?;
        still.SetIsVisible(false)?;
        let geometry = c.CreatePathGeometryWithPath(&path(gfx, border, &Bulge { depth: 0.0, ..*g }, (0.0, 0.0))?)?;
        let moving = c.CreateShapeVisual()?;
        moving.SetIsVisible(false)?;
        let solid = |v: Color| c.CreateColorBrushWithColor(crate::glass::ui_color(v));
        for (width, color) in skin.lines() {
            let s = c.CreateSpriteShapeWithGeometry(&geometry)?;
            s.SetStrokeThickness(width)?;
            s.SetStrokeBrush(&solid(color)?)?;
            moving.Shapes()?.Append(&s)?;
        }
        let fill = c.CreateSpriteShapeWithGeometry(&geometry)?;
        fill.SetFillBrush(&solid(skin.fill)?)?;
        moving.Shapes()?.Append(&fill)?;
        root.Children()?.InsertAtTop(&still)?;
        root.Children()?.InsertAtTop(&moving)?;
        Ok(Panel { bulge: Bulge { speed: 0.0, ..*g }, depth: Animated::new(0.0), still, moving, geometry, until: None, _picture: picture })
    }
    fn rest(&mut self, border: &Border, reach: f32) -> Result<()> {
        self.until = None;
        let depth = self.depth.target();
        if depth > 0.0 {
            let r = room(border, &Bulge { depth, ..self.bulge }, reach);
            self.still.SetOffset(Vector3 { X: r.x, Y: r.y, Z: 0.0 })?;
            self.still.SetSize(Vector2 { X: r.w, Y: r.h })?;
        }
        self.still.SetIsVisible(depth > 0.0)?;
        self.moving.SetIsVisible(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: Border = Border { size: (2560.0, 1440.0), thick: [10.0, 10.0, 52.0, 10.0], radius: 24.0 };
    const SIDES: [Side; 4] = [Side::Top, Side::Right, Side::Bottom, Side::Left];
    fn bulge(side: Side, depth: f32) -> Bulge {
        Bulge { side, from: 600.0, to: 1200.0, depth, radius: 24.0, fillet: 20.0, speed: 0.0 }
    }
    /// Points along the whole line.
    fn walk(o: &Outline) -> Vec<P> {
        let mut at = o.start;
        let mut all = vec![];
        for c in &o.curves {
            for i in 1..=16 {
                let t = i as f32 / 16.0;
                let u = 1.0 - t;
                let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                all.push((f(at.0, c[0].0, c[1].0, c[2].0), f(at.1, c[0].1, c[1].1, c[2].1)));
            }
            at = c[2];
        }
        all
    }
    /// How far a point is from the inner edge of one side of the frame, into the screen.
    fn into(side: Side, p: &P) -> f32 {
        match side {
            Side::Top => p.1 - 10.0,
            Side::Right => 2550.0 - p.0,
            Side::Bottom => 1388.0 - p.1,
            Side::Left => p.0 - 10.0,
        }
    }

    #[test]
    fn both_close_where_they_began() {
        for o in SIDES.map(|s| panel(&B, &bulge(s, 300.0))).into_iter().chain([hole(&B)]) {
            let last = o.curves.last().unwrap()[2];
            assert!((last.0 - o.start.0).abs() < 0.01 && (last.1 - o.start.1).abs() < 0.01, "{last:?} {:?}", o.start);
        }
    }
    #[test]
    fn the_hole_keeps_to_the_inner_edge() {
        let all = walk(&hole(&B));
        assert!(all.iter().all(|(x, y)| (9.9..=2550.1).contains(x) && (9.9..=1388.1).contains(y)));
        // The corner of 24 pixels is an arc around (34, 34).
        let corner: Vec<_> = all.iter().filter(|p| p.0 < 33.0 && p.1 < 33.0).collect();
        assert!(corner.len() > 8 && corner.iter().all(|p| ((p.0 - 34.0).hypot(p.1 - 34.0) - 24.0).abs() < 0.05), "{corner:?}");
    }
    #[test]
    fn every_depth_has_the_same_curves() {
        let n = panel(&B, &bulge(Side::Top, 0.0)).curves.len();
        for d in [0.0, 1.0, 43.0, 44.0, 45.0, 700.0] {
            assert_eq!(panel(&B, &bulge(Side::Top, d)).curves.len(), n, "{d}");
        }
    }
    #[test]
    fn closed_there_is_nothing_of_it_on_the_screen() {
        for s in SIDES {
            assert!(walk(&panel(&B, &bulge(s, 0.0))).iter().all(|p| into(s, p) < 0.01), "{s:?}");
        }
    }
    #[test]
    fn it_grows_out_of_its_side_and_stays_in_its_room() {
        for s in SIDES {
            for speed in [0.0, 5000.0, -5000.0] {
                let g = Bulge { speed, ..bulge(s, 300.0) };
                let all = walk(&panel(&B, &g));
                let far = all.iter().map(|p| into(s, p)).fold(0.0, f32::max);
                assert_eq!(far.round(), if speed > 0.0 { 330.0 } else { 300.0 }, "{s:?} {speed}");
                let r = room(&B, &Bulge { depth: 300.0 + BELLY * 600.0, ..g }, 0.0);
                assert!(all.iter().filter(|p| into(s, p) >= 0.0).all(|p| p.0 >= r.x - 0.01 && p.0 <= r.right() + 0.01 && p.1 >= r.y - 0.01 && p.1 <= r.bottom() + 0.01), "{s:?} {r:?}");
            }
        }
    }
    #[test]
    fn where_it_joins_the_frame_is_an_arc() {
        // Around (580, 30), 20 pixels away: from the frame at (580, 10) to the side of the panel at (600, 30).
        let all = walk(&panel(&B, &bulge(Side::Top, 300.0)));
        let joint: Vec<P> = all.into_iter().filter(|p| p.0 > 580.5 && p.0 < 599.9 && p.1 > 10.0 && p.1 < 30.0).collect();
        assert!(joint.len() > 8);
        assert!(joint.iter().all(|p| ((p.0 - 580.0).hypot(p.1 - 30.0) - 20.0).abs() < 0.05), "{joint:?}");
    }
    #[test]
    fn between_two_key_frames_it_is_never_far_off() {
        let now = Instant::now();
        let mut a = Animated::new(0.0);
        a.go(now, 420.0, Some(Spring::new(15.0, 0.78)));
        let t = beats(&a, now, 0.4);
        assert!(t.len() < 90, "{}", t.len());
        assert!(t.windows(2).all(|w| w[0] < w[1]));
        let at = |t: f32| a.value(now + Duration::from_secs_f32(t));
        for w in t.windows(2) {
            for k in [0.2, 0.4, 0.5, 0.6, 0.8] {
                let real = at(w[0] + (w[1] - w[0]) * k);
                assert!((real - (at(w[0]) + (at(w[1]) - at(w[0])) * k)).abs() < 0.5, "{w:?}");
            }
        }
        assert!((at(*t.last().unwrap()) - 420.0).abs() < 0.1);
    }
    #[test]
    fn one_that_rests_needs_no_animation() {
        assert_eq!(beats(&Animated::new(5.0), Instant::now(), 0.4), [0.0]);
    }
}
