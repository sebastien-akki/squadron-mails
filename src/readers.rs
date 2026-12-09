use crate::mails::{Detail, Mail, encode, named, plain, s};
use mail_parser::{Address, Message, MessageParser, PartType};
use serde_json::Value;

#[derive(Debug, PartialEq)]
pub enum Fail {
    Down(String),
    Status(u16),
    Format,
}

pub trait Net {
    fn call(&self, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), Fail>;
}

#[derive(Debug, Default)]
pub struct Listing {
    pub mails: Vec<Mail>,
    pub total: u64,
    pub all: u64,
    pub unread: Option<u64>,
}

pub const KINDS: [&str; 5] = ["mailpit", "mailhog", "mailcatcher", "smtp4dev", "mailtrap"];
const LIMIT: usize = 50;

pub fn read_state(kind: &str) -> bool {
    matches!(kind, "mailpit" | "smtp4dev" | "mailtrap")
}

pub fn brand(kind: &str) -> &'static str {
    match kind {
        "mailhog" => "MailHog",
        "mailcatcher" => "MailCatcher",
        "smtp4dev" => "smtp4dev",
        "mailtrap" => "Mailtrap",
        _ => "Mailpit",
    }
}

pub fn list(kind: &str, net: &dyn Net, query: &str) -> Result<Listing, Fail> {
    match kind {
        "mailhog" => hog_list(net, query),
        "mailcatcher" => catcher_list(net, query),
        "smtp4dev" => dev_list(net, query),
        "mailtrap" => trap_list(net, query),
        _ => pit_list(net, query),
    }
}

