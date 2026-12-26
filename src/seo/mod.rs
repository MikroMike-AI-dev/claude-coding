//! Käy sivuston läpi ja kerää hakunäkyvyyteen vaikuttavat puutteet.

mod page;
mod reachability;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fmt::Write;

use laravel::http::client::{self, reqwest::Url};
use laravel::prelude::*;

pub use reachability::check as check_reachability;

pub struct Report {
    pub reachability: Vec<reachability::Check>,
    pub start: Url,
    pub pages_checked: usize,
    pub truncated: bool,
    pub structured_types: BTreeSet<String>,
    /// Ongelmat osoitteittain.
    pub problems: BTreeMap<String, Vec<String>>,
}

impl Report {
    pub fn to_markdown(&self) -> String {
        let mut out = format!(
            "# Hakunäkyvyyden tarkistus: {}\n\nTarkistettuja sivuja: {}. Osoitteita, joissa on huomautettavaa: {}.\n",
            self.start,
            self.pages_checked,
            self.problems.len()
        );

        if !self.reachability.is_empty() {
            out.push_str("\n## Vaihe 1: Tavoitettavuus ja HTTPS\n\n");

            for check in &self.reachability {
                let mark = if check.passed { "✅" } else { "❌" };
                let _ = writeln!(out, "- {mark} {}: {}", check.name, check.detail);
            }
        }

        if self.truncated {
            out.push_str("\n**Sivuraja täyttyi, joten kaikkea ei käyty läpi.**\n");
        }

        if self.pages_checked > 0 {
            out.push_str("\n## Rakenteinen data (JSON-LD)\n\n");

            if self.structured_types.is_empty() {
                out.push_str("Yhtään tyyppiä ei löytynyt.\n");
            } else {
                let types: Vec<&str> = self.structured_types.iter().map(String::as_str).collect();
                let _ = writeln!(out, "Löydetyt tyypit: {}", types.join(", "));
            }
        }

        for (url, problems) in &self.problems {
            let _ = write!(out, "\n## {url}\n\n");

            for problem in problems {
                let _ = writeln!(out, "- {problem}");
            }
        }

        out
    }
}

pub async fn crawl(mut start: Url, max_pages: usize) -> laravel::Result<Report> {
    let first = match fetch(&start).await {
        Ok(response) => response,
        // Raportoidaan eikä kaadeta, jotta muut tarkistukset näkyvät.
        Err(error) => {
            return Ok(Report {
                reachability: Vec::new(),
                problems: BTreeMap::from([(start.to_string(), vec![format!("Ei vastausta: {error}")])]),
                start,
                pages_checked: 0,
                truncated: false,
                structured_types: BTreeSet::new(),
            });
        }
    };

    // Seurataan uudelleenohjaus, esim. http -> https tai www-osoitteeseen.
    start = Url::parse(first.url())?;

    let mut queue = VecDeque::from([start.clone()]);
    let mut seen = HashSet::from([start.clone()]);
    let mut found_on: HashMap<Url, Url> = HashMap::new();
    let mut titles: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut descriptions: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut problems: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut visited = HashSet::new();
    let mut structured_types = BTreeSet::new();
    let mut pages_checked = 0;
    let mut requests = 0;
    let mut truncated = false;
    let mut first = Some(first);

    while let Some(url) = queue.pop_front() {
        // Katto pyynnöille, jotta suuri tai loputon sivusto ei pidä ajoa käynnissä.
        if pages_checked >= max_pages || requests >= max_pages * 3 {
            truncated = true;
            break;
        }

        requests += 1;

        let response = match first.take() {
            Some(response) => Ok(response),
            None => fetch(&url).await,
        };

        let source = found_on
            .get(&url)
            .map(|page| format!(" (linkki sivulla {page})"))
            .unwrap_or_default();

        let response = match response {
            Ok(response) => response,
            Err(error) => {
                problems
                    .entry(url.to_string())
                    .or_default()
                    .push(format!("Ei vastausta{source}: {error}"));
                continue;
            }
        };

        if response.failed() {
            let status = response.status().as_u16();

            problems
                .entry(url.to_string())
                .or_default()
                .push(format!("Rikkinäinen osoite, HTTP {status}{source}"));
            continue;
        }

        let Ok(final_url) = Url::parse(response.url()) else {
            continue;
        };
        let is_html = response
            .header("content-type")
            .is_some_and(|kind| kind.contains("text/html"));

        if !is_html || !same_site(&final_url, &start) || !visited.insert(final_url.clone()) {
            continue;
        }

        pages_checked += 1;

        let page = page::analyze(&final_url, &response.text());

        if let Some(title) = page.title {
            titles.entry(title).or_default().push(final_url.to_string());
        }

        if let Some(description) = page.description {
            descriptions.entry(description).or_default().push(final_url.to_string());
        }

        structured_types.extend(page.structured_types);

        if !page.problems.is_empty() {
            problems.entry(final_url.to_string()).or_default().extend(page.problems);
        }

        for link in page.links {
            if same_site(&link, &start) && seen.insert(link.clone()) {
                found_on.insert(link.clone(), final_url.clone());
                queue.push_back(link);
            }
        }
    }

    add_duplicates(&mut problems, titles, "Sama otsikko");
    add_duplicates(&mut problems, descriptions, "Sama meta-kuvaus");

    for file in ["/robots.txt", "/sitemap.xml"] {
        let url = start.join(file)?;
        let found = fetch(&url).await.is_ok_and(|response| response.successful());

        if !found {
            problems
                .entry(url.to_string())
                .or_default()
                .push("Tiedostoa ei löydy".to_string());
        }
    }

    Ok(Report {
        reachability: Vec::new(),
        start,
        pages_checked,
        truncated,
        structured_types,
        problems,
    })
}

async fn fetch(url: &Url) -> Result<client::Response, client::Error> {
    client::get(url.as_str())
        .header("user-agent", "seo-check/0.1")
        .timeout(15.seconds())
        .await
}

fn same_site(a: &Url, b: &Url) -> bool {
    a.host_str() == b.host_str() && a.port_or_known_default() == b.port_or_known_default()
}

fn add_duplicates(
    problems: &mut BTreeMap<String, Vec<String>>,
    pages_by_text: BTreeMap<String, Vec<String>>,
    label: &str,
) {
    for (text, urls) in pages_by_text {
        if urls.len() < 2 {
            continue;
        }

        for url in &urls {
            problems
                .entry(url.clone())
                .or_default()
                .push(format!("{label} kuin {} muulla sivulla: \"{text}\"", urls.len() - 1));
        }
    }
}
