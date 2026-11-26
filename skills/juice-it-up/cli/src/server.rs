use super::*;
use percent_encoding::percent_decode_str;
use std::io::Read;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};
use url::form_urlencoded;

const HTML: &str = "text/html; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";
const JS: &str = "text/javascript";
const JSON: &str = "application/json";
const HARNESS: &str = include_str!("../../assets/lab-harness.html");
const APPROVAL_HEADERS: &[(&str, &str)] = &[
    (
        "Content-Security-Policy",
        "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'",
    ),
    ("Cross-Origin-Opener-Policy", "same-origin"),
];
static HELP_FIELD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{([^}]+)\}\}").unwrap());

pub(super) fn help(locale: &Locale) -> String {
    HELP_FIELD
        .replace_all(
            include_str!("help.txt"),
            |cap: &regex::Captures<'_>| match &cap[1] {
                "LANGUAGES" => LOCALES
                    .as_object()
                    .unwrap()
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("|"),
                "juice-it-up workflow state" => locale
                    .text("jiu — juice-it-up workflow state")
                    .replace("jiu — ", ""),
                key => locale.text(key),
            },
        )
        .into_owned()
}
fn mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "html" => HTML,
        "js" | "mjs" => JS,
        "css" => "text/css",
        "json" => JSON,
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "gif" => "image/gif",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "glb" => "model/gltf-binary",
        "md" => "text/markdown; charset=utf-8",
        _ => "application/octet-stream",
    }
}
fn escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}
struct Reply {
    status: u16,
    content_type: &'static str,
    body: Vec<u8>,
    headers: Vec<(String, String)>,
}
impl Reply {
    fn new(status: u16, content_type: &'static str, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            content_type,
            body: body.into(),
            headers: vec![],
        }
    }
    fn text(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self::new(status, TEXT, body)
    }
    fn json(status: u16, value: &V) -> Result<Self> {
        Ok(Self::new(status, JSON, serde_json::to_vec(value)?))
    }
    fn approval(mut self) -> Self {
        self.headers.extend(
            APPROVAL_HEADERS
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string())),
        );
        self
    }
    fn send(self, request: Request) -> std::io::Result<()> {
        let mut response = Response::from_data(self.body).with_status_code(StatusCode(self.status));
        for (name, value) in [
            ("Content-Type", self.content_type),
            ("Cache-Control", "no-store"),
        ]
        .into_iter()
        .chain(self.headers.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        {
            response.add_header(Header::from_bytes(name, value).expect("valid response header"));
        }
        request.respond(response)
    }
}
fn header<'a>(req: &'a Request, name: &str) -> &'a str {
    req.headers()
        .iter()
        .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
        .map_or("", |h| h.value.as_str())
}
fn body(req: &mut Request, limit: u64) -> Result<Option<Vec<u8>>> {
    let mut bytes = vec![];
    if req
        .body_length()
        .is_some_and(|length| length as u64 > limit)
    {
        return Ok(None);
    }
    req.as_reader().take(limit + 1).read_to_end(&mut bytes)?;
    Ok((bytes.len() as u64 <= limit).then_some(bytes))
}

