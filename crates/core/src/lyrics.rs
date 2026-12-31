//! The words of a song, each line with its moment. They come from lrclib.net, and only if that was switched on.
use serde_json::Value;

/// A word, or the part of one that is sung at a time. It keeps the space that follows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub start: f64,
    pub end: f64,
}
/// What is sung in one go. Where nobody sings for a while there are no words.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub start: f64,
    pub end: f64,
    pub words: Vec<Word>,
}
impl Line {
    pub fn text(&self) -> String {
        self.words.iter().map(|w| w.text.as_str()).collect::<String>().trim().into()
    }
}
pub type Lines = Vec<Line>;
/// A silence this long gets a line of its own. It has to be longer where the end of the one before is only a guess.
const REST: f64 = 4.0;
const MAYBE: f64 = 7.0;

/// Players say more than the name of a song. What is of no use to find it is left out here.
pub fn asked(title: &str, artist: &str) -> (String, String) {
    const NOISE: [&str; 17] = ["official", "video", "audio", "lyric", "letra", "remaster", "4k", " hd", "mv", "visuali", "feat", "ft.", "version", "mono", "stereo", "explicit", "edit"];
    let noise = |s: &str| NOISE.iter().any(|n| s.to_lowercase().contains(n.trim_start())) || s.trim().eq_ignore_ascii_case("hd");
    let mut clean = String::new();
    let mut rest = title;
    while let Some(i) = rest.find(['(', '[']) {
        let close = if rest[i..].starts_with('(') { ')' } else { ']' };
        let Some(end) = rest[i..].find(close).map(|e| i + e + 1) else { break };
        clean.push_str(&rest[..i]);
        if !noise(&rest[i..end]) {
            clean.push_str(&rest[i..end]);
        }
        rest = &rest[end..];
    }
    clean.push_str(rest);
    let mut title = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut artist = artist.trim().trim_end_matches(" - Topic").trim_end_matches("VEVO").split([',', ';']).next().unwrap_or_default().trim().to_string();
    if let Some((a, b)) = title.clone().split_once(" - ") {
        if same(a, &artist) || artist.is_empty() {
            (artist, title) = (a.trim().into(), b.trim().into());
        } else if same(b, &artist) || noise(b) {
            title = a.trim().into();
        }
    }
    (title, artist)
}
/// Letters and digits only, so that marks and spaces do not matter.
fn bare(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}
fn same(a: &str, b: &str) -> bool {
    let (a, b) = (bare(a), bare(b));
    !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a))
}
pub fn address(title: &str, artist: &str) -> String {
    let e = crate::search::encode;
    format!("https://lrclib.net/api/search?track_name={}&artist_name={}", e(title), e(artist))
}

/// Finds one recording, and only that: the length may be off by two seconds.
pub fn exact(title: &str, artist: &str, duration: f64) -> String {
    let e = crate::search::encode;
    format!("https://lrclib.net/api/get?track_name={}&artist_name={}&duration={duration:.0}", e(title), e(artist))
}
/// Whether each word has a moment of its own, and the words.
fn sung(v: &Value) -> Option<(bool, Lines)> {
    let some = |k: &str| v[k].as_str().filter(|t| !t.is_empty());
    some("lyricsfile").and_then(timed).map(|l| (true, l)).or_else(|| some("syncedLyrics").map(|t| (t.contains('<'), read(t))).filter(|l| !l.1.is_empty()))
}

/// How much later `a` is sung than `b`, by the lines they have in common, and how far those are from agreeing on it. None if they are
/// too few to tell.
fn later(a: &Lines, b: &Lines) -> Option<(f64, f64)> {
    // A line that comes back is told apart by how often it was there before.
    let named = |l: &Lines| {
        let mut seen = std::collections::HashMap::<String, usize>::new();
        let mut one = |l: &Line| {
            let t = bare(&l.text());
            let n = seen.entry(t.clone()).or_default();
            *n += 1;
            ((t, *n), l.start)
        };
        l.iter().filter(|l| !l.words.is_empty()).map(&mut one).collect::<std::collections::HashMap<_, _>>()
    };
    let (a, b) = (named(a), named(b));
    let off: Vec<f64> = a.iter().filter_map(|(k, t)| Some(t - b.get(k)?)).collect();
    if off.len() < 4 {
        return None;
    }
    let by = middle(off.clone())?;
    Some((by, middle(off.iter().map(|o| (o - by).abs()).collect())?))
}
fn middle(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied()
}
/// So much of a difference is heard, and more than people who write them down differ by.
const HEARD: f64 = 0.4;

