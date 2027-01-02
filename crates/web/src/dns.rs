//! Questions to the DNS: email protection and forgotten names.
//!
//! DNS questions go to the DNS server of your computer, not to the target.

use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use ferrobreach_core::results::{Certainty, Results};
use ferrobreach_core::scope::AllowedHost;
use futures_util::future::join_all;
use hickory_resolver::TokioResolver;
use hickory_resolver::config::{ConnectionConfig, NameServerConfig, ResolverConfig};
use hickory_resolver::net::runtime::TokioRuntimeProvider;
use hickory_resolver::proto::rr::{RData, RecordType};
use tokio::time::timeout;

use crate::Outside;
use crate::visit::Visitor;

const WAIT: Duration = Duration::from_secs(8);
const MAIL: [&str; 2] = ["spf-missing", "dmarc-weak"];

/// Names that companies often use and then forget.
const COMMON: [&str; 24] = [
    "www",
    "api",
    "app",
    "admin",
    "dev",
    "test",
    "testing",
    "stage",
    "staging",
    "uat",
    "qa",
    "demo",
    "beta",
    "old",
    "new",
    "backup",
    "blog",
    "shop",
    "portal",
    "dashboard",
    "docs",
    "cdn",
    "jenkins",
    "grafana",
];

#[derive(Debug, thiserror::Error)]
#[error("DNS does not work on this computer")]
pub struct DnsError;

pub struct Dns {
    resolver: TokioResolver,
}

/// "There is no such name" is an answer. "I don't know" is not.
#[derive(Debug, PartialEq)]
enum Found {
    Records(Vec<String>),
    /// The name exists, but it has no record of this kind.
    Empty,
    NoSuchName,
}

impl Dns {
    pub fn of_this_computer() -> Result<Dns, DnsError> {
        let builder = TokioResolver::builder_tokio().map_err(|_| DnsError)?;
        let resolver = builder.build().map_err(|_| DnsError)?;
        Ok(Dns { resolver })
    }

    /// Ask one chosen DNS server. The tests use this.
    pub fn at(server: SocketAddr) -> Result<Dns, DnsError> {
        let mut connection = ConnectionConfig::udp();
        connection.port = server.port();
        let server = NameServerConfig::new(server.ip(), true, vec![connection]);
        let config = ResolverConfig::from_parts(None, Vec::new(), vec![server]);
        let provider = TokioRuntimeProvider::default();
        let resolver = TokioResolver::builder_with_config(config, provider)
            .build()
            .map_err(|_| DnsError)?;
        Ok(Dns { resolver })
    }

    async fn ask(&self, name: &str, kind: RecordType) -> Result<Found, String> {
        // The dot at the end means: exactly this name, without additions.
        let question = self.resolver.lookup(format!("{name}."), kind);
        match timeout(WAIT, question).await {
            Err(_) => Err("the DNS server took too long".to_string()),
            Ok(Ok(answer)) => {
                let records: Vec<String> = answer
                    .answers()
                    .iter()
                    .filter(|r| r.record_type() == kind)
                    .map(|r| match &r.data {
                        // Long texts come in pieces that belong together.
                        RData::TXT(text) => text
                            .txt_data
                            .iter()
                            .map(|piece| String::from_utf8_lossy(piece))
                            .collect(),
                        other => other.to_string(),
                    })
                    .collect();
                Ok(if records.is_empty() {
                    Found::Empty
                } else {
                    Found::Records(records)
                })
            }
            Ok(Err(e)) if e.is_nx_domain() => Ok(Found::NoSuchName),
            Ok(Err(e)) if e.is_no_records_found() => Ok(Found::Empty),
            Ok(Err(_)) => Err("the DNS server gave no useful answer".to_string()),
        }
    }

    async fn texts(&self, name: &str) -> Result<Vec<String>, String> {
        Ok(match self.ask(name, RecordType::TXT).await? {
            Found::Records(list) => list,
            _ => Vec::new(),
        })
    }

    async fn has(&self, name: &str, kind: RecordType) -> Result<bool, String> {
        Ok(matches!(self.ask(name, kind).await?, Found::Records(_)))
    }

