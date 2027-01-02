//! The only door to the network.
//!
//! Every connection and every request goes through [`Visitor`]. It asks for the
//! ticket, keeps the speed limit, writes the log, and limits size and time.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use ferrobreach_core::scope::AllowedHost;
use ferrobreach_core::speed::SpeedLimit;
use reqwest::header::{HeaderMap, HeaderValue, LOCATION, ORIGIN, RETRY_AFTER};
use reqwest::{Client, StatusCode, redirect};
use tokio::net::TcpStream;
use tokio::time::timeout;
use url::{Host, Url};

const CONNECT_TIME: Duration = Duration::from_secs(3);
const REQUEST_TIME: Duration = Duration::from_secs(10);
const MOST_REDIRECTS: usize = 5;
/// One scan never sends more than this, even if a site has endless pages.
const MOST_REQUESTS: u32 = 1500;
/// Enough for a page or a script. The rest is not read.
pub const PAGE_SIZE: usize = 2 * 1024 * 1024;

/// Why a request was not sent or gave no answer.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum NoAnswer {
    #[error("{0} is not in your scope file")]
    NotAllowed(String),
    #[error("{0}")]
    Address(String),
    #[error("the server asked us to slow down, so I stopped")]
    SlowDown,
    #[error("the scan reached its limit of {MOST_REQUESTS} requests")]
    TooMany,
    #[error("I can't write the activity log, so I stopped: {0}")]
    Log(String),
    #[error("no answer: {0}")]
    Failed(String),
}

/// Writes one line in the activity log: what, and to which address.
pub type WriteLog<'a> = dyn Fn(&str, &str) -> Result<(), String> + 'a;

/// What a server sent back. Everything in it may be hostile.
#[derive(Debug)]
pub struct Answer {
    /// Where we ended, after the redirects that we may follow.
    pub url: Url,
    pub status: StatusCode,
    pub headers: HeaderMap,
    /// All `Set-Cookie` lines, also from the redirects on the way.
    pub cookies: Vec<String>,
    pub body: Vec<u8>,
    /// A redirect that we did not follow.
    pub points_to: Option<Url>,
}

impl Answer {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn header(&self, name: &str) -> Option<String> {
        let all: Vec<String> = self
            .headers
            .get_all(name)
            .iter()
            .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
            .collect();
        (!all.is_empty()).then(|| all.join(", "))
    }

    pub fn is_html(&self) -> bool {
        self.header("content-type")
            .is_some_and(|t| t.to_lowercase().contains("html"))
    }
}

/// One GET request.
pub struct Ask<'a> {
    pub most_bytes: usize,
    pub follow: bool,
    pub origin: Option<&'a str>,
}

impl Ask<'_> {
    pub const PAGE: Ask<'static> = Ask {
        most_bytes: PAGE_SIZE,
        follow: true,
        origin: None,
    };
    /// Private files are only recognised, so a small piece is enough.
    pub const PEEK: Ask<'static> = Ask {
        most_bytes: 4096,
        follow: false,
        origin: None,
    };
}

pub struct Visitor<'a> {
    tickets: Vec<AllowedHost>,
    /// The addresses of each host. Looked up once, so a name can't move to
    /// another computer in the middle of a scan.
    addresses: HashMap<String, Result<Vec<IpAddr>, NoAnswer>>,
    client: Client,
    speed: SpeedLimit,
    log: &'a WriteLog<'a>,
    sent: Cell<u32>,
    told_to_slow_down: RefCell<Vec<String>>,
}

