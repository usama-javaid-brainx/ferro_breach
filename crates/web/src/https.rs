//! HTTPS, certificates and old TLS versions.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ferrobreach_core::results::{Certainty, Results};
use ferrobreach_core::scope::AllowedHost;
use jiff::Timestamp;
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, Error, RootCertStore, SignatureScheme,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use url::Url;
use x509_parser::prelude::{FromDer, X509Certificate};

use crate::Site;
use crate::visit::{Ask, NoAnswer, Visitor, in_url};

const WAIT: Duration = Duration::from_secs(5);
const DAY: i64 = 24 * 60 * 60;

/// The authorities that browsers trust.
pub fn public_roots() -> RootCertStore {
    RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    }
}

/// Looks at the certificate like a browser, keeps the verdict, and goes on.
#[derive(Debug)]
struct Witness {
    /// Without it, every certificate is accepted and nothing is judged.
    judge: Option<Arc<WebPkiServerVerifier>>,
    provider: Arc<CryptoProvider>,
    seen: Mutex<Option<Seen>>,
}

#[derive(Debug, Clone)]
struct Seen {
    certificate: Vec<u8>,
    verdict: Result<(), Error>,
}

impl ServerCertVerifier for Witness {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        if let (Some(judge), Ok(mut seen)) = (&self.judge, self.seen.lock()) {
            *seen = Some(Seen {
                certificate: end_entity.to_vec(),
                verdict: judge
                    .verify_server_cert(end_entity, intermediates, server_name, ocsp, now)
                    .map(|_| ()),
            });
        }
        Ok(ServerCertVerified::assertion())
    }

    // The server must still prove that it owns the certificate.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let known = &self.provider.signature_verification_algorithms;
        rustls::crypto::verify_tls12_signature(message, certificate, signed, known)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let known = &self.provider.signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, certificate, signed, known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

fn settings(witness: Arc<Witness>) -> Result<ClientConfig, Error> {
    let provider = witness.provider.clone();
    Ok(ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(witness)
        .with_no_client_auth())
}

/// For normal page visits. The certificate is judged separately, below.
pub fn accept_any_certificate() -> Result<ClientConfig, Error> {
    settings(Arc::new(Witness {
        judge: None,
        provider: provider(),
        seen: Mutex::new(None),
    }))
}

pub async fn check(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    sites: &[Site],
    roots: &RootCertStore,
    now: Timestamp,
    results: &mut Results,
) {
    let secure: Vec<&Site> = sites.iter().filter(|s| s.is_https()).collect();
    for site in &secure {
        check_certificate(visitor, host, site, roots, now, results).await;
        check_old_versions(visitor, host, site, results).await;
    }
    for check in ["certificate-bad", "certificate-ends-soon", "old-tls"] {
        if secure.is_empty() {
            results.does_not_apply(check, host.name(), "no HTTPS site answered");
        }
    }
    check_redirect(visitor, host, sites, results).await;
}

async fn check_redirect(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    sites: &[Site],
    results: &mut Results,
) {
    const BOTH: [&str; 2] = ["no-https", "https-redirect"];
    let name = host.name();
    if visitor.is_this_computer(host) {
        for check in BOTH {
            results.does_not_apply(check, name, "it runs only on your own computer");
        }
        return;
    }
    if sites.is_empty() {
        return;
    }
    if !sites.iter().any(Site::is_https) {
        if host.allows_port(443) {
            let saw = "only HTTP answered";
            results.problem("no-https", name, saw, Certainty::Proven);
        } else {
            let why = "port 443 is not in your scope file";
            results.not_checked("no-https", name, why);
        }
        results.does_not_apply("https-redirect", name, "there is no HTTPS yet");
        return;
    }
    results.passed("no-https", name);
    let Some(plain) = sites.iter().find(|s| !s.is_https() && s.port() == 80) else {
        results.passed("https-redirect", name);
        return;
    };
    if !results.wants(&["https-redirect"]) {
        return;
    }
    match visitor.get(&plain.url, &Ask::PAGE).await {
        Ok(answer) => {
            let end = answer.points_to.as_ref().unwrap_or(&answer.url);
            let bad = (end.scheme() != "https")
                .then(|| format!("it ends at {}", end.origin().ascii_serialization()));
            results.judge("https-redirect", plain.url.as_str(), bad);
        }
        Err(why) => results.not_checked("https-redirect", name, &why.to_string()),
    }
}

