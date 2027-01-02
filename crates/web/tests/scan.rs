//! Whole scans against small servers inside the test. Nothing leaves the
//! computer.

#![allow(clippy::unwrap_used)]

use std::cell::RefCell;
use std::net::SocketAddr;
use std::sync::Arc;

use ferrobreach_core::checklist::{Checklist, Wish};
use ferrobreach_core::results::{CheckResult, Outcome};
use ferrobreach_core::scope::{Level, Scope};
use ferrobreach_web::{Dns, Outside, Scan};
use hickory_proto::op::{Message, MessageType, ResponseCode};
use hickory_proto::rr::rdata::{A, CNAME, MX, NS, TXT};
use hickory_proto::rr::{Name, RData, Record};
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair, date_time_ymd};
use rustls::RootCertStore;
use rustls::ServerConfig;
use rustls::pki_types::PrivateKeyDer;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, UdpSocket};
use tokio_rustls::TlsAcceptor;

/// Gets the whole request and gives back the whole answer.
type Page = fn(&str) -> String;

async fn speak(mut stream: impl AsyncRead + AsyncWrite + Unpin, page: Page) {
    let mut request = vec![0; 8192];
    let Ok(size) = stream.read(&mut request).await else {
        return;
    };
    let request = String::from_utf8_lossy(&request[..size]).to_string();
    let _ = stream.write_all(page(&request).as_bytes()).await;
    let _ = stream.shutdown().await;
}

async fn website(page: Page, tls: Option<TlsAcceptor>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let tls = tls.clone();
            tokio::spawn(async move {
                match tls {
                    None => speak(stream, page).await,
                    Some(tls) => {
                        if let Ok(stream) = tls.accept(stream).await {
                            speak(stream, page).await;
                        }
                    }
                }
            });
        }
    });
    port
}

fn answer(status: &str, headers: &str, body: &str) -> String {
    format!("HTTP/1.1 {status}\r\n{headers}Connection: close\r\n\r\n{body}")
}

fn html(body: &str) -> String {
    answer("200 OK", "Content-Type: text/html\r\n", body)
}

fn outside() -> Outside {
    Outside {
        dns: None,
        roots: RootCertStore::empty(),
        now: "2027-01-01T00:00:00Z".parse().unwrap(),
    }
}

async fn scan(host: &str, ports: &[u16], only: &[&str], outside: &Outside) -> (Scan, Vec<String>) {
    scan_again(host, ports, only, outside, Vec::new()).await
}

/// `known` are the problems of an earlier scan.
async fn scan_again(
    host: &str,
    ports: &[u16],
    only: &[&str],
    outside: &Outside,
    known: Vec<(&'static str, String)>,
) -> (Scan, Vec<String>) {
    let text = format!(
        "owner = \"T\"\nexpires = \"2099-01-01\"\n[[target]]\nname = \"t\"\nhosts = [{host:?}]\n\
         ports = {ports:?}"
    );
    let scope = Scope::parse(&text).unwrap();
    let today = "2027-01-01".parse().unwrap();
    let tickets = scope.allow("t", Level::Look, today).unwrap().hosts;
    let checklist = Checklist::load().unwrap();
    let wish = Wish {
        only: only.iter().map(|w| w.to_string()).collect(),
        ..Wish::default()
    };
    let chosen = checklist.choose(&wish).unwrap();
    let lines = RefCell::new(Vec::new());
    let log = |what: &str, place: &str| {
        lines.borrow_mut().push(format!("{what} {place}"));
        Ok(())
    };
    let scan = ferrobreach_web::scan(
        "t",
        tickets,
        &chosen,
        known,
        &checklist,
        outside,
        &log,
        &|_| {},
    )
    .await
    .unwrap();
    (scan, lines.into_inner())
}

/// What happened with one check: `problem`, `passed`, `not checked` or `no`.
fn of(results: &[CheckResult], check: &str) -> Vec<&'static str> {
    results
        .iter()
        .filter(|r| r.check == check)
        .map(|r| match r.outcome {
            Outcome::Problem { .. } => "problem",
            Outcome::Passed => "passed",
            Outcome::NotChecked(_) => "not checked",
            Outcome::DoesNotApply(_) => "no",
        })
        .collect()
}

#[tokio::test]
async fn a_friendly_page_for_every_address_is_no_false_alarm() {
    let port = website(|_| html("<html><title>My app</title></html>"), None).await;
    let (scan, _) = scan("127.0.0.1", &[port], &["files"], &outside()).await;
    for check in ["private-file", "folder-list", "debug-page"] {
        assert_eq!(of(&scan.results, check), ["passed"], "{check}");
    }
}

