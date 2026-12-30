//! What makes a panel a part of the frame instead of something that lies on it.
//!
//! Such a panel is a piece of glass like any other, with its springs and its content. It goes on behind the inner
//! edge of the frame and is cut off exactly there, so the two never lie on each other: the same picture of the
//! wallpaper under the same colour, without a line between them. Two small pictures fill the corners beside it with
//! the arc that Caelestia's smooth minimum gives. They hang on the numbers of the glass, so they come and go with it.
use smooth_shapes::{rect, Rect};
use crate::fluid::{Border, Side, Skin};
use crate::gfx::{Gfx, Layer};
use smooth_shapes::color::Color;
use std::rc::Rc;
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// The blurred wallpaper as the frame shows it.
#[derive(Clone)]
pub struct Wall {
    pub picture: CompositionSurfaceBrush,
    /// Of the picture, which is stretched over the whole screen.
    pub size: (f32, f32),
    /// How much its colours are strengthened, if they are.
    pub vivid: Option<f32>,
}

/// The frame of a screen as something to join panels to.
#[derive(Clone)]
pub struct Seam {
    pub border: Border,
    pub skin: Skin,
    /// `None`: frame and panels are of one opaque colour.
    pub wall: Option<Wall>,
    /// Of the arcs beside a panel, and of its own corners.
    pub fillet: f32,
}
impl Seam {
    /// How far the frame reaches in from the edge of the screen.
    pub fn thick(&self, side: Side) -> f32 {
        self.border.thick[side as usize].max(0.0)
    }
    /// Where the inner edge of a side is.
    pub fn edge(&self, side: Side) -> f32 {
        let t = self.thick(side);
        match side {
            Side::Top | Side::Left => t,
            Side::Right => self.border.size.0 - t,
            Side::Bottom => self.border.size.1 - t,
        }
    }
    /// The screen without the frame on this side.
    pub fn inside(&self, side: Side) -> Rect {
        let ((w, h), t) = (self.border.size, self.thick(side));
        match side {
            Side::Top => rect(0.0, t, w, h - t),
            Side::Left => rect(t, 0.0, w - t, h),
            Side::Right => rect(0.0, 0.0, w - t, h),
            Side::Bottom => rect(0.0, 0.0, w, h - t),
        }
    }
}

/// How far the glass goes on behind the edge: more than it ever swings away from it.
const BEHIND: f32 = 320.0;

/// Formulas about a piece of glass in which `g` is its shape.
pub(crate) struct Formulas {
    side: Side,
    edge: f32,
    fillet: f32,
}
const X: &str = "(g.px - g.w * g.ax)";
const Y: &str = "(g.py - g.h * g.ay)";
impl Formulas {
    pub fn new(seam: &Seam, side: Side) -> Formulas {
        Formulas { side, edge: seam.edge(side), fillet: seam.fillet.round().max(1.0) }
    }
    /// The outline with the part behind the edge, `out` pixels larger all around: place and size.
    pub fn outline(&self, out: f32) -> ((String, String), String) {
        let more = |s: Side| if self.side == s { BEHIND } else { 0.0 } + out;
        let [t, r, b, l] = [Side::Top, Side::Right, Side::Bottom, Side::Left].map(more);
        ((format!("{X} - {l}"), format!("{Y} - {t}")), format!("Vector2(Max(g.w + {}, 0), Max(g.h + {}, 0))", l + r, t + b))
    }
    /// How far it has come out.
    pub fn depth(&self) -> String {
        let e = self.edge;
        match self.side {
            Side::Top => format!("{Y} + g.h - {e}"),
            Side::Bottom => format!("{e} - {Y}"),
            Side::Left => format!("{X} + g.w - {e}"),
            Side::Right => format!("{e} - {X}"),
        }
    }
    /// Here `j.d` is the depth. While there is no room for its corner and the arc, both share what there is.
    fn share(&self) -> String {
        format!("Clamp(j.d / (g.r + {}), 0, 1)", self.fillet)
    }
    /// As long as only a part of its corners is out, it is narrower where it leaves the edge.
    fn inset() -> &'static str {
        "(g.r - Sqrt(Max(g.r * g.r - Max(g.r - j.d, 0) * Max(g.r - j.d, 0), 0)))"
    }
    /// The places of both arcs, and in which corner of its square each of them is filled.
    fn corners(&self) -> [((String, String), (bool, bool)); 2] {
        let (e, f, i) = (self.edge, self.fillet, Self::inset());
        let near = |v: &str| format!("{v} + {i} - {f}");
        let far = |v: &str, l: &str| format!("{v} + {l} - {i}");
        let (x, y) = ((near(X), far(X, "g.w")), (near(Y), far(Y, "g.h")));
        let at = |v: f32| format!("{v}");
        match self.side {
            Side::Top => [((x.0, at(e)), (true, false)), ((x.1, at(e)), (false, false))],
            Side::Bottom => [((x.0, at(e - f)), (true, true)), ((x.1, at(e - f)), (false, true))],
            Side::Left => [((at(e), y.0), (false, true)), ((at(e), y.1), (false, false))],
            Side::Right => [((at(e - f), y.0), (true, true)), ((at(e - f), y.1), (true, false))],
        }
    }
}

