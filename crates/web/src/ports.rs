//! Open ports, and which of them are websites.

use std::time::Duration;

use ferrobreach_core::results::{Certainty, Results};
use ferrobreach_core::scope::AllowedHost;
use futures_util::future::join_all;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;

use crate::Site;
use crate::https::find_site;
use crate::visit::Visitor;

const WEB: [u16; 14] = [
    80, 443, 8080, 8443, 3000, 3001, 4200, 5000, 5173, 8000, 8081, 8082, 8888, 9000,
];
const DATABASES: [(u16, &str); 11] = [
    (1433, "SQL Server"),
    (1521, "Oracle"),
    (2379, "etcd"),
    (3306, "MySQL"),
    (5432, "PostgreSQL"),
    (5984, "CouchDB"),
    (REDIS, "Redis"),
    (9042, "Cassandra"),
    (9200, "Elasticsearch"),
    (11211, "Memcached"),
    (27017, "MongoDB"),
];
const ADMIN: [(u16, &str); 8] = [
    (21, "FTP"),
    (22, "SSH"),
    (23, "Telnet"),
    (445, "Windows file sharing"),
    (2375, "Docker without a password"),
    (3389, "Windows remote desktop"),
    (5900, "VNC screen sharing"),
    (5985, "Windows remote management"),
];
const REDIS: u16 = 6379;

/// Find the open ports, judge them, and give back the websites.
pub async fn check(visitor: &Visitor<'_>, host: &AllowedHost, results: &mut Results) -> Vec<Site> {
    let ports: Vec<u16> = match host.ports() {
        Some(list) => list.to_vec(),
        None => WEB
            .into_iter()
            .chain(DATABASES.iter().chain(&ADMIN).map(|(port, _)| *port))
            .collect(),
    };
    // They start one after another, because of the speed limit. But a silent
    // port does not hold up the next one.
    let tries = ports.iter().map(|port| async move {
        let answer = visitor.connect(host, *port).await;
        (*port, answer.map(|stream| stream.is_some()))
    });
    let answers = join_all(tries).await;
    let open: Vec<u16> = answers
        .iter()
        .filter(|(_, answer)| *answer == Ok(true))
        .map(|(port, _)| *port)
        .collect();

    for (check, known) in [
        ("open-database", &DATABASES[..]),
        ("open-admin-port", &ADMIN[..]),
    ] {
        judge(visitor, host, check, known, &answers, results);
    }

    // No answer counts as closed only if other ports answered. Otherwise the
    // whole computer may be away.
    let awake = answers.iter().any(|(_, answer)| answer.is_ok());
    for (port, answer) in &answers {
        if *answer == Ok(false) || (answer.is_err() && awake) {
            results.now_fine("redis-no-password", &format!("{}:{port}", host.name()));
        }
    }

    let mut sites = Vec::new();
    for port in open {
        let known = DATABASES.iter().chain(&ADMIN).any(|(p, _)| *p == port);
        if !known && let Some(site) = find_site(visitor, host, port).await {
            sites.push(site);
            results.now_fine("redis-no-password", &format!("{}:{port}", host.name()));
            continue;
        }
        // Redis is often moved to another port, so unknown ports are asked too.
        if (!known || port == REDIS) && results.wants(&["redis-no-password"]) {
            check_redis(visitor, host, port, results).await;
        }
    }
    results.does_not_apply_if_quiet("redis-no-password", host.name(), "I found no Redis");
    sites
}

fn judge(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    check: &'static str,
    known: &[(u16, &str)],
    answers: &[(u16, Result<bool, crate::NoAnswer>)],
    results: &mut Results,
) {
    let name = host.name();
    if visitor.is_this_computer(host) {
        let why = "the internet can't reach your own computer";
        results.does_not_apply(check, name, why);
        return;
    }
    // If nothing at all answered, a firewall may hide everything from us only.
    if answers.iter().all(|(_, answer)| answer.is_err()) {
        results.not_checked(check, name, "no port gave any answer");
        return;
    }
    let mut found = false;
    let mut asked = false;
    for (port, service) in known {
        let Some((_, answer)) = answers.iter().find(|(p, _)| p == port) else {
            continue;
        };
        asked = true;
        if *answer == Ok(true) {
            found = true;
            let saw = format!("port {port} is open, normally {service}");
            let place = format!("{name}:{port}");
            results.problem(check, &place, &saw, Certainty::Proven);
        } else {
            // Other ports answered, so this one is closed or behind a firewall.
            results.now_fine(check, &format!("{name}:{port}"));
        }
    }
    if !asked {
        results.not_checked(check, name, "these ports are not in your scope file");
    } else if !found {
        results.passed(check, name);
    }
}

/// `PING` changes nothing. A Redis with a password answers with an error.
async fn check_redis(visitor: &Visitor<'_>, host: &AllowedHost, port: u16, results: &mut Results) {
    let place = format!("{}:{port}", host.name());
    let unclear = "the port is open, but it gave no clear answer";
    let Ok(Some(mut stream)) = visitor.connect(host, port).await else {
        results.not_checked("redis-no-password", &place, unclear);
        return;
    };
    let mut answer = [0; 7];
    let talk = async {
        stream.write_all(b"PING\r\n").await?;
        stream.read_exact(&mut answer).await
    };
    if !matches!(timeout(Duration::from_secs(3), talk).await, Ok(Ok(_))) {
        // Most ports that stay silent are no Redis. Only an old problem is unclear.
        if results.known("redis-no-password").contains(&place) {
            results.not_checked("redis-no-password", &place, unclear);
        }
        return;
    }
    if &answer == b"+PONG\r\n" {
        let saw = "it answered PING without a password";
        results.problem("redis-no-password", &place, saw, Certainty::Proven);
    } else if answer.starts_with(b"-NOAUTH") || answer.starts_with(b"-DENIED") {
        results.passed("redis-no-password", &place);
    } else {
        results.now_fine("redis-no-password", &place);
    }
}
