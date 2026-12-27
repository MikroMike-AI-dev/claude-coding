# claude-coding: hakunäkyvyyden tarkistin

Kokeiluprojekti [Laravel Rustilla](https://github.com/laravel/rust) (beta). Komento `seo:check` käy sivuston läpi ja raportoi:

- puuttuvat, liian lyhyet tai pitkät ja toistuvat otsikot ja meta-kuvaukset
- puuttuvat tai ylimääräiset `<h1>`-otsikot
- `noindex`-merkinnät, puuttuvat `lang`- ja canonical-tiedot
- kuvat ilman `alt`-tekstiä
- puuttuvat jakotiedot (Open Graph) ja virheellinen rakenteinen data (JSON-LD); löydetyt tyypit listataan
- rikkinäiset sisäiset linkit
- puuttuvat `robots.txt` ja `sitemap.xml`

Ulkoisia linkkejä ei tarkisteta. JavaScriptillä rakennettu sisältö ei näy tarkistimelle.

## Ajo GitHubissa

**Actions → SEO-tarkistus → Run workflow**. Raportti näkyy ajon yhteenvedossa ja ladattavana tiedostona.

## Ajo omalla koneella

Vaatii Rustin 1.99 tai uudemman.

```sh
cp .env.example .env
cargo run -- seo:check https://mikromike.fi/ --output raportti.md
```

Testit: `cargo test`
