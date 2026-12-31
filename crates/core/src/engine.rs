//! What Wallpaper Engine writes into its files: which wallpaper is on a screen, and what each of them is called.
use serde_json::Value;

/// The file of the wallpaper on that screen, as its settings have it. They are kept for each user of the computer, and
/// the screens are called `Monitor0` or by what Windows calls them.
pub fn chosen(config: &str, user: &str, screen: usize) -> Option<String> {
    let v: Value = serde_json::from_str(config).ok()?;
    let of = |u: &Value| u["general"]["wallpaperconfig"]["selectedwallpapers"].as_object().cloned();
    let own = v.as_object()?.iter().find(|(k, _)| k.eq_ignore_ascii_case(user)).and_then(|(_, u)| of(u));
    let all = own.or_else(|| v.as_object()?.values().find_map(of))?;
    let one = all.get(&format!("Monitor{screen}")).or_else(|| all.values().nth(screen)).or_else(|| all.values().next())?;
    one["file"].as_str().filter(|f| !f.is_empty()).map(|f| f.replace('/', "\\"))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Project {
    pub title: String,
    /// The name of a picture beside it.
    pub preview: String,
}
pub fn project(json: &str) -> Option<Project> {
    let v: Value = serde_json::from_str(json.trim_start_matches('\u{feff}')).ok()?;
    let text = |k: &str| v[k].as_str().unwrap_or_default().trim().to_string();
    // A name and not a way to somewhere else.
    let preview = Some(text("preview")).filter(|p| !p.is_empty() && !p.contains(['/', '\\', ':']))?;
    Some(Project { title: text("title"), preview })
}

#[cfg(test)]
mod tests {
    use super::*;
    const CONFIG: &str = r#"{"?installdirectory":"C:/we","ana":{"general":{"browser":{},"wallpaperconfig":{"selectedwallpapers":{
        "Monitor0":{"file":"C:/we/431960/12/scene.pkg"},"Monitor1":{"file":"C:/we/431960/7/a.mp4"}}}}},
        "Zoe":{"general":{"wallpaperconfig":{"selectedwallpapers":{"\\\\?\\DISPLAY#X":{"file":"C:/we/431960/3/index.html"}}}}},"steamuser":{"general":{}}}"#;

    #[test]
    fn each_user_and_screen_has_its_own() {
        assert_eq!(chosen(CONFIG, "Ana", 0).as_deref(), Some(r"C:\we\431960\12\scene.pkg"));
        assert_eq!(chosen(CONFIG, "ana", 1).as_deref(), Some(r"C:\we\431960\7\a.mp4"));
        assert_eq!(chosen(CONFIG, "zoe", 0).as_deref(), Some(r"C:\we\431960\3\index.html"));
        assert_eq!(chosen(CONFIG, "zoe", 4).as_deref(), Some(r"C:\we\431960\3\index.html"), "one for all");
        assert!(chosen(CONFIG, "nobody", 0).is_some());
        for bad in ["", "[]", "{}", r#"{"a":1}"#, r#"{"a":{"general":{"wallpaperconfig":{"selectedwallpapers":{"Monitor0":{}}}}}}"#] {
            assert_eq!(chosen(bad, "a", 0), None, "{bad}");
        }
    }
    #[test]
    fn a_wallpaper_has_a_name_and_a_picture() {
        let p = |s: &str| project(s);
        assert_eq!(p("\u{feff}{\"title\":\" Rain \",\"preview\":\"preview.gif\",\"type\":\"scene\"}"), Some(Project { title: "Rain".into(), preview: "preview.gif".into() }));
        assert_eq!(p(r#"{"title":"No picture"}"#), None);
        assert_eq!(p(r#"{"title":"Elsewhere","preview":"..\\..\\a.png"}"#), None);
        assert_eq!(p("nothing"), None);
    }
}
