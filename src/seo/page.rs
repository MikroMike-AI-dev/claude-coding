//! Yhden HTML-sivun tarkistukset.

use std::collections::BTreeSet;

use laravel::http::client::reqwest::Url;
use scraper::{Html, Selector};
use serde_json::Value;

const TITLE_MAX: usize = 60;
const TITLE_MIN: usize = 10;
const DESCRIPTION_MAX: usize = 160;
const OPEN_GRAPH: [&str; 4] = ["og:title", "og:description", "og:image", "og:url"];

#[derive(Default)]
pub struct Page {
    pub title: Option<String>,
    pub description: Option<String>,
    pub links: Vec<Url>,
    pub problems: Vec<String>,
    /// JSON-LD:n @type-arvot.
    pub structured_types: BTreeSet<String>,
}

pub fn analyze(url: &Url, html: &str) -> Page {
    let document = Html::parse_document(html);
    let mut problems = Vec::new();

    let title = select(&document, "head title")
        .first()
        .map(|element| squash(&element.text().collect::<String>()))
        .filter(|title| !title.is_empty());

    match title.as_ref().map(|title| title.chars().count()) {
        None => problems.push("Sivun otsikko (<title>) puuttuu".to_string()),
        Some(length) if length > TITLE_MAX => problems.push(format!("Otsikko on pitkä ({length} merkkiä)")),
        Some(length) if length < TITLE_MIN => problems.push(format!("Otsikko on lyhyt ({length} merkkiä)")),
        Some(_) => {}
    }

    let description = meta(&document, "description");

    match description.as_ref().map(|text| text.chars().count()) {
        None => problems.push("Meta-kuvaus puuttuu".to_string()),
        Some(length) if length > DESCRIPTION_MAX => problems.push(format!("Meta-kuvaus on pitkä ({length} merkkiä)")),
        Some(_) => {}
    }

    match select(&document, "h1").len() {
        0 => problems.push("Pääotsikko (<h1>) puuttuu".to_string()),
        1 => {}
        count => problems.push(format!("Sivulla on {count} <h1>-otsikkoa")),
    }

    if meta(&document, "robots").is_some_and(|robots| robots.to_lowercase().contains("noindex")) {
        problems.push("Sivu on merkitty noindex: se ei näy hakukoneissa".to_string());
    }

    if select(&document, "html[lang]").is_empty() {
        problems.push("Kieli puuttuu (<html lang>)".to_string());
    }

    if select(&document, r#"link[rel="canonical"]"#).is_empty() {
        problems.push("Canonical-osoite puuttuu".to_string());
    }

    let images = select(&document, "img:not([alt])").len();

    if images > 0 {
        problems.push(format!("{images} kuvalta puuttuu alt-teksti"));
    }

    let missing: Vec<&str> = OPEN_GRAPH
        .into_iter()
        .filter(|property| !has_property(&document, property))
        .collect();

    if !missing.is_empty() {
        problems.push(format!("Jakotietoja puuttuu: {}", missing.join(", ")));
    }

    let mut structured_types = BTreeSet::new();

    for script in select(&document, r#"script[type="application/ld+json"]"#) {
        match serde_json::from_str(&script.text().collect::<String>()) {
            Ok(data) => collect_types(&data, &mut structured_types),
            Err(_) => problems.push("Rakenteinen data (JSON-LD) ei ole kelvollista JSONia".to_string()),
        }
    }

    let base = select(&document, "base[href]")
        .first()
        .and_then(|element| element.attr("href"))
        .and_then(|href| url.join(href).ok())
        .unwrap_or_else(|| url.clone());

    let links = select(&document, "a[href]")
        .iter()
        .filter_map(|element| element.attr("href"))
        .filter_map(|href| base.join(href.trim()).ok())
        .filter(|link| matches!(link.scheme(), "http" | "https"))
        .map(|mut link| {
            link.set_fragment(None);
            link
        })
        .collect();

    Page {
        title,
        description,
        links,
        problems,
        structured_types,
    }
}

fn select<'a>(document: &'a Html, css: &str) -> Vec<scraper::ElementRef<'a>> {
    let selector = Selector::parse(css).expect("valid CSS selector");

    document.select(&selector).collect()
}

fn meta(document: &Html, name: &str) -> Option<String> {
    select(document, "meta[name][content]")
        .iter()
        .find(|element| {
            element
                .attr("name")
                .is_some_and(|value| value.eq_ignore_ascii_case(name))
        })
        .and_then(|element| element.attr("content"))
        .map(squash)
        .filter(|content| !content.is_empty())
}

fn has_property(document: &Html, property: &str) -> bool {
    select(document, "meta[property][content]").iter().any(|element| {
        element.attr("property") == Some(property)
            && element
                .attr("content")
                .is_some_and(|content| !content.trim().is_empty())
    })
}

// Tyypit voivat olla sisäkkäin, esim. @graph-listassa tai toisen kohteen kentässä.
fn collect_types(value: &Value, types: &mut BTreeSet<String>) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                if key == "@type" {
                    let names = value.as_array().map_or(std::slice::from_ref(value), Vec::as_slice);
                    types.extend(names.iter().filter_map(Value::as_str).map(str::to_string));
                } else {
                    collect_types(value, types);
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| collect_types(item, types)),
        _ => {}
    }
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
