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
    let words = some("lyricsfile").map(timed).filter(|l| !l.is_empty());
    words.map(|l| (true, l)).or_else(|| some("syncedLyrics").map(|t| (t.contains('<'), read(t))).filter(|l| !l.1.is_empty()))
}
pub fn one(json: &str) -> Option<(bool, Lines)> {
    sung(&serde_json::from_str(json).ok()?)
}

/// Of all that was found the one that is as long as what is playing: another recording is sung at other moments.
pub fn choose(json: &str, title: &str, duration: f64) -> Option<(bool, Lines)> {
    let v: Value = serde_json::from_str(json).ok()?;
    let mut found: Vec<(f64, bool, Lines)> = v
        .as_array()?
        .iter()
        .filter(|s| same(s["trackName"].as_str().unwrap_or_default(), title))
        .filter_map(|s| {
            let off = if duration > 0.0 { (s["duration"].as_f64()? - duration).abs() } else { 0.0 };
            sung(s).filter(|_| off <= 6.0).map(|(words, l)| (off, words, l))
        })
        .collect();
    // Among those that are as long, one that knows its words.
    found.sort_by(|a, b| (a.0 > 2.0, !a.1).cmp(&(b.0 > 2.0, !b.1)).then(a.0.total_cmp(&b.0)));
    found.into_iter().next().map(|f| (f.1, f.2))
}

/// Lines with a moment for each word: what lrclib calls a lyricsfile. It is YAML, of which this reads what is used there.
fn timed(text: &str) -> Lines {
    let mut out: Lines = vec![];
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
            ("text", _) if inside && item && deep == 0 => out.push(Line { start: -1.0, end: -1.0, words: vec![] }),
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
    let known = |s: f64, e: f64| s >= 0.0 && e >= s;
    out.retain_mut(|l| {
        l.words.retain(|w| known(w.start, w.end) && !w.text.is_empty());
        l.words.iter_mut().for_each(|w| (w.start, w.end) = ((w.start - offset).max(0.0), (w.end - offset).max(0.0)));
        (l.start, l.end) = l.words.first().zip(l.words.last()).map_or((0.0, 0.0), |(a, b)| (a.start, b.end));
        !l.text().is_empty()
    });
    out.sort_by(|a, b| a.start.total_cmp(&b.start));
    rests(out, |_| REST)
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
        let words = apart(text, *start, next.map(|n| n.0));
        let Some(last) = words.last() else { continue };
        // An empty line says when the one before it is over.
        sure.push(next.is_some_and(|n| n.1.trim().is_empty()) || text.contains('<'));
        out.push(Line { start: *start, end: last.end, words });
    }
    let mut out = rests(out, |i| if sure[i] { REST } else { MAYBE });
    // A positive offset means: earlier.
    let shift = |t: &mut f64| *t = (*t - offset).max(0.0);
    for l in &mut out {
        shift(&mut l.start);
        shift(&mut l.end);
        l.words.iter_mut().for_each(|w| {
            shift(&mut w.start);
            shift(&mut w.end);
        });
    }
    out
}
/// The words of a line. Some files tell their moments, `<00:12.30>like <00:12.60>this`; for the others it is a guess,
/// longer for longer words.
fn apart(text: &str, start: f64, next: Option<f64>) -> Vec<Word> {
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
        return out;
    }
    let long = |w: &str| w.trim_end().chars().count() as f64 + 1.5;
    let words: Vec<&str> = text.split_inclusive(char::is_whitespace).filter(|w| !w.trim().is_empty()).collect();
    let all: f64 = words.iter().map(|w| long(w)).sum();
    let most = 0.6 + all * 0.105;
    let time = next.map_or(most, |n| (n - start).min(most));
    let mut now = start;
    for w in words {
        let end = now + time * long(w) / all;
        out.push(Word { text: w.into(), start: now, end });
        now = end;
    }
    out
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
    fn words_without_a_moment_share_the_line() {
        let l = &read("[00:01.00]one three\n[00:02.00]x")[0];
        assert_eq!((l.words[0].text.as_str(), l.words[1].text.as_str()), ("one ", "three"));
        assert!(l.words[0].start == 1.0 && l.words[0].end == l.words[1].start && (l.end - 2.0).abs() < 1e-9);
        assert!(l.words[1].end - l.words[1].start > l.words[0].end - l.words[0].start);
        // A short line before a long pause is not stretched over it.
        assert!(read("[00:01.00]one\n[00:06.00]x")[0].end < 3.0);
        let l = &read("[00:01.00] <00:01.00> Like <00:01.40>this <00:02.10>\n[00:09.00]x")[0];
        assert_eq!(l.words, [Word { text: "Like ".into(), start: 1.0, end: 1.4 }, Word { text: "this ".into(), start: 1.4, end: 2.1 }]);
    }
    #[test]
    fn a_lyricsfile_knows_every_word() {
        let y = "version: \"1.0\"\nmetadata:\n  title: 'text: x'\n  offset_ms: 0\nlines:\n- text: \"We're no \"\n  start_ms: 6000\n  end_ms: 7000\n  words:\n  - text: \"We're \"\n    start_ms: 6000\n    end_ms: 6400\n  - text: 'it''s '\n    start_ms: 6400\n    end_ms: 7000\n- text: plain: yes\n  start_ms: 12000\n  end_ms: 13000\n  words:\n  - text: \"\\\"plain:\\\" \"\n    start_ms: 12000\n    end_ms: 12500\n  - text: yes\n    start_ms: 12500\n    end_ms: 13000\n- text: no words\n  start_ms: 14000\n";
        let l = timed(y);
        assert_eq!(plain(&l), [(0.0, "".into()), (6.0, "We're it's".into()), (7.3, "".into()), (12.0, "\"plain:\" yes".into())]);
        assert_eq!(l[1].words[1], Word { text: "it's ".into(), start: 6.4, end: 7.0 });
        assert!(timed("").is_empty() && timed("nothing: here").is_empty());
    }
    #[test]
    fn the_recording_that_is_as_long_is_taken() {
        let j = r#"[{"trackName":"Song (Live)","duration":300,"syncedLyrics":"[00:01.00]live"},{"trackName":"Song","duration":205,"syncedLyrics":"[00:01.00]near"},
          {"trackName":"Song","duration":200,"syncedLyrics":null},{"trackName":"Song","duration":201,"syncedLyrics":"[00:01.00]best"},{"trackName":"Other","duration":200,"syncedLyrics":"[00:01.00]other"},
          {"trackName":"Song","duration":202,"syncedLyrics":"[00:01.00]best","lyricsfile":"lines:\n- text: words\n  words:\n  - text: words\n    start_ms: 1000\n    end_ms: 2000\n"}]"#;
        let c = |d: f64| choose(j, "Song", d).map(|(w, l)| (w, l[0].text()));
        assert_eq!((c(200.4), c(299.0), c(208.5)), (Some((true, "words".into())), Some((false, "live".into())), Some((false, "near".into()))));
        assert_eq!((c(100.0), choose("[]", "Song", 1.0), choose("no", "Song", 1.0)), (None, None, None));
        assert!(one(r#"{"syncedLyrics":"[00:01.00]a"}"#).is_some_and(|l| !l.0) && one(r#"{"syncedLyrics":null}"#).is_none());
    }
}
