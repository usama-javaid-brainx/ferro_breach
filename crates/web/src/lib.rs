//! Checks from outside. They only look, like a careful visitor.

mod dns;
mod files;
mod https;
mod javascript;
mod pages;
mod ports;
mod visit;

use ferrobreach_core::checklist::Checklist;
use ferrobreach_core::results::{CheckResult, Results};
use ferrobreach_core::scope::AllowedHost;
use ferrobreach_core::secret::HIDDEN;
use jiff::Timestamp;
use rustls::RootCertStore;
use url::Url;

pub use dns::{Dns, DnsError};
pub use visit::{NoAnswer, WriteLog};

/// A website that answered: a scheme, a host and a port.
#[derive(Debug, Clone, PartialEq)]
pub struct Site {
    pub url: Url,
    /// A firewall answers 403 to everything. Then we learn nothing about the site.
    pub blocked: bool,
}

impl Site {
    pub fn is_https(&self) -> bool {
        self.url.scheme() == "https"
    }

    pub fn port(&self) -> u16 {
        self.url.port_or_known_default().unwrap_or(0)
    }

    /// An address on this site. `None` when it would lead somewhere else.
    pub fn at(&self, path: &str) -> Option<Url> {
        let url = self.url.join(path).ok()?;
        (url.origin() == self.url.origin()).then_some(url)
    }
}

/// The places on this site where a check found a problem before.
fn known_on(site: &Site, check: &str, results: &Results) -> Vec<Url> {
    let places = results.known(check);
    places
        .iter()
        // The address is not complete when a part of it was hidden.
        .filter(|place| !place.contains(HIDDEN))
        .filter_map(|place| Url::parse(place).ok())
        .filter(|url| url.origin() == site.url.origin())
        .collect()
}

/// What the scan needs from the world around it. Tests use their own.
pub struct Outside {
    pub dns: Option<Dns>,
    pub roots: RootCertStore,
    pub now: Timestamp,
}

impl Outside {
    /// The real DNS of this computer and the authorities that browsers trust.
    pub fn real() -> Outside {
        Outside {
            dns: Dns::of_this_computer().ok(),
            roots: https::public_roots(),
            now: Timestamp::now(),
        }
    }
}

/// The end of a scan.
#[derive(Debug)]
pub struct Scan {
    pub results: Vec<CheckResult>,
    pub sites: Vec<Site>,
    /// Connections and requests. DNS questions go to your DNS server.
    pub requests: u32,
}

/// Look at all hosts of one target.
///
/// `known` holds the problems of earlier scans: check and place. They are always
/// looked at again. `tell` gets short messages about the progress, and `log` every request.
#[allow(clippy::too_many_arguments)]
pub async fn scan(
    target: &str,
    tickets: Vec<AllowedHost>,
    chosen: &[&'static str],
    known: Vec<(&'static str, String)>,
    checklist: &Checklist,
    outside: &Outside,
    log: &WriteLog<'_>,
    tell: &dyn Fn(&str),
) -> Result<Scan, NoAnswer> {
    let visitor = visit::Visitor::new(tickets, log).await?;
    let mut results = Results::new(chosen).with_known(known);
    let mut all_sites = Vec::new();

    for host in visitor.tickets() {
        if let Err(why) = visitor.addresses(host) {
            for check in checklist.of_part("web").filter(|c| c.group != "dns") {
                results.not_checked(check.id, host.name(), &why.to_string());
            }
            dns::check(&visitor, host, outside, &mut results).await;
            continue;
        }
        tell(&format!("{}: looking for open ports", host.name()));
        let sites = ports::check(&visitor, host, &mut results).await;
        tell(&format!("{}: HTTPS and DNS", host.name()));
        https::check(
            &visitor,
            host,
            &sites,
            &outside.roots,
            outside.now,
            &mut results,
        )
        .await;
        dns::check(&visitor, host, outside, &mut results).await;
        for site in &sites {
            if site.blocked {
                let on_site = ["headers", "cookies", "javascript", "files"];
                for check in checklist.of_part("web") {
                    if on_site.contains(&check.group.as_str()) {
                        let why = "the site refused the visit (403), maybe a firewall";
                        results.not_checked(check.id, site.url.as_str(), why);
                    }
                }
                continue;
            }
            tell(&format!("{}: looking at the site", site.url));
            let pages = pages::check(&visitor, host, site, &mut results).await;
            javascript::check(&visitor, site, &pages, &mut results).await;
            files::check(&visitor, site, &mut results).await;
        }
        all_sites.extend(sites);
    }
    Ok(Scan {
        results: results.finish(checklist.of_part("web").map(|c| c.id), target),
        sites: all_sites,
        requests: visitor.sent(),
    })
}

#[cfg(test)]
mod tests_help {
    use ferrobreach_core::scope::{AllowedHost, Level, Scope};

    use super::WriteLog;

    /// Real tickets, from the real gate.
    pub fn tickets(hosts: &[&str], ports: Option<&str>) -> Vec<AllowedHost> {
        let ports = ports.map(|p| format!("ports = {p}")).unwrap_or_default();
        let text = format!(
            "owner = \"T\"\nexpires = \"2099-01-01\"\n[[target]]\nname = \"t\"\nhosts = {hosts:?}\n{ports}"
        );
        let today = "2027-01-01".parse().unwrap();
        Scope::parse(&text)
            .unwrap()
            .allow("t", Level::Look, today)
            .unwrap()
            .hosts
    }

    pub fn no_log() -> Box<WriteLog<'static>> {
        Box::new(|_, _| Ok(()))
    }
}
