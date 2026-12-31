//! How fast the clock of the compositor goes. An animation should last as long as it is told to, but on some computers all of them are
//! over sooner: 8 % on one with a screen of 180 Hz. Nobody sees that in a panel that opens. Words that go along with music are half a
//! second early at the end of a long line. So it is measured, and made up for.
use crate::glass::span;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::TypedEventHandler;
use windows::UI::Composition::*;

/// What was found out last, as bits. Nought: nothing yet.
static PACE: AtomicU64 = AtomicU64::new(0);
/// When it was looked at last.
static SINCE: Mutex<Option<Instant>> = Mutex::new(None);
const PROBE: Duration = Duration::from_secs(3);

/// Seconds of an animation in a real one.
pub fn pace() -> f64 {
    known().unwrap_or(1.0)
}
fn known() -> Option<f64> {
    Some(PACE.load(Relaxed)).filter(|b| *b != 0).map(f64::from_bits)
}
/// What to believe after an animation of `told` took `took`. Who hears of its end late thinks it slow, so one look alone does not
/// change much of what is known.
fn settle(known: Option<f64>, told: Duration, took: Duration) -> Option<f64> {
    let new = told.as_secs_f64() / took.as_secs_f64().max(0.001);
    if !(0.8..=1.25).contains(&new) {
        return known;
    }
    Some(known.map_or(new, |k| k + (new - k) * 0.3))
}
/// Look again, unless somebody does already. It costs one number that nobody sees going from one value to another.
pub fn measure(c: &Compositor) -> Result<()> {
    let now = Instant::now();
    {
        let mut since = SINCE.lock().unwrap_or_else(|e| e.into_inner());
        if since.is_some_and(|s| now - s < PROBE * 2) {
            return Ok(());
        }
        *since = Some(now);
    }
    let set = c.CreatePropertySet()?;
    set.InsertScalar(h!("t"), 0.0)?;
    let batch = c.CreateScopedBatch(CompositionBatchTypes::Animation)?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    a.InsertKeyFrame(0.0, 0.0)?;
    a.InsertKeyFrame(1.0, 1.0)?;
    a.SetDuration(span(PROBE))?;
    set.StartAnimation(h!("t"), &a)?;
    batch.End()?;
    batch.Completed(&TypedEventHandler::new(move |_, _| {
        // It has to stay until then.
        let _ = &set;
        if let Some(p) = settle(known(), PROBE, now.elapsed()) {
            PACE.store(p.to_bits(), Relaxed);
        }
        Ok(())
    }))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_look_does_not_change_much() {
        let s = |known, took: f64| settle(known, PROBE, Duration::from_secs_f64(took)).map(|p| (p * 1000.0).round() / 1000.0);
        assert_eq!(s(None, 2.78), Some(1.079));
        assert_eq!(s(Some(1.08), 3.0), Some(1.056));
        // It was asleep, or nothing moves at all.
        assert_eq!((s(None, 9.0), s(Some(1.08), 60.0), s(Some(1.08), 0.0)), (None, Some(1.08), Some(1.08)));
    }
}
