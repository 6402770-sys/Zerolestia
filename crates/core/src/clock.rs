//! How far a player is into a song. Windows only passes on what the player said last, and when that was.

/// All moments are seconds of the same clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock {
    /// When it spoke, and what it said.
    said: Option<(f64, f64)>,
    /// When that was heard first.
    heard: f64,
    at: f64,
    position: f64,
    /// Seconds of the song in a second. None pass while it is paused.
    rate: f64,
}
impl Clock {
    /// `rate`: nought while it is paused. `new`: another song than the last time.
    pub fn hear(&mut self, now: f64, said: (f64, f64), rate: f64, new: bool) -> f64 {
        self.position = if self.said != Some(said) {
            self.heard = now;
            // A player may tell where it stands, and begin to play only later: until then nothing went by.
            let from = if self.said.is_some() && self.rate == 0.0 { said.0.max(self.at) } else { said.0 };
            let age = if said.0 > 0.0 { (now - from).clamp(0.0, 6.0 * 3600.0) } else { 0.0 };
            said.1 + age * rate
        } else if new && now - self.heard > 3.0 {
            // It has not said yet where this one is. If it spoke just now, it was about this one: either may come first.
            0.0
        } else {
            // It went on or stopped without a word about where: counted here, a pause is no part of the song.
            self.position + (now - self.at).max(0.0) * self.rate
        }
        .max(0.0);
        (self.said, self.at, self.rate) = (Some(said), now, rate);
        self.position
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_was_said_a_while_ago_has_gone_on() {
        let mut c = Clock::default();
        assert_eq!(c.hear(103.0, (100.0, 20.0), 1.0, true), 23.0);
        assert_eq!(c.hear(104.0, (100.0, 20.0), 1.0, false), 24.0);
        // It knows better, by less than a second too.
        assert_eq!(c.hear(105.0, (105.0, 24.5), 1.0, false), 24.5);
        assert_eq!(c.hear(107.0, (105.0, 24.5), 1.5, false), 26.5);
        assert_eq!(c.hear(109.0, (105.0, 24.5), 1.5, false), 29.5);
        assert_eq!(Clock::default().hear(50.0, (0.0, 7.0), 1.0, true), 7.0, "nobody knows when that was");
    }
    #[test]
    fn a_pause_is_no_part_of_the_song() {
        let mut c = Clock::default();
        c.hear(100.0, (100.0, 20.0), 1.0, true);
        assert_eq!(c.hear(101.0, (100.0, 20.0), 0.0, false), 21.0, "it stops where it had got to");
        assert_eq!(c.hear(102.0, (100.0, 20.0), 1.0, false), 21.0, "and goes on from there");
        assert_eq!(c.hear(103.0, (100.0, 20.0), 1.0, false), 22.0);
        // It told where it stopped, and began again without a word.
        c.hear(104.0, (104.0, 23.0), 0.0, false);
        assert_eq!(c.hear(110.0, (104.0, 23.0), 1.0, false), 23.0);
        // Somebody moved it while it was paused, and both were heard at once.
        c.hear(111.0, (111.0, 24.0), 0.0, false);
        assert_eq!(c.hear(120.0, (112.0, 60.0), 1.0, false), 68.0);
    }
    #[test]
    fn the_next_song_begins_at_its_beginning() {
        let mut c = Clock::default();
        c.hear(100.0, (90.0, 180.0), 1.0, true);
        assert_eq!(c.hear(110.0, (90.0, 180.0), 1.0, true), 0.0);
        assert_eq!(c.hear(110.5, (110.2, 0.1), 1.0, false), 0.1 + (110.5 - 110.2));
        // The other way round: first where it is, and then what it is.
        c.hear(200.0, (200.0, 0.0), 1.0, false);
        assert_eq!(c.hear(200.5, (200.0, 0.0), 1.0, true), 0.5);
    }
}
