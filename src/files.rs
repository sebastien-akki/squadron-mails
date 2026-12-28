use serde::{Deserialize, Serialize};
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Path(String),
    Bytes(Vec<u8>),
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Attachment {
    pub name: String,
    pub kind: String,
    pub size: u64,
    pub about: bool,
    pub opens: bool,
    #[serde(skip)]
    pub source: Source,
}

// The files host::open_file accepts: it refuses every other one, archives included.
const OPENS: &str = "avif bmp csv doc docx gif heic jpeg jpg json key log m4a md mov mp3 mp4 numbers odg odp ods odt ogg pages pdf png ppt pptx rtf tif tiff tsv txt wav webm webp xls xlsx";

impl Attachment {
    pub fn new(name: &str, kind: &str, size: u64, source: Source) -> Self {
        let kind = kind.split(';').next().unwrap_or_default().trim().to_lowercase();
        let name = file_name(name, &kind);
        let opens = name.rsplit_once('.').is_some_and(|(_, e)| OPENS.split(' ').any(|x| e.eq_ignore_ascii_case(x)));
        Attachment { name, kind, size, about: false, opens, source }
    }
}

const NAME: usize = 150;

fn extension(kind: &str) -> &str {
    match kind {
        "message/rfc822" => "eml",
        "text/plain" => "txt",
        "text/calendar" => "ics",
        "image/jpeg" => "jpg",
        _ => kind.split_once('/').map(|(_, k)| k).filter(|k| (1..=4).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_alphanumeric())).unwrap_or("bin"),
    }
}

fn cut(text: &str, max: usize) -> &str {
    &text[..(0..=max.min(text.len())).rev().find(|&i| text.is_char_boundary(i)).unwrap_or(0)]
}

// The name comes from whoever sent the mail: a plain, visible name with no path in it.
pub fn file_name(raw: &str, kind: &str) -> String {
    let hidden = |c: char| c.is_control() || matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    let mut name = String::new();
    for c in raw.trim().chars().filter(|c| !hidden(*c)) {
        match c {
            '.' if name.ends_with('.') => {}
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => name.push('_'),
            c => name.push(c),
        }
    }
    let name = name.trim_start_matches(|c: char| c == '.' || c.is_whitespace()).trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    if name.is_empty() {
        return format!("attachment.{}", extension(kind));
    }
    if name.len() <= NAME {
        return name.to_string();
    }
    match name.rsplit_once('.') {
        Some((stem, end)) if end.len() <= 16 => format!("{}.{end}", cut(stem, NAME - end.len() - 1).trim_end_matches(['.', ' '])),
        _ => cut(name, NAME).trim_end_matches(['.', ' ']).to_string(),
    }
}

pub fn choose(list: &[Attachment], wanted: &str) -> Option<usize> {
    let wanted = wanted.trim();
    if wanted.is_empty() {
        return (list.len() == 1).then_some(0);
    }
    if let Some(n) = wanted.parse::<usize>().ok().filter(|n| (1..=list.len()).contains(n)) {
        return Some(n - 1);
    }
    let mut named = list.iter().enumerate().filter(|(_, a)| a.name == wanted);
    named.next().filter(|_| named.next().is_none()).map(|(i, _)| i)
}

pub fn weight(size: u64, about: bool) -> String {
    let (n, unit) = match size {
        0..1_000 => (size as f64, "B"),
        1_000..1_000_000 => (size as f64 / 1e3, "KB"),
        _ => (size as f64 / 1e6, "MB"),
    };
    let digits = if unit == "B" || n >= 100.0 { 0 } else { 1 };
    format!("{}{n:.digits$} {unit}", if about { "about " } else { "" })
}