pub fn open(kind: &str, net: &dyn Net, id: &str) -> Result<Detail, Fail> {
    let id = encode(id);
    match kind {
        "mailhog" => {
            let (mail, text, html) = hog_mail(&json(&get(net, &format!("api/v1/messages/{id}"))?)?);
            Ok(Detail::new(mail, text, html))
        }
        "mailcatcher" => {
            let v = json(&get(net, &format!("messages/{id}.json"))?)?;
            let has = |f: &str| v["formats"].as_array().is_some_and(|a| a.iter().any(|x| x == f));
            let text = if has("plain") { get(net, &format!("messages/{id}.plain"))? } else { String::new() };
            let html = if has("html") { get(net, &format!("messages/{id}.html"))? } else { String::new() };
            Ok(Detail::new(catcher_mail(&v), text, html))
        }
        "smtp4dev" => {
            let v = json(&get(net, &format!("api/messages/{id}"))?)?;
            let text = if v["hasPlainTextBody"] == false { String::new() } else { optional(net, &format!("api/messages/{id}/plaintext"))? };
            let html = if v["hasHtmlBody"] == false { String::new() } else { optional(net, &format!("api/messages/{id}/html"))? };
            let _ = net.call("POST", &format!("api/messages/{id}/markRead"), None);
            Ok(Detail::new(dev_mail(&v), text, html))
        }
        "mailtrap" => {
            let v = json(&get(net, &format!("messages/{id}"))?)?;
            let text = optional(net, &format!("messages/{id}/body.txt"))?;
            let html = optional(net, &format!("messages/{id}/body.html"))?;
            if v["is_read"] != true {
                let _ = net.call("PATCH", &format!("messages/{id}"), Some(r#"{"message":{"is_read":true}}"#));
            }
            Ok(Detail::new(trap_mail(&v), text, html))
        }
        _ => {
            let v = json(&get(net, &format!("api/v1/message/{id}"))?)?;
            Ok(Detail::new(pit_mail(&v), s(&v["Text"]), s(&v["HTML"])))
        }
    }
}

pub fn clear(kind: &str, net: &dyn Net) -> Result<(), Fail> {
    let (method, path) = match kind {
        "mailcatcher" => ("DELETE", "messages"),
        "smtp4dev" => ("DELETE", "api/messages/*"),
        "mailtrap" => ("PATCH", "clean"),
        _ => ("DELETE", "api/v1/messages"),
    };
    send(net, method, path, None).map(|_| ())
}

fn send(net: &dyn Net, method: &str, path: &str, data: Option<&str>) -> Result<String, Fail> {
    let (status, text) = net.call(method, path, data)?;
    if (200..300).contains(&status) { Ok(text) } else { Err(Fail::Status(status)) }
}

fn get(net: &dyn Net, path: &str) -> Result<String, Fail> {
    send(net, "GET", path, None)
}

fn optional(net: &dyn Net, path: &str) -> Result<String, Fail> {
    match get(net, path) {
        Err(Fail::Status(404 | 409)) => Ok(String::new()),
        other => other,
    }
}

fn json(text: &str) -> Result<Value, Fail> {
    serde_json::from_str(text).map_err(|_| Fail::Format)
}

fn array(v: &Value) -> Result<&Vec<Value>, Fail> {
    v.as_array().ok_or(Fail::Format)
}

fn terms(query: &str) -> Vec<(String, String)> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    for c in query.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            c => word.push(c),
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
        .into_iter()
        .map(|w| match w.split_once(':') {
            Some((k, v)) if ["to", "from", "subject", "is"].contains(&k.to_lowercase().as_str()) => (k.to_lowercase(), v.to_lowercase()),
            _ => (String::new(), w.to_lowercase()),
        })
        .collect()
}

fn keeps(m: &Mail, terms: &[(String, String)]) -> bool {
    let has = |field: &str, v: &str| field.to_lowercase().contains(v);
    terms.iter().all(|(k, v)| match k.as_str() {
        "is" => match v.as_str() {
            "unread" => !m.read,
            "read" => m.read,
            _ => true,
        },
        "to" => has(&m.to, v),
        "from" => has(&m.from, v),
        "subject" => has(&m.subject, v),
        _ => [&m.subject, &m.from, &m.to, &m.snippet].iter().any(|f| has(f, v)),
    })
}

fn word(query: &str) -> Option<(String, String)> {
    terms(query).into_iter().find(|(k, _)| k != "is")
}

fn narrowed(mut mails: Vec<Mail>, query: &str, all: u64, unread: Option<u64>) -> Listing {
    let terms = terms(query);
    if !terms.is_empty() {
        mails.retain(|m| keeps(m, &terms));
    }
    let total = if terms.is_empty() { all } else { mails.len() as u64 };
    mails.truncate(LIMIT);
    Listing { mails, total, all, unread }
}

fn unread_in(mails: &[Mail]) -> u64 {
    mails.iter().filter(|m| !m.read).count() as u64
}

fn pit_mail(v: &Value) -> Mail {
    let address = |a: &Value| named(&s(&a["Name"]), &s(&a["Address"]));
    Mail {
        id: s(&v["ID"]),
        from: address(&v["From"]),
        to: v["To"].as_array().into_iter().flatten().map(address).collect::<Vec<_>>().join(", "),
        subject: s(&v["Subject"]),
        created: [s(&v["Created"]), s(&v["Date"])].into_iter().find(|d| !d.is_empty()).unwrap_or_default(),
        snippet: s(&v["Snippet"]),
        read: v["Read"] == true,
    }
}

fn pit_list(net: &dyn Net, query: &str) -> Result<Listing, Fail> {
    let path = if query.trim().is_empty() { format!("api/v1/messages?limit={LIMIT}") } else { format!("api/v1/search?limit={LIMIT}&query={}", encode(query.trim())) };
    let v = json(&get(net, &path)?)?;
    let mails = array(&v["messages"])?.iter().map(pit_mail).collect();
    let all = v["total"].as_u64().unwrap_or(0);
    Ok(Listing { mails, total: v["messages_count"].as_u64().unwrap_or(all), all, unread: v["unread"].as_u64() })
}

fn addresses(a: &Address) -> String {
    a.iter().map(|x| named(x.name().unwrap_or_default(), x.address().unwrap_or_default())).collect::<Vec<_>>().join(", ")
}

fn part(m: &Message, ids: &[u32], html: bool) -> String {
    ids.iter()
        .find_map(|&i| match &m.parts.get(i as usize)?.body {
            PartType::Html(h) if html => Some(h.to_string()),
            PartType::Text(t) if !html => Some(t.to_string()),
            _ => None,
        })
        .unwrap_or_default()
}

fn hog_mail(v: &Value) -> (Mail, String, String) {
    let raw = s(&v["Raw"]["Data"]);
    let parsed = MessageParser::default().parse(raw.as_bytes());
    let mailbox = |a: &Value| format!("{}@{}", s(&a["Mailbox"]), s(&a["Domain"]));
    let mut mail = Mail { id: s(&v["ID"]), created: s(&v["Created"]), read: true, ..Mail::default() };
    let (mut text, mut html) = (String::new(), String::new());
    if let Some(p) = &parsed {
        mail.subject = p.subject().unwrap_or_default().to_string();
        mail.from = p.from().map(addresses).unwrap_or_default();
        mail.to = p.to().map(addresses).unwrap_or_default();
        text = part(p, &p.text_body, false);
        html = part(p, &p.html_body, true);
    }
    if mail.from.is_empty() {
        mail.from = mailbox(&v["From"]);
    }
    if mail.to.is_empty() {
        mail.to = v["To"].as_array().into_iter().flatten().map(mailbox).collect::<Vec<_>>().join(", ");
    }
    let summary = if text.trim().is_empty() { plain(&html) } else { text.split_whitespace().collect::<Vec<_>>().join(" ") };
    mail.snippet = summary.chars().take(140).collect();
    (mail, text, html)
}

fn hog_list(net: &dyn Net, query: &str) -> Result<Listing, Fail> {
    let path = match word(query) {
        Some((k, v)) => format!("api/v2/search?kind={}&query={}&limit={LIMIT}", if k == "to" || k == "from" { k.as_str() } else { "containing" }, encode(&v)),
        None => format!("api/v2/messages?limit={LIMIT}"),
    };
    let v = json(&get(net, &path)?)?;
    let mails: Vec<Mail> = array(&v["items"])?.iter().map(|i| hog_mail(i).0).collect();
    let all = if path.starts_with("api/v2/search") { json(&get(net, "api/v2/messages?limit=1")?)?["total"].as_u64().unwrap_or(0) } else { v["total"].as_u64().unwrap_or(mails.len() as u64) };
    Ok(narrowed(mails, query, all, None))
}

fn bare(address: &str) -> String {
    match (address.find('<'), address.find('>')) {
        (Some(a), Some(b)) if a < b => address[a + 1..b].to_string(),
        _ => address.trim().to_string(),
    }
}

fn utc(date: &str) -> String {
    if date.contains('T') || date.is_empty() { date.to_string() } else { format!("{}Z", date.replacen(' ', "T", 1)) }
}

fn catcher_mail(v: &Value) -> Mail {
    Mail {
        id: s(&v["id"]),
        from: bare(&s(&v["sender"])),
        to: v["recipients"].as_array().into_iter().flatten().map(|r| bare(&s(r))).collect::<Vec<_>>().join(", "),
        subject: s(&v["subject"]),
        created: utc(&s(&v["created_at"])),
        snippet: String::new(),
        read: true,
    }
}

fn catcher_list(net: &dyn Net, query: &str) -> Result<Listing, Fail> {
    let v = json(&get(net, "messages")?)?;
    let mails: Vec<Mail> = array(&v)?.iter().rev().map(catcher_mail).collect();
    let all = mails.len() as u64;
    Ok(narrowed(mails, query, all, None))
}

fn header_address(h: &str) -> String {
    match (h.find('<'), h.rfind('>')) {
        (Some(a), Some(b)) if a < b => named(&h[..a], &h[a + 1..b]),
        _ => h.trim().to_string(),
    }
}

fn dev_mail(v: &Value) -> Mail {
    Mail {
        id: s(&v["id"]),
        from: header_address(&s(&v["from"])),
        to: v["to"].as_array().into_iter().flatten().map(|t| header_address(&s(t))).collect::<Vec<_>>().join(", "),
        subject: s(&v["subject"]),
        created: s(&v["receivedDate"]),
        snippet: String::new(),
        read: v["isUnread"] != true,
    }
}

fn dev_page(net: &dyn Net, search: &str, size: usize) -> Result<(Vec<Mail>, u64), Fail> {
    let v = json(&get(net, &format!("api/messages?pageSize={size}{search}"))?)?;
    let rows = if v.is_array() { &v } else { &v["results"] };
    let mails: Vec<Mail> = array(rows)?.iter().map(dev_mail).collect();
    let count = v["rowCount"].as_u64().unwrap_or(mails.len() as u64);
    Ok((mails, count))
}

fn dev_list(net: &dyn Net, query: &str) -> Result<Listing, Fail> {
    match word(query) {
        Some((_, v)) => {
            let (mails, _) = dev_page(net, &format!("&searchTerms={}", encode(&v)), LIMIT)?;
            let (_, all) = dev_page(net, "", 1)?;
            Ok(narrowed(mails, query, all, None))
        }
        None => {
            let (mails, all) = dev_page(net, "", LIMIT)?;
            let unread = unread_in(&mails);
            Ok(narrowed(mails, query, all, Some(unread)))
        }
    }
}

fn trap_mail(v: &Value) -> Mail {
    Mail {
        id: s(&v["id"]),
        from: named(&s(&v["from_name"]), &s(&v["from_email"])),
        to: named(&s(&v["to_name"]), &s(&v["to_email"])),
        subject: s(&v["subject"]),
        created: [s(&v["sent_at"]), s(&v["created_at"])].into_iter().find(|d| !d.is_empty()).unwrap_or_default(),
        snippet: String::new(),
        read: v["is_read"] == true,
    }
}

fn trap_list(net: &dyn Net, query: &str) -> Result<Listing, Fail> {
    let path = match word(query) {
        Some((_, v)) => format!("messages?search={}", encode(&v)),
        None => "messages".to_string(),
    };
    let mails: Vec<Mail> = array(&json(&get(net, &path)?)?)?.iter().map(trap_mail).collect();
    let sandbox = json(&get(net, "")?)?;
    let all = sandbox["emails_count"].as_u64().unwrap_or(mails.len() as u64);
    let unread = sandbox["emails_unread_count"].as_u64();
    Ok(narrowed(mails, query, all, unread))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Fake {
        answers: Vec<(&'static str, String, u16, String)>,
        calls: RefCell<Vec<String>>,
    }

    impl Fake {
        fn new(answers: &[(&'static str, &str, u16, &str)]) -> Self {
            Fake { answers: answers.iter().map(|(m, p, st, b)| (*m, p.to_string(), *st, b.to_string())).collect(), calls: RefCell::new(Vec::new()) }
        }
        fn called(&self, call: &str) -> bool {
            self.calls.borrow().iter().any(|c| c == call)
        }
    }

    impl Net for Fake {
        fn call(&self, method: &str, path: &str, _body: Option<&str>) -> Result<(u16, String), Fail> {
            self.calls.borrow_mut().push(format!("{method} {path}"));
            Ok(self.answers.iter().find(|(m, p, ..)| *m == method && p == path).map(|(_, _, st, b)| (*st, b.clone())).unwrap_or((404, "404 page not found".into())))
        }
    }

    const PIT_LIST: &str = r#"{"total":3,"unread":2,"count":1,"messages_count":1,"messages_unread":1,"start":0,"tags":[],"messages":[{"ID":"5VfVrIRATbD66Xw3rlTUq1","Read":false,"From":{"Name":"Maison Bléo","Address":"no-reply@maison-bleo.test"},"To":[{"Name":"Claire Morel","Address":"claire.morel@example.test"}],"Subject":"Réinitialisation de votre mot de passe","Created":"2026-12-09T15:30:15.16Z","Snippet":"Bonjour Claire, Choisir"}]}"#;

    #[test]
    fn mailpit() {
        let net = Fake::new(&[
            ("GET", "api/v1/search?limit=50&query=to%3Aclaire", 200, PIT_LIST),
            ("GET", "api/v1/message/5VfV", 200, r#"{"ID":"5VfV","From":{"Name":"","Address":"no-reply@maison-bleo.test"},"To":[],"Subject":"S","Date":"2026-12-09T15:30:15Z","Text":"Bonjour","HTML":"<a href=\"https://maison-bleo.test/reset?token=8f3c&amp;a=1\">Choisir</a>"}"#),
            ("DELETE", "api/v1/messages", 200, "ok"),
        ]);
        let l = list("mailpit", &net, "to:claire").unwrap();
        assert_eq!((l.total, l.all, l.unread), (1, 3, Some(2)));
        assert_eq!(l.mails[0].from, "Maison Bléo <no-reply@maison-bleo.test>");
        let d = open("mailpit", &net, "5VfV").unwrap();
        assert_eq!(d.links, ["https://maison-bleo.test/reset?token=8f3c&a=1"]);
        clear("mailpit", &net).unwrap();
        assert!(matches!(list("mailpit", &Fake::new(&[("GET", "api/v1/messages?limit=50", 200, "404 page not found")]), ""), Err(Fail::Format)));
    }

    const HOG_ITEM: &str = r#"{"ID":"LB75=@mailhog.example","From":{"Mailbox":"no-reply","Domain":"maison-bleo.test"},"To":[{"Mailbox":"claire.morel","Domain":"example.test"}],"Created":"2026-12-09T15:30:30.905468132Z","Raw":{"Data":"From: =?UTF-8?Q?Maison_Bl=C3=A9o?= <no-reply@maison-bleo.test>\r\nTo: Claire Morel <claire.morel@example.test>\r\nSubject: =?UTF-8?B?UsOpaW5pdGlhbGlzYXRpb24gZGUgdm90cmUgbW90IGRlIHBhc3Nl?=\r\nMIME-Version: 1.0\r\nContent-Type: multipart/alternative; boundary=\"b1\"\r\n\r\n--b1\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nBonjour Claire, valable 30 minutes =C3=A0 partir de maintenant\r\n\r\n--b1\r\nContent-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\nPHA+Qm9uam91ciBDbGFpcmUsIDxhIGhyZWY9Imh0dHBzOi8vbWFpc29uLWJsZW8udGVzdC9yZXNldD90b2tlbj04ZjNjJmFtcDthPTEiPkNob2lzaXI8L2E+PC9wPg==\r\n--b1--\r\n"}}"#;

    #[test]
    fn mailhog() {
        let list_body = format!(r#"{{"total":1,"count":1,"start":0,"items":[{HOG_ITEM}]}}"#);
        let net = Fake::new(&[
            ("GET", "api/v2/search?kind=to&query=claire&limit=50", 200, &list_body),
            ("GET", "api/v2/messages?limit=1", 200, r#"{"total":7,"count":1,"start":0,"items":[]}"#),
            ("GET", "api/v1/messages/LB75%3D%40mailhog.example", 200, HOG_ITEM),
            ("DELETE", "api/v1/messages", 200, ""),
        ]);
        let l = list("mailhog", &net, "to:claire").unwrap();
        assert_eq!((l.total, l.all, l.unread), (1, 7, None));
        let m = &l.mails[0];
        assert_eq!(m.subject, "Réinitialisation de votre mot de passe");
        assert_eq!(m.from, "Maison Bléo <no-reply@maison-bleo.test>");
        assert!(m.snippet.starts_with("Bonjour Claire, valable 30 minutes à partir"));
        let d = open("mailhog", &net, "LB75=@mailhog.example").unwrap();
        assert!(d.text.contains("à partir"));
        assert_eq!(d.links, ["https://maison-bleo.test/reset?token=8f3c&a=1"]);
        clear("mailhog", &net).unwrap();
        assert!(net.called("DELETE api/v1/messages"));
    }

    #[test]
    fn mailcatcher() {
        let net = Fake::new(&[
            ("GET", "messages", 200, r#"[{"id":1,"sender":"<shop@maison-bleo.test>","recipients":["<hugo@example.test>"],"subject":"Bienvenue","created_at":"2026-12-09 15:30:15"},{"id":2,"sender":"<no-reply@maison-bleo.test> size=919","recipients":["<claire.morel@example.test>"],"subject":"Réinitialisation","created_at":"2026-12-09 15:30:30"}]"#),
            ("GET", "messages/2.json", 200, r#"{"id":2,"sender":"<no-reply@maison-bleo.test>","recipients":["<claire.morel@example.test>"],"subject":"Réinitialisation","created_at":"2026-12-09 15:30:30","formats":["source","html","plain"]}"#),
            ("GET", "messages/2.plain", 200, "Bonjour Claire"),
            ("GET", "messages/2.html", 200, r#"<a href="https://maison-bleo.test/reset">Choisir</a>"#),
        ]);
        let l = list("mailcatcher", &net, "").unwrap();
        assert_eq!(l.mails.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["2", "1"]);
        assert_eq!((l.mails[0].from.as_str(), l.mails[0].created.as_str()), ("no-reply@maison-bleo.test", "2026-12-09T15:30:30Z"));
        let found = list("mailcatcher", &net, "to:hugo bienvenue").unwrap();
        assert_eq!((found.total, found.all, found.mails[0].id.as_str()), (1, 2, "1"));
        let d = open("mailcatcher", &net, "2").unwrap();
        assert_eq!((d.text.as_str(), d.links.len()), ("Bonjour Claire", 1));
        clear("mailcatcher", &Fake::new(&[("DELETE", "messages", 204, "")])).unwrap();
    }

    #[test]
    fn smtp4dev() {
        let net = Fake::new(&[
            ("GET", "api/messages?pageSize=50", 200, r#"{"results":[{"id":"f2fc","from":"no-reply@maison-bleo.test","to":["claire.morel@example.test"],"receivedDate":"2026-12-09T15:30:30.98Z","subject":"Réinitialisation","isUnread":true},{"id":"e994","from":"no-reply@maison-bleo.test","to":["hugo@example.test"],"receivedDate":"2026-12-09T15:30:15.90Z","subject":"Bienvenue","isUnread":false}],"rowCount":2}"#),
            ("GET", "api/messages/f2fc", 200, r#"{"hasHtmlBody":true,"hasPlainTextBody":true,"id":"f2fc","from":"\"Maison Bléo\" <no-reply@maison-bleo.test>","to":["\"Claire Morel\" <claire.morel@example.test>"],"receivedDate":"2026-12-09T15:30:30.98Z","subject":"Réinitialisation"}"#),
            ("GET", "api/messages/f2fc/plaintext", 200, "Bonjour Claire"),
            ("GET", "api/messages/f2fc/html", 200, r#"<a href="https://maison-bleo.test/reset">Choisir</a>"#),
            ("POST", "api/messages/f2fc/markRead", 200, ""),
            ("DELETE", "api/messages/*", 200, ""),
        ]);
        let l = list("smtp4dev", &net, "").unwrap();
        assert_eq!((l.total, l.all, l.unread), (2, 2, Some(1)));
        let unread = list("smtp4dev", &net, "is:unread").unwrap();
        assert_eq!((unread.total, unread.mails[0].id.as_str()), (1, "f2fc"));
        let d = open("smtp4dev", &net, "f2fc").unwrap();
        assert_eq!(d.mail.from, "Maison Bléo <no-reply@maison-bleo.test>");
        assert_eq!(d.links, ["https://maison-bleo.test/reset"]);
        assert!(net.called("POST api/messages/f2fc/markRead"));
        clear("smtp4dev", &net).unwrap();
    }

    #[test]
    fn mailtrap() {
        let net = Fake::new(&[
            ("GET", "messages?search=claire", 200, r#"[{"id":41,"subject":"Réinitialisation","sent_at":"2026-12-09T15:30:30Z","from_email":"no-reply@maison-bleo.test","from_name":"Maison Bléo","to_email":"claire.morel@example.test","to_name":"Claire Morel","is_read":false}]"#),
            ("GET", "", 200, r#"{"id":2564102,"emails_count":12,"emails_unread_count":3}"#),
            ("GET", "messages/41", 200, r#"{"id":41,"subject":"Réinitialisation","sent_at":"2026-12-09T15:30:30Z","from_email":"no-reply@maison-bleo.test","from_name":"","to_email":"claire.morel@example.test","to_name":"","is_read":false}"#),
            ("GET", "messages/41/body.txt", 200, "Bonjour Claire https://maison-bleo.test/reset"),
            ("GET", "messages/41/body.html", 409, "no html"),
            ("PATCH", "messages/41", 200, "{}"),
            ("PATCH", "clean", 200, "{}"),
        ]);
        let l = list("mailtrap", &net, "claire").unwrap();
        assert_eq!((l.total, l.all, l.unread), (1, 12, Some(3)));
        assert_eq!(l.mails[0].to, "Claire Morel <claire.morel@example.test>");
        let d = open("mailtrap", &net, "41").unwrap();
        assert_eq!((d.html.as_str(), d.links.clone()), ("", vec!["https://maison-bleo.test/reset".to_string()]));
        assert!(net.called("PATCH messages/41"));
        clear("mailtrap", &net).unwrap();
        assert!(net.called("PATCH clean"));
    }

    #[test]
    fn reads_the_search_syntax() {
        assert_eq!(terms(r#"to:Claire subject:"mot de passe" is:unread commande"#), [("to".into(), "claire".into()), ("subject".into(), "mot de passe".into()), ("is".into(), "unread".into()), (String::new(), "commande".into())]);
        assert_eq!(word("is:unread from:shop"), Some(("from".into(), "shop".into())));
        assert_eq!(word(""), None);
    }
}
