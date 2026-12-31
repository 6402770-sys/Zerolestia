//! Where every word of a song goes.
use smooth_compose::painter::Shared;
use smooth_compose::verses::{Piece, Sheet, Verse};
use smooth_core::lyrics::Lines;
use smooth_core::rect;

const WEIGHT: u16 = 700;
/// Room at the sides, so that nothing that glows is cut.
const SIDE: f32 = 14.0;
/// The line that is sung is above the middle: what comes is worth more than what has been.
const EYE: f32 = 0.4;

fn back(s: &str) -> bool {
    // Hebrew, Arabic and their relatives.
    s.chars().find(|c| c.is_alphabetic()).is_some_and(|c| matches!(c as u32, 0x590..=0x8ff | 0xfb1d..=0xfdff | 0xfe70..=0xfeff))
}
/// Scripts without spaces can be broken anywhere.
fn dense(c: char) -> bool {
    matches!(c as u32, 0x2e80..=0x9fff | 0xf900..=0xfaff | 0xff00..=0xffef | 0x20000..=0x3ffff)
}

/// Lay out a song in a view of this size.
pub fn lay_out(sh: &Shared, lines: &Lines, size: f32, view: (f32, f32)) -> Sheet {
    let (row, gap) = ((size * 1.3).round(), (size * 0.62).round());
    let w = view.0 - 2.0 * SIDE;
    let mut y = view.1 * EYE - row / 2.0;
    let mut verses = vec![];
    for l in lines {
        if l.words.is_empty() {
            let part = (l.end - l.start).max(0.3) / 3.0;
            let dot = |i: usize| Piece { text: String::new(), r: rect(SIDE + (i as f32 * 0.85 - 0.25) * size, y, size, row), start: l.start + i as f64 * part, end: l.start + (i + 1) as f64 * part };
            verses.push(Verse { r: rect(0.0, y, view.0, row), start: l.start, pieces: (0..3).map(dot).collect(), rest: true, back: false });
            y += row + gap;
            continue;
        }
        let back = back(&l.text());
        let mut pieces: Vec<Piece> = vec![];
        // Where the row and the word that is being put together begin. A word may be sung in parts.
        let (mut first, mut word, mut x, mut top) = (0, 0, 0.0f32, y);
        let turn = |row: &mut [Piece], wide: f32| {
            if back {
                row.iter_mut().for_each(|p| p.r.x = wide - p.r.x - p.r.w);
            }
        };
        for one in &l.words {
            let ends = |p: Option<&Piece>| p.is_none_or(|p| p.text.ends_with(char::is_whitespace) || p.text.chars().last().is_some_and(dense));
            if ends(pieces.last()) {
                word = pieces.len();
            }
            // Measured with what is before it, so that the letters keep their distances.
            let before: String = pieces[first..].iter().map(|p| p.text.as_str()).collect();
            let right = sh.measure(&format!("{before}{}", one.text), size, WEIGHT, None).0;
            let bare = sh.measure(format!("{before}{}", one.text).trim_end(), size, WEIGHT, None).0;
            if bare > w && word > first {
                // The whole word goes to the next row, with the parts of it that are here already.
                turn(&mut pieces[first..word], view.0);
                let from = pieces[word..].first().map_or(x, |p| p.r.x - SIDE);
                (first, top) = (word, top + row);
                for p in &mut pieces[word..] {
                    p.r.x -= from;
                    p.r.y = top;
                }
                let before: String = pieces[first..].iter().map(|p| p.text.as_str()).collect();
                x = sh.measure(&before, size, WEIGHT, None).0;
                let right = sh.measure(&format!("{before}{}", one.text), size, WEIGHT, None).0;
                pieces.push(Piece { text: one.text.clone(), r: rect(SIDE + x, top, right - x, row), start: one.start, end: one.end });
                x = right;
                continue;
            }
            pieces.push(Piece { text: one.text.clone(), r: rect(SIDE + x, top, right - x, row), start: one.start, end: one.end });
            x = right;
        }
        turn(&mut pieces[first..], view.0);
        let h = top + row - y;
        verses.push(Verse { r: rect(0.0, y, view.0, h), start: l.start, pieces, rest: false, back });
        y += h + gap;
    }
    let total = y - gap + view.1 * (1.0 - EYE) - row / 2.0;
    Sheet { verses, size, view, total }
}
/// How far down the sheet has to be for a line to be where one looks.
pub fn place(s: &Sheet, at: Option<usize>) -> f32 {
    let Some(v) = s.verses.get(at.unwrap_or(0)) else { return 0.0 };
    (v.r.y + v.r.h / 2.0 - s.view.1 * EYE).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;

    fn song(text: &str, w: f32) -> Sheet {
        lay_out(&Gfx::fonts().unwrap(), &smooth_core::lyrics::read(text), 24.0, (w, 400.0))
    }
    #[test]
    fn words_stand_in_rows_that_fit() {
        let s = song("[00:01.00]some words that take more than one row here\n[00:05.00]short", 260.0);
        let v = &s.verses[0];
        assert!(v.r.h > 31.0 && s.verses[1].r.h == 31.0 && s.verses[1].r.y > v.r.bottom());
        for p in v.pieces.windows(2) {
            let same = p[0].r.y == p[1].r.y;
            assert!(if same { (p[1].r.x - p[0].r.right()).abs() < 0.1 } else { p[1].r.x == SIDE && p[1].r.y > p[0].r.y }, "{p:?}");
        }
        assert!(v.pieces.iter().all(|p| p.r.w > 0.0 && p.r.right() < 260.0 + 8.0));
        // The first line is where one looks before anything has moved, and the last one can get there.
        assert_eq!((place(&s, None), place(&s, Some(0)) > 0.0), (place(&s, Some(0)), true));
        assert!(place(&s, Some(1)) <= s.total - 400.0 + 0.5);
    }
    #[test]
    fn a_word_in_parts_stays_whole_and_some_scripts_run_the_other_way() {
        let s = song("[00:01.00]<00:01.00>a long be<00:02.00>gin<00:02.10>ning <00:03.00>end", 150.0);
        let y = |t: &str| s.verses[0].pieces.iter().find(|p| p.text.starts_with(t)).unwrap().r.y;
        assert_eq!(y("gin"), y("ning"));
        let s = song("[00:01.00]שלום עולם", 300.0);
        assert!(s.verses[0].back && s.verses[0].pieces[0].r.x > s.verses[0].pieces[1].r.x);
        // A silence is three dots.
        let s = song("[00:08.00]later", 300.0);
        assert!(s.verses[0].rest && s.verses[0].pieces.len() == 3 && s.verses[0].pieces[2].end == 8.0);
    }
}