    /// Does this name lead to an address?
    async fn lives(&self, name: &str) -> Result<bool, String> {
        Ok(self.has(name, RecordType::A).await? || self.has(name, RecordType::AAAA).await?)
    }
}

pub async fn check(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    outside: &Outside,
    results: &mut Results,
) {
    const ALL: [&str; 4] = [
        "dangling-name",
        "unlisted-subdomain",
        "spf-missing",
        "dmarc-weak",
    ];
    let name = host.name();
    if !results.wants(&ALL) {
        return;
    }
    if name.parse::<IpAddr>().is_ok() || !name.contains('.') {
        for check in ALL {
            results.does_not_apply(check, name, "it has no name in the public DNS");
        }
        return;
    }
    let Some(dns) = &outside.dns else {
        for check in ALL {
            results.not_checked(check, name, &DnsError.to_string());
        }
        return;
    };
    // Email and subdomains belong to the domain, also if the site is at www.
    let domain = name.strip_prefix("www.").unwrap_or(name);
    if results.wants(&MAIL) {
        check_mail(dns, domain, results).await;
    }
    if results.wants(&["dangling-name", "unlisted-subdomain"]) {
        check_names(dns, visitor, name, domain, results).await;
    }
}

async fn check_mail(dns: &Dns, domain: &str, results: &mut Results) {
    // `shop.company.example` normally sends no email. A domain of its own has
    // NS records, and a name that gets email has MX records.
    let has_own = match dns.has(domain, RecordType::NS).await {
        Ok(true) => Ok(true),
        Ok(false) => dns.has(domain, RecordType::MX).await,
        Err(why) => Err(why),
    };
    match has_own {
        Ok(true) => {}
        Ok(false) => {
            for check in MAIL {
                results.does_not_apply(check, domain, "it is not a domain of its own");
            }
            return;
        }
        Err(why) => {
            for check in MAIL {
                results.not_checked(check, domain, &why);
            }
            return;
        }
    }
    match dns.texts(domain).await {
        Ok(texts) => results.judge("spf-missing", domain, spf_problem(&texts)),
        Err(why) => results.not_checked("spf-missing", domain, &why),
    }
    match find_dmarc(dns, domain).await {
        Ok(record) => results.judge("dmarc-weak", domain, dmarc_problem(record.as_deref())),
        Err(why) => results.not_checked("dmarc-weak", domain, &why),
    }
}

/// A domain without its own rule uses the rule of the domain above it.
async fn find_dmarc(dns: &Dns, domain: &str) -> Result<Option<String>, String> {
    let mut rest = domain;
    while rest.contains('.') {
        let texts = dns.texts(&format!("_dmarc.{rest}")).await?;
        let found = texts
            .into_iter()
            .find(|t| t.to_lowercase().starts_with("v=dmarc1"));
        if found.is_some() {
            return Ok(found);
        }
        rest = rest.split_once('.').map_or("", |(_, above)| above);
    }
    Ok(None)
}

fn spf_problem(texts: &[String]) -> Option<String> {
    let records: Vec<String> = texts
        .iter()
        .map(|t| t.trim().to_lowercase())
        .filter(|t| t == "v=spf1" || t.starts_with("v=spf1 "))
        .collect();
    match records.as_slice() {
        [] => Some("there is no SPF record".to_string()),
        [one] if one.split(' ').any(|w| w == "+all" || w == "all") => {
            Some("the SPF record allows everyone".to_string())
        }
        [_] => None,
        _ => Some("there are several SPF records, so mail servers ignore them".to_string()),
    }
}

fn dmarc_problem(record: Option<&str>) -> Option<String> {
    let Some(record) = record else {
        return Some("there is no DMARC record".to_string());
    };
    let policy = record
        .to_lowercase()
        .split(';')
        .find_map(|part| part.trim().strip_prefix("p=").map(|p| p.trim().to_string()));
    match policy.as_deref() {
        Some("reject" | "quarantine") => None,
        Some("none") => Some("the record only watches (p=none)".to_string()),
        _ => Some("the record has no valid rule (p=)".to_string()),
    }
}

