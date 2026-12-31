//! Short words that become longer texts: `;mail` typed anywhere, or `!mail` in Start.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snippet {
    /// What is typed.
    pub key: String,
    /// What it becomes, see `fill`.
    pub text: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snippets {
    /// While typing in any program, and not only from Start.
    pub expand: bool,
    pub list: Vec<Snippet>,
}
impl Default for Snippets {
    fn default() -> Self {
        Self { expand: true, list: vec![] }
    }
}
impl Snippets {
    /// Room for everybody, and for a file that somebody has filled with nonsense.
    pub const MOST: usize = 200;
    pub fn tidy(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.list.retain_mut(|s| {
            s.key = s.key.trim().into();
            usable(&s.key) && !s.text.is_empty() && seen.insert(s.key.clone())
        });
        self.list.truncate(Self::MOST);
    }
    /// A new one, or in the place of the one with this number. False if it cannot be typed.
    pub fn put(&mut self, at: Option<usize>, key: &str, text: &str) -> bool {
        let key = key.trim();
        if !usable(key) || text.trim().is_empty() || self.list.iter().enumerate().any(|(i, s)| s.key == key && Some(i) != at) {
            return false;
        }
        let s = Snippet { key: key.into(), text: text.into() };
        match at.filter(|i| *i < self.list.len()) {
            Some(i) => self.list[i] = s,
            None if self.list.len() < Self::MOST => self.list.push(s),
            None => return false,
        }
        true
    }
}
/// One word, and long enough not to be typed by accident all the time.
pub fn usable(key: &str) -> bool {
    (2..=32).contains(&key.chars().count()) && !key.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// `{date}`, `{time}`, `{clipboard}` and `{enter}` become what they stand for. Anything else in braces stays.
pub fn fill(text: &str, date: &str, time: &str, clipboard: impl FnOnce() -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut rest, mut clipboard, mut copied) = (text, Some(clipboard), None);
    while let Some(at) = rest.find('{') {
        out += &rest[..at];
        rest = &rest[at..];
        let Some(end) = rest.find('}') else { break };
        match rest[1..end].to_lowercase().as_str() {
            "date" => out += date,
            "time" => out += time,
            "enter" => out.push('\n'),
            "clipboard" => out += copied.get_or_insert_with(|| clipboard.take().map(|f| f()).unwrap_or_default()),
            _ => {
                // The next one may begin within: `{a {date}`.
                out.push('{');
                rest = &rest[1..];
                continue;
            }
        }
        rest = &rest[end + 1..];
    }
    (out + rest).replace("\r\n", "\n")
}

/// The last letters that were typed, no more of them than the longest word has, and only in memory.
#[derive(Default)]
pub struct Typed {
    keys: Vec<Vec<char>>,
    last: Vec<char>,
    room: usize,
}
impl Typed {
    pub fn new(keys: impl Iterator<Item = String>) -> Typed {
        let keys: Vec<Vec<char>> = keys.map(|k| k.chars().collect()).collect();
        // One more: the letter before the word counts, too.
        let room = keys.iter().map(|k| k.len() + 1).max().unwrap_or(0);
        Typed { keys, last: vec![], room }
    }
    pub fn forget(&mut self) {
        // Not only out of reach: gone.
        self.last.fill('\0');
        self.last.clear();
    }
    pub fn back(&mut self) {
        self.last.pop();
    }
    /// The number of the word that this letter completes. Of two that end alike, the longer one.
    pub fn letter(&mut self, c: char) -> Option<usize> {
        if self.room == 0 {
            return None;
        }
        if self.last.len() == self.room {
            self.last.remove(0);
        }
        self.last.push(c);
        let hit = self.keys.iter().enumerate().filter(|(_, k)| {
            self.last.ends_with(k) && {
                // `;mail` begins wherever it likes, `mail` only where a word does.
                let before = self.last.len().checked_sub(k.len() + 1).map(|i| self.last[i]);
                !k[0].is_alphanumeric() || before.is_none_or(|c| !c.is_alphanumeric())
            }
        });
        let hit = hit.max_by_key(|(_, k)| k.len()).map(|(i, _)| i);
        if hit.is_some() {
            self.forget();
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words_are_found_as_they_are_typed() {
        let mut t = Typed::new([";mail", "dir", ";m2", "2;m2"].into_iter().map(String::from));
        let mut run = |s: &str| s.chars().filter_map(|c| if c == '<' { t.back(); None } else if c == '|' { t.forget(); None } else { t.letter(c) }).collect::<Vec<_>>();
        assert_eq!(run("hola ;mail"), [0]);
        assert_eq!(run("x;mail"), [0]);
        assert_eq!(run(";maik<l"), [0]);
        assert_eq!(run(";ma|il"), [0; 0]);
        assert_eq!(run(" dir"), [1]);
        assert_eq!(run("|dir"), [1]);
        assert_eq!(run("subdir "), [0; 0]);
        assert_eq!(run("|2;m2"), [3]);
        assert_eq!(run("|;MAIL"), [0; 0]);
        // Nothing is kept beyond the longest one.
        run("a long sentence without any of them");
        assert_eq!(t.last.len(), 6);
        assert_eq!(Typed::new(std::iter::empty()).letter('a'), None);
    }
    #[test]
    fn braces_stand_for_something() {
        let f = |s: &str| fill(s, "30/12/2026", "21:05", || "copied".into());
        assert_eq!(f("Hoy {date}, {TIME}.{enter}{clipboard} {clipboard}"), "Hoy 30/12/2026, 21:05.\ncopied copied");
        assert_eq!(f("{x} {a {date} { b"), "{x} {a 30/12/2026 { b");
        assert_eq!(fill("nothing", "", "", || panic!("not asked for")), "nothing");
    }
    #[test]
    fn only_what_can_be_typed_is_kept() {
        let mut s = Snippets::default();
        assert!(s.put(None, " ;a ", "one"));
        assert!(!s.put(None, ";a", "again") && !s.put(None, "x", "short") && !s.put(None, "a b", "two words") && !s.put(None, ";b", " "));
        assert!(s.put(Some(0), ";a", "other") && s.put(None, ";b", "two"));
        assert_eq!(s.list.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["other", "two"]);
        assert!(!s.put(Some(1), ";a", "taken"));
        s.list.push(Snippet { key: ";b".into(), text: "twice".into() });
        s.list.push(Snippet { key: "a b".into(), text: "no".into() });
        s.tidy();
        assert_eq!(s.list.len(), 2);
    }
}
