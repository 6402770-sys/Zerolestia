//! What kind of thing something is, by its name.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Class {
    #[default]
    All,
    Apps,
    Folders,
    Documents,
    Pictures,
    Videos,
    Audio,
    /// Every other file.
    Others,
}
const DOCUMENTS: &str = " pdf doc docx docm dot dotx odt rtf txt md tex epub mobi azw3 djvu xps oxps xls xlsx xlsm xlsb xltx ods csv tsv ppt pptx pptm pps ppsx potx odp one vsd vsdx pub pages ";
const PICTURES: &str = " png jpg jpeg jpe jfif gif bmp dib webp avif heic heif tif tiff svg ico psd xcf kra ai raw cr2 cr3 nef arw dng orf rw2 ";
const VIDEOS: &str = " mp4 mkv avi mov wmv webm m4v mpg mpeg flv 3gp 3g2 mts m2ts vob ogv ";
const AUDIO: &str = " mp3 flac wav ogg oga opus m4a m4b aac wma aif aiff mid midi alac ape amr ";

impl Class {
    pub const ALL: [Class; 8] = [Class::All, Class::Apps, Class::Folders, Class::Documents, Class::Pictures, Class::Videos, Class::Audio, Class::Others];

    pub fn of(name: &str, folder: bool) -> Class {
        if folder {
            return Class::Folders;
        }
        let Some((_, end)) = name.rsplit_once('.').filter(|n| !n.0.is_empty() && (1..=5).contains(&n.1.len()) && n.1.is_ascii()) else { return Class::Others };
        // With a space around it, so that it is found whole or not at all.
        let mut word = [b' '; 7];
        for (to, from) in word[1..].iter_mut().zip(end.bytes()) {
            *to = from.to_ascii_lowercase();
        }
        let word = std::str::from_utf8(&word[..end.len() + 2]).unwrap_or(" ");
        [(DOCUMENTS, Class::Documents), (PICTURES, Class::Pictures), (VIDEOS, Class::Videos), (AUDIO, Class::Audio)].into_iter().find(|l| l.0.contains(word)).map_or(Class::Others, |l| l.1)
    }
    /// Is it something on a disk?
    pub fn file(self) -> bool {
        !matches!(self, Class::All | Class::Apps)
    }
    /// Those that are best told apart by looking at them.
    pub fn seen(self) -> bool {
        matches!(self, Class::Pictures | Class::Videos)
    }
    /// Does it belong under this heading?
    pub fn has(self, one: Class) -> bool {
        self == Class::All || self == one
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_name_tells_what_it_is() {
        for (name, class) in [
            ("Tesis final.DOCX", Class::Documents), ("notes.md", Class::Documents), ("a.b.PNG", Class::Pictures), ("clip.mkv", Class::Videos), ("canción.flac", Class::Audio),
            ("setup.exe", Class::Others), ("main.rs", Class::Others), ("no ending", Class::Others), (".png", Class::Others), ("x.", Class::Others), ("x.oc", Class::Others), ("x.d f", Class::Others), ("x.ñandú", Class::Others),
        ] {
            assert_eq!(Class::of(name, false), class, "{name}");
        }
        assert_eq!(Class::of("holiday.png", true), Class::Folders);
        assert!(Class::All.has(Class::Audio) && Class::Audio.has(Class::Audio) && !Class::Audio.has(Class::Videos));
        assert!(!Class::Apps.file() && Class::Folders.file());
    }
}