async fn check_names(
    dns: &Dns,
    visitor: &Visitor<'_>,
    host: &str,
    domain: &str,
    results: &mut Results,
) {
    // Some domains answer for every name, so a found name would mean nothing.
    let invented = format!("ferrobreach-no-such-name.{domain}");
    let wildcard = match dns.ask(&invented, RecordType::A).await {
        Ok(answer) => answer != Found::NoSuchName,
        Err(why) => {
            for check in ["dangling-name", "unlisted-subdomain"] {
                results.not_checked(check, domain, &why);
            }
            return;
        }
    };
    let mut names = BTreeSet::from([host.to_string(), domain.to_string()]);
    if !wildcard {
        names.extend(COMMON.iter().map(|word| format!("{word}.{domain}")));
    }
    for check in ["dangling-name", "unlisted-subdomain"] {
        let end = format!(".{domain}");
        names.extend(
            results
                .known(check)
                .into_iter()
                .filter(|n| n.ends_with(&end)),
        );
    }
    let looks = join_all(names.iter().map(|name| look_at(dns, name))).await;

    let listed = |name: &str| visitor.tickets().iter().any(|t| t.name() == name);
    let mut failed = None;
    let (mut dangling, mut unlisted) = (false, false);
    for (name, look) in names.iter().zip(looks) {
        if matches!(look, Ok(Look::Lives | Look::Nothing)) {
            results.now_fine("dangling-name", name);
        }
        // Gone, or it is in the scope file now. Both are fine.
        if !wildcard && (matches!(look, Ok(Look::Nothing)) || listed(name)) {
            results.now_fine("unlisted-subdomain", name);
        }
        match look {
            Err(why) => failed = Some(why),
            Ok(Look::PointsToNothing(goal)) => {
                dangling = true;
                let saw = format!("it points to {goal}, which does not exist");
                results.problem("dangling-name", name, &saw, Certainty::Possible);
            }
            Ok(Look::Lives) if !listed(name) && name != domain => {
                unlisted = true;
                let saw = "the name has an address. I did not visit it";
                results.problem("unlisted-subdomain", name, saw, Certainty::Proven);
            }
            Ok(_) => {}
        }
    }
    if wildcard {
        let why = "this domain answers for every name";
        results.not_checked("unlisted-subdomain", domain, why);
    }
    for (check, found) in [
        ("dangling-name", dangling),
        ("unlisted-subdomain", unlisted),
    ] {
        match &failed {
            Some(why) => results.not_checked(check, domain, &format!("not completely: {why}")),
            None if !found && !(wildcard && check == "unlisted-subdomain") => {
                results.passed(check, domain);
            }
            None => {}
        }
    }
}

enum Look {
    Lives,
    Nothing,
    PointsToNothing(String),
}

async fn look_at(dns: &Dns, name: &str) -> Result<Look, String> {
    if let Found::Records(goals) = dns.ask(name, RecordType::CNAME).await? {
        let goal = goals
            .first()
            .map(|g| g.trim_end_matches('.').to_string())
            .unwrap_or_default();
        let gone = dns.ask(&goal, RecordType::A).await? == Found::NoSuchName;
        return Ok(if gone {
            Look::PointsToNothing(goal)
        } else {
            Look::Lives
        });
    }
    Ok(if dns.lives(name).await? {
        Look::Lives
    } else {
        Look::Nothing
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spf(texts: &[&str]) -> Option<String> {
        spf_problem(&texts.iter().map(|t| t.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn spf_needs_exactly_one_record_with_an_end() {
        assert_eq!(spf(&["v=spf1 include:mail.example -all"]), None);
        assert_eq!(spf(&["other=1", "v=spf1 -all"]), None);
        assert!(spf(&["other=1"]).is_some());
        assert!(spf(&["v=spf1 +all"]).is_some());
        assert!(spf(&["v=spf1 -all", "v=spf1 ~all"]).is_some());
    }

    #[test]
    fn dmarc_must_stop_false_email() {
        assert_eq!(dmarc_problem(Some("v=DMARC1; p=reject")), None);
        assert_eq!(dmarc_problem(Some("v=DMARC1;p=quarantine;pct=100")), None);
        // sp= is the rule for subdomains, not the rule of the domain.
        assert!(dmarc_problem(Some("v=DMARC1; sp=reject; p=none")).is_some());
        assert!(dmarc_problem(None).is_some());
    }
}