/// What a line along an edge leaves at `d` pixels from it: colour and strength, premultiplied.
fn trim(lines: &[(f32, Color)], d: f32) -> [f32; 4] {
    lines.iter().fold([0.0; 4], |under, (width, c)| {
        let a = c.a * (width / 2.0 - d + 0.5).clamp(0.0, 1.0);
        let [r, g, b, u] = under.map(|v| v * (1.0 - a));
        [r + c.r * a, g + c.g * a, b + c.b * a, u + a]
    })
}
fn bytes([r, g, b, a]: [f32; 4]) -> [u8; 4] {
    [b, g, r, a].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}
/// Inside of the arc, from 0 to 1, for a square whose corner `filled` is filled: also how far outside a pixel is.
fn arc(n: u32, filled: (bool, bool), x: u32, y: u32) -> (f32, f32, (f32, f32)) {
    let from = |v: u32, far: bool| if far { v as f32 + 0.5 } else { n as f32 - v as f32 - 0.5 };
    let (cx, cy) = (from(x, filled.0), from(y, filled.1));
    let d = n as f32 - cx.hypot(cy);
    ((0.5 - d).clamp(0.0, 1.0), d, (cx, cy))
}
/// The corner between frame and panel: filled, with the line and the shadow of the frame along its arc. Those of
/// the frame itself are there already, so this only adds what is missing.
fn corner_pixels(n: u32, filled: (bool, bool), along: bool, skin: &Skin) -> Vec<u8> {
    let lines = skin.lines();
    let fill = [skin.fill.r * skin.fill.a, skin.fill.g * skin.fill.a, skin.fill.b * skin.fill.a, skin.fill.a];
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (inside, d, (cx, cy)) = arc(n, filled, x, y);
            let (want, there) = (trim(&lines, d.max(0.0)), trim(&lines, n as f32 - if along { cy } else { cx }));
            let left = ((1.0 - want[3]) / (1.0 - there[3]).max(0.001)).clamp(0.0, 1.0);
            let add: [f32; 4] = std::array::from_fn(|i| if i == 3 { 1.0 - left } else { (want[i] - left * there[i]).clamp(0.0, 1.0 - left) });
            out.extend_from_slice(&bytes(std::array::from_fn(|i| fill[i] * inside + add[i] * (1.0 - inside))));
        }
    }
    out
}
fn mask_pixels(n: u32, filled: (bool, bool)) -> Vec<u8> {
    (0..n * n).flat_map(|i| [(arc(n, filled, i % n, i / n).0 * 255.0).round() as u8; 4]).collect()
}
/// The shadow of the frame, around a panel with this rounding. Also how far it reaches.
fn shadow_pixels(radius: f32, skin: &Skin) -> (u32, f32, Vec<u8>) {
    let lines = &skin.lines()[..3];
    let reach = skin.reach.ceil() + 1.0;
    let n = ((reach + radius.ceil()) * 2.0) as u32 + 2;
    let half = n as f32 / 2.0;
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let q = |v: u32| (v as f32 + 0.5 - half).abs() - (half - reach) + radius;
            let (qx, qy) = (q(x), q(y));
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius;
            out.extend_from_slice(&bytes(if d < -2.0 { [0.0; 4] } else { trim(lines, d.max(0.0)) }));
        }
    }
    (n, reach, out)
}

