//! Newer versions of the programs that are installed, as winget and Scoop know of them.
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Winget,
    Scoop,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub name: String,
    pub id: String,
    pub now: String,
    pub next: String,
    pub from: From,
}
impl Update {
    /// What brings it up to date. `None`: what it is called has no place in a command.
    pub fn command(&self) -> Option<String> {
        let plain = !self.id.is_empty() && !self.id.starts_with('-') && self.id.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c));
        plain.then(|| match self.from {
            From::Winget => format!("winget upgrade --exact --id {}", self.id),
            From::Scoop => format!("scoop update {}", self.id),
        })
    }
}
/// What brings all of them up to date.
pub fn all(list: &[Update]) -> Option<String> {
    let has = |f: From| list.iter().any(|u| u.from == f);
    let lines: Vec<&str> = [(From::Winget, "winget upgrade --all"), (From::Scoop, "scoop update *")].into_iter().filter(|x| has(x.0)).map(|x| x.1).collect();
    (!lines.is_empty()).then(|| lines.join(" & "))
}

/// The tables of `winget upgrade`. The words in them are in the language of Windows, only their order is always the same:
/// name, id, version, available, source. The source is left out when there is only one.
pub fn winget(text: &str) -> Vec<Update> {
    let mut out: Vec<Update> = vec![];
    // How many columns the table has that is being read.
    let mut columns = None;
    let mut above = "";
    for l in text.lines() {
        // Whatever moved while it was looking is before the last return.
        let l = l.trim_end_matches('\r').rsplit('\r').find(|p| !p.trim().is_empty()).unwrap_or_default().trim();
        if l.len() > 20 && l.chars().all(|c| c == '-') {
            columns = Some(if above.split_whitespace().count() == 4 { 4 } else { 5 });
        } else if let Some(n) = columns {
            match row(l, n) {
                Some(u) if out.iter().all(|o| o.id != u.id) => out.push(u),
                Some(_) => {}
                None => columns = None,
            }
        }
        above = l;
    }
    out
}
fn row(l: &str, columns: usize) -> Option<Update> {
    let mut words: Vec<&str> = l.split_whitespace().collect();
    if columns == 5 {
        words.pop().filter(|s| s.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_'))?;
    }
    let number = |s: &str| s.chars().any(|c| c.is_ascii_digit());
    let next = words.pop().filter(|s| number(s))?;
    let now = words.pop()?;
    // "< 1.2": older than that, but nobody knows how old.
    if words.last() == Some(&"<") {
        words.pop();
    }
    let id = words.pop().filter(|s| s.len() > 2 && !s.contains('…'))?;
    (!words.is_empty()).then(|| Update { name: words.join(" "), id: id.into(), now: now.into(), next: next.into(), from: From::Winget })
}

/// Which bucket something came from, as its `install.json` has it.
pub fn bucket(info: &str) -> Option<String> {
    let name = serde_json::from_str::<Value>(info).ok()?["bucket"].as_str()?.to_string();
    (!name.is_empty() && !name.contains(['/', '\\', ':']) && name != "..").then_some(name)
}
/// What Scoop has installed, and what its bucket offers: the texts of both manifests.
pub fn scoop(app: &str, installed: &str, offered: &str) -> Option<Update> {
    let version = |t: &str| Some(serde_json::from_str::<Value>(t).ok()?["version"].as_str()?.to_string());
    let (now, next) = (version(installed)?, version(offered)?);
    (now != next && now != "nightly").then(|| Update { name: app.into(), id: app.into(), now, next, from: From::Scoop })
}

#[cfg(test)]
mod tests {
    use super::*;
    const TABLE: &str = "\r   - \r   \\ \rNombre                  Id                        Versión        Disponible   Origen\r\n\
--------------------------------------------------------------------------------------\r\n\
Android SDK Tools       Google.PlatformTools      37.0.3         37.0.4       winget\r\n\
Chromium                Hibbiki.Chromium          158.0.8127.108 159.0.8154.1 winget\r\n\
Old one                 Some.Old                  < 1.2          1.3          winget\r\n\
Cut                     Some.Very.Long…           1.0            1.1          winget\r\n\
12 mises à niveau disponibles.\r\n\
These need to be named:\r\n\
Name  Id  Version  Available  Source\r\n\
-------------------------------------\r\n\
Pinned App (User) Some.Pinned 1.0 2.0 winget\r\n";
    #[test]
    fn reads_the_tables() {
        let v = winget(&TABLE.replace("Cut                     Some.Very.Long…           1.0            1.1          winget\r\n", ""));
        assert_eq!(v.iter().map(|u| u.id.as_str()).collect::<Vec<_>>(), ["Google.PlatformTools", "Hibbiki.Chromium", "Some.Old", "Some.Pinned"]);
        assert_eq!((v[0].name.as_str(), v[0].now.as_str(), v[0].next.as_str()), ("Android SDK Tools", "37.0.3", "37.0.4"));
        assert_eq!((v[2].now.as_str(), v[3].name.as_str()), ("1.2", "Pinned App (User)"));
        // Without a source, and with nothing at all.
        let one = "Name  Id  Version  Available\n------------------------------\nApp X.App 1.0 2.0\n1 upgrades available.";
        assert_eq!(winget(one).len(), 1);
        assert!(winget("No installed package found.").is_empty() && winget("").is_empty());
    }
    #[test]
    fn only_plain_names_get_into_a_command() {
        let u = |id: &str, from| Update { name: "x".into(), id: id.into(), now: "1".into(), next: "2".into(), from };
        assert_eq!(u("Git.Git", From::Winget).command().unwrap(), "winget upgrade --exact --id Git.Git");
        assert_eq!(u("7zip", From::Scoop).command().unwrap(), "scoop update 7zip");
        for bad in ["a&calc", "a b", "", "-x", "a\"b", "a|b", "a%b%"] {
            assert_eq!(u(bad, From::Winget).command(), None);
        }
        assert_eq!(all(&[u("a", From::Winget), u("b", From::Scoop)]).unwrap(), "winget upgrade --all & scoop update *");
        assert_eq!(all(&[]), None);
    }
    #[test]
    fn scoop_is_behind_when_the_versions_differ() {
        assert_eq!(scoop("git", r#"{"version":"2.1"}"#, r#"{"version":"2.2"}"#).map(|u| (u.now, u.next)), Some(("2.1".into(), "2.2".into())));
        assert_eq!(scoop("git", r#"{"version":"2.2"}"#, r#"{"version":"2.2"}"#), None);
        assert_eq!(scoop("git", "no", r#"{"version":"2.2"}"#), None);
    }
}