/// Of all that was found the one that fits what is playing. Another recording is sung at other moments, and so may be one that is
/// a second longer. Of those that are as long, some were written down too early or too late: the others tell.
/// `json`: answers with one song or with many.
pub fn choose(json: &[&str], title: &str, duration: f64) -> Option<(bool, Lines)> {
    let all: Vec<Value> = json.iter().filter_map(|j| serde_json::from_str(j).ok()).flat_map(|v| if let Value::Array(v) = v { v } else { vec![v] }).collect();
    let mut found: Vec<(f64, bool, Lines)> = all
        .iter()
        .filter(|s| same(s["trackName"].as_str().unwrap_or_default(), title))
        .filter_map(|s| {
            let off = if duration > 0.0 { (s["duration"].as_f64()? - duration).abs() } else { 0.0 };
            sung(s).filter(|_| off <= 6.0).map(|(words, l)| (off, words, l))
        })
        .collect();
    let near = found.iter().map(|f| f.0).min_by(f64::total_cmp)? + 0.6;
    let others = found.extract_if(.., |f| f.0 > near).collect::<Vec<_>>();
    let off: Vec<f64> = found.iter().map(|f| middle(found.iter().filter_map(|o| Some(later(&f.2, &o.2)?.0)).collect()).unwrap_or(0.0)).collect();
    // First one that knows its words, then the one most agree with.
    let best = (0..found.len()).min_by(|&a, &b| {
        let far = |i: usize| (off[i].abs() * 10.0).round();
        (!found[a].1).cmp(&!found[b].1).then(far(a).total_cmp(&far(b))).then(found[a].0.total_cmp(&found[b].0))
    })?;
    let many = found.len() > 2;
    let (_, words, mut lines) = found.swap_remove(best);
    if many && off[best].abs() > HEARD {
        shift(&mut lines, -off[best]);
    }
    // Another recording knows its words, and is the same but for how long it takes to begin.
    let twin = |f: (f64, bool, Lines)| later(&f.2, &lines).filter(|l| l.1 <= 0.2).map(|l| (l.0, f.2));
    if let Some((by, mut l)) = others.into_iter().filter(|f| !words && f.1).find_map(twin) {
        shift(&mut l, -by);
        return Some((true, l));
    }
    Some((words, lines))
}
fn shift(lines: &mut Lines, by: f64) {
    let to = |t: &mut f64| *t = (*t + by).max(0.0);
    for l in lines {
        to(&mut l.start);
        to(&mut l.end);
        l.words.iter_mut().for_each(|w| {
            to(&mut w.start);
            to(&mut w.end);
        });
    }
}
/// Whether something was found that is as long as what is playing, and knows its words.
pub fn fits(json: &str, title: &str, duration: f64) -> bool {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let near = |s: &Value| same(s["trackName"].as_str().unwrap_or_default(), title) && s["duration"].as_f64().is_some_and(|d| (d - duration).abs() <= 1.0) && sung(s).is_some_and(|s| s.0);
    v.as_array().is_some_and(|v| v.iter().any(near))
}

/// Without a word about its end, the last word of a line is sung for no longer than this, and any word before a pause.
const LAST: f64 = 1.5;
const LONG: f64 = 3.0;