impl<'a> Visitor<'a> {
    pub async fn new(
        tickets: Vec<AllowedHost>,
        log: &'a WriteLog<'a>,
    ) -> Result<Visitor<'a>, NoAnswer> {
        let mut addresses = HashMap::new();
        // Never use a proxy from the environment, and never go to another host
        // by itself. A bad certificate is reported by `https.rs`. We still want to
        // look at the site, and we never send a secret, so it is accepted here.
        let https = crate::https::accept_any_certificate()
            .map_err(|_| NoAnswer::Failed("HTTPS does not work here".to_string()))?;
        let mut builder = Client::builder()
            .tls_backend_preconfigured(https)
            .user_agent(concat!("Ferrobreach/", env!("CARGO_PKG_VERSION")))
            .redirect(redirect::Policy::none())
            .connect_timeout(CONNECT_TIME)
            .timeout(REQUEST_TIME)
            .referer(false)
            .no_proxy();
        for ticket in &tickets {
            let found = look_up(ticket, &tickets).await;
            if let Ok(found) = &found {
                let sockets: Vec<SocketAddr> =
                    found.iter().map(|ip| SocketAddr::new(*ip, 0)).collect();
                builder = builder.resolve_to_addrs(ticket.name(), &sockets);
            }
            addresses.insert(ticket.name().to_string(), found);
        }
        let client = builder.build().map_err(|e| NoAnswer::Failed(reason(&e)))?;
        Ok(Visitor {
            tickets,
            addresses,
            client,
            speed: SpeedLimit::new(),
            log,
            sent: Cell::new(0),
            told_to_slow_down: RefCell::default(),
        })
    }

    pub fn tickets(&self) -> &[AllowedHost] {
        &self.tickets
    }

    /// How many connections and requests were made.
    pub fn sent(&self) -> u32 {
        self.sent.get()
    }

    pub fn addresses(&self, host: &AllowedHost) -> Result<&[IpAddr], NoAnswer> {
        match self.addresses.get(host.name()) {
            Some(Ok(list)) => Ok(list),
            Some(Err(why)) => Err(why.clone()),
            None => Err(NoAnswer::NotAllowed(host.name().to_string())),
        }
    }

    /// Is this host our own computer? Then the internet can't reach it.
    pub fn is_this_computer(&self, host: &AllowedHost) -> bool {
        self.addresses(host)
            .is_ok_and(|list| list.iter().all(|ip| ip.to_canonical().is_loopback()))
    }

    /// Open a connection, as the first step of any check that is not HTTP.
    /// `None` means that the computer said no: the port is closed.
    pub async fn connect(
        &self,
        host: &AllowedHost,
        port: u16,
    ) -> Result<Option<TcpStream>, NoAnswer> {
        let addresses = self.addresses(host)?;
        let mut last = NoAnswer::Failed("there is no address".to_string());
        let mut closed = false;
        for ip in addresses {
            let place = SocketAddr::new(*ip, port);
            self.before_sending(host.name(), port, "connect", &place.to_string())
                .await?;
            match timeout(CONNECT_TIME, TcpStream::connect(place)).await {
                Ok(Ok(stream)) => return Ok(Some(stream)),
                Ok(Err(e)) if e.kind() == std::io::ErrorKind::ConnectionRefused => closed = true,
                Ok(Err(e)) => last = NoAnswer::Failed(e.kind().to_string()),
                Err(_) => last = NoAnswer::Failed("it took too long".to_string()),
            }
        }
        if closed { Ok(None) } else { Err(last) }
    }

    /// Send one GET request. Every redirect goes through the gate again.
    pub async fn get(&self, url: &Url, ask: &Ask<'_>) -> Result<Answer, NoAnswer> {
        let mut url = url.clone();
        let mut cookies = Vec::new();
        for turn in 0..=MOST_REDIRECTS {
            let mut answer = self.get_once(&url, ask).await?;
            cookies.append(&mut answer.cookies);
            let next = answer
                .status
                .is_redirection()
                .then(|| answer.headers.get(LOCATION))
                .flatten()
                .and_then(|place| place.to_str().ok())
                .and_then(|place| url.join(place).ok());
            match next {
                Some(next) if ask.follow && turn < MOST_REDIRECTS && self.allows(&next).is_ok() => {
                    url = next;
                }
                next => {
                    answer.points_to = next;
                    answer.cookies = cookies;
                    return Ok(answer);
                }
            }
        }
        Err(NoAnswer::Failed("too many redirects".to_string()))
    }

    async fn get_once(&self, url: &Url, ask: &Ask<'_>) -> Result<Answer, NoAnswer> {
        let (host, port) = self.allows(url)?;
        let host = host.to_string();
        // The part after ? can hold something private, so it is not logged.
        let place = format!("{}{}", url.origin().ascii_serialization(), url.path());
        self.before_sending(&host, port, "GET", &place).await?;

        let mut request = self.client.get(url.clone());
        if let Some(origin) = ask.origin.and_then(|o| HeaderValue::from_str(o).ok()) {
            request = request.header(ORIGIN, origin);
        }
        let mut answer = request
            .send()
            .await
            .map_err(|e| NoAnswer::Failed(reason(&e)))?;
        let status = answer.status();
        if status == StatusCode::TOO_MANY_REQUESTS
            || (status == StatusCode::SERVICE_UNAVAILABLE
                && answer.headers().contains_key(RETRY_AFTER))
        {
            self.told_to_slow_down.borrow_mut().push(host);
            return Err(NoAnswer::SlowDown);
        }
        let headers = answer.headers().clone();
        let mut body = Vec::new();
        while body.len() < ask.most_bytes {
            match answer.chunk().await {
                Ok(Some(piece)) => body.extend_from_slice(&piece),
                Ok(None) => break,
                Err(e) => return Err(NoAnswer::Failed(reason(&e))),
            }
        }
        body.truncate(ask.most_bytes);
        let cookies = headers
            .get_all(reqwest::header::SET_COOKIE)
            .iter()
            .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
            .collect();
        Ok(Answer {
            url: url.clone(),
            status,
            headers,
            cookies,
            body,
            points_to: None,
        })
    }

    /// The scope gate for a web address. Used before every single request.
    pub fn allows(&self, url: &Url) -> Result<(&str, u16), NoAnswer> {
        let refuse = || NoAnswer::NotAllowed(url.host_str().unwrap_or("this address").to_string());
        let port = url.port_or_known_default().ok_or_else(refuse)?;
        let host = match url.host().ok_or_else(refuse)? {
            Host::Ipv6(ip) => ip.to_string(),
            other => other.to_string(),
        };
        let ticket = self
            .tickets
            .iter()
            .find(|t| t.name() == host || same_ip(t.name(), &host))
            .ok_or_else(refuse)?;
        let plain_web = matches!(url.scheme(), "http" | "https");
        if !plain_web || !url.username().is_empty() || url.password().is_some() {
            return Err(refuse());
        }
        if !ticket.allows_port(port) {
            return Err(NoAnswer::NotAllowed(format!("port {port} of {host}")));
        }
        self.addresses(ticket)?;
        Ok((ticket.name(), port))
    }

    /// Ticket, limits, speed and log. In this order, and before anything leaves.
    async fn before_sending(
        &self,
        host: &str,
        port: u16,
        what: &str,
        place: &str,
    ) -> Result<(), NoAnswer> {
        let ticket = self
            .tickets
            .iter()
            .find(|t| t.name() == host && t.allows_port(port))
            .ok_or_else(|| NoAnswer::NotAllowed(format!("port {port} of {host}")))?;
        if self.told_to_slow_down.borrow().iter().any(|h| h == host) {
            return Err(NoAnswer::SlowDown);
        }
        if self.sent.get() >= MOST_REQUESTS {
            return Err(NoAnswer::TooMany);
        }
        self.sent.set(self.sent.get() + 1);
        self.speed.wait(ticket).await;
        (self.log)(what, place).map_err(NoAnswer::Log)
    }
}