#[tokio::test]
async fn debug_mode_shows_itself_on_the_error_page() {
    let page: Page = |request| {
        if request.contains("does-not-exist") {
            let body = "You're seeing this error because you have <code>DEBUG = True</code>";
            return answer("404 Not Found", "Content-Type: text/html\r\n", body);
        }
        html("<html></html>")
    };
    let port = website(page, None).await;
    let (scan, _) = scan("127.0.0.1", &[port], &["debug-page"], &outside()).await;
    assert_eq!(of(&scan.results, "debug-page"), ["problem"]);
}

#[tokio::test]
async fn a_redirect_to_a_stranger_is_never_followed() {
    let page: Page = |_| {
        let place = "Location: http://localhost:1/stolen\r\n";
        answer("302 Found", place, "")
    };
    let port = website(page, None).await;
    let (scan, log) = scan("127.0.0.1", &[port], &["headers"], &outside()).await;
    assert!(log.iter().all(|line| line.contains("127.0.0.1")), "{log:?}");
    assert_eq!(of(&scan.results, "csp-missing"), ["no"]);
}

#[tokio::test]
async fn a_server_that_says_stop_is_left_alone() {
    let page: Page = |request| {
        if request.starts_with("GET / ") {
            return html("<html></html>");
        }
        answer("429 Too Many Requests", "", "")
    };
    let port = website(page, None).await;
    let (scan, log) = scan("127.0.0.1", &[port], &["private-file"], &outside()).await;
    // One connection, the home page, and the first file. Then silence.
    assert_eq!(log.len(), 3, "{log:?}");
    assert_eq!(of(&scan.results, "private-file"), ["not checked"]);
}

#[tokio::test]
async fn a_firewall_is_not_counted_as_passed() {
    let port = website(|_| answer("403 Forbidden", "", "no"), None).await;
    let (scan, _) = scan("127.0.0.1", &[port], &["headers", "files"], &outside()).await;
    assert_eq!(of(&scan.results, "csp-missing"), ["not checked"]);
    assert_eq!(of(&scan.results, "private-file"), ["not checked"]);
}

#[tokio::test]
async fn links_that_change_things_stay_closed() {
    let page: Page = |request| {
        if request.starts_with("GET / ") {
            return html(
                "<a href=/about>a</a> <a href=/logout>b</a> <a href='/x?delete=1'>c</a>\
                 <a href=http://localhost:1/>d</a>",
            );
        }
        html("")
    };
    let port = website(page, None).await;
    let (_, log) = scan("127.0.0.1", &[port], &["cookies"], &outside()).await;
    let asked: Vec<&String> = log.iter().filter(|l| l.starts_with("GET")).collect();
    assert!(asked.iter().any(|l| l.ends_with("/about")));
    for never in ["logout", "delete", "localhost"] {
        assert!(!asked.iter().any(|l| l.contains(never)), "{asked:?}");
    }
}

#[tokio::test]
async fn cors_is_a_problem_only_together_with_cookies() {
    let open: Page = |request| {
        let stranger = request.contains("origin: https://stranger.invalid");
        let more = if stranger {
            "Access-Control-Allow-Origin: https://stranger.invalid\r\n\
             Access-Control-Allow-Credentials: true\r\n"
        } else {
            ""
        };
        answer("200 OK", more, "{}")
    };
    // A public service for everyone. Browsers send no cookies with a star.
    let public: Page = |_| answer("200 OK", "Access-Control-Allow-Origin: *\r\n", "{}");
    for (page, expected) in [(open, "problem"), (public, "passed")] {
        let port = website(page, None).await;
        let (scan, _) = scan("127.0.0.1", &[port], &["cors-open"], &outside()).await;
        assert_eq!(of(&scan.results, "cors-open"), [expected]);
    }
}

/// A new authority that only this test trusts.
fn authority() -> (RootCertStore, Issuer<'static, KeyPair>) {
    let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let key = KeyPair::generate().unwrap();
    let certificate = params.self_signed(&key).unwrap();
    let mut roots = RootCertStore::empty();
    roots.add(certificate.der().clone()).unwrap();
    (roots, Issuer::new(params, key))
}

fn certificate(issuer: &Issuer<'static, KeyPair>, name: &str, last_year: i32) -> TlsAcceptor {
    let mut params = CertificateParams::new(vec![name.to_string()]).unwrap();
    params.not_before = date_time_ymd(2020, 1, 1);
    params.not_after = date_time_ymd(last_year, 1, 1);
    let key = KeyPair::generate().unwrap();
    let certificate = params.signed_by(&key, issuer).unwrap();
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let key = PrivateKeyDer::Pkcs8(key.serialize_der().into());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![certificate.der().clone()], key)
        .unwrap();
    TlsAcceptor::from(Arc::new(config))
}