pub fn inventory(list: &[Attachment]) -> String {
    list.iter().enumerate().map(|(i, a)| format!("{}. {} · {} · {}", i + 1, a.name, a.kind, weight(a.size, a.about))).collect::<Vec<_>>().join("\n")
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Kept {
    pub name: String,
    pub size: u64,
    pub at: u64,
    pub mailer: String,
}

pub const DAYS: u64 = 7;
const ROOM: u64 = 500 * 1024 * 1024;
const FILES: usize = 200;

pub fn slot(parts: &[&str], name: &str) -> String {
    let mut hash = DefaultHasher::new();
    parts.hash(&mut hash);
    format!("attachments/{:016x}/{name}", hash.finish())
}

pub fn expired(mut kept: Vec<Kept>, now: u64) -> (Vec<Kept>, Vec<Kept>) {
    kept.sort_by_key(|k| std::cmp::Reverse(k.at));
    let (mut room, mut count) = (0, 0);
    kept.into_iter().partition(|k| {
        room += k.size;
        count += 1;
        now < k.at + DAYS * 86_400 && (count == 1 || room <= ROOM && count <= FILES)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, kind: &str, size: u64) -> Attachment {
        Attachment::new(name, kind, size, Source::Path(String::new()))
    }

    #[test]
    fn cleans_the_names_strangers_give() {
        let clean = |raw: &str| file_name(raw, "application/zip");
        assert_eq!(clean("Export commandes été.zip"), "Export commandes été.zip");
        assert_eq!(clean("../../.ssh/authorized_keys"), "_._.ssh_authorized_keys");
        assert_eq!(clean("/etc/passwd"), "_etc_passwd");
        assert_eq!(clean(r"C:\Users\claire\export.csv"), "C__Users_claire_export.csv");
        assert_eq!(clean(".bashrc"), "bashrc");
        assert_eq!(clean("export\u{202e}gpj.exe\0\n"), "exportgpj.exe");
        assert_eq!(clean(".\u{200b}./x..zip. "), "_x.zip");
        for nameless in ["", "  ", "..", ". . .", "\u{200b}"] {
            assert_eq!(clean(nameless), "attachment.zip");
        }
        assert_eq!(file_name("", "message/rfc822"), "attachment.eml");
        assert_eq!(file_name("", "application/octet-stream"), "attachment.bin");
        let long = clean(&format!("{}.csv", "é".repeat(400)));
        assert!(long.len() <= NAME && long.ends_with("é.csv"));
        assert!(clean(&"é".repeat(400)).len() <= NAME);
    }

    #[test]
    fn tells_what_squadron_opens() {
        assert!(file("Facture.PDF", "application/pdf", 1).opens);
        assert!(file("clients.csv", "text/csv; charset=utf-8", 1).opens);
        for closed in ["export.zip", "run.sh", "page.html", "csv"] {
            assert!(!file(closed, "application/octet-stream", 1).opens, "{closed}");
        }
        assert_eq!(file("clients.csv", "Text/CSV; charset=utf-8", 1).kind, "text/csv");
    }

    #[test]
    fn finds_an_attachment_by_number_or_name() {
        let two = [file("a.csv", "text/csv", 1), file("b.csv", "text/csv", 1)];
        assert_eq!([choose(&two, "2"), choose(&two, " a.csv "), choose(&two, ""), choose(&two, "0"), choose(&two, "3"), choose(&two, "c.csv")], [Some(1), Some(0), None, None, None, None]);
        assert_eq!(choose(&two[..1], ""), Some(0));
        assert_eq!(choose(&[], ""), None);
        let twins = [file("a.csv", "text/csv", 1), file("a.csv", "text/csv", 2)];
        assert_eq!([choose(&twins, "a.csv"), choose(&twins, "2")], [None, Some(1)]);
    }

    #[test]
    fn describes_attachments() {
        let mut zip = file("export.zip", "application/zip", 1_449_000);
        zip.about = true;
        assert_eq!(inventory(&[zip, file("a.csv", "text/csv", 640)]), "1. export.zip · application/zip · about 1.4 MB\n2. a.csv · text/csv · 640 B");
        assert_eq!([weight(19_391, false), weight(250_000, false)], ["19.4 KB", "250 KB"]);
    }

    #[test]
    fn keeps_two_mails_files_apart() {
        let one = slot(&["m1", "https://mails.test", "1", "2026-12-09T15:30:15Z", "2"], "export.zip");
        assert_eq!(one, slot(&["m1", "https://mails.test", "1", "2026-12-09T15:30:15Z", "2"], "export.zip"));
        for other in [["m2", "https://mails.test", "1", "2026-12-09T15:30:15Z", "2"], ["m1", "https://mails.test", "11", "2026-12-09T15:30:15Z", "2"], ["m1", "https://mails.test", "1", "2026-12-10T08:00:00Z", "2"], ["m1", "https://mails.test", "1", "2026-12-09T15:30:15Z", "3"]] {
            assert_ne!(one, slot(&other, "export.zip"));
        }
        assert!(one.starts_with("attachments/") && one.ends_with("/export.zip") && one.split('/').count() == 3);
    }

    #[test]
    fn forgets_old_and_heavy_files() {
        let day = 86_400;
        let kept = |name: &str, size: u64, at: u64| Kept { name: name.into(), size, at, mailer: "m1".into() };
        let names = |list: &[Kept]| list.iter().map(|k| k.name.clone()).collect::<Vec<_>>();
        let (stay, go) = expired(vec![kept("old", 1, 2 * day), kept("new", 1, 9 * day), kept("limit", 1, 3 * day + 1)], 10 * day);
        assert_eq!((names(&stay), names(&go)), (vec!["new".into(), "limit".into()], vec!["old".to_string()]));
        let (stay, go) = expired(vec![kept("a", ROOM / 2, 1), kept("b", ROOM / 2, 2), kept("c", ROOM / 2, 3)], 4);
        assert_eq!((names(&stay), names(&go)), (vec!["c".into(), "b".into()], vec!["a".to_string()]));
        assert_eq!(names(&expired(vec![kept("huge", ROOM + 1, 1)], 2).0), ["huge"]);
        assert_eq!(expired((0..=FILES as u64).map(|i| kept("x", 1, i)).collect(), 300).1, [kept("x", 1, 0)]);
    }
}