/// Write an IPv6 address in a web address with its brackets.
pub fn in_url(host: &str) -> String {
    if host.parse::<Ipv6Addr>().is_ok() {
        format!("[{host}]")
    } else {
        host.to_string()
    }
}

fn same_ip(a: &str, b: &str) -> bool {
    matches!((a.parse::<IpAddr>(), b.parse::<IpAddr>()), (Ok(a), Ok(b)) if a == b)
}

async fn look_up(ticket: &AllowedHost, all: &[AllowedHost]) -> Result<Vec<IpAddr>, NoAnswer> {
    let host = ticket.name();
    let mut found: Vec<IpAddr> = match host.parse::<IpAddr>() {
        Ok(ip) => vec![ip],
        Err(_) => timeout(REQUEST_TIME, tokio::net::lookup_host((host, 0)))
            .await
            .map_err(|_| NoAnswer::Address(format!("looking up {host} took too long")))?
            .map_err(|_| NoAnswer::Address(format!("{host} has no address in DNS")))?
            .map(|place| place.ip())
            .collect(),
    };
    found.dedup();
    may_visit(host, &found, all)?;
    Ok(found)
}

/// A public name must not lead us into a private network.
///
/// Somebody who controls the DNS of a name could point it at your router or at
/// the secret address of a cloud server. Your permission was for the website.
fn may_visit(host: &str, found: &[IpAddr], all: &[AllowedHost]) -> Result<(), NoAnswer> {
    if found.is_empty() {
        return Err(NoAnswer::Address(format!("{host} has no address in DNS")));
    }
    for ip in found {
        let ip = ip.to_canonical();
        let listed = all.iter().any(|t| same_ip(t.name(), &ip.to_string()));
        let own_name = host == "localhost" && ip.is_loopback();
        if is_link_local(ip) || (is_private(ip) && !listed && !own_name) {
            return Err(NoAnswer::Address(format!(
                "{host} points to the private address {ip}. If that is right, add {ip} to scope.toml"
            )));
        }
    }
    Ok(())
}

