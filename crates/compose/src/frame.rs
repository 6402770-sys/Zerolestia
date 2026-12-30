//! The frame around the screen: a small picture whose corners stay as they are and whose sides are stretched. It is
//! painted once. What moves is the side with the bar, which can sink over the edge of the screen, and that is one
//! number the compositor runs by itself.
use crate::fluid::{geometry, hole, nine, Border, Side, Skin};
use crate::gfx::{Gfx, Layer};
use crate::glass::{drive, fade};
use smooth_motion::{Animated, Spring};
use smooth_shapes::color::Color;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::Vector2;

/// The thickness of a side that has no frame: its line and its shadow lie outside of the screen.
pub const NONE: f32 = -32.0;

pub struct Frame {
    gfx: Rc<Gfx>,
    pub root: ContainerVisual,
    props: CompositionPropertySet,
    sunk: RefCell<Animated>,
    shown: Cell<bool>,
    /// When it has faded out.
    until: Cell<Option<Instant>>,
    _pictures: Vec<Layer>,
}

impl Frame {
    /// `bar`: the side that can sink. `wall`: a picture of the whole screen to put under the fill, which then has
    /// to let it through. It starts out of sight.
    pub fn new(gfx: &Rc<Gfx>, border: &Border, skin: &Skin, bar: Side, wall: Option<&CompositionBrush>) -> Result<Frame> {
        let c = &gfx.compositor;
        let root = c.CreateContainerVisual()?;
        root.SetIsVisible(false)?;
        let props = c.CreatePropertySet()?;
        props.InsertScalar(h!("sunk"), 0.0)?;
        let (w, h) = border.size;
        let expr = |e: String| -> Result<ExpressionAnimation> {
            let x = c.CreateExpressionAnimationWithExpression(&HSTRING::from(e))?;
            x.SetReferenceParameter(h!("g"), &props)?;
            Ok(x)
        };
        // Sinking makes the picture larger than the screen, on the side with the bar.
        let place = |v: &SpriteVisual| -> Result<()> {
            v.SetSize(Vector2 { X: w, Y: h })?;
            match bar {
                Side::Top | Side::Bottom => v.StartAnimation(h!("Size"), &expr(format!("Vector2({w}, {h} + g.sunk)"))?)?,
                Side::Left | Side::Right => v.StartAnimation(h!("Size"), &expr(format!("Vector2({w} + g.sunk, {h})"))?)?,
            }
            match bar {
                Side::Top => v.StartAnimation(h!("Offset"), &expr("Vector3(0, -g.sunk, 0)".into())?),
                Side::Left => v.StartAnimation(h!("Offset"), &expr("Vector3(-g.sunk, 0, 0)".into())?),
                _ => Ok(()),
            }
        };
        // Just large enough to have all four corners.
        let deep = border.radius.max(skin.reach).ceil() + 1.0;
        let [top, right, bottom, left] = border.thick.map(|t| (t.ceil() + deep).max(1.0));
        let small = Border { size: (left + right + 2.0, top + bottom + 2.0), ..*border };
        let (inner, ring) = (geometry(gfx, &hole(&small), (0.0, 0.0), None)?, geometry(gfx, &hole(&small), (0.0, 0.0), Some(small.size))?);
        let insets = [left, top, right, bottom];
        let mut pictures = vec![];
        if let Some(wall) = wall {
            let (mask, picture) = nine(gfx, small.size, insets, true, |p| p.shape(&ring, &[], Color::WHITE))?;
            pictures.push(picture);
            let brush = c.CreateMaskBrush()?;
            brush.SetSource(wall)?;
            brush.SetMask(&mask)?;
            // One for each side, so that nothing is worked out for the middle of the screen.
            let [t, r, b, l] = border.thick.map(|t| if t > 0.0 { (t + border.radius).ceil() } else { 0.0 });
            let sides = [
                (t, ["0".into(), "0".into(), "0".into(), format!("s.Size.Y - {t}")]),
                (b, ["0".into(), format!("s.Size.Y - {b}"), "0".into(), "0".into()]),
                (l, ["0".into(), format!("{t}"), format!("s.Size.X - {l}"), format!("{b}")]),
                (r, [format!("s.Size.X - {r}"), format!("{t}"), "0".into(), format!("{b}")]),
            ];
            for (_, edges) in sides.into_iter().filter(|s| s.0 > 0.0) {
                let v = c.CreateSpriteVisual()?;
                place(&v)?;
                v.SetBrush(&brush)?;
                let clip = c.CreateInsetClip()?;
                for (name, e) in [h!("LeftInset"), h!("TopInset"), h!("RightInset"), h!("BottomInset")].into_iter().zip(edges) {
                    let x = c.CreateExpressionAnimationWithExpression(&HSTRING::from(e))?;
                    x.SetReferenceParameter(h!("s"), &v)?;
                    clip.StartAnimation(name, &x)?;
                }
                v.SetClip(&clip)?;
                root.Children()?.InsertAtTop(&v)?;
            }
        }
        let (brush, picture) = nine(gfx, small.size, insets, true, |p| {
            // The fill may let through what is under it, so the lines keep to the hole.
            p.within(&inner, |p| p.shape(&inner, &skin.lines(), Color::BLACK.alpha(0.0)));
            p.shape(&ring, &[], skin.fill);
        })?;
        pictures.push(picture);
        let v = c.CreateSpriteVisual()?;
        place(&v)?;
        v.SetBrush(&brush)?;
        root.Children()?.InsertAtTop(&v)?;
        Ok(Frame { gfx: gfx.clone(), root, props, sunk: RefCell::new(Animated::new(0.0)), shown: Cell::new(false), until: Cell::new(None), _pictures: pictures })
    }
    /// Push the side with the bar over the edge by so many pixels.
    pub fn sink(&self, by: f32, spring: Option<Spring>) -> Result<()> {
        drive(&self.gfx.compositor, &self.props, h!("sunk"), &mut self.sunk.borrow_mut(), by, spring, Instant::now())
    }
    /// Call `tick` when it has faded.
    pub fn show(&self, on: bool, time: Duration) -> Result<()> {
        if self.shown.replace(on) == on {
            return Ok(());
        }
        if on {
            self.until.set(None);
            self.root.SetIsVisible(true)?;
        } else {
            self.until.set(Some(Instant::now() + time));
        }
        fade(&self.root, on.then_some(0.0).filter(|_| !time.is_zero()), if on { 1.0 } else { 0.0 }, time, Duration::ZERO)
    }
    pub fn tick(&self, now: Instant) -> Option<Instant> {
        let t = self.until.get()?;
        if now < t {
            return Some(t);
        }
        self.until.set(None);
        let _ = self.root.SetIsVisible(false);
        None
    }
}
