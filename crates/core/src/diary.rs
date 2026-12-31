//! A short log of when the shell ran, what it cost and why it ended. It stays on this PC, and it names no file,
//! window or program.
use crate::date::Date;

/// How many lines are kept.
pub const MOST: usize = 400;

/// One line about a moment, in seconds of local time.
pub fn line(at: i64, what: &str) -> String {
    let (d, s) = (Date::from_days(at.div_euclid(86_400)), at.rem_euclid(86_400));
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}  {}\n", d.y, d.m, d.d, s / 3600, s / 60 % 60, s % 60, what.replace(['\r', '\n'], " "))
}
/// `text` without its oldest lines, or none if nothing has to go.
pub fn trimmed(text: &str) -> Option<String> {
    let n = text.lines().count();
    (n > MOST).then(|| text.lines().skip(n - MOST / 2).flat_map(|l| [l, "\n"]).collect())
}
/// What a run took: seconds it lasted, seconds of processor in all threads, and bytes now and at most.
pub fn cost(ran: f64, busy: f64, cores: usize, now: u64, most: u64) -> String {
    let (m, mb) = ((ran / 60.0) as u64, |b: u64| b as f64 / 1_048_576.0);
    let cpu = 100.0 * busy / ran.max(1.0) / cores.max(1) as f64;
    format!("{} h {:02} min, CPU {cpu:.3} %, {:.0} MB ({:.0} at most)", m / 60, m % 60, mb(now), mb(most))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_line_says_when() {
        let at = Date::new(2026, 12, 30).days() * 86_400 + 22 * 3600 + 6 * 60 + 5;
        assert_eq!(line(at, "started"), "2026-12-30 22:06:05  started\n");
        assert_eq!(line(at, "a\r\nb").lines().count(), 1, "one line each, whatever is said");
    }
    #[test]
    fn it_does_not_grow_for_ever() {
        let mut text = String::new();
        for i in 0..MOST as i64 {
            text += &line(i, &i.to_string());
        }
        assert_eq!(trimmed(&text), None);
        text += &line(0, "last");
        let t = trimmed(&text).unwrap();
        assert_eq!(t.lines().count(), MOST / 2);
        assert!(t.ends_with("last\n"));
    }
    #[test]
    fn what_a_run_took() {
        assert_eq!(cost(11_520.0, 36.864, 16, 52 << 20, 99 << 20), "3 h 12 min, CPU 0.020 %, 52 MB (99 at most)");
        assert_eq!(cost(0.0, 0.0, 0, 0, 0), "0 h 00 min, CPU 0.000 %, 0 MB (0 at most)");
    }
}