/// 169.254.169.254 gives a cloud server its keys. We never go there.
fn is_link_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_link_local(),
        IpAddr::V6(ip) => ip.is_unicast_link_local(),
    }
}

fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, ..] = ip.octets();
            ip.is_loopback()
                || ip.is_private()
                || a == 0
                || (a == 100 && (64..128).contains(&b))
                || ip.is_broadcast()
                || ip.is_multicast()
        }
        IpAddr::V6(ip) => {
            ip.is_loopback() || ip.is_unspecified() || ip.is_unique_local() || ip.is_multicast()
        }
    }
}

/// The last cause says the most. The address is left out: it can hold a token.
fn reason(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        return "it took too long".to_string();
    }
    let mut cause: &dyn std::error::Error = error;
    while let Some(next) = cause.source() {
        cause = next;
    }
    if std::ptr::eq(cause, error as &dyn std::error::Error) {
        return "the request failed".to_string();
    }
    cause.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_help::{no_log, tickets};

    fn ips(list: &[&str]) -> Vec<IpAddr> {
        list.iter().map(|ip| ip.parse().unwrap()).collect()
    }

    #[test]
    fn a_name_can_not_lead_into_a_private_network() {
        let only_name = tickets(&["shop.example"], None);
        for bad in [
            "127.0.0.1",
            "10.0.0.5",
            "192.168.1.1",
            "172.16.0.1",
            "100.64.0.1",
            "0.0.0.0",
            "169.254.169.254",
            "::1",
            "fd00:ec2::254",
            "::ffff:10.0.0.5",
        ] {
            let answer = may_visit("shop.example", &ips(&["93.184.216.34", bad]), &only_name);
            assert!(answer.is_err(), "{bad} should be refused");
        }
        assert!(may_visit("shop.example", &ips(&["93.184.216.34"]), &only_name).is_ok());

        // Your own test server is fine when the address is listed too.
        let both = tickets(&["shop.example", "10.0.0.5"], None);
        assert!(may_visit("shop.example", &ips(&["10.0.0.5"]), &both).is_ok());
        let metadata = tickets(&["169.254.169.254"], None);
        assert!(may_visit("169.254.169.254", &ips(&["169.254.169.254"]), &metadata).is_err());
    }

    #[tokio::test]
    async fn the_gate_checks_every_web_address() {
        let log = no_log();
        let visitor = Visitor::new(tickets(&["127.0.0.1", "::1"], Some("[80, 8081]")), &log)
            .await
            .unwrap();
        let ok = |text: &str| visitor.allows(&Url::parse(text).unwrap()).is_ok();
        assert!(ok("http://127.0.0.1/a"));
        assert!(ok("http://127.0.0.1:8081/"));
        assert!(ok("http://[::1]/"));
        assert!(!ok("https://127.0.0.1/"), "port 443 is not listed");
        assert!(!ok("http://127.0.0.2/"));
        assert!(!ok("http://127.0.0.1.example.com/"));
        assert!(!ok("http://127.0.0.1@example.com/"));
        assert!(!ok("http://me:pw@127.0.0.1/"));
        assert!(!ok("ftp://127.0.0.1:80/"));
    }

    #[tokio::test]
    async fn nothing_leaves_when_the_log_is_broken() {
        let log = |_: &str, _: &str| Err("disk full".to_string());
        let visitor = Visitor::new(tickets(&["127.0.0.1"], None), &log)
            .await
            .unwrap();
        let host = visitor.tickets()[0].clone();
        let answer = visitor.connect(&host, 9).await;
        assert!(matches!(answer, Err(NoAnswer::Log(_))));
    }
}
