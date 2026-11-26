use std::io::{self, Read, Write};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use anyhow::{Context, Result, ensure};
use serde_json::json;
use subtle::ConstantTimeEq;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};
use uuid::Uuid;

use crate::locale::Locale;
use crate::queue::{Approval, Queue};
use crate::review::Review;

const MAX_PAYLOAD: usize = 1024 * 1024;

pub fn serve(
    review: Review,
    state: PathBuf,
    root: PathBuf,
    port: u16,
    locale: &Locale,
    theme: &str,
) -> Result<()> {
    ensure!(
        review.has_plans(),
        "{}",
        locale.t("The manifest has no prepared source edits. Use preview for preview only.")
    );
    let server =
        Server::http((Ipv4Addr::LOCALHOST, port)).map_err(|error| anyhow::anyhow!("{error}"))?;
    let port = server.server_addr().to_ip().expect("bound to an IP").port();
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let page = review.render(locale, theme, Some(&token))?;
    let queue = Queue::open(state, root, &review, locale)?;
    let host = format!("127.0.0.1:{port}");
    let origin = format!("http://{host}");
    let (wake, changes) = mpsc::channel();
    thread::scope(|scope| -> Result<()> {
        let queue = &queue;
        let review = &review;
        let worker = scope.spawn(move || queue_worker(queue, review, locale, changes));
        let result = run_listener(
            &server, &host, &origin, &token, &page, queue, review, locale, &wake, port,
        );
        drop(wake);
        worker.join().expect("source queue worker")?;
        result
    })
}

fn queue_worker(
    queue: &Queue,
    review: &Review,
    locale: &Locale,
    changes: mpsc::Receiver<()>,
) -> Result<()> {
    let result = (|| -> Result<()> {
        queue.work(review, locale)?;
        while changes.recv().is_ok() {
            queue.work(review, locale)?;
        }
        Ok(())
    })();
    if let Err(error) = &result {
        eprintln!("jdeslop: {error:#}");
    }
    result
}

#[allow(clippy::too_many_arguments)]
fn run_listener(
    server: &Server,
    host: &str,
    origin: &str,
    token: &str,
    page: &str,
    queue: &Queue,
    review: &Review,
    locale: &Locale,
    wake: &mpsc::Sender<()>,
    port: u16,
) -> Result<()> {
    println!(
        "{}",
        locale.format("Review ready at http://127.0.0.1:{0}/", &[&port])
    );
    io::stdout().flush()?;
    for mut request in server.incoming_requests() {
        let authorized = header(&request, "X-Review-Token")
            .is_some_and(|received| bool::from(received.as_bytes().ct_eq(token.as_bytes())));
        let route = request.url().split('?').next().unwrap_or_default();
        let reply = match (request.method(), route) {
            _ if header(&request, "Host") != Some(host) => {
                reply(403, "text/plain", "Forbidden".into())
            }
            (Method::Get, "/") => reply(200, "text/html; charset=utf-8", page.to_owned()),
            (Method::Get, "/api/queue") if request.url() == "/api/queue" && authorized => {
                match queue.status(review, locale) {
                    Ok(jobs) => json_reply(200, json!({"jobs": jobs})),
                    Err(error) => json_reply(500, json!({"error": format!("{error:#}")})),
                }
            }
            (Method::Post, "/api/queue")
                if request.url() == "/api/queue"
                    && authorized
                    && header(&request, "Origin") == Some(origin) =>
            {
                let result = approvals(&mut request, locale)
                    .and_then(|entries| queue.enqueue(review, entries, locale));
                match result {
                    Ok(()) => {
                        let result = wake
                            .send(())
                            .context(locale.t("The source queue stopped. Reopen the review."))
                            .and_then(|()| queue.status(review, locale));
                        match result {
                            Ok(jobs) => json_reply(200, json!({"jobs": jobs})),
                            Err(error) => json_reply(500, json!({"error": format!("{error:#}")})),
                        }
                    }
                    Err(error) => json_reply(400, json!({"error": format!("{error:#}")})),
                }
            }
            (Method::Post, _) => reply(403, "text/plain", "Forbidden".into()),
            _ => reply(404, "text/plain", "Not found".into()),
        };
        // The browser can abort polling during navigation or refresh.
        let _ = request.respond(reply);
    }
    Ok(())
}

fn approvals(request: &mut Request, locale: &Locale) -> Result<Vec<Approval>> {
    let error = locale.t("Invalid approval payload.");
    let content_type = header(request, "Content-Type").and_then(|value| value.split(';').next());
    let length = header(request, "Content-Length")
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|len| (1..=MAX_PAYLOAD).contains(len))
        .context(error)?;
    ensure!(
        content_type.is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
            && header(request, "Transfer-Encoding").is_none(),
        "{error}"
    );
    let mut body = Vec::new();
    request
        .as_reader()
        .take(length as u64)
        .read_to_end(&mut body)?;
    ensure!(body.len() == length, "{error}");
    serde_json::from_slice(&body).context(error)
}

fn header<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    let mut values = request
        .headers()
        .iter()
        .filter(|header| header.field.equiv(name));
    let value = values.next()?.value.as_str();
    values.next().is_none().then_some(value)
}

fn json_reply(status: u16, value: serde_json::Value) -> Response<io::Cursor<Vec<u8>>> {
    reply(status, "application/json; charset=utf-8", value.to_string())
}

fn reply(status: u16, content_type: &str, content: String) -> Response<io::Cursor<Vec<u8>>> {
    let mut response = Response::from_string(content).with_status_code(StatusCode(status));
    for (name, value) in [
        ("Content-Type", content_type),
        ("Cache-Control", "no-store"),
        ("X-Content-Type-Options", "nosniff"),
        ("X-Frame-Options", "DENY"),
    ] {
        response.add_header(Header::from_bytes(name, value).unwrap());
    }
    response
}
