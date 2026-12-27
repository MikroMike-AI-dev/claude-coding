use laravel::http::client;
use laravel::testing::prelude::*;

const HOME: &str = r#"<html lang="fi"><head>
<title>Etusivu - Esimerkkiyritys</title>
<meta name="description" content="Kuvaus">
<link rel="canonical" href="https://example.test/">
</head><body><h1>Etusivu</h1>
<a href="/rikki">Rikki</a> <a href="/toinen#osa">Toinen</a> <a href="https://muualla.test/">Ulos</a>
</body></html>"#;

const OTHER: &str = r#"<html><head><title>Etusivu - Esimerkkiyritys</title></head>
<body><img src="a.png"></body></html>"#;

fn html(body: &str) -> client::FakeResponse {
    client::response()
        .header("content-type", "text/html; charset=utf-8")
        .body(body.to_string())
}

#[laravel::test]
async fn reports_broken_links_missing_tags_and_duplicates(app: Application) {
    let http = client::fake()
        .with("example.test/rikki", 404)
        .with("example.test/toinen", html(OTHER))
        .with("example.test/robots.txt", "User-agent: *")
        .with("example.test/sitemap.xml", 404)
        .with("example.test*", html(HOME));

    app.command("seo:check https://example.test/ --skip-certificate")
        .await
        .assert_successful()
        .assert_output_contains("Tarkistettuja sivuja: 2.")
        .assert_output_contains("Rikkinäinen osoite, HTTP 404 (linkki sivulla https://example.test/)")
        .assert_output_contains("Meta-kuvaus puuttuu")
        .assert_output_contains("1 kuvalta puuttuu alt-teksti")
        .assert_output_contains("Sama otsikko kuin 1 muulla sivulla")
        .assert_output_contains("https://example.test/sitemap.xml");

    http.assert_not_sent(|request| request.url().contains("muualla.test"));
}

#[laravel::test]
async fn stops_at_the_page_limit(app: Application) {
    let _http = client::fake().with("example.test*", html(HOME));

    app.command("seo:check https://example.test/ --skip-certificate --max-pages 1")
        .await
        .assert_successful()
        .assert_output_contains("Sivuraja täyttyi");
}

#[laravel::test]
async fn reports_reachability_checks(app: Application) {
    let _http = client::fake()
        .with("*seo-check-sivua-ei-ole", 404)
        .with("example.test*", html(HOME));

    app.command("seo:check https://example.test/ --skip-certificate")
        .await
        .assert_successful()
        .assert_output_contains("✅ Etusivu vastaa: HTTP 200")
        .assert_output_contains("✅ Olematon sivu palauttaa 404")
        .assert_output_contains("❌ http ohjautuu https-osoitteeseen");
}

#[laravel::test]
async fn reports_an_unreachable_site(app: Application) {
    let _http = client::fake().with("example.test*", client::response().status(503));

    app.command("seo:check https://example.test/ --skip-certificate")
        .await
        .assert_successful()
        .assert_output_contains("❌ Etusivu vastaa: HTTP 503");
}

#[laravel::test]
async fn reports_open_graph_and_structured_data(app: Application) {
    const PAGE: &str = r#"<html lang="fi"><head>
<meta property="og:title" content="Otsikko">
<meta property="og:image" content="">
<script type="application/ld+json">{"@graph":[{"@type":["LocalBusiness","Store"],"address":{"@type":"PostalAddress"}}]}</script>
<script type="application/ld+json">{rikki</script>
</head><body></body></html>"#;

    let _http = client::fake().with("example.test*", html(PAGE));

    app.command("seo:check https://example.test/ --skip-certificate")
        .await
        .assert_successful()
        .assert_output_contains("Jakotietoja puuttuu: og:description, og:image, og:url")
        .assert_output_contains("Löydetyt tyypit: LocalBusiness, PostalAddress, Store")
        .assert_output_contains("ei ole kelvollista JSONia");
}