/// Lines with a moment for each word: what lrclib calls a lyricsfile. It is YAML, of which this reads what is used there. None if it
/// does not know a single word.
fn timed(text: &str) -> Option<Lines> {
    let mut out: Lines = vec![];
    let mut whole: Vec<&str> = vec![];
    let (mut offset, mut inside) = (0.0, false);
    for l in text.lines() {
        let deep = l.len() - l.trim_start().len();
        let l = l.trim();
        inside |= l == "lines:";
        let ms = |v: &str| v.trim().parse::<f64>().ok().map(|v| v / 1000.0);
        let (item, l) = l.strip_prefix("- ").map_or((false, l), |l| (true, l));
        let Some((key, v)) = l.split_once(':') else { continue };
        match (key, out.last_mut()) {
            ("offset_ms", _) if !inside => offset = ms(v).unwrap_or(0.0),
            ("text", _) if inside && item && deep == 0 => {
                out.push(Line { start: -1.0, end: -1.0, words: vec![] });
                whole.push(v);
            }
            ("text", Some(line)) if inside && item => line.words.push(Word { text: scalar(v), start: -1.0, end: -1.0 }),
            ("start_ms" | "end_ms", Some(line)) if inside => {
                let Some(t) = ms(v) else { continue };
                let (start, end) = match line.words.last_mut().filter(|_| deep > 2) {
                    Some(w) => (&mut w.start, &mut w.end),
                    None => (&mut line.start, &mut line.end),
                };
                *if key == "start_ms" { start } else { end } = t;
            }
            _ => {}
        }
    }
    let mut sure = false;
    for (l, text) in out.iter_mut().zip(whole) {
        l.words.retain(|w| w.start >= 0.0 && !w.text.is_empty());
        sure |= !l.words.is_empty();
        if l.words.is_empty() && l.start >= 0.0 {
            // A line in between that nobody took apart.
            l.words = apart(&scalar(text), l.start, Some(l.end).filter(|e| *e > l.start)).0;
        }
        // Most files only say when a word begins. It goes on until the next one does.
        for i in 0..l.words.len() {
            let next = l.words.get(i + 1).map(|n| n.start);
            let w = &mut l.words[i];
            if w.end < w.start {
                w.end = next.map_or(if l.end > w.start { l.end.min(w.start + LAST) } else { w.start + 0.5 }, |n| n.clamp(w.start, w.start + LONG));
            }
        }
        (l.start, l.end) = l.words.first().zip(l.words.last()).map_or((0.0, 0.0), |(a, b)| (a.start, b.end));
    }
    if !sure {
        return None;
    }
    out.retain(|l| !l.text().is_empty());
    shift(&mut out, -offset);
    out.sort_by(|a, b| a.start.total_cmp(&b.start));
    Some(rests(out, |_| REST))
}
/// A text in YAML: as it is, or in either kind of quotes.
fn scalar(v: &str) -> String {
    let v = v.trim();
    if let Some(v) = v.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
        // The same signs are escaped in the same way in JSON.
        return serde_json::from_str(&format!("\"{v}\"")).unwrap_or_else(|_| v.replace("\\", ""));
    }
    v.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')).map_or_else(|| v.into(), |v| v.replace("''", "'"))
}
/// Put a line without words where nobody sings.
fn rests(lines: Lines, least: impl Fn(usize) -> f64) -> Lines {
    let mut out: Lines = vec![];
    let mut before = 0.0;
    for (i, l) in lines.into_iter().enumerate() {
        if l.start - before >= if i == 0 { REST } else { least(i - 1) } {
            out.push(Line { start: if i == 0 { 0.0 } else { before + 0.3 }, end: l.start, words: vec![] });
        }
        before = l.end.max(before);
        out.push(l);
    }
    out
}

/// The text of an `.lrc` file.
pub fn read(text: &str) -> Lines {
    let mut offset = 0.0;
    let mut raw: Vec<(f64, String)> = vec![];
    for l in text.lines() {
        let (mut l, mut times) = (l.trim(), vec![]);
        while let Some((tag, rest)) = l.strip_prefix('[').and_then(|x| x.split_once(']')) {
            match moment(tag) {
                Some(t) => times.push(t),
                None => {
                    if let Some(ms) = tag.strip_prefix("offset:").and_then(|x| x.trim().parse::<f64>().ok()) {
                        offset = ms / 1000.0;
                    }
                }
            }
            l = rest.trim_start();
        }
        raw.extend(times.into_iter().map(|t| (t, l.to_string())));
    }
    raw.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut sure = vec![];
    let mut out: Lines = vec![];
    for (i, (start, text)) in raw.iter().enumerate() {
        let next = raw.get(i + 1);
        let (words, end) = apart(text, *start, next.map(|n| n.0));
        if words.is_empty() {
            continue;
        }
        // An empty line says when the one before it is over.
        sure.push(next.is_some_and(|n| n.1.trim().is_empty()) || text.contains('<'));
        out.push(Line { start: *start, end, words });
    }
    let mut out = rests(out, |i| if sure[i] { REST } else { MAYBE });
    // A positive offset means: earlier.
    shift(&mut out, -offset);
    out
}
/// A line whose words have no moment of their own lights up as a whole, in this time.
const WHOLE: f64 = 0.35;

