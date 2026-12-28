use crate::files::Attachment;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Mail {
    pub id: String,
    pub from: String,
    pub to: String,
    pub subject: String,
    pub created: String,
    pub snippet: String,
    pub read: bool,
    pub attachments: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Detail {
    pub mail: Mail,
    pub text: String,
    pub html: String,
    pub links: Vec<String>,
    pub attachments: Vec<Attachment>,
}

impl Detail {
    pub fn new(mail: Mail, text: String, html: String, attachments: Vec<Attachment>) -> Self {
        let links = if html.is_empty() { text_links(&text) } else { links(&html) };
        Detail { mail, text, html, links, attachments }
    }
}

pub fn s(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

pub fn named(name: &str, address: &str) -> String {
    let name = name.trim().trim_matches('"');
    if name.is_empty() || name == address { address.to_string() } else { format!("{name} <{address}>") }
}

pub fn links(html: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in html.split("href=").skip(1) {
        let quote = part.chars().next().unwrap_or(' ');
        let link: String = if quote == '"' || quote == '\'' { part[1..].chars().take_while(|c| *c != quote).collect() } else { part.chars().take_while(|c| !c.is_whitespace() && *c != '>').collect() };
        let link = link.replace("&amp;", "&");
        if link.starts_with("http") && !out.contains(&link) {
            out.push(link);
        }
    }
    out
}

pub fn text_links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split(|c: char| c.is_whitespace() || c == '<' || c == '>' || c == '"') {
        let link = word.trim_end_matches(['.', ',', ';', ')', ']']);
        if (link.starts_with("http://") || link.starts_with("https://")) && !out.iter().any(|l| l == link) {
            out.push(link.to_string());
        }
    }
    out
}

pub fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in html.chars() {
        match c {
            '<' => tag = true,
            '>' => {
                tag = false;
                out.push(' ');
            }
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ").replace("&amp;", "&").split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn lando_url(info: &str) -> Option<(String, String)> {
    let v: Value = serde_json::from_str(info.get(info.find('[')?..)?).ok()?;
    let is = |s: &Value, name: &str| ["service", "type"].iter().any(|k| s[k].as_str().is_some_and(|x| x.contains(name)));
    let service = v.as_array()?.iter().find(|s| is(s, "mailpit") || is(s, "mailhog"))?;
    let kind = if is(service, "mailhog") { "mailhog" } else { "mailpit" };
    let urls: Vec<String> = service["urls"].as_array()?.iter().filter_map(Value::as_str).map(String::from).collect();
    let url = urls.iter().find(|u| u.starts_with("http://")).or_else(|| urls.first())?;
    Some((url.trim_end_matches('/').to_string(), kind.to_string()))
}

pub fn sandbox_id(url: &str) -> Option<String> {
    let url = url.trim();
    let rest = ["/sandboxes/", "/inboxes/"].iter().find_map(|k| url.find(k).map(|i| &url[i + k.len()..])).unwrap_or(url);
    let id: String = rest.chars().take_while(char::is_ascii_digit).collect();
    (!id.is_empty()).then_some(id)
}

pub fn host_of(url: &str) -> String {
    let rest = url.trim().split("://").nth(1).unwrap_or_default();
    rest.split(['/', ':', '?', '#']).next().unwrap_or_default().to_lowercase()
}

pub fn address(base: &str, path: &str) -> String {
    let start = base.find("://").map_or(0, |i| i + 3);
    let root = &base[..base[start..].find('/').map_or(base.len(), |i| start + i)];
    match path {
        "" => base.to_string(),
        _ if path.starts_with('/') => format!("{root}{path}"),
        _ => format!("{base}/{path}"),
    }
}

pub fn encode(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_mailer_in_lando_info() {
        let info = r#"Some warning
[{"service":"appserver_nginx","type":"symfony-nginx","urls":["http://maison-bleo.lndo.site:8000/"]},{"service":"mailpit","type":"compose","urls":["https://mailpit-maison-bleo.lndo.site/","http://mailpit-maison-bleo.lndo.site:8000/"]}]"#;
        assert_eq!(lando_url(info), Some(("http://mailpit-maison-bleo.lndo.site:8000".into(), "mailpit".into())));
        let hog = r#"[{"service":"mail","type":"mailhog","urls":["http://mail.maison-bleo.lndo.site/"]}]"#;
        assert_eq!(lando_url(hog), Some(("http://mail.maison-bleo.lndo.site".into(), "mailhog".into())));
        assert_eq!(lando_url(r#"[{"service":"appserver","type":"php","urls":[]}]"#), None);
    }

    #[test]
    fn reads_links_addresses_and_ids() {
        assert_eq!(links(r#"<a href="https://shop.test/o/1?a=1&amp;b=2">x</a> <a href='https://shop.test/x'>x</a> <a href="mailto:a@b">m</a> <a href="https://shop.test/x">y</a>"#), ["https://shop.test/o/1?a=1&b=2", "https://shop.test/x"]);
        assert_eq!(text_links("Voir https://shop.test/a. Ou <https://shop.test/b>, puis https://shop.test/a"), ["https://shop.test/a", "https://shop.test/b"]);
        assert_eq!(named("\"Maison Bléo\"", "no-reply@maison-bleo.test"), "Maison Bléo <no-reply@maison-bleo.test>");
        assert_eq!(named("", "a@b.test"), "a@b.test");
        assert_eq!(sandbox_id("https://mailtrap.io/sandboxes/2564102/settings").as_deref(), Some("2564102"));
        assert_eq!(sandbox_id("https://mailtrap.io/inboxes/42/messages").as_deref(), Some("42"));
        assert_eq!(sandbox_id("https://mailtrap.io/"), None);
        assert_eq!(host_of("https://Mails.Staging.test:8443/x"), "mails.staging.test");
        assert_eq!([address("https://m.test/pit", "api/v1/messages"), address("https://m.test/pit", ""), address("https://m.test/pit", "/files/1"), address("http://m.test:8025", "/files/1")], ["https://m.test/pit/api/v1/messages", "https://m.test/pit", "https://m.test/files/1", "http://m.test:8025/files/1"]);
        assert_eq!(plain("<p>Bonjour&nbsp;<b>Claire</b></p>"), "Bonjour Claire");
        assert_eq!(encode("subject:commande #1"), "subject%3Acommande%20%231");
    }
}
