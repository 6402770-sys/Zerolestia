//! The words of a song, each lighting up while it is sung. What is far from there is out of focus.
//! The compositor is told a whole line at a time and runs it on its own: between two lines the
//! program sleeps.
use crate::gfx::{Gfx, Layer};
use crate::glass::{fade, go, span, ui_color};
use crate::painter::{Align, Bitmap, TextStyle};
use smooth_motion::Spring;
use smooth_shapes::color::Color;
use smooth_shapes::{rect, Rect};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// A word on the sheet, or a dot.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub text: String,
    pub r: Rect,
    pub start: f64,
    pub end: f64,
}
/// A line of the song; it may take several rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Verse {
    pub r: Rect,
    pub start: f64,
    pub pieces: Vec<Piece>,
    /// Nobody sings: three dots count the time.
    pub rest: bool,
    /// Written from right to left.
    pub back: bool,
}
/// All of a song as it is laid out, in units of the interface.
#[derive(Debug, PartialEq)]
pub struct Sheet {
    pub verses: Vec<Verse>,
    pub size: f32,
    pub view: (f32, f32),
    pub total: f32,
}

const WEIGHT: u16 = 700;
/// How bright a line is that is not being sung.
const DIM: f32 = 0.4;
/// How soft the edge between what was sung and what was not is, as a share of the size of the text.
const EDGE: f32 = 0.7;
/// A line at rest is this much smaller.
const SMALL: f32 = 0.95;
/// Room around a line for its glow.
const PAD: f32 = 10.0;
/// A word held this long glows.
const HELD: f64 = 0.9;

struct Shown {
    /// Fades at the ends of the view; the line itself is inside.
    edge: ContainerVisual,
    line: ContainerVisual,
    sharp: Layer,
    soft: Layer,
}
/// The line that is being sung, word by word.
struct Sung {
    visual: ContainerVisual,
    _glows: Vec<Layer>,
}
#[derive(Clone, Copy)]
struct Told {
    at: Option<usize>,
    now: f64,
    when: Instant,
    /// Seconds of the song in one second; none pass while it is paused.
    rate: f64,
    clear: bool,
}

pub struct Verses {
    pub visual: ContainerVisual,
    pub sheet: Rc<Sheet>,
    pub color: Color,
    gfx: Rc<Gfx>,
    scale: f32,
    scroller: Visual,
    shown: BTreeMap<usize, Shown>,
    sung: Option<Sung>,
    told: Option<Told>,
}

fn v2(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}
fn v3(x: f32, y: f32) -> Vector3 {
    Vector3 { X: x, Y: y, Z: 0.0 }
}
fn secs(t: f64) -> Duration {
    Duration::from_secs_f64(t.max(0.001))
}

impl Verses {
    /// `scroller` moves the whole sheet; the visual belongs into it.
    pub fn new(gfx: &Rc<Gfx>, scroller: &Visual, sheet: Rc<Sheet>, color: Color, scale: f32) -> Result<Verses> {
        let visual = gfx.compositor.CreateContainerVisual()?;
        Ok(Verses { visual, sheet, color, gfx: gfx.clone(), scale, scroller: scroller.clone(), shown: BTreeMap::new(), sung: None, told: None })
    }

    /// The device was replaced since this was painted.
    pub fn stale(&self) -> bool {
        self.shown.values().any(|s| s.sharp.stale())
    }
    fn have(&mut self, i: usize) -> Result<()> {
        if self.shown.contains_key(&i) {
            return Ok(());
        }
        let s = self.write(&self.sheet.verses[i])?;
        self.visual.Children()?.InsertAtTop(&s.edge)?;
        self.shown.insert(i, s);
        let (at, clear) = self.told.map_or((None, false), |t| (t.at, t.clear));
        self.pose(i, at, clear, None, Duration::ZERO)
    }
    /// Someone looks around in the song, or does not any more.
    pub fn clear(&mut self, on: bool, spring: Option<Spring>) -> Result<()> {
        let Some(t) = self.told.filter(|t| t.clear != on) else { return Ok(()) };
        let now = t.now + t.when.elapsed().as_secs_f64() * t.rate;
        self.sing(t.at, now, t.rate, on, spring)
    }

    /// Have what lies between `top` and `bottom`, and let the rest go.
    pub fn look(&mut self, top: f32, bottom: f32) -> Result<()> {
        let sheet = self.sheet.clone();
        let at = self.told.and_then(|t| t.at);
        let near = |r: Rect, room: f32| r.bottom() > top - room && r.y < bottom + room;
        for (i, v) in sheet.verses.iter().enumerate() {
            if near(v.r, 80.0) {
                self.have(i)?;
            }
        }
        let kids = self.visual.Children()?;
        self.shown.retain(|i, s| {
            let keep = Some(*i) == at || near(sheet.verses[*i].r, 400.0);
            if !keep {
                let _ = kids.Remove(&s.edge);
            }
            keep
        });
        Ok(())
    }