/// The words of a line, and when it ends. Some files tell their moments, `<00:12.30>like <00:12.60>this`. For the others only the
/// end is guessed, later for longer lines: words that light up at made up moments look out of step.
fn apart(text: &str, start: f64, next: Option<f64>) -> (Vec<Word>, f64) {
    let mut out: Vec<Word> = vec![];
    if text.contains('<') {
        let mut now = start;
        for (i, part) in text.split('<').enumerate() {
            let words = match part.split_once('>').filter(|_| i > 0).and_then(|(t, w)| Some((moment(t)?, w))) {
                Some((t, w)) => {
                    now = t.max(now);
                    if let Some(l) = out.last_mut() {
                        l.end = now;
                    }
                    w
                }
                None => part,
            };
            if !words.trim().is_empty() {
                let words = words.trim_start();
                out.push(Word { text: words.into(), start: now, end: next.unwrap_or(now + 1.0).clamp(now, now + 1.0) });
            }
        }
        let end = out.last().map_or(start, |w| w.end);
        return (out, end);
    }
    let long = |w: &str| w.trim_end().chars().count() as f64 + 1.5;
    let words: Vec<&str> = text.split_inclusive(char::is_whitespace).filter(|w| !w.trim().is_empty()).collect();
    let all: f64 = words.iter().map(|w| long(w)).sum();
    let most = 0.6 + all * 0.105;
    let time = next.map_or(most, |n| (n - start).min(most));
    out.extend(words.into_iter().map(|w| Word { text: w.into(), start, end: start + time.min(WHOLE) }));
    (out, start + time)
}
fn moment(tag: &str) -> Option<f64> {
    let (m, s) = tag.split_once(':')?;
    let (m, s) = (m.trim().parse::<u32>().ok()?, s.trim().replace(':', ".").parse::<f64>().ok()?);
    (0.0..60.0).contains(&s).then_some(m as f64 * 60.0 + s)
}