struct Lab<'a> {
    dir: &'a Path,
    locale: &'a Locale,
    port: u16,
}
impl Lab<'_> {
    fn url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.port)
    }
    fn approval_origin(&self) -> String {
        format!("http://localhost:{}", self.port)
    }
    fn approval_page(
        &self,
        s: &State,
        batch: &flow::Batch,
        message: Option<String>,
        l: &Locale,
    ) -> String {
        let t = |key: &str| escape(&l.text(key));
        let title = t("Approve recommended changes");
        let lang = &l.language;
        let theme = if l.theme == "system" {
            "light dark"
        } else {
            l.theme.as_str()
        };
        let back = t("Back to Lab");
        let lab = escape(&self.url());
        let subject = escape(st(&s.run["title"]));
        let mut html = format!(
            r#"<!doctype html>
<html lang="{lang}"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · jjuicer</title>
<style>
:root {{ color-scheme: {theme}; font: 16px/1.55 system-ui,sans-serif; }}
body {{ max-width: 38rem; margin: 3rem auto; padding: 0 1.25rem; }}
h1 {{ line-height: 1.16; margin-block: 2rem 1rem; }}
li {{ margin-block: .5rem; }} small {{ opacity: .75; }}
button {{ font: inherit; padding: .55rem .9rem; cursor: pointer; }}
</style>
<main><a href="{lab}">{back}</a><h1>{title}</h1><p>{subject}</p>"#
        );
        use std::fmt::Write as _;
        if let Some(message) = &message {
            let _ = write!(&mut html, r#"<p role="status">{}</p>"#, escape(message));
        }
        if !batch.entries.is_empty() {
            html.push_str("<ol>");
            for row in &batch.entries {
                let _ = write!(
                    &mut html,
                    "<li><strong>{}</strong> · {} <small>{}</small></li>",
                    escape(st(&row["title"])),
                    escape(st(&row["name"])),
                    escape(st(&row["ref"]))
                );
            }
            html.push_str("</ol>");
        } else {
            let _ = write!(&mut html, "<p>{}</p>", t("No pending recommended changes."));
        }
        if !batch.blocked.is_empty() {
            let _ = write!(&mut html, "<h2>{}</h2><ul>", t("Resolve before approving"));
            for issue in &batch.blocked {
                let _ = write!(&mut html, "<li>{}</li>", escape(issue));
            }
            html.push_str("</ul>");
        }
        if let Some(token) = &batch.token
            && message.is_none()
        {
            let approval = format!("/approve?lang={lang}&theme={}", l.theme);
            let _ = write!(
                &mut html,
                r#"<p>{}</p><form method="post" action="{}"><input type="hidden" name="batch" value="{}"><button type="submit">{}</button></form>"#,
                t("Authorize the controller to implement these exact revisions in the project."),
                escape(&approval),
                escape(token),
                t("Approve all for implementation")
            );
        }
        html.push_str("</main></html>");
        html
    }
    fn approve(&self, req: &mut Request, path: &str, query: &str) -> Result<Reply> {
        if req.method() == &Method::Get && path == "/" {
            let mut reply = Reply::text(302, "");
            reply.headers.push(("Location".into(), self.url()));
            return Ok(reply);
        }
        if path != "/approve" {
            return Ok(Reply::text(404, "not found"));
        }
        let query = form_urlencoded::parse(query.as_bytes()).collect::<HashMap<_, _>>();
        let mut l = self
            .locale
            .with_language(query.get("lang").map(|v| v.as_ref()).unwrap_or(""));
        if let Some(theme) = query.get("theme")
            && matches!(theme.as_ref(), "light" | "dark" | "system")
        {
            l.theme = theme.to_string();
        }
        if req.method() == &Method::Get {
            let _guard = lock(&self.dir.join(".controller.lock"))?;
            let s = State::load(self.dir)?;
            let batch = flow::approval_batch(self.dir, &s, &l)?;
            return Ok(Reply::new(200, HTML, self.approval_page(&s, &batch, None, &l)).approval());
        }
        if req.method() != &Method::Post
            || header(req, "Origin") != self.approval_origin()
            || header(req, "Sec-Fetch-Site") != "same-origin"
            || header(req, "Content-Type") != "application/x-www-form-urlencoded"
        {
            return Ok(Reply::text(403, l.text("Open the approval form in the Lab.")).approval());
        }
        let Some(data) = body(req, 1024)? else {
            return Ok(Reply::text(413, "Payload too large").approval());
        };
        let query = form_urlencoded::parse(&data).collect::<HashMap<_, _>>();
        let token = query.get("batch").map(|v| v.as_ref());
        let _guard = lock(&self.dir.join(".controller.lock"))?;
        let s = State::load(self.dir)?;
        let batch = flow::approval_batch(self.dir, &s, &l)?;
        if token.is_none_or(str::is_empty) || token != batch.token.as_deref() {
            return Ok(Reply::text(
                409,
                l.text("The batch has changed. Reopen the approval page from the Lab."),
            )
            .approval());
        }
        motion::queue(self.dir, json!({"type":"approve-batch","token":token}))?;
        let message =
            l.text("Approval queued. The controller will incorporate it before implementing.");
        Ok(Reply::new(202, HTML, self.approval_page(&s, &batch, Some(message), &l)).approval())
    }
    fn route(&self, req: &mut Request) -> Result<Reply> {
        let raw = req.url().to_owned();
        let (path, query) = raw.split_once('?').unwrap_or((&raw, ""));
        let host = header(req, "Host");
        if host == format!("localhost:{}", self.port) {
            return self.approve(req, path, query);
        }
        if host != format!("127.0.0.1:{}", self.port) {
            return Ok(Reply::text(403, "Open the local Lab URL"));
        }
        match (req.method(), path) {
            (&Method::Get, "/" | "/index.html") => Ok(Reply::new(
                200,
                HTML,
                HARNESS
                    .replacen("__DEFAULT_LANG__", &self.locale.language, 1)
                    .replacen("__DEFAULT_THEME__", &self.locale.theme, 1),
            )),
            (&Method::Get, "/assets/motion-library.mjs") => Ok(Reply::new(200, JS, motion::ASSET)),
            (&Method::Get, "/assets/lab-locale.mjs") => Ok(Reply::new(200, JS, motion::LAB_LOCALE)),
            (&Method::Get, "/api/state") => {
                let _guard = lock(&self.dir.join(".controller.lock"))?;
                let s = State::load(self.dir)?;
                let approval = s.all().iter().any(|o| {
                    o["state"] == "open"
                        && truth(&o["recommended"])
                        && !revisions(o).any(|(_, r)| r["decision"] == "implement")
                });
                Reply::json(
                    200,
                    &json!({
                        "run":s.run,"opportunities":s.all(),"diagnostics":ledger::diagnostics(self.dir,&s.run,self.locale),
                        "motionSuggestions":motion::pending(self.dir,&s,self.locale)?,
                        "approvalUrl":approval.then(||format!("{}/approve",self.approval_origin()))
                    }),
                )
            }
            (&Method::Post, "/api/events") => {
                let l = self.locale.with_language(header(req, "X-Jiu-Lang"));
                let Some(data) = body(req, 65536)? else {
                    return Ok(Reply::text(413, "Payload too large"));
                };
                let Ok(event) = serde_json::from_slice::<V>(&data) else {
                    return Ok(Reply::text(400, l.text("Invalid JSON")));
                };
                let _guard = lock(&self.dir.join(".controller.lock"))?;
                let s = State::load(self.dir)?;
                if let Err(error) = motion::validate_event(&event, &s, &l) {
                    return Ok(Reply::text(422, error.to_string()));
                }
                let file = motion::queue(self.dir, event)?;
                Reply::json(201, &json!({"ok":true,"file":file}))
            }
            (&Method::Get, path) if path.starts_with("/run/") => self.preview(&path[5..]),
            _ => Ok(Reply::text(404, "not found")),
        }
    }
    fn preview(&self, relative: &str) -> Result<Reply> {
        let Ok(relative) = percent_decode_str(relative).decode_utf8() else {
            return Ok(Reply::text(400, "Invalid path"));
        };
        let relative = Path::new(relative.as_ref());
        if relative
            .components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Ok(Reply::text(403, "outside the run"));
        }
        let mut file = self.dir.join(relative);
        if file.is_dir() {
            file.push("index.html");
        }
        let Ok(file) = file.canonicalize() else {
            return Ok(Reply::text(404, "not found"));
        };
        if !file.starts_with(self.dir) {
            return Ok(Reply::text(403, "outside the run"));
        }
        if !file.is_file() {
            return Ok(Reply::text(404, "not found"));
        }
        Ok(Reply::new(200, mime(&file), fs::read(file)?))
    }
}
pub(super) fn serve(a: &Args, dir: &Path) -> Result<()> {
    let port = a
        .opt("port")
        .unwrap_or_else(|| "4977".into())
        .parse::<u16>()
        .context("Invalid Lab port")?;
    let server =
        Server::http(("127.0.0.1", port)).map_err(|err| anyhow!("Could not start Lab: {err}"))?;
    let port = server
        .server_addr()
        .to_ip()
        .context("The Lab requires a TCP port")?
        .port();
    let dir = dir.canonicalize()?;
    let lab = Lab {
        dir: &dir,
        locale: &a.locale,
        port,
    };
    println!(
        "{}",
        a.locale.format(
            "LAB {0}  (run {1}; events in events/inbox; Ctrl+C stops without deleting anything)",
            &[&lab.url(), a.pos(0)]
        )
    );
    // Allow the browser to load several independent preview assets together.
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for mut request in server.incoming_requests() {
                    let reply = lab.route(&mut request).unwrap_or_else(|e| {
                        eprintln!("Lab request failed: {e:#}");
                        Reply::text(500, "Could not read the Lab session")
                    });
                    let _ = reply.send(request);
                }
            });
        }
    });
    Ok(())
}