async fn check_certificate(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    site: &Site,
    roots: &RootCertStore,
    now: Timestamp,
    results: &mut Results,
) {
    const BOTH: [&str; 2] = ["certificate-bad", "certificate-ends-soon"];
    if !results.wants(&BOTH) {
        return;
    }
    let place = site.url.as_str();
    let seen = match fetch_certificate(visitor, host, site.port(), roots).await {
        Ok(seen) => seen,
        Err(why) => {
            for check in BOTH {
                results.not_checked(check, place, &why.to_string());
            }
            return;
        }
    };
    let bad = seen.verdict.as_ref().err().map(in_plain_words);
    let is_bad = bad.is_some();
    results.judge("certificate-bad", place, bad);
    if is_bad {
        let why = "first repair the certificate";
        results.does_not_apply("certificate-ends-soon", place, why);
        return;
    }
    match X509Certificate::from_der(&seen.certificate) {
        Ok((_, certificate)) => {
            let life = certificate.validity();
            let (start, end) = (life.not_before.timestamp(), life.not_after.timestamp());
            let soon = ends_soon(start, end, now.as_second());
            results.judge("certificate-ends-soon", place, soon);
        }
        Err(_) => results.not_checked("certificate-ends-soon", place, "I can't read its dates"),
    }
}

/// Some certificates live 90 days and some only 6. So "soon" is the last fifth
/// of its life, but never more than 30 days.
fn ends_soon(start: i64, end: i64, now: i64) -> Option<String> {
    let limit = ((end - start) / 5).min(30 * DAY);
    (end - now < limit).then(|| format!("{} days are left", (end - now) / DAY))
}

fn in_plain_words(error: &Error) -> String {
    let Error::InvalidCertificate(problem) = error else {
        return "a browser would refuse it".to_string();
    };
    match problem {
        CertificateError::Expired | CertificateError::ExpiredContext { .. } => "it has expired",
        CertificateError::NotValidYet | CertificateError::NotValidYetContext { .. } => {
            "it is not valid yet"
        }
        CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. } => {
            "it belongs to another name"
        }
        CertificateError::UnknownIssuer => {
            "no public authority signed it, or a part of the chain is missing"
        }
        _ => "a browser would refuse it",
    }
    .to_string()
}

async fn fetch_certificate(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    port: u16,
    roots: &RootCertStore,
) -> Result<Seen, NoAnswer> {
    let failed = |why: &str| NoAnswer::Failed(why.to_string());
    let judge = WebPkiServerVerifier::builder_with_provider(Arc::new(roots.clone()), provider())
        .build()
        .map_err(|_| failed("the list of authorities is empty"))?;
    let witness = Arc::new(Witness {
        judge: Some(judge),
        provider: provider(),
        seen: Mutex::new(None),
    });
    let name = ServerName::try_from(host.name().to_string())
        .map_err(|_| failed("this name can't have a certificate"))?;
    let stream = visitor
        .connect(host, port)
        .await?
        .ok_or_else(|| failed("the port is closed"))?;
    let settings = settings(witness.clone()).map_err(|_| failed("HTTPS does not work here"))?;
    let connector = TlsConnector::from(Arc::new(settings));
    let handshake = timeout(WAIT, connector.connect(name, stream)).await;
    let seen = witness.seen.lock().ok().and_then(|seen| seen.clone());
    match (seen, handshake) {
        (Some(seen), _) => Ok(seen),
        (None, Err(_)) => Err(failed("it took too long")),
        (None, _) => Err(failed("the HTTPS handshake failed")),
    }
}

async fn check_old_versions(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    site: &Site,
    results: &mut Results,
) {
    if !results.wants(&["old-tls"]) {
        return;
    }
    let place = site.url.as_str();
    let mut accepted = Vec::new();
    for (word, version) in [("TLS 1.0", 1), ("TLS 1.1", 2)] {
        match offers_version(visitor, host, site.port(), version).await {
            Ok(true) => accepted.push(word),
            Ok(false) => {}
            Err(why) => {
                results.not_checked("old-tls", place, &why.to_string());
                return;
            }
        }
    }
    let bad = (!accepted.is_empty()).then(|| format!("it accepted {}", accepted.join(" and ")));
    results.judge("old-tls", place, bad);
}