    fn draw(p: &crate::Painter, v: &Verse, size: f32, from: (f32, f32), col: Color) {
        for w in &v.pieces {
            let r = w.r.offset(from.0, from.1);
            if v.rest {
                p.circle(r.cx(), r.cy(), size * 0.2, col);
            } else {
                // The space at its end needs no room, but the last letter may lean over it.
                p.text(&w.text, rect(r.x, r.y, r.w + size, r.h), TextStyle { size, weight: WEIGHT, align: Align::Left, color: col, wrap: false });
            }
        }
    }
    /// Paint a line, once as it is and once out of focus.
    fn write(&self, v: &Verse) -> Result<Shown> {
        let (c, k, size) = (&self.gfx.compositor, self.scale, self.sheet.size);
        let sharp = self.gfx.layer()?;
        sharp.paint(v.r.w, v.r.h, k, |p| Self::draw(p, v, size, (-v.r.x, -v.r.y), self.color))?;
        let soft = self.blurred(v.r.w, v.r.h, size * 0.075, |p| Self::draw(p, v, size, (PAD - v.r.x, PAD - v.r.y), Color::WHITE))?;
        let (edge, line) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let (w, h, y) = ((v.r.w * k).round(), (v.r.h * k).round(), (v.r.y * k).round());
        for b in [&edge, &line] {
            b.SetSize(v2(w, h))?;
        }
        edge.SetOffset(v3((v.r.x * k).round(), y))?;
        line.SetCenterPoint(v3(if v.back { w } else { 0.0 }, h / 2.0))?;
        line.Children()?.InsertAtTop(&soft.visual)?;
        line.Children()?.InsertAtTop(&sharp.visual)?;
        edge.Children()?.InsertAtTop(&line)?;
        // The compositor knows where the sheet has got to, so it fades the line at either end of the view.
        let (view, room) = (self.sheet.view.1 * k, size * 2.2 * k);
        let mid = y + h / 2.0;
        let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Clamp(({mid} + s.Offset.Y) / {room}, 0, 1) * Clamp(({view} - {mid} - s.Offset.Y) / {room}, 0, 1)")))?;
        e.SetReferenceParameter(h!("s"), &self.scroller)?;
        edge.StartAnimation(h!("Opacity"), &e)?;
        Ok(Shown { edge, line, sharp, soft })
    }
    /// White drawn by `draw` on a sheet that is `PAD` larger on all sides, out of focus and in our colour.
    fn blurred(&self, w: f32, h: f32, by: f32, draw: impl FnOnce(&mut crate::Painter)) -> Result<Layer> {
        let k = self.scale;
        let (w, h) = (w + 2.0 * PAD, h + 2.0 * PAD);
        let px = ((w * k).ceil() as usize, (h * k).ceil() as usize);
        let raw = self.gfx.offscreen(px.0 as u32, px.1 as u32, k, draw)?;
        let mut ink: Vec<u8> = raw.chunks_exact(4).map(|p| p[3]).collect();
        blur(&mut ink, px.0, px.1, by * k);
        let c = self.color;
        let out = ink.iter().flat_map(|a| [(*a as f32 * c.b) as u8, (*a as f32 * c.g) as u8, (*a as f32 * c.r) as u8, *a]).collect();
        let pic = Bitmap::new(px.0 as u32, px.1 as u32, out);
        let l = self.gfx.layer()?;
        l.paint(px.0 as f32 / k, px.1 as f32 / k, k, |p| p.image(&pic, rect(0.0, 0.0, px.0 as f32 / k, px.1 as f32 / k), 0.0, 1.0))?;
        let at = -(PAD * k).round();
        l.visual.SetOffset(v3(at, at))?;
        Ok(l)
    }

    /// How a line looks from the one that is being sung. `clear`: someone is looking around, so all can be read.
    fn pose(&self, i: usize, at: Option<usize>, clear: bool, spring: Option<Spring>, time: Duration) -> Result<()> {
        let Some(s) = self.shown.get(&i) else { return Ok(()) };
        let far = at.map_or(i + 1, |a| a.abs_diff(i));
        let rest = self.sheet.verses[i].rest;
        let (all, sharp) = match far {
            // Its words are drawn one by one.
            0 => (1.0, 0.0),
            _ if rest => (0.0, 1.0),
            _ if clear => (0.7, 1.0),
            1 => (DIM, 0.75),
            2 => (DIM, 0.4),
            _ => (DIM, 0.0),
        };
        fade(&s.line, None, all, time, Duration::ZERO)?;
        fade(&s.sharp.visual, None, sharp, if far == 0 { Duration::ZERO } else { time }, Duration::ZERO)?;
        fade(&s.soft.visual, None, if far == 0 { 0.0 } else { 1.0 - sharp }, time, Duration::ZERO)?;
        let to = if far == 0 || clear { 1.0 } else { SMALL };
        for axis in [h!("Scale.X"), h!("Scale.Y")] {
            go(&s.line, axis, None, to, spring, Duration::ZERO)?;
        }
        Ok(())
    }

