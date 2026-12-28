use crate::files::{Attachment, Source, choose};
use crate::mails::{Detail, Mail, encode, named, plain, s};
use mail_parser::decoders::{base64::base64_decode, quoted_printable::quoted_printable_decode};
use mail_parser::{Address, Encoding, Message, MessageParser, MessagePart, MimeHeaders, PartType};
use serde_json::Value;

#[derive(Debug, PartialEq)]
pub enum Fail {
    Down(String),
    Status(u16),
    Format,
    Gone,
    NoFile(Vec<Attachment>),
    Save(String),
}

#[derive(Debug, PartialEq)]
pub struct Saved {
    pub name: String,
    pub path: String,
    pub size: u64,
}

pub trait Net {
    fn call(&self, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), Fail>;
    fn save(&self, path: &str, name: &str) -> Result<(u16, Saved), Fail>;
    fn write(&self, name: &str, bytes: &[u8]) -> Result<Saved, Fail>;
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

pub fn counts_files(kind: &str) -> bool {
    matches!(kind, "mailpit" | "mailhog" | "smtp4dev")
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
            let v = one(net, &format!("api/v1/messages/{id}"))?;
            let (mail, text, html) = hog_mail(&v);
            let files = hog_files(&v, &html);
            Ok(Detail::new(mail, text, html, files))
        }
        "mailcatcher" => {
            let v = one(net, &format!("messages/{id}.json"))?;
            let has = |f: &str| v["formats"].as_array().is_some_and(|a| a.iter().any(|x| x == f));
            let text = if has("plain") { get(net, &format!("messages/{id}.plain"))? } else { String::new() };
            let html = if has("html") { get(net, &format!("messages/{id}.html"))? } else { String::new() };
            let files = catcher_files(&v, &id, &html);
            Ok(Detail::new(catcher_mail(&v), text, html, files))
        }
        "smtp4dev" => {
            let v = one(net, &format!("api/messages/{id}"))?;
            let text = if v["hasPlainTextBody"] == false { String::new() } else { optional(net, &format!("api/messages/{id}/plaintext"))? };
            let html = if v["hasHtmlBody"] == false { String::new() } else { optional(net, &format!("api/messages/{id}/html"))? };
            let _ = net.call("POST", &format!("api/messages/{id}/markRead"), None);
            let files = dev_files(&v["parts"], &id, &html);
            Ok(Detail::new(dev_mail(&v), text, html, files))
        }
        "mailtrap" => {
            let v = one(net, &format!("messages/{id}"))?;
            let text = optional(net, &format!("messages/{id}/body.txt"))?;
            let html = optional(net, &format!("messages/{id}/body.html"))?;
            let files = match optional(net, &format!("messages/{id}/attachments"))?.as_str() {
                "" => Vec::new(),
                list => trap_files(&json(list)?, &html)?,
            };
            if v["is_read"] != true {
                let _ = net.call("PATCH", &format!("messages/{id}"), Some(r#"{"message":{"is_read":true}}"#));
            }
            Ok(Detail::new(trap_mail(&v), text, html, files))
        }
        _ => {
            let v = one(net, &format!("api/v1/message/{id}"))?;
            let html = s(&v["HTML"]);
            let files = pit_files(&v, &id, &html);
            Ok(Detail::new(pit_mail(&v), s(&v["Text"]), html, files))
        }
    }
}

pub fn save(kind: &str, net: &dyn Net, id: &str, wanted: &str, name: impl Fn(&Mail, usize, &str) -> String) -> Result<(Attachment, Saved), Fail> {
    let mut d = open(kind, net, id)?;
    let Some(at) = choose(&d.attachments, wanted) else { return Err(Fail::NoFile(d.attachments)) };
    let file = d.attachments.swap_remove(at);
    let name = name(&d.mail, at, &file.name);
    let saved = match &file.source {
        Source::Bytes(bytes) => net.write(&name, bytes)?,
        Source::Path(path) if path.is_empty() => return Err(Fail::Format),
        Source::Path(path) => match net.save(path, &name)? {
            (200..300, saved) => saved,
            (status, _) => {
                let _ = net.write(&name, &[]);
                return Err(Fail::Save(format!("HTTP {status}")));
            }
        },
    };
    Ok((file, saved))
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

fn one(net: &dyn Net, path: &str) -> Result<Value, Fail> {
    match get(net, path) {
        Err(Fail::Status(404)) => Err(Fail::Gone),
        text => Some(json(&text?)?).filter(|v| !v.is_null()).ok_or(Fail::Gone),
    }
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

fn cid(v: &str) -> &str {
    v.trim().trim_start_matches('<').trim_end_matches('>')
}

// A picture the HTML shows is part of the mail's look, not a file to list.
fn shown(kind: &str, html: &str, cids: &[&str]) -> bool {
    kind.starts_with("image/") && cids.iter().map(|c| cid(c)).any(|c| !c.is_empty() && (html.contains(&format!("cid:{c}")) || html.contains(&format!("cid:{}", encode(c)))))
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
        attachments: v["Attachments"].as_u64().unwrap_or(0),
    }
}

fn pit_files(v: &Value, id: &str, html: &str) -> Vec<Attachment> {
    let files = ["Attachments", "Inline"].into_iter().filter_map(|k| v[k].as_array()).flatten();
    files
        .filter(|a| !shown(&s(&a["ContentType"]), html, &[&s(&a["ContentID"])]))
        .map(|a| Attachment::new(&s(&a["FileName"]), &s(&a["ContentType"]), a["Size"].as_u64().unwrap_or(0), Source::Path(format!("api/v1/message/{id}/part/{}", encode(&s(&a["PartID"]))))))
        .collect()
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
        mail.attachments = p.attachments().filter(|a| !hog_shown(a, &html)).count() as u64;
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

fn hog_kind(a: &MessagePart) -> String {
    a.content_type().map(|c| format!("{}/{}", c.ctype(), c.subtype().unwrap_or_default())).unwrap_or_else(|| "text/plain".into())
}

fn hog_shown(a: &MessagePart, html: &str) -> bool {
    shown(&hog_kind(a), html, &[a.content_id().unwrap_or_default()])
}

// mail-parser turns text parts into UTF-8: decode the raw part again to keep the file's own bytes.
fn hog_bytes(a: &MessagePart, raw: &[u8]) -> Vec<u8> {
    let body = raw.get(a.raw_body_offset() as usize..a.raw_end_offset() as usize).unwrap_or_default();
    let exact = match a.encoding {
        Encoding::Base64 => base64_decode(body),
        Encoding::QuotedPrintable => quoted_printable_decode(body),
        Encoding::None => Some(body.to_vec()),
    };
    exact.unwrap_or_else(|| a.contents().to_vec())
}

fn hog_files(v: &Value, html: &str) -> Vec<Attachment> {
    let raw = v["Raw"]["Data"].as_str().unwrap_or_default().as_bytes();
    let Some(p) = MessageParser::default().parse(raw) else { return Vec::new() };
    p.attachments()
        .filter(|a| !hog_shown(a, html))
        .map(|a| {
            let bytes = hog_bytes(a, raw);
            Attachment::new(a.attachment_name().unwrap_or_default(), &hog_kind(a), bytes.len() as u64, Source::Bytes(bytes))
        })
        .collect()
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
        attachments: 0,
    }
}

// MailCatcher writes the pictures of the HTML as {id}/parts/{cid}.
fn catcher_files(v: &Value, id: &str, html: &str) -> Vec<Attachment> {
    let files = v["attachments"].as_array().into_iter().flatten();
    files
        .filter(|a| !(s(&a["type"]).starts_with("image/") && html.contains(&format!("{id}/parts/{}", s(&a["cid"])))))
        .map(|a| Attachment::new(&s(&a["filename"]), &s(&a["type"]), a["size"].as_u64().unwrap_or(0), Source::Path(format!("messages/{id}/parts/{}", encode(&s(&a["cid"]))))))
        .collect()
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
        attachments: v["attachmentCount"].as_u64().unwrap_or(0),
    }
}

// smtp4dev gives the length of the part's source: its headers, then its body, encoded.
fn dev_size(part: &Value, headers: &[(String, String)]) -> u64 {
    let head: usize = headers.iter().map(|(k, v)| k.len() + v.len() + 3).sum::<usize>() + 1;
    let body = part["size"].as_u64().unwrap_or(0).saturating_sub(head as u64);
    let base64 = headers.iter().any(|(k, v)| k == "content-transfer-encoding" && v.trim().eq_ignore_ascii_case("base64"));
    if base64 { body * 76 / 77 * 3 / 4 } else { body }
}

// smtp4dev rewrites the pictures of the HTML as api/Messages/{id}/part/{part}/content.
fn dev_files(parts: &Value, id: &str, html: &str) -> Vec<Attachment> {
    let mut out = Vec::new();
    for part in parts.as_array().into_iter().flatten() {
        let headers: Vec<(String, String)> = part["headers"].as_array().into_iter().flatten().map(|h| (s(&h["name"]).to_lowercase(), s(&h["value"]))).collect();
        let header = |name: &str| headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.to_lowercase()).unwrap_or_default();
        let (kind, place) = (header("content-type"), header("content-disposition"));
        let named = place.contains("filename") || kind.contains("name=") || kind.contains("name*");
        if !(part["isAttachment"] == true || place.trim_start().starts_with("attachment") || named) {
            out.extend(dev_files(&part["childParts"], id, html));
            continue;
        }
        let at = s(&part["id"]);
        if kind.starts_with("image/") && (html.contains(&format!("part/{at}/content")) || shown(&kind, html, &[&s(&part["contentId"])])) {
            continue;
        }
        let label = s(&part["name"]);
        let name = label.rsplit_once(" - ").map(|(n, _)| n).filter(|_| named).unwrap_or_default();
        let mut file = Attachment::new(name, &kind, dev_size(part, &headers), Source::Path(format!("api/messages/{id}/part/{}/content", encode(&at))));
        file.about = true;
        out.push(file);
    }
    out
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
        attachments: 0,
    }
}

