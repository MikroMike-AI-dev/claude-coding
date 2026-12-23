use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::http::client::reqwest::Url;

use crate::seo;

/// Tarkista sivuston hakunäkyvyys.
#[command("seo:check")]
async fn seo_check(
    /// Sivuston etusivu, esim. https://example.com
    url: String,
    /// Enintään näin monta sivua.
    #[arg(long, default_value_t = 100)]
    max_pages: usize,
    /// Kirjoita raportti tähän Markdown-tiedostoon.
    #[arg(long)]
    output: Option<PathBuf>,
    /// Älä avaa erillistä yhteyttä varmenteen tarkistamiseksi.
    #[arg(long)]
    skip_certificate: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let url = Url::parse(&url)?;
    let reachability = seo::check_reachability(&url, !skip_certificate).await?;
    let mut report = seo::crawl(url, max_pages).await?;
    report.reachability = reachability;
    let markdown = report.to_markdown();

    match output {
        Some(path) => {
            tokio::fs::write(&path, markdown).await?;
            console.success(format!("Raportti: {}", path.display()));
        }
        None => console.line(markdown),
    }

    Ok(())
}