    /// Line `at` is being sung, `now` seconds into the song. Nothing happens if that is known already.
    pub fn sing(&mut self, at: Option<usize>, now: f64, rate: f64, clear: bool, spring: Option<Spring>) -> Result<()> {
        let was = self.told;
        if let Some(t) = was.filter(|t| t.at == at && t.rate == rate) {
            let expected = t.now + t.when.elapsed().as_secs_f64() * rate;
            if (expected - now).abs() < 0.05 {
                if t.clear != clear {
                    self.told = Some(Told { clear, ..t });
                    for i in self.shown.keys() {
                        if Some(*i) != at {
                            self.pose(*i, at, clear, spring, Duration::from_millis(250))?;
                        }
                    }
                }
                return Ok(());
            }
        }
        self.told = Some(Told { at, now, when: Instant::now(), rate, clear });
        let time = if was.is_some() && spring.is_some() { Duration::from_millis(420) } else { Duration::ZERO };
        let moved = was.is_none_or(|t| t.at != at || t.clear != clear);
        if let Some(old) = self.sung.take() {
            if let Some(s) = was.and_then(|t| t.at).and_then(|i| self.shown.get(&i)) {
                s.line.Children()?.Remove(&old.visual)?;
                // All of it has been sung: whole, it looks the same.
                fade(&s.sharp.visual, None, 1.0, Duration::ZERO, Duration::ZERO)?;
            }
        }
        if moved {
            for i in self.shown.keys() {
                self.pose(*i, at, clear, spring, time)?;
            }
        }
        if let Some(i) = at {
            self.have(i)?;
        }
        if rate > 0.0 {
            crate::pace::measure(&self.gfx.compositor)?;
        }
        if let Some((i, s)) = at.and_then(|i| Some((i, self.shown.get(&i)?))) {
            let sung = self.perform(&self.sheet.verses[i], s, now, rate, spring.is_some())?;
            fade(&s.sharp.visual, None, 0.0, Duration::ZERO, Duration::ZERO)?;
            s.line.Children()?.InsertAtTop(&sung.visual)?;
            self.sung = Some(sung);
        }
        Ok(())
    }