fn trap_files(v: &Value, html: &str) -> Result<Vec<Attachment>, Fail> {
    let files = array(v)?.iter().filter(|a| !shown(&s(&a["content_type"]), html, &[&s(&a["content_id"])]));
    Ok(files.map(|a| Attachment::new(&s(&a["filename"]), &s(&a["content_type"]), a["attachment_size"].as_u64().unwrap_or(0), Source::Path(s(&a["download_path"])))).collect())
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
        files: RefCell<Vec<(String, Vec<u8>)>>,
    }

    impl Fake {
        fn new(answers: &[(&'static str, &str, u16, &str)]) -> Self {
            Fake { answers: answers.iter().map(|(m, p, st, b)| (*m, p.to_string(), *st, b.to_string())).collect(), calls: RefCell::default(), files: RefCell::default() }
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

        fn save(&self, path: &str, name: &str) -> Result<(u16, Saved), Fail> {
            let (status, body) = self.call("GET", path, None)?;
            Ok((status, self.write(name, body.as_bytes())?))
        }

        fn write(&self, name: &str, bytes: &[u8]) -> Result<Saved, Fail> {
            let mut files = self.files.borrow_mut();
            files.retain(|(n, _)| n != name);
            files.push((name.into(), bytes.to_vec()));
            Ok(Saved { name: name.into(), path: format!("/data/{name}"), size: bytes.len() as u64 })
        }
    }

    fn rows(d: &Detail) -> Vec<(&str, &str, u64)> {
        d.attachments.iter().map(|a| (a.name.as_str(), a.kind.as_str(), a.size)).collect()
    }

    fn take(kind: &str, net: &Fake, id: &str, wanted: &str) -> Result<(Attachment, Saved), Fail> {
        save(kind, net, id, wanted, |mail, at, name| format!("{}-{at}/{name}", mail.id))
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

    const PIT_FILES: &str = r#"{"ID":"8Xu2","From":{"Name":"","Address":"export@maison-bleo.test"},"To":[],"Subject":"Export","Date":"2026-12-09T15:30:15Z","Text":"","HTML":"<img src=\"cid:logo@bleo\">","Attachments":[{"PartID":"2","FileName":"Export commandes été.zip","ContentType":"application/zip","ContentID":"","Size":19391},{"PartID":"3","FileName":"../../.ssh/authorized_keys","ContentType":"text/plain","ContentID":"","Size":3}],"Inline":[{"PartID":"1.2.2","FileName":"logo.png","ContentType":"image/png","ContentID":"logo@bleo","Size":70},{"PartID":"1.2.3","FileName":"plan.png","ContentType":"image/png","ContentID":"plan@bleo","Size":80}]}"#;

    #[test]
    fn mailpit_attachments() {
        let list_body = PIT_LIST.replace(r#""Snippet""#, r#""Attachments":3,"Snippet""#);
        let net = Fake::new(&[
            ("GET", "api/v1/messages?limit=50", 200, &list_body),
            ("GET", "api/v1/message/8Xu2", 200, PIT_FILES),
            ("GET", "api/v1/message/8Xu2/part/2", 200, "PK zip"),
            ("GET", "api/v1/message/8Xu2/part/3", 200, "key"),
        ]);
        assert_eq!(list("mailpit", &net, "").unwrap().mails[0].attachments, 3);
        let d = open("mailpit", &net, "8Xu2").unwrap();
        assert_eq!(rows(&d), [("Export commandes été.zip", "application/zip", 19391), ("_._.ssh_authorized_keys", "text/plain", 3), ("plan.png", "image/png", 80)]);
        let (file, saved) = take("mailpit", &net, "8Xu2", "1").unwrap();
        assert_eq!((file.name.as_str(), saved.path.as_str(), saved.size), ("Export commandes été.zip", "/data/8Xu2-0/Export commandes été.zip", 6));
        assert_eq!(take("mailpit", &net, "8Xu2", "2").unwrap().1.name, "8Xu2-1/_._.ssh_authorized_keys");
        assert_eq!(net.files.borrow()[0].1, b"PK zip");
    }

    #[test]
    fn saves_nothing_when_an_attachment_is_not_there() {
        let net = Fake::new(&[
            ("GET", "api/v1/message/8Xu2", 200, PIT_FILES),
            ("GET", "api/v1/message/8Xu2/part/2", 302, "<html>login</html>"),
            ("GET", "api/v1/message/none", 200, r#"{"ID":"none","Attachments":[],"Inline":[]}"#),
        ]);
        for wanted in ["", "9", "logo.png"] {
            assert!(matches!(take("mailpit", &net, "8Xu2", wanted), Err(Fail::NoFile(l)) if l.len() == 3), "{wanted}");
        }
        assert_eq!(take("mailpit", &net, "none", "").unwrap_err(), Fail::NoFile(Vec::new()));
        assert_eq!(take("mailpit", &net, "gone", "1").unwrap_err(), Fail::Gone);
        assert_eq!(take("mailhog", &Fake::new(&[("GET", "api/v1/messages/gone", 200, "null")]), "gone", "1").unwrap_err(), Fail::Gone);
        assert!(net.files.borrow().is_empty());
        assert_eq!(take("mailpit", &net, "8Xu2", "1").unwrap_err(), Fail::Save("HTTP 302".into()));
        assert_eq!(net.files.borrow()[..], [("8Xu2-0/Export commandes été.zip".to_string(), Vec::new())]);
    }

    #[test]
    fn mailhog_attachments() {
        let raw = "From: export@maison-bleo.test\r\nSubject: Export\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"b1\"\r\n\r\n--b1\r\nContent-Type: multipart/related; boundary=\"b2\"\r\n\r\n--b2\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<img src=\"cid:logo@bleo\">\r\n--b2\r\nContent-Type: image/png; name=\"logo.png\"\r\nContent-ID: <logo@bleo>\r\nContent-Disposition: inline; filename=\"logo.png\"\r\nContent-Transfer-Encoding: base64\r\n\r\niVBORw0=\r\n--b2--\r\n--b1\r\nContent-Type: application/zip\r\nContent-Disposition: attachment; filename*=utf-8''Export%20%C3%A9t%C3%A9.zip\r\nContent-Transfer-Encoding: base64\r\n\r\nUEsDBAD/\r\n/oA=\r\n--b1\r\nContent-Type: text/csv; charset=iso-8859-1\r\nContent-Disposition: attachment; filename=\"clients.csv\"\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nnom;Bl=E9o\r\n--b1--\r\n";
        let item = serde_json::json!({ "ID": "K1", "Created": "2026-12-09T15:30:30Z", "Raw": { "Data": raw } }).to_string();
        let net = Fake::new(&[("GET", "api/v2/messages?limit=50", 200, &format!(r#"{{"total":1,"items":[{item}]}}"#)), ("GET", "api/v1/messages/K1", 200, &item)]);
        assert_eq!(list("mailhog", &net, "").unwrap().mails[0].attachments, 2);
        assert_eq!(rows(&open("mailhog", &net, "K1").unwrap()), [("Export été.zip", "application/zip", 8), ("clients.csv", "text/csv", 8)]);
        take("mailhog", &net, "K1", "1").unwrap();
        take("mailhog", &net, "K1", "clients.csv").unwrap();
        assert_eq!(net.files.borrow()[..], [("K1-0/Export été.zip".to_string(), b"PK\x03\x04\x00\xff\xfe\x80".to_vec()), ("K1-1/clients.csv".to_string(), b"nom;Bl\xe9o".to_vec())]);
    }

    #[test]
    fn mailcatcher_attachments() {
        let net = Fake::new(&[
            ("GET", "messages/1.json", 200, r#"{"id":1,"subject":"Export","created_at":"2026-12-09 15:30:30","formats":["source","html"],"attachments":[{"cid":"6b32@735.mail","type":"application/zip","filename":"Export été.zip","size":19391},{"cid":"logo@bleo","type":"image/png","filename":"logo.png","size":70}]}"#),
            ("GET", "messages/1.html", 200, r#"<img src="1/parts/logo@bleo">"#),
            ("GET", "messages/1/parts/6b32%40735.mail", 200, "PK zip"),
        ]);
        assert!(!counts_files("mailcatcher"));
        assert_eq!(rows(&open("mailcatcher", &net, "1").unwrap()), [("Export été.zip", "application/zip", 19391)]);
        assert_eq!(take("mailcatcher", &net, "1", "").unwrap().1.path, "/data/1-0/Export été.zip");
    }

    #[test]
    fn smtp4dev_attachments() {
        let net = Fake::new(&[
            ("GET", "api/messages?pageSize=50", 200, r#"{"results":[{"id":"f2fc","to":[],"attachmentCount":2}],"rowCount":1}"#),
            ("GET", "api/messages/f2fc", 200, r#"{"id":"f2fc","hasPlainTextBody":false,"parts":[{"id":"0","name":"0 - multipart/mixed","isAttachment":false,"headers":[{"name":"Content-Type","value":"multipart/mixed; boundary=b1"}],"childParts":[{"id":"1","name":"1 - text/html","isAttachment":false,"headers":[{"name":"Content-Type","value":"text/html"}],"childParts":[]},{"id":"5","name":"logo.png - image/png","contentId":"logo@bleo","isAttachment":false,"headers":[{"name":"Content-Type","value":"image/png; name=logo.png"}],"childParts":[]},{"id":"6","name":"Export - été.zip - application/zip","isAttachment":true,"size":26370,"headers":[{"name":"Content-Type","value":"application/zip"},{"name":"Content-Disposition","value":"attachment; filename*=utf-8''Export"},{"name":"Content-Transfer-Encoding","value":"base64"}],"childParts":[]},{"id":"10","name":"10 - message/rfc822","isAttachment":true,"size":300,"headers":[{"name":"Content-Type","value":"message/rfc822"}],"childParts":[{"id":"11","name":"inner.csv - text/csv","isAttachment":true,"headers":[],"childParts":[]}]}]}]}"#),
            ("GET", "api/messages/f2fc/html", 200, r#"<img src="api/Messages/f2fc/part/5/content">"#),
            ("GET", "api/messages/f2fc/part/6/content", 200, "PK zip"),
        ]);
        assert_eq!(list("smtp4dev", &net, "").unwrap().mails[0].attachments, 2);
        let d = open("smtp4dev", &net, "f2fc").unwrap();
        assert_eq!(d.attachments.iter().map(|a| (a.name.as_str(), a.kind.as_str(), a.about)).collect::<Vec<_>>(), [("Export - été.zip", "application/zip", true), ("attachment.eml", "message/rfc822", true)]);
        assert!((19_300..19_600).contains(&d.attachments[0].size), "{}", d.attachments[0].size);
        assert_eq!(take("smtp4dev", &net, "f2fc", "1").unwrap().1.size, 6);
    }

    #[test]
    fn mailtrap_attachments() {
        let net = Fake::new(&[
            ("GET", "messages/41", 200, r#"{"id":41,"is_read":true}"#),
            ("GET", "messages/41/body.html", 200, r#"<img src="cid:logo@bleo">"#),
            ("GET", "messages/41/attachments", 200, r#"[{"id":70,"filename":"export.zip","attachment_type":"attachment","content_type":"application/zip","content_id":null,"attachment_size":19391,"download_path":"/api/accounts/3838/sandboxes/4401/messages/41/attachments/70/download"},{"id":71,"filename":"logo.png","attachment_type":"inline","content_type":"image/png","content_id":"<logo@bleo>","attachment_size":70,"download_path":"/x"},{"id":72,"filename":"lost.csv","content_type":"text/csv","attachment_size":1}]"#),
            ("GET", "/api/accounts/3838/sandboxes/4401/messages/41/attachments/70/download", 200, "PK zip"),
        ]);
        assert!(!counts_files("mailtrap"));
        assert_eq!(rows(&open("mailtrap", &net, "41").unwrap()), [("export.zip", "application/zip", 19391), ("lost.csv", "text/csv", 1)]);
        assert_eq!(take("mailtrap", &net, "41", "export.zip").unwrap().1.path, "/data/41-0/export.zip");
        assert_eq!(take("mailtrap", &net, "41", "2").unwrap_err(), Fail::Format);
    }

    #[test]
    fn reads_the_search_syntax() {
        assert_eq!(terms(r#"to:Claire subject:"mot de passe" is:unread commande"#), [("to".into(), "claire".into()), ("subject".into(), "mot de passe".into()), ("is".into(), "unread".into()), (String::new(), "commande".into())]);
        assert_eq!(word("is:unread from:shop"), Some(("from".into(), "shop".into())));
        assert_eq!(word(""), None);
    }
}
