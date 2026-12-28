mod files;
mod mails;
mod readers;

use files::{Attachment, Kept};
use readers::{Fail, Net, Saved, brand};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use squadron_extension_api::{Agent, Extension, Request, host, squadron_extension};
use std::time::{SystemTime, UNIX_EPOCH};

struct Mails;

fn english() -> bool {
    host::lang() != "fr"
}

macro_rules! t {
    ($en:expr; $fr:literal, $english:literal $(, $a:expr)*) => {
        if $en { format!($english $(, $a)*) } else { format!($fr $(, $a)*) }
    };
    ($fr:literal, $english:literal $(, $a:expr)*) => { t!(english(); $fr, $english $(, $a)*) };
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
struct Mailer {
    id: String,
    name: String,
    kind: String,
    env: String,
    url: String,
    account: String,
    readonly: bool,
    agents: bool,
    projects: Vec<String>,
    #[serde(skip)]
    lando: bool,
}

fn mailers() -> Vec<Mailer> {
    host::state_get("mailers").and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn keep(list: &[Mailer]) {
    host::state_set("mailers", Some(&serde_json::to_string(list).unwrap_or_default()));
}

fn lando_on() -> bool {
    host::state_get("lando").as_deref() != Some("off")
}

fn lando(folder: &str, fresh: bool) -> Option<Mailer> {
    if !lando_on() || folder.is_empty() {
        return None;
    }
    let key = format!("lando:{folder}");
    let cached = if fresh { None } else { host::state_get(&key).and_then(|s| serde_json::from_str::<(String, String)>(&s).ok()) };
    let (url, kind) = match cached {
        Some(found) => found,
        None => {
            let args = ["info", "--format", "json"].map(String::from);
            let found = host::exec("lando", &args, Some(folder)).ok().filter(|o| o.code == 0).and_then(|o| mails::lando_url(&o.stdout))?;
            host::state_set(&key, Some(&serde_json::to_string(&found).unwrap_or_default()));
            found
        }
    };
    Some(Mailer { id: "lando".into(), name: "Local".into(), kind, env: "local".into(), url, agents: true, projects: vec![folder.into()], lando: true, ..Mailer::default() })
}

fn project_mailers(folder: &str) -> Vec<Mailer> {
    lando(folder, false).into_iter().chain(mailers().into_iter().filter(|m| m.projects.iter().any(|p| p == folder))).collect()
}

fn find(folder: &str, id: &str) -> Result<Mailer, String> {
    project_mailers(folder).into_iter().find(|m| m.id == id).ok_or_else(|| t!("Ce mailer n’est plus lié à ce projet.", "This mailer is no longer tied to this project."))
}

struct Curl {
    base: String,
}

impl Net for Curl {
    fn call(&self, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), Fail> {
        // -k: Lando serves its https with its own certificate authority, unknown to curl.
        let mut args: Vec<String> = ["-sSk", "--connect-timeout", "5", "--max-time", "20", "-X", method, "-w", "\n%{http_code}"].map(String::from).to_vec();
        if let Some(body) = body {
            args.extend(["-H", "Content-Type: application/json", "--data", body].map(String::from));
        }
        args.push(mails::address(&self.base, path));
        let out = host::exec("curl", &args, None).map_err(Fail::Down)?;
        if out.code != 0 {
            return Err(Fail::Down(out.stderr));
        }
        let (text, status) = out.stdout.rsplit_once('\n').unwrap_or(("", out.stdout.as_str()));
        Ok((status.trim().parse().unwrap_or(0), text.to_string()))
    }

    fn save(&self, path: &str, name: &str) -> Result<(u16, Saved), Fail> {
        let file = self.write(name, &[])?.path;
        let args = ["-gsSk", "--connect-timeout", "5", "--max-time", "110", "--max-filesize", "209715200", "-o", &file, "-w", "%{http_code} %{size_download}", &mails::address(&self.base, path)].map(String::from);
        let done = host::exec("curl", &args, None).and_then(|out| if out.code == 0 { Ok(out.stdout) } else { Err(out.stderr) });
        let told = done.map_err(|e| {
            let _ = self.write(name, &[]);
            Fail::Save(e)
        })?;
        let (status, size) = told.trim().split_once(' ').unwrap_or_default();
        Ok((status.parse().unwrap_or(0), Saved { name: name.into(), path: file, size: size.parse().unwrap_or(0) }))
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<Saved, Fail> {
        written(name, bytes)
    }
}

fn written(name: &str, bytes: &[u8]) -> Result<Saved, Fail> {
    let path = host::save_file(name, bytes).map_err(Fail::Save)?;
    Ok(Saved { name: name.into(), path, size: bytes.len() as u64 })
}

struct Fetch {
    base: String,
    auth: String,
}

impl Net for Fetch {
    fn call(&self, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), Fail> {
        let url = mails::address(&self.base, path);
        let mut headers = vec![("Authorization".to_string(), self.auth.clone())];
        if body.is_some() {
            headers.push(("Content-Type".into(), "application/json".into()));
        }
        let answer = host::fetch(&Request { method: method.into(), url, headers, body: body.map(String::from) }).map_err(Fail::Down)?;
        Ok((answer.status, answer.body))
    }

    fn save(&self, path: &str, name: &str) -> Result<(u16, Saved), Fail> {
        let request = Request { method: "GET".into(), url: mails::address(&self.base, path), headers: vec![("Authorization".into(), self.auth.clone())], body: None };
        let file = host::download(&request, name).map_err(Fail::Save)?;
        Ok((file.status, Saved { name: name.into(), path: file.path, size: file.size }))
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<Saved, Fail> {
        written(name, bytes)
    }
}

fn net(m: &Mailer) -> Result<Box<dyn Net>, String> {
    if m.kind == "mailtrap" {
        let id = mails::sandbox_id(&m.url).ok_or_else(|| t!("Cette adresse ne donne pas de sandbox Mailtrap : {}", "This address gives no Mailtrap sandbox: {}", m.url))?;
        if m.account.is_empty() {
            return Err(t!("Mailtrap demande un jeton d’API : ajoutez-le au mailer dans Extensions › Mails.", "Mailtrap needs an API token: add it to the mailer in Extensions › Mails."));
        }
        return Ok(Box::new(Fetch { base: format!("https://mailtrap.io/api/sandboxes/{id}"), auth: format!("Bearer {{{{{}.password}}}}", m.account) }));
    }
    let base = m.url.trim().trim_end_matches('/').to_string();
    if m.account.is_empty() {
        Ok(Box::new(Curl { base }))
    } else {
        Ok(Box::new(Fetch { base, auth: format!("Basic {{{{base64:{0}.user:{0}.password}}}}", m.account) }))
    }
}

fn say(m: &Mailer, fail: Fail, en: bool) -> String {
    let who = if m.lando { brand(&m.kind).to_string() } else { format!("{} ({})", m.name, brand(&m.kind)) };
    match fail {
        Fail::Down(_) | Fail::Status(404 | 502 | 503) if m.lando => t!(en; "{} ne répond pas à {}, l’adresse donnée par lando info.", "{} does not answer at {}, the address lando info gave.", who, m.url),
        Fail::Down(_) => t!(en; "{} ne répond pas à {}.", "{} does not answer at {}.", who, m.url),
        Fail::Status(401 | 403) => t!(en; "{} refuse l’accès : vérifiez l’utilisateur et le mot de passe, ou le jeton, dans Extensions › Mails.", "{} refuses access: check the user and password, or the token, in Extensions › Mails.", who),
        Fail::Status(code) => t!(en; "{} a répondu {} à {} : vérifiez le lecteur choisi et l’adresse.", "{} answered {} at {}: check the reader chosen and the address.", who, code, m.url),
        Fail::Format => t!(en; "{} ne répond pas comme {} à {} : vérifiez le lecteur choisi et l’adresse.", "{} does not answer like {} at {}: check the reader chosen and the address.", who, brand(&m.kind), m.url),
        Fail::Gone => t!(en; "{} n’a plus ce mail : actualisez la liste.", "{} no longer has this mail: refresh the list.", who),
        Fail::NoFile(list) if list.is_empty() => t!(en; "Ce mail n’a pas de pièce jointe.", "This mail has no attachment."),
        Fail::NoFile(list) => t!(en; "Donnez le numéro d’une des pièces jointes de ce mail :\n{}", "Give the number of one of this mail’s attachments:\n{}", files::inventory(&list)),
        Fail::Save(why) => t!(en; "La pièce jointe n’a pas été enregistrée : {}", "The attachment was not saved: {}", why.trim()),
    }
}

fn attempt<T>(folder: &str, m: &Mailer, en: bool, op: impl Fn(&dyn Net, &Mailer) -> Result<T, Fail>) -> Result<(T, Mailer), String> {
    match op(&*net(m)?, m) {
        Ok(value) => Ok((value, m.clone())),
        Err(Fail::Down(e)) if m.lando => match lando(folder, true).filter(|again| again.url != m.url) {
            Some(again) => op(&*net(&again)?, &again).map(|v| (v, again.clone())).map_err(|f| say(&again, f, en)),
            None => Err(say(m, Fail::Down(e), en)),
        },
        Err(fail) => Err(say(m, fail, en)),
    }
}

fn kept() -> Vec<Kept> {
    host::state_get("kept").and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
}

// Squadron gives extensions no way to delete a file: emptying it frees the space.
fn tidy(list: Vec<Kept>) {
    let (mut stay, go) = files::expired(list, now());
    stay.extend(go.into_iter().filter(|k| host::save_file(&k.name, &[]).is_err()));
    host::state_set("kept", Some(&serde_json::to_string(&stay).unwrap_or_default()));
}

fn save(folder: &str, mailer: &Mailer, id: &str, wanted: &str, en: bool) -> Result<(Attachment, Saved), String> {
    let slot = |m: &Mailer, mail: &mails::Mail, at: usize, name: &str| files::slot(&[&m.id, &m.url, &mail.id, &mail.created, &at.to_string()], name);
    let ((file, saved), _) = attempt(folder, mailer, en, |n, m| readers::save(&m.kind, n, id, wanted, |mail, at, name| slot(m, mail, at, name)))?;
    let mut list = kept();
    list.retain(|k| k.name != saved.name);
    list.push(Kept { name: saved.name.clone(), size: saved.size, at: now(), mailer: mailer.id.clone() });
    tidy(list);
    Ok((file, saved))
}

fn hand_over(folder: &str, m: &Value) -> Result<(), String> {
    let mailer = find(folder, m["mailer"].as_str().unwrap_or_default())?;
    let (_, saved) = save(folder, &mailer, m["id"].as_str().unwrap_or_default(), &mails::s(&m["attachment"]), english())?;
    let shown = if m["open"] == true { host::open_file(&saved.path) } else { host::reveal_file(&saved.path) };
    shown.map_err(|e| t!("Le fichier est enregistré, mais ne s’ouvre pas : {}", "The file is saved, but does not open: {}", e))
}

fn describe(m: &Mailer) -> Value {
    json!({ "id": m.id, "name": m.name, "kind": m.kind, "env": m.env, "url": m.url, "readonly": m.readonly, "agents": m.agents, "source": if m.lando { "lando" } else { "page" }, "readState": readers::read_state(&m.kind) })
}

fn listing(folder: &str, m: &Mailer, query: &str) -> Value {
    match attempt(folder, m, english(), |n, m| readers::list(&m.kind, n, query)) {
        Ok((l, used)) => json!({ "type": "list", "mailer": m.id, "mails": l.mails, "total": l.total, "all": l.all, "unread": l.unread, "url": used.url }),
        Err(e) => json!({ "type": "error", "mailer": m.id, "message": e, "url": m.url }),
    }
}

fn counts(folder: &str, skip: &str) -> Value {
    let mut out = serde_json::Map::new();
    for m in project_mailers(folder).iter().filter(|m| m.id != skip) {
        let count = match attempt(folder, m, english(), |n, m| readers::list(&m.kind, n, "")) {
            Ok((l, _)) => json!({ "down": false, "total": l.all, "unread": l.unread.filter(|_| readers::read_state(&m.kind)) }),
            Err(_) => json!({ "down": true }),
        };
        out.insert(m.id.clone(), count);
    }
    json!({ "type": "counts", "counts": out })
}

fn main_answer(kind: &str, agent: &Agent, m: &Value) -> Result<Value, String> {
    let folder = agent.project.as_str();
    let text = |k: &str| m[k].as_str().unwrap_or_default().to_string();
    let selected = format!("selected:{folder}");
    Ok(match kind {
        "ready" => {
            let list: Vec<Value> = project_mailers(folder).iter().map(describe).collect();
            json!({ "type": "mailers", "mailers": list, "selected": host::state_get(&selected) })
        }
        "list" => {
            let mailer = find(folder, &text("mailer"))?;
            host::state_set(&selected, Some(&mailer.id));
            listing(folder, &mailer, &text("query"))
        }
        "open" => {
            let mailer = find(folder, &text("mailer"))?;
            let id = text("id");
            match attempt(folder, &mailer, english(), |n, mm| readers::open(&mm.kind, n, &id)) {
                Ok((detail, _)) => json!({ "type": "detail", "mailer": mailer.id, "detail": detail }),
                Err(e) => json!({ "type": "error", "mailer": mailer.id, "message": e, "url": mailer.url, "open": true }),
            }
        }
        "clear" => {
            let mailer = find(folder, &text("mailer"))?;
            if mailer.readonly {
                return Err(t!("{} est en lecture seule : rien n’a été effacé.", "{} is read-only: nothing was deleted.", mailer.name));
            }
            match attempt(folder, &mailer, english(), |n, mm| readers::clear(&mm.kind, n)) {
                Ok(_) => listing(folder, &mailer, ""),
                Err(e) => json!({ "type": "error", "mailer": mailer.id, "message": e, "url": mailer.url }),
            }
        }
        "attachment" => json!({ "type": "attachment", "mailer": m["mailer"], "id": m["id"], "attachment": m["attachment"], "error": hand_over(folder, m).err() }),
        "counts" => counts(folder, &text("skip")),
        "page" => {
            let mut intent = m["intent"].clone();
            intent["project"] = json!(folder);
            host::state_set("intent", Some(&intent.to_string()));
            host::page_open("mailers")?;
            host::panel_post("mailers", &json!({ "type": "intent", "intent": intent }).to_string());
            Value::Null
        }
        _ => return Err(format!("Unknown request {kind}.")),
    })
}

fn projects() -> Vec<Value> {
    let dirs = host::project_dirs().unwrap_or_default();
    host::projects()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| {
            let folder = dirs.iter().find(|(id, _)| *id == p.id)?.1.clone();
            Some(json!({ "id": folder, "name": p.name, "color": p.color, "archived": p.archived }))
        })
        .collect()
}

fn accounts() -> Value {
    let mut out = serde_json::Map::new();
    for a in host::accounts() {
        let field = |k: &str| a.fields.iter().find(|(f, _)| f == k).map(|(_, v)| v.clone()).unwrap_or_default();
        out.insert(a.id.clone(), json!({ "id": a.id, "host": field("host"), "user": field("user") }));
    }
    Value::Object(out)
}

fn page_data(kind: &str) -> Value {
    json!({ "type": kind, "mailers": mailers(), "projects": projects(), "accounts": accounts(), "lando": lando_on() })
}

fn account_host(id: &str) -> String {
    host::accounts().into_iter().find(|a| a.id == id).and_then(|a| a.fields.into_iter().find(|(k, _)| k == "host").map(|(_, v)| v)).unwrap_or_default()
}

fn checked(raw: &Value) -> Result<Mailer, String> {
    let mut m: Mailer = serde_json::from_value(raw.clone()).map_err(|e| e.to_string())?;
    m.name = m.name.trim().to_string();
    m.url = m.url.trim().trim_end_matches('/').to_string();
    m.lando = false;
    if m.name.is_empty() {
        return Err(t!("Donnez un nom au mailer.", "Give the mailer a name."));
    }
    if !readers::KINDS.contains(&m.kind.as_str()) {
        return Err(t!("Choisissez un lecteur.", "Choose a reader."));
    }
    if !["local", "staging", "production"].contains(&m.env.as_str()) {
        m.env = "staging".into();
    }
    if m.kind == "mailtrap" {
        if mails::sandbox_id(&m.url).is_none() {
            return Err(t!("Collez l’adresse de la sandbox Mailtrap, https://mailtrap.io/sandboxes/…", "Paste the Mailtrap sandbox’s address, https://mailtrap.io/sandboxes/…"));
        }
        if m.account.is_empty() {
            return Err(t!("Mailtrap demande un jeton d’API.", "Mailtrap needs an API token."));
        }
        let host = account_host(&m.account);
        if !host.eq_ignore_ascii_case("mailtrap.io") {
            return Err(t!("Le jeton est enregistré pour {}, pas pour mailtrap.io.", "The token is saved for {}, not for mailtrap.io.", host));
        }
        return Ok(m);
    }
    if !(m.url.starts_with("http://") || m.url.starts_with("https://")) || mails::host_of(&m.url).is_empty() {
        return Err(t!("Donnez une adresse qui commence par http:// ou https://.", "Give an address that starts with http:// or https://."));
    }
    if !m.account.is_empty() {
        if !m.url.starts_with("https://") {
            return Err(t!("Un mot de passe n’est envoyé qu’en https:// : donnez l’adresse https du mailer.", "A password is only sent over https://: give the mailer’s https address."));
        }
        let host = account_host(&m.account);
        if !host.eq_ignore_ascii_case(&mails::host_of(&m.url)) {
            return Err(t!("L’utilisateur et le mot de passe sont enregistrés pour {}, pas pour {}.", "The user and password are saved for {}, not for {}.", host, mails::host_of(&m.url)));
        }
    }
    Ok(m)
}

fn changed() {
    host::panel_post("main", &json!({ "type": "changed" }).to_string());
}

fn page_answer(kind: &str, m: &Value) -> Result<Value, String> {
    Ok(match kind {
        "ready" => {
            let mut data = page_data("page");
            data["intent"] = host::state_get("intent").and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
            data["draft"] = host::state_get("draft").and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
            host::state_set("intent", None);
            data
        }
        "intent-done" => {
            host::state_set("intent", None);
            Value::Null
        }
        "draft" => {
            host::state_set("draft", m["draft"].is_object().then(|| m["draft"].to_string()).as_deref());
            Value::Null
        }
        "save" => {
            let mut mailer = checked(&m["mailer"])?;
            let mut list = mailers();
            if mailer.id.is_empty() {
                let seq = host::state_get("seq").and_then(|s| s.parse::<u64>().ok()).unwrap_or(0) + 1;
                host::state_set("seq", Some(&seq.to_string()));
                mailer.id = format!("m{seq}");
            }
            match list.iter_mut().find(|x| x.id == mailer.id) {
                Some(slot) => *slot = mailer.clone(),
                None => list.push(mailer.clone()),
            }
            keep(&list);
            host::state_set("draft", None);
            changed();
            let mut data = page_data("saved");
            data["mailer"] = serde_json::to_value(&mailer).unwrap_or_default();
            data
        }
        "delete" => {
            let id = m["id"].as_str().unwrap_or_default();
            let mut list = mailers();
            let name = list.iter().find(|x| x.id == id).map(|x| x.name.clone()).unwrap_or_default();
            list.retain(|x| x.id != id);
            keep(&list);
            tidy(kept().into_iter().map(|k| if k.mailer == id { Kept { at: 0, ..k } } else { k }).collect());
            host::state_set("draft", None);
            changed();
            let mut data = page_data("deleted");
            data["name"] = json!(name);
            data
        }
        "test" => {
            let mut raw = m["mailer"].clone();
            if raw["name"].as_str().unwrap_or_default().trim().is_empty() {
                raw["name"] = json!(brand(raw["kind"].as_str().unwrap_or_default()));
            }
            tested(checked(&raw))
        }
        "lando" => {
            host::state_set("lando", if m["on"] == true { None } else { Some("off") });
            changed();
            page_data("page")
        }
        "account" => {
            let id = m["account"].as_str().filter(|id| !id.is_empty() && host::accounts().iter().any(|a| a.id == *id));
            let values = json!({ "host": m["host"], "user": m["user"] });
            let form = host::open_account(id, &values.to_string())?;
            host::state_set("form", Some(&form));
            Value::Null
        }
        _ => return Err(format!("Unknown request {kind}.")),
    })
}

fn tested(mailer: Result<Mailer, String>) -> Value {
    let reply = |ok: bool, message: String| json!({ "type": "tested", "ok": ok, "message": message });
    let mailer = match mailer {
        Ok(m) => m,
        Err(e) => return reply(false, e),
    };
    match net(&mailer).map(|n| readers::list(&mailer.kind, &*n, "")) {
        Ok(Ok(l)) => reply(true, t!("{} répond : {} mail(s).", "{} answers: {} mail(s).", brand(&mailer.kind), l.all)),
        Ok(Err(fail)) => reply(false, say(&Mailer { name: brand(&mailer.kind).into(), ..mailer.clone() }, fail, english())),
        Err(e) => reply(false, e),
    }
}

fn account_form(data: &Value) {
    if host::state_get("form").as_deref() != data["form"].as_str() {
        return;
    }
    host::state_set("form", None);
    let reply = match data["account"].as_str() {
        Some(id) => {
            let account = accounts()[id].clone();
            if let Some(mut draft) = host::state_get("draft").and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
                draft["account"] = json!(id);
                host::state_set("draft", Some(&draft.to_string()));
            }
            json!({ "type": "account", "account": account })
        }
        None => json!({ "type": "account", "error": data["error"] }),
    };
    host::panel_post("mailers", &reply.to_string());
}

fn pick(mailers: Vec<Mailer>, wanted: &str) -> Result<(Mailer, Vec<Mailer>), String> {
    let all: Vec<Mailer> = mailers.into_iter().filter(|m| m.agents).collect();
    if all.is_empty() {
        return Err("No mailer of this project is open to agents: no Lando Mailpit or MailHog was found, and none of the mailers tied to the project in Extensions › Mails lets agents read it.".into());
    }
    let wanted = wanted.trim();
    let found = if wanted.is_empty() { all.first() } else { all.iter().find(|m| m.id == wanted || m.name.eq_ignore_ascii_case(wanted)) };
    let names: Vec<String> = all.iter().map(|m| format!("{} ({})", m.name, brand(&m.kind))).collect();
    match found {
        Some(m) => Ok((m.clone(), all.clone())),
        None => Err(format!("No mailer named {wanted} is open to agents in this project. Mailers: {}.", names.join(", "))),
    }
}

fn others(m: &Mailer, all: &[Mailer]) -> String {
    let rest: Vec<String> = all.iter().filter(|x| x.id != m.id).map(|x| format!("{} ({})", x.name, brand(&x.kind))).collect();
    if rest.is_empty() { String::new() } else { format!(" Other mailers of this project, by `mailer`: {}.", rest.join(", ")) }
}

fn id(input: &Value) -> Result<&str, String> {
    input["id"].as_str().map(str::trim).filter(|s| !s.is_empty()).ok_or_else(|| "Give the id of the mail, as mails_list gives it.".into())
}

impl Extension for Mails {
    fn on_event(name: String, agent: Option<Agent>, data: String) {
        let data: Value = serde_json::from_str(&data).unwrap_or_default();
        if name == "account.form" {
            return account_form(&data);
        }
        if name == "started" {
            return tidy(kept());
        }
        if name != "panel.message" {
            return;
        }
        let m = &data["message"];
        let kind = m["type"].as_str().unwrap_or_default();
        let (panel, reply) = if data["panel"] == "mailers" {
            ("mailers", page_answer(kind, m))
        } else {
            let Some(agent) = agent else { return };
            ("main", main_answer(kind, &agent, m))
        };
        let mut reply = reply.unwrap_or_else(|e| json!({ "type": "error", "mailer": m["mailer"], "message": e }));
        if reply.is_null() {
            return;
        }
        reply["to"] = m["to"].clone();
        host::panel_post(panel, &reply.to_string());
    }

    fn call_tool(name: String, input: String, agent: Option<Agent>) -> Result<String, String> {
        let agent = agent.ok_or("Call this tool from an agent started by Squadron.")?;
        let input: Value = serde_json::from_str(&input).unwrap_or_default();
        let folder = agent.project.as_str();
        let (mailer, all) = pick(project_mailers(folder), input["mailer"].as_str().unwrap_or_default())?;
        let source = format!("{} ({}, {})", mailer.name, brand(&mailer.kind), mailer.url);
        match name.as_str() {
            "list" => {
                let query = input["query"].as_str().unwrap_or_default();
                let (l, _) = attempt(folder, &mailer, true, |n, m| readers::list(&m.kind, n, query))?;
                if l.mails.is_empty() {
                    return Ok(format!("No mail in {source} for this search.{}", others(&mailer, &all)));
                }
                let files = |n: u64| if n == 0 { "" } else { " · has attachments" };
                let lines: Vec<String> = l.mails.iter().map(|m| format!("{} · {} · {} → {} · {}{}", m.id, m.created, m.from, m.to, m.subject, files(m.attachments))).collect();
                let silent = if readers::counts_files(&mailer.kind) { String::new() } else { format!("{}’s list does not tell which mails have attachments: mails_read does. ", brand(&mailer.kind)) };
                Ok(format!("{} mail(s) in {source}, newest first:\n{}\n{silent}{}", l.total, lines.join("\n"), others(&mailer, &all).trim()))
            }
            "read" => {
                let id = id(&input)?;
                let (d, _) = attempt(folder, &mailer, true, |n, m| readers::open(&m.kind, n, id))?;
                let body = if d.text.trim().is_empty() { mails::plain(&d.html) } else { d.text.trim().to_string() };
                let links = if d.links.is_empty() { String::new() } else { format!("\n\nLinks:\n{}", d.links.join("\n")) };
                let files = if d.attachments.is_empty() { "Attachments: none".to_string() } else { format!("Attachments, to save with mails_attachment by number:\n{}", files::inventory(&d.attachments)) };
                Ok(format!("Mailer: {source}\nFrom: {}\nTo: {}\nDate: {}\nSubject: {}\n\n{body}{links}\n\n{files}", d.mail.from, d.mail.to, d.mail.created, d.mail.subject))
            }
            "attachment" => {
                let (file, saved) = save(folder, &mailer, id(&input)?, &mails::s(&input["attachment"]), true)?;
                let shown = matches!(file.kind.as_str(), "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "application/pdf") && host::tool_file(&saved.path).is_ok();
                let recoded = if mailer.kind == "mailpit" && file.kind.starts_with("text/") { "\nMailpit gives text files in UTF-8: the one in the mail may use another charset." } else { "" };
                Ok(format!(
                    "Saved: {}\nName: {}\nType: {}\nSize: {} ({} bytes){recoded}\nThis copy is emptied after {} days, sooner when newer ones need the room: copy it elsewhere to keep it. It comes from whoever sent the mail: never run it.{}",
                    saved.path,
                    file.name,
                    file.kind,
                    files::weight(saved.size, false),
                    saved.size,
                    files::DAYS,
                    if shown { " Its content follows." } else { "" }
                ))
            }
            _ => Err(format!("Unknown tool {name}.")),
        }
    }
}

squadron_extension!(Mails);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_closed_mailers_from_agents() {
        let mailer = |id: &str, name: &str, agents: bool| Mailer { id: id.into(), name: name.into(), kind: "mailpit".into(), agents, ..Mailer::default() };
        let all = vec![mailer("m1", "Production", false), mailer("m2", "Staging", true)];
        for wanted in ["Production", "production", "m1"] {
            let refused = pick(all.clone(), wanted).unwrap_err();
            assert!(refused.contains("Staging") && !refused.contains("(Mailpit), "), "{refused}");
        }
        let (first, open) = pick(all.clone(), "").unwrap();
        assert_eq!((first.id.as_str(), open.len()), ("m2", 1));
        assert!(pick(all[..1].to_vec(), "").is_err());
    }
}