    /// Set out all that happens to a line from now to its end.
    fn perform(&self, v: &Verse, s: &Shown, now: f64, rate: f64, lively: bool) -> Result<Sung> {
        let playing = rate > 0.0;
        // How long that much of the song takes, by the clock of the compositor.
        let lasts = |t: f64| secs(t / rate.max(0.1) * crate::pace::pace());
        let (c, k, size) = (&self.gfx.compositor, self.scale, self.sheet.size);
        let host = c.CreateContainerVisual()?;
        let kids = host.Children()?;
        let linear = c.CreateLinearEasingFunction()?;
        let edge = size * EDGE * k;
        let mut glows = vec![];
        for p in &v.pieces {
            let r = p.r.offset(-v.r.x, -v.r.y);
            let (x, y) = ((r.x * k).round(), (r.y * k).round());
            let (w, h) = ((r.right() * k).round() - x, (r.bottom() * k).round() - y);
            // Bright up to an edge that moves over the word, and dim behind it.
            let g = c.CreateLinearGradientBrush()?;
            g.SetMappingMode(CompositionMappingMode::Absolute)?;
            g.SetStartPoint(v2(0.0, 0.0))?;
            g.SetEndPoint(v2(if v.back { -edge } else { edge }, 0.0))?;
            for (at, a) in [(0.0, 1.0), (1.0, DIM)] {
                g.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(at, ui_color(self.color.alpha(a)))?)?;
            }
            // How far it is after this share of its time.
            let place = |t: f64| if v.back { w - (w + edge) * t as f32 + edge } else { (w + edge) * t as f32 - edge };
            let long = (p.end - p.start).max(0.05);
            let done = ((now - p.start) / long).clamp(0.0, 1.0);
            g.SetOffset(v2(place(done), 0.0))?;
            let wait = lasts(p.start - now);
            if playing && done < 1.0 {
                let a = c.CreateVector2KeyFrameAnimation()?;
                a.InsertKeyFrame(0.0, v2(place(done), 0.0))?;
                a.InsertKeyFrameWithEasingFunction(1.0, v2(place(1.0), 0.0), &linear)?;
                a.SetDuration(span(lasts(p.end - now.max(p.start))))?;
                a.SetDelayTime(span(wait))?;
                g.StartAnimation(h!("Offset"), &a)?;
            }
            let b = c.CreateMaskBrush()?;
            b.SetSource(&g)?;
            b.SetMask(&s.sharp.window(x, y)?)?;
            let word = c.CreateSpriteVisual()?;
            word.SetSize(v2(w, h))?;
            word.SetOffset(v3(x, y))?;
            word.SetCenterPoint(v3(w / 2.0, h * 0.8))?;
            word.SetBrush(&b)?;
            kids.InsertAtTop(&word)?;
            // What has begun already is left alone: it would jump.
            if !playing || !lively || now > p.start + 0.05 {
                continue;
            }
            let held = !v.rest && long >= HELD;
            let (grow, lift) = if v.rest { (1.3, 0.0) } else if held { (1.05, 0.07) } else { (1.02, 0.04) };
            let time = lasts(long.max(0.22) + 0.35);
            for (name, base, top) in [(h!("Scale.X"), 1.0, grow), (h!("Scale.Y"), 1.0, grow), (h!("Offset.Y"), y, y - lift * size * k)] {
                if base == top {
                    continue;
                }
                let a = c.CreateScalarKeyFrameAnimation()?;
                a.InsertKeyFrame(0.0, base)?;
                a.InsertKeyFrame(0.55, top)?;
                a.InsertKeyFrame(1.0, base)?;
                a.SetDuration(span(time))?;
                a.SetDelayTime(span(wait))?;
                word.StartAnimation(name, &a)?;
            }
            if held {
                let glow = self.blurred(p.r.w, p.r.h, size * 0.2, |pt| {
                    let own = Verse { r: p.r, start: 0.0, pieces: vec![p.clone()], rest: false, back: v.back };
                    Self::draw(pt, &own, size, (PAD - p.r.x, PAD - p.r.y), Color::WHITE)
                })?;
                let pad = (PAD * k).round();
                glow.visual.SetOffset(v3(x - pad, y - pad))?;
                let a = c.CreateScalarKeyFrameAnimation()?;
                for (t, o) in [(0.0, 0.0), (0.45, 0.8), (0.7, 0.8), (1.0, 0.0)] {
                    a.InsertKeyFrame(t, o)?;
                }
                a.SetDuration(span(time))?;
                a.SetDelayTime(span(wait))?;
                // It would shine from the beginning of the line.
                a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
                glow.visual.StartAnimation(h!("Opacity"), &a)?;
                kids.InsertAtBottom(&glow.visual)?;
                glows.push(glow);
            }
        }
        Ok(Sung { visual: host, _glows: glows })
    }
}

/// Three averages in a row come close to the real thing, and take the same time however far it goes.
pub fn blur(px: &mut [u8], w: usize, h: usize, sigma: f32) {
    let r = ((sigma * sigma * 4.0 + 1.0).sqrt() / 2.0 - 0.5).round().max(1.0) as usize;
    let mut line = vec![0u8; w.max(h)];
    let mut pass = |px: &mut [u8], from: usize, step: usize, n: usize| {
        let mut sum: u32 = 0;
        // Outside there is nothing.
        let at = |px: &[u8], i: isize| if (0..n as isize).contains(&i) { px[from + i as usize * step] as u32 } else { 0 };
        for i in 0..r as isize {
            sum += at(px, i);
        }
        for i in 0..n as isize {
            sum += at(px, i + r as isize);
            line[i as usize] = ((sum + r as u32) / (2 * r as u32 + 1)) as u8;
            sum -= at(px, i - r as isize);
        }
        for i in 0..n {
            px[from + i * step] = line[i];
        }
    };
    for _ in 0..3 {
        (0..h).for_each(|y| pass(px, y * w, 1, w));
        (0..w).for_each(|x| pass(px, x, w, h));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blur_spreads_and_keeps_what_there_is() {
        let (w, h) = (41, 31);
        let mut px = vec![0u8; w * h];
        for y in 12..19 {
            for x in 16..25 {
                px[y * w + x] = 255;
            }
        }
        let before: u32 = px.iter().map(|p| *p as u32).sum();
        blur(&mut px, w, h, 2.0);
        let after: u32 = px.iter().map(|p| *p as u32).sum();
        assert!((before as f32 / after as f32 - 1.0).abs() < 0.03, "{before} {after}");
        let at = |x: usize, y: usize| px[y * w + x];
        assert!(at(20, 15) > 180 && (40..200).contains(&at(16, 15)) && at(13, 15) > 0 && at(2, 2) == 0);
        // The same on both sides.
        assert_eq!((at(14, 15), at(20, 11)), (at(26, 15), at(20, 19)));
    }
}
