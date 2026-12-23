//! Vaihe 1: tavoitettavuus ja HTTPS.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use laravel::http::client::reqwest::Url;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore, crypto::aws_lc_rs};
use x509_parser::parse_x509_certificate;

/// Varoitetaan, jos varmenne vanhenee tätä useamman päivän sisällä.
const CERTIFICATE_WARNING_DAYS: i64 = 14;

pub struct Check {
    pub name: &'static str,
    pub passed: bool,
    pub detail: String,
}

impl Check {
    fn new(name: &'static str, passed: bool, detail: impl Into<String>) -> Self {
        Self {
            name,
            passed,
            detail: detail.into(),
        }
    }
}

pub async fn check(url: &Url, certificate: bool) -> laravel::Result<Vec<Check>> {
    let host = url.host_str().unwrap_or_default().to_string();
    let mut checks = vec![home(url).await, redirects_to_https(url).await?];

    // IP-osoitteilla ja localhostilla ei ole www-muotoa.
    if host.contains('.') && host.parse::<std::net::IpAddr>().is_err() {
        checks.push(www(&host).await?);
    }

    if certificate && url.scheme() == "https" {
        checks.push(expiry(&host, url.port().unwrap_or(443)).await);
    }

    checks.push(missing_page(url).await?);

    Ok(checks)
}

async fn home(url: &Url) -> Check {
    const NAME: &str = "Etusivu vastaa";

    match super::fetch(url).await {
        Ok(response) => Check::new(
            NAME,
            response.successful(),
            format!("HTTP {} ({})", response.status().as_u16(), response.url()),
        ),
        Err(error) => Check::new(NAME, false, error.to_string()),
    }
}

async fn redirects_to_https(url: &Url) -> laravel::Result<Check> {
    const NAME: &str = "http ohjautuu https-osoitteeseen";

    let mut plain = url.join("/")?;
    let _ = plain.set_scheme("http");
    let _ = plain.set_port(None);

    Ok(match super::fetch(&plain).await {
        Ok(response) => Check::new(
            NAME,
            response.url().starts_with("https://"),
            format!("{plain} päätyy osoitteeseen {}", response.url()),
        ),
        Err(error) => Check::new(NAME, false, error.to_string()),
    })
}

async fn www(host: &str) -> laravel::Result<Check> {
    const NAME: &str = "www ja ilman www päätyvät samaan";

    let bare = host.strip_prefix("www.").unwrap_or(host);
    let mut finals = Vec::new();

    for name in [bare.to_string(), format!("www.{bare}")] {
        match super::fetch(&Url::parse(&format!("https://{name}/"))?).await {
            Ok(response) if response.successful() => finals.push(Url::parse(response.url())?),
            Ok(response) => {
                let status = response.status().as_u16();

                return Ok(Check::new(NAME, false, format!("{name}: HTTP {status}")));
            }
            Err(error) => return Ok(Check::new(NAME, false, format!("{name}: {error}"))),
        }
    }

    Ok(Check::new(
        NAME,
        finals[0].host_str() == finals[1].host_str(),
        format!("{} ja {}", finals[0], finals[1]),
    ))
}

async fn missing_page(url: &Url) -> laravel::Result<Check> {
    const NAME: &str = "Olematon sivu palauttaa 404";

    let missing = url.join("/seo-check-sivua-ei-ole")?;

    Ok(match super::fetch(&missing).await {
        Ok(response) => {
            let status = response.status().as_u16();

            Check::new(NAME, matches!(status, 404 | 410), format!("HTTP {status}"))
        }
        Err(error) => Check::new(NAME, false, error.to_string()),
    })
}

async fn expiry(host: &str, port: u16) -> Check {
    const NAME: &str = "TLS-varmenne on voimassa";

    let lookup = tokio::time::timeout(Duration::from_secs(15), not_after(host, port)).await;

    match lookup {
        Ok(Ok(not_after)) => {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs() as i64);
            let days = (not_after - now) / 86_400;

            Check::new(
                NAME,
                days > CERTIFICATE_WARNING_DAYS,
                format!("vanhenee {days} päivän kuluttua"),
            )
        }
        Ok(Err(error)) => Check::new(NAME, false, error.to_string()),
        Err(_) => Check::new(NAME, false, "aikakatkaisu"),
    }
}

/// Varmenteen viimeinen voimassaolohetki Unix-aikana.
async fn not_after(host: &str, port: u16) -> laravel::Result<i64> {
    let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let config = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();

    let tcp = tokio::net::TcpStream::connect((host, port)).await?;
    let tls = TlsConnector::from(Arc::new(config))
        .connect(ServerName::try_from(host.to_string())?, tcp)
        .await?;

    let certificate = tls
        .get_ref()
        .1
        .peer_certificates()
        .and_then(<[_]>::first)
        .expect("a completed handshake has a server certificate");
    let (_, parsed) =
        parse_x509_certificate(certificate.as_ref()).map_err(|error| std::io::Error::other(error.to_string()))?;

    Ok(parsed.validity().not_after.timestamp())
}