#[tokio::test]
async fn certificates_are_judged_like_a_browser_does() {
    let (roots, issuer) = authority();
    let mut world = outside();
    world.roots = roots;
    for (name, last_year, expected) in [
        ("127.0.0.1", 2090, "passed"),
        ("127.0.0.1", 2021, "problem"), // expired
        ("other.example", 2090, "problem"),
    ] {
        let tls = certificate(&issuer, name, last_year);
        let port = website(|_| html(""), Some(tls)).await;
        let (scan, _) = scan("127.0.0.1", &[port], &["certificate-bad"], &world).await;
        let found = of(&scan.results, "certificate-bad");
        assert_eq!(found, [expected], "{name} {last_year}");
    }

    // The same good certificate, eleven days before its end.
    world.now = "2089-12-21T00:00:00Z".parse().unwrap();
    let port = website(|_| html(""), Some(certificate(&issuer, "127.0.0.1", 2090))).await;
    let (scan, _) = scan("127.0.0.1", &[port], &["https"], &world).await;
    assert_eq!(of(&scan.results, "certificate-ends-soon"), ["problem"]);
    // This server is modern, so it refuses TLS 1.0 and 1.1.
    assert_eq!(of(&scan.results, "old-tls"), ["passed"]);
}

/// Answers the questions about `shop.example`.
fn records(name: &str, kind: &str) -> Option<Vec<RData>> {
    let to = |name: &str| Name::from_ascii(name).unwrap();
    let here = || RData::A(A::new(192, 0, 2, 1));
    let text = |t: &str| RData::TXT(TXT::try_new([t.as_bytes()].into_iter()).unwrap());
    let list = match (name, kind) {
        ("shop.example.", "NS") => vec![RData::NS(NS(to("ns.shop.example.")))],
        ("shop.example.", "MX") => vec![RData::MX(MX::new(1, to("mail.shop.example.")))],
        ("shop.example.", "TXT") => vec![text("v=spf1 -all")],
        ("_dmarc.shop.example.", "TXT") => vec![text("v=DMARC1; p=none")],
        ("shop.example." | "staging.shop.example.", "A") => vec![here()],
        ("old.shop.example.", _) => vec![RData::CNAME(CNAME(to("gone.cloud.example.")))],
        (name, "A") if name.ends_with(".wild.example.") => vec![here()],
        ("shop.example." | "_dmarc.shop.example." | "staging.shop.example.", _) => vec![],
        (name, _) if name.ends_with("wild.example.") => vec![],
        _ => return None,
    };
    Some(list)
}

async fn dns_server() -> SocketAddr {
    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let place = socket.local_addr().unwrap();
    tokio::spawn(async move {
        let mut bytes = [0; 2048];
        while let Ok((size, from)) = socket.recv_from(&mut bytes).await {
            let mut message = Message::from_vec(&bytes[..size]).unwrap();
            let question = message.queries[0].clone();
            let name = question.name().to_ascii().to_lowercase();
            message.metadata.message_type = MessageType::Response;
            message.metadata.recursion_available = true;
            match records(&name, &question.query_type().to_string()) {
                None => message.metadata.response_code = ResponseCode::NXDomain,
                Some(list) => {
                    for data in list {
                        let record = Record::from_rdata(question.name().clone(), 60, data);
                        message.add_answer(record);
                    }
                }
            }
            let _ = socket.send_to(&message.to_vec().unwrap(), from).await;
        }
    });
    place
}

#[tokio::test]
async fn dns_finds_forgotten_names_and_weak_email() {
    let mut world = outside();
    world.dns = Some(Dns::at(dns_server().await).unwrap());
    let (scan, log) = scan("www.shop.example", &[443], &["dns"], &world).await;
    assert_eq!(of(&scan.results, "spf-missing"), ["passed"]);
    assert_eq!(of(&scan.results, "dmarc-weak"), ["problem"]);
    let places = |check: &str| -> Vec<&str> {
        let all = scan.results.iter().filter(|r| r.check == check);
        all.map(|r| r.place.as_str()).collect()
    };
    assert_eq!(places("dangling-name"), ["old.shop.example"]);
    assert_eq!(places("unlisted-subdomain"), ["staging.shop.example"]);
    assert!(log.is_empty(), "no found name is ever visited: {log:?}");
}

#[tokio::test]
async fn a_domain_that_answers_for_every_name_is_no_false_alarm() {
    let mut world = outside();
    world.dns = Some(Dns::at(dns_server().await).unwrap());
    let (scan, _) = scan("wild.example", &[443], &["dns"], &world).await;
    assert_eq!(of(&scan.results, "unlisted-subdomain"), ["not checked"]);
    assert_eq!(of(&scan.results, "dangling-name"), ["passed"]);
    assert_eq!(of(&scan.results, "spf-missing"), ["no"]);
}