/// The parts of one panel that a piece of glass standing on its own does not have.
pub(crate) struct Joint {
    pub side: Side,
    /// Shadow and rim, which end where the arcs begin.
    pub hem: ContainerVisual,
    pub shadow: SpriteVisual,
    hem_clip: InsetClip,
    /// `d`: how far the panel has come out.
    depth: CompositionPropertySet,
    corners: ContainerVisual,
    _pictures: Vec<Layer>,
}
fn inset(c: &InsetClip, side: Side) -> &'static HSTRING {
    let _ = c;
    match side {
        Side::Top => h!("TopInset"),
        Side::Right => h!("RightInset"),
        Side::Bottom => h!("BottomInset"),
        Side::Left => h!("LeftInset"),
    }
}
impl Joint {
    pub fn new(gfx: &Rc<Gfx>, side: Side, screen: (f32, f32)) -> Result<Joint> {
        let c = &gfx.compositor;
        let (hem, shadow, corners) = (c.CreateContainerVisual()?, c.CreateSpriteVisual()?, c.CreateContainerVisual()?);
        hem.SetSize(Vector2 { X: screen.0, Y: screen.1 })?;
        let hem_clip = c.CreateInsetClip()?;
        hem.SetClip(&hem_clip)?;
        hem.Children()?.InsertAtTop(&shadow)?;
        let depth = c.CreatePropertySet()?;
        depth.InsertScalar(h!("d"), 0.0)?;
        Ok(Joint { side, hem, shadow, hem_clip, depth, corners, _pictures: vec![] })
    }
    pub fn corners(&self) -> &ContainerVisual {
        &self.corners
    }
    /// Cut `v`, which is as large as the screen, at the inner edge of the frame.
    pub fn cut(&self, gfx: &Gfx, seam: &Seam, v: &ContainerVisual) -> Result<()> {
        let clip = gfx.compositor.CreateInsetClip()?;
        let t = seam.thick(self.side);
        match self.side {
            Side::Top => clip.SetTopInset(t)?,
            Side::Right => clip.SetRightInset(t)?,
            Side::Bottom => clip.SetBottomInset(t)?,
            Side::Left => clip.SetLeftInset(t)?,
        }
        v.SetSize(Vector2 { X: seam.border.size.0, Y: seam.border.size.1 })?;
        v.SetClip(&clip)
    }
    /// Paint everything anew. The corners of the panel are as round as the arcs beside it.
    pub fn dress(&mut self, gfx: &Rc<Gfx>, seam: &Seam, g: &CompositionPropertySet) -> Result<()> {
        let c = &gfx.compositor;
        let radius = seam.fillet;
        let f = Formulas::new(seam, self.side);
        let expr = |e: &str| -> Result<ExpressionAnimation> {
            let x = c.CreateExpressionAnimationWithExpression(&HSTRING::from(e))?;
            x.SetReferenceParameter(h!("g"), g)?;
            if e.contains("j.d") {
                x.SetReferenceParameter(h!("j"), &self.depth)?;
            }
            Ok(x)
        };
        self.depth.StartAnimation(h!("d"), &expr(&f.depth())?)?;
        self.hem_clip.StartAnimation(inset(&self.hem_clip, self.side), &expr(&format!("{} + {} * {}", seam.thick(self.side), f.fillet, f.share()))?)?;

        let mut pictures = vec![];
        let mut picture = |w: u32, px: &[u8]| -> Result<CompositionSurfaceBrush> {
            let l = gfx.layer()?;
            l.paint(w as f32, w as f32, 1.0, |p| p.raw(w, w, px))?;
            let b = l.brush().clone();
            pictures.push(l);
            Ok(b)
        };
        let (n, reach, px) = shadow_pixels(radius, &seam.skin);
        let grid = c.CreateNineGridBrush()?;
        grid.SetInsets(reach + radius.ceil())?;
        let shade = picture(n, &px)?;
        shade.SetStretch(CompositionStretch::Fill)?;
        grid.SetSource(&shade)?;
        self.shadow.SetBrush(&grid)?;
        let ((x, y), size) = f.outline(reach);
        self.shadow.StartAnimation(h!("Offset"), &expr(&format!("Vector3({x}, {y}, 0)"))?)?;
        self.shadow.StartAnimation(h!("Size"), &expr(&size)?)?;

        let kids = self.corners.Children()?;
        kids.RemoveAll()?;
        let n = f.fillet as u32;
        for ((x, y), filled) in f.corners() {
            let v = c.CreateContainerVisual()?;
            let at = |on: bool| if on { f.fillet } else { 0.0 };
            v.SetCenterPoint(Vector3 { X: at(filled.0), Y: at(filled.1), Z: 0.0 })?;
            v.StartAnimation(h!("Offset"), &expr(&format!("Vector3({x}, {y}, 0)"))?)?;
            v.StartAnimation(h!("Scale"), &expr(&format!("Vector3({0}, {0}, 1)", f.share()))?)?;
            let part = |b: &CompositionBrush| -> Result<()> {
                let s = c.CreateSpriteVisual()?;
                s.SetSize(Vector2 { X: f.fillet, Y: f.fillet })?;
                s.SetBrush(b)?;
                v.Children()?.InsertAtTop(&s)
            };
            if let Some(wall) = &seam.wall {
                // The same picture as in the frame, moved so that this square shows its part of the screen.
                let b = c.CreateSurfaceBrushWithSurface(&wall.picture.Surface()?)?;
                b.SetStretch(CompositionStretch::None)?;
                b.SetHorizontalAlignmentRatio(0.0)?;
                b.SetVerticalAlignmentRatio(0.0)?;
                b.SetScale(Vector2 { X: seam.border.size.0 / wall.size.0, Y: seam.border.size.1 / wall.size.1 })?;
                b.StartAnimation(h!("Offset"), &expr(&format!("Vector2(-({x}), -({y}))"))?)?;
                let source: CompositionBrush = match wall.vivid {
                    Some(k) => {
                        let e = gfx.effect(false, k, h!("wall"))?;
                        e.SetSourceParameter(h!("wall"), &b)?;
                        e.cast()?
                    }
                    None => b.cast()?,
                };
                let m = c.CreateMaskBrush()?;
                m.SetSource(&source)?;
                m.SetMask(&picture(n, &mask_pixels(n, filled))?)?;
                part(&m.cast()?)?;
            }
            let along = matches!(self.side, Side::Top | Side::Bottom);
            part(&picture(n, &corner_pixels(n, filled, along, &seam.skin))?.cast()?)?;
            kids.InsertAtTop(&v)?;
        }
        self._pictures = pictures;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKIN: Skin = Skin { fill: Color { r: 0.1, g: 0.2, b: 0.3, a: 0.6 }, rim: Color { r: 1.0, g: 1.0, b: 1.0, a: 0.16 }, shadow: 1.0, reach: 9.0 };
    const SIDES: [Side; 4] = [Side::Top, Side::Right, Side::Bottom, Side::Left];

    #[test]
    fn the_corner_goes_over_into_frame_and_panel() {
        let n = 20;
        let px = corner_pixels(n, (true, true), true, &SKIN);
        let at = |x: u32, y: u32| -> [u8; 4] { std::array::from_fn(|i| px[((y * n + x) * 4) as usize + i]) };
        // Filled where the two meet, and nothing far from both.
        assert_eq!(at(n - 1, n - 1), bytes([0.06, 0.12, 0.18, 0.6]));
        assert_eq!(at(0, 0), [0; 4]);
        // Beside the panel, above the arc, it has the shadow the panel has there.
        let lines = SKIN.lines();
        for x in 12..n - 1 {
            let (got, want) = (at(x, 0)[3] as i32, bytes(trim(&lines, n as f32 - x as f32 - 0.5))[3] as i32);
            assert!((got - want).abs() <= 3, "{x}: {got} {want}");
        }
        // Along the frame its line and shadow are there already.
        assert!((1..n - 1).all(|y| at(0, y)[3] <= 2), "{:?}", (0..n).map(|y| at(0, y)[3]).collect::<Vec<_>>());
    }
    #[test]
    fn corners_mirror_each_other() {
        let n = 17;
        let [a, b, c] = [(true, true), (false, true), (true, false)].map(|f| corner_pixels(n, f, true, &SKIN));
        for y in 0..n {
            for x in 0..n {
                let at = |v: &[u8], x: u32, y: u32| v[((y * n + x) * 4) as usize + 3];
                assert_eq!(at(&a, x, y), at(&b, n - 1 - x, y));
                assert_eq!(at(&a, x, y), at(&c, x, n - 1 - y));
            }
        }
    }
    #[test]
    fn the_shadow_of_a_panel_is_that_of_the_frame() {
        let (n, reach, px) = shadow_pixels(22.0, &SKIN);
        let mid = n / 2;
        for i in 0..reach as u32 {
            let got = px[((mid * n + i) * 4) as usize + 3] as i32;
            let want = bytes(trim(&SKIN.lines()[..3], reach - i as f32 - 0.5))[3] as i32;
            assert!((got - want).abs() <= 1, "{i}: {got} {want}");
        }
        assert_eq!(px[3], 0);
    }
    #[test]
    fn the_edge_is_the_inner_one() {
        let seam = Seam { border: Border { size: (2560.0, 1440.0), thick: [8.0, 8.0, 46.0, -32.0], radius: 22.0 }, skin: SKIN, wall: None, fillet: 22.0 };
        assert_eq!(SIDES.map(|s| seam.edge(s)), [8.0, 2552.0, 1394.0, 0.0]);
    }
}