/// Modern libraries refuse to speak TLS 1.0. So we write the first message
/// ourselves, read the first answer, and hang up.
async fn offers_version(
    visitor: &Visitor<'_>,
    host: &AllowedHost,
    port: u16,
    minor: u8,
) -> Result<bool, NoAnswer> {
    let Some(mut stream) = visitor.connect(host, port).await? else {
        return Err(NoAnswer::Failed("the port is closed".to_string()));
    };
    let hello = first_message(host.name(), minor);
    let mut answer = [0; 11];
    let talk = async {
        stream.write_all(&hello).await?;
        stream.read_exact(&mut answer).await
    };
    match timeout(WAIT, talk).await {
        // 22 and 2 mean "server hello". Bytes 9 and 10 are the chosen version.
        Ok(Ok(_)) => Ok(answer[0] == 22 && answer[5] == 2 && answer[9] == 3 && answer[10] == minor),
        // A short answer is an alert, and hanging up is also a clear no.
        Ok(Err(_)) => Ok(false),
        Err(_) => Err(NoAnswer::Failed("it took too long".to_string())),
    }
}

fn first_message(host: &str, minor: u8) -> Vec<u8> {
    fn with_length(body: &[u8]) -> Vec<u8> {
        let length = u16::try_from(body.len()).unwrap_or(u16::MAX);
        [&length.to_be_bytes()[..], body].concat()
    }
    let mut extensions = Vec::new();
    if host.parse::<std::net::IpAddr>().is_err() {
        // The name of the site. A server with many sites needs it.
        let name = [&[0][..], &with_length(host.as_bytes())].concat();
        extensions.extend([0, 0]);
        extensions.extend(with_length(&with_length(&name)));
    }
    // Which curves and point formats we know.
    extensions.extend([0, 10, 0, 8, 0, 6, 0, 29, 0, 23, 0, 24]);
    extensions.extend([0, 11, 0, 2, 1, 0]);

    let mut body = vec![3, minor];
    body.extend([0x46; 32]); // Normally random. We hang up before it matters.
    body.push(0);
    body.extend(with_length(&[
        0xc0, 0x14, 0xc0, 0x0a, 0xc0, 0x13, 0xc0, 0x09, 0x00, 0x39, 0x00, 0x33, 0x00, 0x35, 0x00,
        0x2f, 0x00, 0x0a,
    ]));
    body.extend([1, 0]);
    body.extend(with_length(&extensions));

    let message = [&[1, 0][..], &with_length(&body)].concat();
    [&[22, 3, 1][..], &with_length(&message)].concat()
}

/// Is there HTTPS or HTTP behind an open port?
pub async fn find_site(visitor: &Visitor<'_>, host: &AllowedHost, port: u16) -> Option<Site> {
    let secure_first = matches!(port, 443 | 8443);
    let order = if secure_first {
        ["https", "http"]
    } else {
        ["http", "https"]
    };
    for scheme in order {
        let url = format!("{scheme}://{}:{port}/", in_url(host.name()));
        let Ok(url) = Url::parse(&url) else { continue };
        let Ok(answer) = visitor.get(&url, &Ask::PEEK).await else {
            continue;
        };
        // Servers with HTTPS answer a plain request with this hint.
        let hint = answer.text().to_lowercase();
        if scheme == "http" && answer.status == 400 && hint.contains("https") {
            continue;
        }
        let blocked = answer.status == 403;
        return Some(Site { url, blocked });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soon_depends_on_the_life_of_the_certificate() {
        // 90 days: the last 18 days are soon.
        assert!(ends_soon(0, 90 * DAY, 60 * DAY).is_none());
        assert!(ends_soon(0, 90 * DAY, 75 * DAY).is_some());
        // 6 days: two days left is normal.
        assert!(ends_soon(0, 6 * DAY, 4 * DAY).is_none());
        // One year: never more than 30 days.
        assert!(ends_soon(0, 365 * DAY, 330 * DAY).is_none());
        assert!(ends_soon(0, 365 * DAY, 340 * DAY).is_some());
    }
}