#[tokio::test]
async fn silence_from_the_dns_is_not_a_result() {
    let silent = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let mut world = outside();
    world.dns = Some(Dns::at(silent.local_addr().unwrap()).unwrap());
    let (scan, _) = scan("shop.example", &[443], &["spf-missing"], &world).await;
    assert_eq!(of(&scan.results, "spf-missing"), ["not checked"]);
}

/// Results about exactly one place.
fn at(scan: &Scan, check: &str, place: &str) -> Vec<&'static str> {
    let mut here = scan.results.clone();
    here.retain(|r| r.place == place);
    of(&here, check)
}

#[tokio::test]
async fn old_problems_are_looked_at_again_even_without_a_link() {
    // The home page links to nothing. Two old problems are still there and two
    // are gone.
    let page: Page = |request| {
        let path = request.split(' ').nth(1).unwrap_or_default();
        let key = format!("-----BEGIN {}-----", "PRIVATE KEY");
        match path {
            "/" => html("<html></html>"),
            "/old.js" => answer("200 OK", "", &key),
            "/old.js.map" => answer("200 OK", "", "{\"version\":3}"),
            "/fixed.js" => answer("200 OK", "", "x()"),
            _ => answer("404 Not Found", "", ""),
        }
    };
    let port = website(page, None).await;
    let url = |path: &str| format!("http://127.0.0.1:{port}{path}");
    let known = vec![
        ("secret-in-javascript", url("/old.js")),
        ("secret-in-javascript", url("/fixed.js")),
        ("source-map", url("/old.js.map")),
        ("source-map", url("/gone.js.map")),
    ];
    let world = outside();
    let (scan, _) = scan_again("127.0.0.1", &[port], &["javascript"], &world, known).await;
    for (check, path, expected) in [
        ("secret-in-javascript", "/old.js", "problem"),
        ("secret-in-javascript", "/fixed.js", "passed"),
        ("source-map", "/old.js.map", "problem"),
        ("source-map", "/gone.js.map", "passed"),
    ] {
        assert_eq!(at(&scan, check, &url(path)), [expected], "{path}");
    }
}

#[tokio::test]
async fn one_repaired_file_is_seen_while_another_stays_open() {
    let page: Page = |request| match request.split(' ').nth(1) {
        Some("/") => html(""),
        Some("/.git/HEAD") => answer("200 OK", "", "ref: refs/heads/main"),
        _ => answer("404 Not Found", "", ""),
    };
    let port = website(page, None).await;
    let url = |path: &str| format!("http://127.0.0.1:{port}{path}");
    let known = vec![
        ("private-file", url("/.env")),
        ("private-file", url("/.git/HEAD")),
    ];
    let world = outside();
    let (scan, _) = scan_again("127.0.0.1", &[port], &["private-file"], &world, known).await;
    assert_eq!(at(&scan, "private-file", &url("/.env")), ["passed"]);
    assert_eq!(at(&scan, "private-file", &url("/.git/HEAD")), ["problem"]);
}

#[tokio::test]
async fn a_broken_server_does_not_look_repaired() {
    let page: Page = |request| match request.split(' ').nth(1) {
        Some("/") => html(""),
        _ => answer("500 Internal Server Error", "", ""),
    };
    let port = website(page, None).await;
    let url = |path: &str| format!("http://127.0.0.1:{port}{path}");
    let known = vec![
        ("private-file", url("/.env")),
        ("source-map", url("/app.js.map")),
        ("secret-in-javascript", url("/app.js")),
        ("cors-open", url("/api")),
    ];
    let checks = known.clone();
    let world = outside();
    let only = ["files", "javascript", "cors-open"];
    let (scan, _) = scan_again("127.0.0.1", &[port], &only, &world, known).await;
    for (check, place) in checks {
        let here = at(&scan, check, &place);
        assert!(!here.contains(&"passed"), "{check}: {here:?}");
    }
}

#[tokio::test]
async fn an_old_dns_problem_is_asked_again() {
    let mut world = outside();
    world.dns = Some(Dns::at(dns_server().await).unwrap());
    let known = vec![
        ("dangling-name", "rare-name.shop.example".to_string()),
        ("unlisted-subdomain", "staging.shop.example".to_string()),
    ];
    let (scan, _) = scan_again("shop.example", &[443], &["dns"], &world, known).await;
    assert_eq!(
        at(&scan, "dangling-name", "rare-name.shop.example"),
        ["passed"]
    );
    assert_eq!(
        at(&scan, "unlisted-subdomain", "staging.shop.example"),
        ["problem"]
    );
}