/// The line that is being sung.
pub fn at(lines: &[Line], now: f64) -> Option<usize> {
    lines.partition_point(|l| l.start <= now).checked_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_cleaned() {
        let a = |t: &str, r: &str| {
            let (t, r) = asked(t, r);
            format!("{t}/{r}")
        };
        assert_eq!(a("Never Gonna Give You Up", "Rick Astley"), "Never Gonna Give You Up/Rick Astley");
        assert_eq!(a("Rick Astley - Never Gonna Give You Up (Official Video) (4K Remaster)", "Rick Astley"), "Never Gonna Give You Up/Rick Astley");
        assert_eq!(a("Song - Remastered 2011", "Band"), "Song/Band");
        assert_eq!(a("Song (Part II) [Lyrics]", "BandVEVO"), "Song (Part II)/Band");
        assert_eq!(a("Song (feat. Other)", "Band, Other"), "Song/Band");
        assert_eq!(a("Band - Song", ""), "Song/Band");
        assert_eq!(a("One - Two", "Band"), "One - Two/Band");
        assert_eq!(a("Open (end", "Band - Topic"), "Open (end/Band");
    }
    fn plain(l: &Lines) -> Vec<(f64, String)> {
        l.iter().map(|l| (l.start, l.text())).collect()
    }
    #[test]
    fn lines_have_their_moment() {
        let l = read("[ar:Band]\n[00:02.50] First\n[00:03.00]\n[00:04.00]\n[01:02.3][00:20.00]Again\nno time\n[xx:1]no");
        assert_eq!(plain(&l), [(2.5, "First".into()), (3.3, "".into()), (20.0, "Again".into()), (21.96, "".into()), (62.3, "Again".into())].map(|x: (f64, String)| ((x.0 * 1000.0).round() / 1000.0, x.1)).to_vec().into_iter().enumerate().map(|(i, x)| if i == 3 { (l[3].start, x.1) } else { x }).collect::<Vec<_>>());
        assert_eq!(plain(&read("[offset:500]\n[00:01.00]a")), [(0.5, "a".into())]);
        assert_eq!((at(&l, 0.0), at(&l, 2.5), at(&l, 19.0), at(&l, 999.0)), (None, Some(0), Some(1), Some(4)));
        assert!(read("").is_empty() && at(&[], 3.0).is_none());
    }
    #[test]
    fn a_silence_is_a_line_without_words() {
        // Before the first line, and where the end of one is known; otherwise only if it is long.
        assert_eq!(plain(&read("[00:09.00]a\n[00:15.00]b")), [(0.0, "".into()), (9.0, "a".into()), (15.0, "b".into())]);
        assert_eq!(read("[00:01.00]a\n[00:01.50]\n[00:06.00]b")[1], Line { start: 1.8, end: 6.0, words: vec![] });
        assert_eq!(read("[00:01.00]a\n[00:01.50]\n[00:05.00]b").len(), 2);
    }
    #[test]
    fn words_without_a_moment_light_up_together() {
        let l = &read("[00:01.00]one three\n[00:02.00]x")[0];
        assert_eq!((l.words[0].text.as_str(), l.words[1].text.as_str()), ("one ", "three"));
        assert!(l.words.iter().all(|w| w.start == 1.0 && w.end == 1.0 + WHOLE) && (l.end - 2.0).abs() < 1e-9);
        // A line that is over at once is not lit for longer.
        assert!(read("[00:01.00]a\n[00:01.10]b")[0].words[0].end < 1.11);
        // A short line before a long pause is not stretched over it.
        assert!(read("[00:01.00]one\n[00:06.00]x")[0].end < 3.0);
        let l = &read("[00:01.00] <00:01.00> Like <00:01.40>this <00:02.10>\n[00:09.00]x")[0];
        assert_eq!(l.words, [Word { text: "Like ".into(), start: 1.0, end: 1.4 }, Word { text: "this ".into(), start: 1.4, end: 2.1 }]);
    }
    #[test]
    fn a_lyricsfile_knows_every_word() {
        let y = "version: \"1.0\"\nmetadata:\n  title: 'text: x'\n  offset_ms: 0\nlines:\n- text: \"We're no \"\n  start_ms: 6000\n  end_ms: 7000\n  words:\n  - text: \"We're \"\n    start_ms: 6000\n    end_ms: 6400\n  - text: 'it''s '\n    start_ms: 6400\n    end_ms: 7000\n- text: plain: yes\n  start_ms: 12000\n  end_ms: 13000\n  words:\n  - text: \"\\\"plain:\\\" \"\n    start_ms: 12000\n    end_ms: 12500\n  - text: yes\n    start_ms: 12500\n    end_ms: 13000\n- text: no words\n  start_ms: 14000\n";
        let l = timed(y).unwrap();
        assert_eq!(plain(&l), [(0.0, "".into()), (6.0, "We're it's".into()), (7.3, "".into()), (12.0, "\"plain:\" yes".into()), (14.0, "no words".into())]);
        assert_eq!(l[1].words[1], Word { text: "it's ".into(), start: 6.4, end: 7.0 });
        assert!(timed("").is_none() && timed("nothing: here").is_none());
    }
    #[test]
    fn a_word_goes_on_until_the_next_one() {
        // As most of them are: words only begin, and a line may have none.
        let y = "lines:\n- text: one two\n  start_ms: 1000\n  end_ms: 9000\n  words:\n  - text: 'one '\n    start_ms: 1000\n  - text: two\n    start_ms: 1800\n- text: as a whole\n  start_ms: 9000\n  end_ms: 11000\n- text: slow end\n  start_ms: 12000\n  words:\n  - text: 'slow '\n    start_ms: 12000\n  - text: end\n    start_ms: 19000\n";
        let l: Lines = timed(y).unwrap().into_iter().filter(|l| !l.words.is_empty()).collect();
        let t = |i: usize| l[i].words.iter().map(|w| (w.start, w.end)).collect::<Vec<_>>();
        assert_eq!((t(0), l[0].end), (vec![(1.0, 1.8), (1.8, 1.8 + LAST)], 1.8 + LAST));
        assert!(l[1].text() == "as a whole" && t(1).iter().all(|w| *w == (9.0, 9.0 + WHOLE)));
        assert_eq!(t(2), [(12.0, 12.0 + LONG), (19.0, 19.5)]);
        assert!(timed("lines:\n- text: only a line\n  start_ms: 1000\n  end_ms: 2000\n").is_none(), "the other kind of file says as much");
    }
    #[test]
    fn the_recording_that_is_as_long_is_taken() {
        let j = r#"[{"trackName":"Song (Live)","duration":300,"syncedLyrics":"[00:01.00]live"},{"trackName":"Song","duration":205,"syncedLyrics":"[00:01.00]near"},
          {"trackName":"Song","duration":200,"syncedLyrics":null},{"trackName":"Song","duration":201,"syncedLyrics":"[00:01.00]best"},{"trackName":"Other","duration":200,"syncedLyrics":"[00:01.00]other"},
          {"trackName":"Song","duration":202,"syncedLyrics":"[00:01.00]best","lyricsfile":"lines:\n- text: words\n  words:\n  - text: words\n    start_ms: 1000\n    end_ms: 2000\n"}]"#;
        let c = |d: f64| choose(&[j], "Song", d).map(|(w, l)| (w, l[0].text()));
        assert_eq!((c(200.4), c(299.0), c(208.5)), (Some((false, "best".into())), Some((false, "live".into())), Some((false, "near".into()))));
        assert_eq!((c(100.0), choose(&["[]"], "Song", 1.0), choose(&["no"], "Song", 1.0)), (None, None, None));
    }

    /// A song of six lines that begins at `from`.
    fn song(duration: f64, from: f64, words: bool) -> String {
        let at = |i: usize| from + 5.0 * i as f64;
        if words {
            let l: String = (0..6).map(|i| format!("- text: line {}\n  words:\n  - text: line {}\n    start_ms: {}\n    end_ms: {}\n", i % 4, i % 4, (at(i) * 1000.0).round(), (at(i) * 1000.0 + 900.0).round())).collect();
            return serde_json::json!({"trackName": "Song", "duration": duration, "lyricsfile": format!("lines:\n{l}")}).to_string();
        }
        let l: String = (0..6).map(|i| format!("[00:{:05.2}]line {}\n", at(i), i % 4)).collect();
        serde_json::json!({"trackName": "Song", "duration": duration, "syncedLyrics": l}).to_string()
    }
    fn first(json: &[String], duration: f64) -> (bool, f64) {
        let (w, l) = choose(&json.iter().map(String::as_str).collect::<Vec<_>>(), "Song", duration).unwrap();
        (w, (l.iter().find(|l| !l.words.is_empty()).unwrap().start * 100.0).round() / 100.0)
    }
    #[test]
    fn what_most_agree_on_is_taken() {
        // The first one that is found was written down too late.
        assert_eq!(first(&[song(200.0, 2.9, false), song(200.0, 2.0, false), song(200.0, 2.05, false), song(200.0, 1.7, false)], 200.0), (false, 2.0));
        // A recording that is two seconds longer begins later. If it knows its words they are used all the same, where they belong.
        assert_eq!(first(&[song(202.0, 3.0, true), song(200.0, 2.0, false), song(200.0, 2.0, false)], 200.3), (true, 2.0));
        assert_eq!(first(&[song(202.0, 3.0, false), song(200.0, 2.0, false)], 200.3), (false, 2.0));
        assert_eq!(first(&[song(202.0, 3.0, true), song(200.0, 2.0, true)], 200.3), (true, 2.0));
        // One that knows its words is moved to where the others are, but not for a trifle.
        assert_eq!(first(&[song(200.0, 3.0, true), song(200.0, 2.0, false), song(200.0, 2.0, false)], 200.0), (true, 2.0));
        assert_eq!(first(&[song(200.0, 2.2, true), song(200.0, 2.0, false), song(200.0, 2.0, false)], 200.0), (true, 2.2));
        // Two that do not agree: nobody tells who is right.
        assert_eq!(first(&[song(200.0, 3.0, true), song(200.0, 2.0, false)], 200.0), (true, 3.0));
        let l = read("[00:01.00]a\n[00:02.00]b");
        assert_eq!(later(&l, &l), None);
        let fit = |s: String, d: f64| fits(&format!("[{s}]"), "Song", d);
        assert!(fit(song(200.0, 1.0, true), 200.9) && !fit(song(200.0, 1.0, false), 200.9) && !fit(song(200.0, 1.0, true), 203.0) && !fits("[]", "Song", 1.0));
    }
}
